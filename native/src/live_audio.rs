//! macOS Live System Audio Tap (ScreenCaptureKit) + Now Playing Monitor (Spotify / Apple Music).
//! Lets Dithr dance to anything playing on macOS without needing local file playback or virtual drivers.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const LIVE_FFT_SIZE: usize = 1024;

struct TapRing {
    samples: [f32; LIVE_FFT_SIZE],
    write_pos: usize,
    frames_seen: u64,
    last_err: Option<String>,
}

/// Captures desktop system audio at 48 kHz mono f32 via the bundled `dithr-audiotap` ScreenCaptureKit helper.
pub struct SystemAudioTap {
    ring: Arc<Mutex<TapRing>>,
    running: Arc<AtomicBool>,
    child: Option<Child>,
    status: String,
}

impl SystemAudioTap {
    pub fn new() -> Self {
        Self {
            ring: Arc::new(Mutex::new(TapRing {
                samples: [0.0; LIVE_FFT_SIZE],
                write_pos: 0,
                frames_seen: 0,
                last_err: None,
            })),
            running: Arc::new(AtomicBool::new(false)),
            child: None,
            status: "System Audio Idle".into(),
        }
    }

    pub fn is_active(&self) -> bool {
        self.running.load(Ordering::Relaxed) && self.child.is_some()
    }

