//! macOS Live System Audio Tap (ScreenCaptureKit) + Now Playing Monitor (Spotify / Apple Music).
//! Lets Dithr dance to anything playing on macOS without needing local file playback or virtual drivers.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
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
            let mut batch = [0.0f32; 1025];
            while run_clone.load(Ordering::Relaxed) {
                match stdout.read(&mut raw) {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut idx = 0usize;
                        let mut count = 0usize;
                        if left_len > 0 {
                            let need = 4 - left_len;
                            if n >= need {
                                leftover[left_len..4].copy_from_slice(&raw[..need]);
                                let s = f32::from_le_bytes(leftover);
                                if s.is_finite() {
                                    batch[count] = s.clamp(-2.0, 2.0);
                                    count += 1;
                                }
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
                                batch[count] = s.clamp(-2.0, 2.0);
                                count += 1;
                            }
                            idx += 4;
                        }
                        if idx < n {
                            left_len = n - idx;
                            leftover[..left_len].copy_from_slice(&raw[idx..n]);
                        }
                        if count > 0 {
                            if let Ok(mut g) = ring_clone.lock() {
                                for &s in &batch[..count] {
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

/// Live desktop Now Playing metadata (Apple Music / Spotify).
#[derive(Clone, Debug)]
pub struct NowPlayingInfo {
    pub app: String,
    pub artist: String,
    pub title: String,
    pub position_sec: f32,
    pub duration_sec: f32,
    pub is_playing: bool,
    pub volume: f32,
    pub fetched_at: Instant,
}

impl NowPlayingInfo {
    pub fn app_display_name(&self) -> &'static str {
        match self.app.as_str() {
            "Music" => "Apple Music",
            "Spotify" => "Spotify",
            _ => "System Audio",
        }
    }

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

#[derive(Clone, Copy, Debug)]
pub enum LiveTransportCommand {
    PlayPause,
    PrevTrack,
    NextTrack,
    Seek(f32),
    SetVolume(f32),
}

enum MonitorMsg {
    SetEnabled(bool),
    Command(LiveTransportCommand),
}

/// Polls Apple Music & Spotify in-process via macOS `NSRunningApplication` + `NSAppleScript`
/// on a single dedicated background worker (zero subprocess forks, native macOS Automation TCC
/// prompt attributed directly to `Dithr.app`, and instant transport command dispatch).
pub struct NowPlayingMonitor {
    tx: mpsc::Sender<MonitorMsg>,
    latest: Arc<Mutex<Option<NowPlayingInfo>>>,
    last_err: Arc<Mutex<Option<String>>>,
}

impl NowPlayingMonitor {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<MonitorMsg>();
        let latest = Arc::new(Mutex::new(None));
        let last_err = Arc::new(Mutex::new(None));
        let lat_bg = Arc::clone(&latest);
        let err_bg = Arc::clone(&last_err);

        #[cfg(target_os = "macos")]
        thread::spawn(move || {
            let mut enabled = false;
            let mut last_poll = Instant::now() - Duration::from_secs(10);
            loop {
                let msg = if !enabled {
                    match rx.recv() {
                        Ok(m) => Some(m),
                        Err(_) => break,
                    }
                } else {
                    let near_end = lat_bg
                        .lock()
                        .ok()
                        .and_then(|g| {
                            g.as_ref().map(|n: &NowPlayingInfo| {
                                n.is_playing
                                    && n.duration_sec > 1.0
                                    && n.interpolated_position() + 1.0 >= n.duration_sec
                            })
                        })
                        .unwrap_or(false);
                    let wait = if near_end {
                        Duration::from_millis(350)
                    } else {
                        Duration::from_millis(2200).saturating_sub(last_poll.elapsed())
                    };
                    match rx.recv_timeout(wait) {
                        Ok(m) => Some(m),
                        Err(mpsc::RecvTimeoutError::Timeout) => None,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                };

                let mut force_poll = false;
                if let Some(m) = msg {
                    match m {
                        MonitorMsg::SetEnabled(on) => {
                            enabled = on;
                            if on {
                                force_poll = true;
                            } else {
                                if let Ok(mut g) = lat_bg.lock() {
                                    *g = None;
                                }
                                if let Ok(mut e) = err_bg.lock() {
                                    *e = None;
                                }
                            }
                        }
                        MonitorMsg::Command(cmd) => {
                            let target_app = lat_bg
                                .lock()
                                .ok()
                                .and_then(|g| g.as_ref().map(|n| n.app.clone()))
                                .or_else(detect_running_media_app);
                            if let Some(app) = target_app {
                                if let Err(msg) = run_media_command(&app, cmd) {
                                    if let Ok(mut e) = err_bg.lock() {
                                        *e = Some(msg);
                                    }
                                } else if let Ok(mut e) = err_bg.lock() {
                                    *e = None;
                                }
                                // Brief settle so Music/Spotify updates track/position before re-polling
                                let settle = match cmd {
                                    LiveTransportCommand::PrevTrack | LiveTransportCommand::NextTrack => 240,
                                    _ => 100,
                                };
                                thread::sleep(Duration::from_millis(settle));
                                force_poll = enabled;
                            }
                        }
                    }
                }

                if enabled && (force_poll || last_poll.elapsed() >= Duration::from_millis(2200)) {
                    match poll_macos_now_playing() {
                        Ok(info) => {
                            if let Ok(mut g) = lat_bg.lock() {
                                *g = info;
                            }
                            if let Ok(mut e) = err_bg.lock() {
                                *e = None;
                            }
                        }
                        Err(msg) => {
                            if let Ok(mut e) = err_bg.lock() {
                                *e = Some(msg);
                            }
                        }
                    }
                    last_poll = Instant::now();
                }
            }
        });

        #[cfg(not(target_os = "macos"))]
        let _ = rx;

        Self { tx, latest, last_err }
    }

    pub fn set_enabled(&self, on: bool) {
        let _ = self.tx.send(MonitorMsg::SetEnabled(on));
        if !on {
            if let Ok(mut g) = self.latest.lock() {
                *g = None;
            }
            if let Ok(mut e) = self.last_err.lock() {
                *e = None;
            }
        }
    }

    pub fn current(&self) -> Option<NowPlayingInfo> {
        self.latest.lock().ok().and_then(|g| g.clone())
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_err.lock().ok().and_then(|e| e.clone())
    }

    /// Dispatch a transport command to Apple Music / Spotify on the dedicated AppleScript thread
    /// and optimistically update cached state so UI icons/scrubber respond immediately.
    pub fn send_command(&self, cmd: LiveTransportCommand) {
        if let Ok(mut g) = self.latest.lock() {
            if let Some(ref mut np) = *g {
                match cmd {
                    LiveTransportCommand::PlayPause => {
                        np.position_sec = np.interpolated_position();
                        np.is_playing = !np.is_playing;
                        np.fetched_at = Instant::now();
                    }
                    LiveTransportCommand::Seek(sec) => {
                        np.position_sec = sec.max(0.0);
                        np.fetched_at = Instant::now();
                    }
                    LiveTransportCommand::SetVolume(v) => {
                        np.volume = v.clamp(0.0, 1.0);
                    }
                    LiveTransportCommand::PrevTrack | LiveTransportCommand::NextTrack => {}
                }
            }
        }
        let _ = self.tx.send(MonitorMsg::Command(cmd));
    }
}

#[cfg(target_os = "macos")]
mod mac_applescript {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};

    type Id = *mut c_void;
    type Sel = *mut c_void;
    type Class = *mut c_void;

    #[link(name = "objc")]
    #[link(name = "Foundation", kind = "framework")]
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> Class;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    unsafe fn sel(s: &str) -> Sel {
        let cs = CString::new(s).unwrap();
        sel_registerName(cs.as_ptr())
    }

    unsafe fn cls(s: &str) -> Class {
        let cs = CString::new(s).unwrap();
        objc_getClass(cs.as_ptr())
    }

    unsafe fn msg0_id(obj: Id, s: &str) -> Id {
        let f: extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    unsafe fn msg0_usize(obj: Id, s: &str) -> usize {
        let f: extern "C" fn(Id, Sel) -> usize = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    unsafe fn msg0_int(obj: Id, s: &str) -> c_int {
        let f: extern "C" fn(Id, Sel) -> c_int = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    unsafe fn msg0_cstr(obj: Id, s: &str) -> *const c_char {
        let f: extern "C" fn(Id, Sel) -> *const c_char = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    unsafe fn msg1_id(obj: Id, s: &str, a1: Id) -> Id {
        let f: extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s), a1)
    }

    unsafe fn msg1_out_id(obj: Id, s: &str, a1: *mut Id) -> Id {
        let f: extern "C" fn(Id, Sel, *mut Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s), a1)
    }

    unsafe fn nsstring(text: &str) -> Id {
        let cs = CString::new(text).unwrap_or_else(|_| CString::new("").unwrap());
        let f: extern "C" fn(Class, Sel, *const c_char) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        f(cls("NSString"), sel("stringWithUTF8String:"), cs.as_ptr())
    }

    unsafe fn nsstring_to_rust(ns: Id) -> String {
        if ns.is_null() {
            return String::new();
        }
        let ptr = msg0_cstr(ns, "UTF8String");
        if ptr.is_null() {
            String::new()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }

    pub fn is_bundle_running(bundle_id: &str) -> bool {
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let c = cls("NSRunningApplication");
            let running = if !c.is_null() {
                let arr = msg1_id(c, "runningApplicationsWithBundleIdentifier:", nsstring(bundle_id));
                !arr.is_null() && msg0_usize(arr, "count") > 0
            } else {
                false
            };
            objc_autoreleasePoolPop(pool);
            running
        }
    }

    pub fn run_script(source: &str) -> Result<String, (i32, String)> {
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let c = cls("NSAppleScript");
            if c.is_null() {
                objc_autoreleasePoolPop(pool);
                return Err((-1, "NSAppleScript unavailable".into()));
            }
            let alloc = msg0_id(c, "alloc");
            let script = msg1_id(alloc, "initWithSource:", nsstring(source));
            if script.is_null() {
                objc_autoreleasePoolPop(pool);
                return Err((-1, "Failed to init NSAppleScript".into()));
            }
            let _ = msg0_id(script, "autorelease");

            let mut err_dict: Id = std::ptr::null_mut();
            let desc = msg1_out_id(script, "executeAndReturnError:", &mut err_dict);
            let res = if !desc.is_null() {
                let sv = msg0_id(desc, "stringValue");
                Ok(nsstring_to_rust(sv))
            } else if !err_dict.is_null() {
                let num_obj = msg1_id(err_dict, "objectForKey:", nsstring("NSAppleScriptErrorNumber"));
                let code = if !num_obj.is_null() { msg0_int(num_obj, "intValue") } else { -1 };
                let msg_obj = msg1_id(err_dict, "objectForKey:", nsstring("NSAppleScriptErrorBriefMessage"));
                let msg = nsstring_to_rust(msg_obj);
                Err((code, msg))
            } else {
                Err((-1, "Unknown AppleScript error".into()))
            };
            objc_autoreleasePoolPop(pool);
            res
        }
    }
}

#[cfg(target_os = "macos")]
fn detect_running_media_app() -> Option<String> {
    if mac_applescript::is_bundle_running("com.apple.Music") {
        Some("Music".into())
    } else if mac_applescript::is_bundle_running("com.spotify.client") {
        Some("Spotify".into())
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
fn format_applescript_error(app: &str, code: i32, msg: &str) -> String {
    let app_lbl = if app == "Music" { "Apple Music" } else { app };
    if code == -1743 {
        format!("Allow Dithr → {app_lbl} in System Settings → Privacy & Security → Automation")
    } else if msg.is_empty() {
        format!("{app_lbl} control error ({code})")
    } else {
        format!("{app_lbl}: {msg}")
    }
}

#[cfg(target_os = "macos")]
fn run_media_command(app: &str, cmd: LiveTransportCommand) -> Result<(), String> {
    let script = match (app, cmd) {
        ("Music", LiveTransportCommand::PlayPause) => {
            "tell application \"Music\" to playpause".to_string()
        }
        ("Music", LiveTransportCommand::PrevTrack) => {
            "tell application \"Music\" to back track".to_string()
        }
        ("Music", LiveTransportCommand::NextTrack) => {
            "tell application \"Music\" to next track".to_string()
        }
        ("Music", LiveTransportCommand::Seek(sec)) => {
            format!("tell application \"Music\" to set player position to {:.2}", sec.max(0.0))
        }
        ("Music", LiveTransportCommand::SetVolume(vol)) => {
            let v = (vol.clamp(0.0, 1.0) * 100.0).round() as i32;
            format!("tell application \"Music\" to set sound volume to {v}")
        }
        ("Spotify", LiveTransportCommand::PlayPause) => {
            "tell application \"Spotify\" to playpause".to_string()
        }
        ("Spotify", LiveTransportCommand::PrevTrack) => {
            "tell application \"Spotify\" to previous track".to_string()
        }
        ("Spotify", LiveTransportCommand::NextTrack) => {
            "tell application \"Spotify\" to next track".to_string()
        }
        ("Spotify", LiveTransportCommand::Seek(sec)) => {
            format!("tell application \"Spotify\" to set player position to {:.2}", sec.max(0.0))
        }
        ("Spotify", LiveTransportCommand::SetVolume(vol)) => {
            let v = (vol.clamp(0.0, 1.0) * 100.0).round() as i32;
            format!("tell application \"Spotify\" to set sound volume to {v}")
        }
        _ => return Ok(()),
    };
    mac_applescript::run_script(&script)
        .map(|_| ())
        .map_err(|(code, msg)| format_applescript_error(app, code, &msg))
}

fn parse_now_playing_line(raw: &str) -> Option<NowPlayingInfo> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split("|||").collect();
    if parts.len() < 6 {
        return None;
    }
    let vol_pct = parts
        .get(6)
        .and_then(|v| v.trim().replace(',', ".").parse::<f32>().ok())
        .unwrap_or(80.0);
    Some(NowPlayingInfo {
        app: parts[0].trim().to_string(),
        artist: parts[1].trim().to_string(),
        title: parts[2].trim().to_string(),
        position_sec: parts[3].trim().replace(',', ".").parse::<f32>().unwrap_or(0.0).max(0.0),
        duration_sec: parts[4].trim().replace(',', ".").parse::<f32>().unwrap_or(0.0).max(0.0),
        is_playing: parts[5].trim() == "playing",
        volume: (vol_pct / 100.0).clamp(0.0, 1.0),
        fetched_at: Instant::now(),
    })
}

#[cfg(target_os = "macos")]
fn poll_music_app() -> Result<Option<NowPlayingInfo>, String> {
    if !mac_applescript::is_bundle_running("com.apple.Music") {
        return Ok(None);
    }
    let script = r#"
tell application "Music"
    set playState to player state as string
    if playState is "playing" or playState is "paused" then
        set trackName to ""
        set trackArtist to ""
        set trackPos to 0
        set trackDur to 0
        set trackVol to 80
        try
            set trackName to name of current track
        end try
        try
            set trackArtist to artist of current track
        end try
        if trackName is "" then
            try
                set trackName to current stream title
            end try
        end if
        try
            set trackPos to player position
        end try
        try
            set trackDur to duration of current track
        end try
        try
            set trackVol to sound volume
        end try
        return "Music|||" & trackArtist & "|||" & trackName & "|||" & trackPos & "|||" & trackDur & "|||" & playState & "|||" & trackVol
    end if
end tell
return ""
"#;
    match mac_applescript::run_script(script) {
        Ok(out) => Ok(parse_now_playing_line(&out)),
        Err((code, msg)) => Err(format_applescript_error("Music", code, &msg)),
    }
}

#[cfg(target_os = "macos")]
fn poll_spotify_app() -> Result<Option<NowPlayingInfo>, String> {
    if !mac_applescript::is_bundle_running("com.spotify.client") {
        return Ok(None);
    }
    let script = r#"
tell application "Spotify"
    set playState to player state as string
    if playState is "playing" or playState is "paused" then
        set trackName to ""
        set trackArtist to ""
        set trackPos to 0
        set trackDur to 0
        set trackVol to 80
        try
            set trackName to name of current track
        end try
        try
            set trackArtist to artist of current track
        end try
        try
            set trackPos to player position
        end try
        try
            set trackDur to (duration of current track) / 1000.0
        end try
        try
            set trackVol to sound volume
        end try
        return "Spotify|||" & trackArtist & "|||" & trackName & "|||" & trackPos & "|||" & trackDur & "|||" & playState & "|||" & trackVol
    end if
end tell
return ""
"#;
    match mac_applescript::run_script(script) {
        Ok(out) => Ok(parse_now_playing_line(&out)),
        Err((code, msg)) => Err(format_applescript_error("Spotify", code, &msg)),
    }
}

#[cfg(target_os = "macos")]
fn poll_macos_now_playing() -> Result<Option<NowPlayingInfo>, String> {
    let music = poll_music_app();
    if let Ok(Some(ref m)) = music {
        if m.is_playing {
            return Ok(music.unwrap());
        }
    }
    let spotify = poll_spotify_app();
    if let Ok(Some(ref sp)) = spotify {
        if sp.is_playing {
            return Ok(spotify.unwrap());
        }
    }
    match (music, spotify) {
        (Ok(Some(m)), _) => Ok(Some(m)),
        (_, Ok(Some(s))) => Ok(Some(s)),
        (Err(e), _) => Err(e),
        (_, Err(e)) => Err(e),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apple_music_now_playing_line() {
        let info = parse_now_playing_line("Music|||Cat Power|||Colors and the Kids|||58.42|||395.67|||playing|||100")
            .expect("should parse");
        assert_eq!(info.app, "Music");
        assert_eq!(info.app_display_name(), "Apple Music");
        assert_eq!(info.artist, "Cat Power");
        assert_eq!(info.title, "Colors and the Kids");
        assert!(info.is_playing);
        assert!((info.volume - 1.0).abs() < 1e-4);
    }
}