    fn locate_helper() -> Option<PathBuf> {
        // 1. Next to current executable (inside Dithr.app/Contents/MacOS/ or target/release/)
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let p = dir.join("dithr-audiotap");
                if p.exists() {
                    return Some(p);
                }
                let p2 = dir.join("../Resources/dithr-audiotap");
                if p2.exists() {
                    return Some(p2);
                }
            }
        }
        // 2. Repo relative paths
        for cand in [
            "native/target/release/dithr-audiotap",
            "target/release/dithr-audiotap",
            "/tmp/dithr-audiotap",
        ] {
            let p = PathBuf::from(cand);
            if p.exists() {
                return Some(p);
            }
        }
        // 3. Try compiling on the fly if swift source is present
        for src in [
            "native/src/swift/dithr_audiotap.swift",
            "src/swift/dithr_audiotap.swift",
        ] {
            if PathBuf::from(src).exists() {
                let out = PathBuf::from("/tmp/dithr-audiotap");
                let ok = Command::new("/usr/bin/swiftc")
                    .args([
                        "-O",
                        "-module-cache-path",
                        "/tmp/swift_modcache",
                        src,
                        "-framework",
                        "ScreenCaptureKit",
                        "-framework",
                        "CoreMedia",
                        "-framework",
                        "AVFoundation",
                        "-o",
                        "/tmp/dithr-audiotap",
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if ok && out.exists() {
                    return Some(out);
                }
            }
        }
        None
    }

    pub fn start(&mut self) -> Result<(), String> {
        self.stop();
        let helper = Self::locate_helper().ok_or_else(|| {
            "dithr-audiotap helper not found (run build script or use CoreAudio input)".to_string()
        })?;
        let mut child = Command::new(&helper)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn dithr-audiotap: {e}"))?;

        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Failed to attach dithr-audiotap stdout".to_string())?;
        let stderr = child.stderr.take();

        {
            let mut g = self.ring.lock().unwrap();
            g.samples.fill(0.0);
            g.write_pos = 0;
            g.frames_seen = 0;
            g.last_err = None;
        }
        self.running.store(true, Ordering::Relaxed);
        let ring_clone = Arc::clone(&self.ring);
        let run_clone = Arc::clone(&self.running);

        thread::spawn(move || {
            let mut raw = [0u8; 4096];
            let mut leftover = [0u8; 4];
            let mut left_len = 0usize;
            while run_clone.load(Ordering::Relaxed) {
                match stdout.read(&mut raw) {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut idx = 0usize;
                        let mut samples_batch = Vec::with_capacity((n + left_len) / 4);
                        if left_len > 0 {
                            let need = 4 - left_len;
                            if n >= need {
                                leftover[left_len..4].copy_from_slice(&raw[..need]);
                                samples_batch.push(f32::from_le_bytes(leftover));
                                left_len = 0;
                                idx = need;
                            } else {
                                leftover[left_len..left_len + n].copy_from_slice(&raw[..n]);
                                left_len += n;
                                continue;
                            }
                        }
                        while idx + 4 <= n {
                            let bytes = [raw[idx], raw[idx + 1], raw[idx + 2], raw[idx + 3]];
                            let s = f32::from_le_bytes(bytes);
                            if s.is_finite() {
                                samples_batch.push(s.clamp(-2.0, 2.0));
                            }
                            idx += 4;
                        }
                        if idx < n {
                            left_len = n - idx;
                            leftover[..left_len].copy_from_slice(&raw[idx..n]);
                        }
                        if !samples_batch.is_empty() {
                            if let Ok(mut g) = ring_clone.lock() {
                                for s in samples_batch {
                                    let p = g.write_pos;
                                    g.samples[p] = s;
                                    g.write_pos = (p + 1) % LIVE_FFT_SIZE;
                                    g.frames_seen += 1;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            run_clone.store(false, Ordering::Relaxed);
        });

        if let Some(mut se) = stderr {
            let ring_err = Arc::clone(&self.ring);
            thread::spawn(move || {
                let mut buf = String::new();
                let _ = se.read_to_string(&mut buf);
                if let Some(line) = buf.lines().rev().find(|l| !l.trim().is_empty()) {
                    if !line.contains("streaming") {
                        if let Ok(mut g) = ring_err.lock() {
                            g.last_err = Some(line.trim().to_string());
                        }
                    }
                }
            });
        }

        self.child = Some(child);
        self.status = "Live System Audio (48 kHz)".into();
        Ok(())
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.status = "System Audio Idle".into();
    }

    /// Copy the latest 1024-sample window in chronological order. Returns `true` if live samples are flowing.
    pub fn read_window(&mut self, out: &mut [f32; LIVE_FFT_SIZE]) -> bool {
        if let Ok(g) = self.ring.lock() {
            if let Some(ref e) = g.last_err {
                self.status = format!("Audio Tap: {e}");
            }
            if g.frames_seen == 0 {
                out.fill(0.0);
                return false;
            }
            let wp = g.write_pos;
            for i in 0..LIVE_FFT_SIZE {
                out[i] = g.samples[(wp + i) % LIVE_FFT_SIZE];
            }
            true
        } else {
            out.fill(0.0);
            false
        }
    }
}

impl Drop for SystemAudioTap {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Live desktop Now Playing metadata (Spotify / Apple Music).
#[derive(Clone, Debug)]
pub struct NowPlayingInfo {
    #[allow(dead_code)]
    pub app: String,
    pub artist: String,
    pub title: String,
    pub position_sec: f32,
    pub duration_sec: f32,
    pub is_playing: bool,
    pub fetched_at: Instant,
}

impl NowPlayingInfo {
    pub fn display_title(&self) -> String {
        if !self.artist.is_empty() && !self.title.is_empty() {
            format!("{} — {}", self.artist, self.title)
        } else if !self.title.is_empty() {
            self.title.clone()
        } else {
            "Live System Audio".into()
        }
    }

    pub fn query_string(&self) -> String {
        if !self.artist.is_empty() && !self.title.is_empty() {
            format!("{} {}", self.artist, self.title)
        } else {
            self.title.clone()
        }
    }

    pub fn interpolated_position(&self) -> f32 {
        if self.is_playing {
            let elapsed = self.fetched_at.elapsed().as_secs_f32().clamp(0.0, 4.0);
            let p = self.position_sec + elapsed;
            if self.duration_sec > 1.0 {
                p.min(self.duration_sec)
            } else {
                p
            }
        } else {
            self.position_sec
        }
    }
}

/// Polls Spotify & Apple Music via non-intrusive AppleScript (never launches closed apps).
pub struct NowPlayingMonitor {
    enabled: Arc<AtomicBool>,
    latest: Arc<Mutex<Option<NowPlayingInfo>>>,
}

impl NowPlayingMonitor {
    pub fn new() -> Self {
        let enabled = Arc::new(AtomicBool::new(false));
        let latest = Arc::new(Mutex::new(None));
        let en_bg = Arc::clone(&enabled);
        let lat_bg = Arc::clone(&latest);

        #[cfg(target_os = "macos")]
        thread::spawn(move || {
            loop {
                if en_bg.load(Ordering::Relaxed) {
                    let info = poll_macos_now_playing();
                    if let Ok(mut g) = lat_bg.lock() {
                        *g = info;
                    }
                    thread::sleep(Duration::from_millis(1800));
                } else {
                    thread::sleep(Duration::from_millis(600));
                }
            }
        });

        Self { enabled, latest }
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            if let Ok(mut g) = self.latest.lock() {
                *g = None;
            }
        }
    }

    pub fn current(&self) -> Option<NowPlayingInfo> {
        self.latest.lock().ok().and_then(|g| g.clone())
    }
}

#[cfg(target_os = "macos")]
fn poll_macos_now_playing() -> Option<NowPlayingInfo> {
    // Check running processes first so we never launch Spotify or Music.app
    let script = r#"
tell application "System Events"
    set procs to name of every process
end tell
if procs contains "Spotify" then
    tell application "Spotify"
        set st to player state as string
        if st is "playing" or st is "paused" then
            set tr to name of current track
            set ar to artist of current track
            set pos to player position
            set dur to (duration of current track) / 1000.0
            return "Spotify|||" & ar & "|||" & tr & "|||" & pos & "|||" & dur & "|||" & st
        end if
    end tell
end if
if procs contains "Music" then
    tell application "Music"
        set st to player state as string
        if st is "playing" or st is "paused" then
            set tr to name of current track
            set ar to artist of current track
            set pos to player position
            set dur to duration of current track
            return "Music|||" & ar & "|||" & tr & "|||" & pos & "|||" & dur & "|||" & st
        end if
    end tell
end if
return ""
"#;
    let out = Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split("|||").collect();
    if parts.len() < 6 {
        return None;
    }
    Some(NowPlayingInfo {
        app: parts[0].trim().to_string(),
        artist: parts[1].trim().to_string(),
        title: parts[2].trim().to_string(),
        position_sec: parts[3].trim().replace(',', ".").parse::<f32>().unwrap_or(0.0).max(0.0),
        duration_sec: parts[4].trim().replace(',', ".").parse::<f32>().unwrap_or(0.0).max(0.0),
        is_playing: parts[5].trim() == "playing",
        fetched_at: Instant::now(),
    })
}
