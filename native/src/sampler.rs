use crate::song_map::{SongMap, SongMapSample};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const SAMPLE_RATE: f32 = 48000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackMode {
    Off,
    DemoGroove,
    AudioFile,
}

struct PlayerState {
    mode: TrackMode,
    playing: bool,
    volume: f32,
    samples: Vec<f32>,
    pos: usize,
    synth_idx: u64,
    out_ring: Vec<f32>,
    out_write: usize,
}

impl PlayerState {
    fn new() -> Self {
        Self {
            mode: TrackMode::DemoGroove,
            playing: false,
            volume: 0.72,
            samples: Vec::new(),
            pos: 0,
            synth_idx: 0,
            out_ring: vec![0.0; 1024],
            out_write: 0,
        }
    }

    /// Smooth 16-bar procedural electronic arc (4-bar quiet verse -> 4-bar build -> 8-bar full chorus)
    /// designed specifically to audition Song-Form buildups & section transitions without any external file.
    fn next_demo_sample(&mut self) -> f32 {
        let t = self.synth_idx as f32 / SAMPLE_RATE;
        self.synth_idx = self.synth_idx.wrapping_add(1);

        let bpm = 116.0f32;
        let beat = t * (bpm / 60.0);
        let bar = ((beat / 4.0).floor() as u32) % 16;
        let beat_frac = beat.fract();
        let step16 = (beat * 4.0).floor() as u32;
        let step_frac = (beat * 4.0).fract();

        // Multi-bar musical form envelope: verse (0..4), build (4..8), chorus (8..16)
        let energy = if bar < 4 {
            0.30
        } else if bar < 8 {
            0.30 + ((bar - 4) as f32 + (beat % 4.0) / 4.0) / 4.0 * 0.65
        } else {
            0.95
        };

        let chord_idx = (bar % 4) as usize;
        let roots = [65.41f32, 73.42, 82.41, 73.42]; // C2, D2, E2, D2
        let chords: [[f32; 3]; 4] = [
            [261.63, 329.63, 392.00],
            [293.66, 349.23, 440.00],
            [329.63, 392.00, 493.88],
            [293.66, 349.23, 440.00],
        ];

        let kick_f = 46.0 + 95.0 * (-beat_frac * 24.0).exp();
        let kick = (beat_frac * kick_f * std::f32::consts::TAU).sin() * (-beat_frac * 8.5).exp() * (0.25 + energy * 0.42);

        let noise = ((self.synth_idx.wrapping_mul(1664525).wrapping_add(1013904223) >> 8) as f32 / 8388608.0) - 1.0;
        let hat = noise * (-step_frac * 24.0).exp() * (0.03 + energy * 0.12);

        let bf = roots[chord_idx] * if step16 % 2 == 1 && bar >= 8 { 2.0 } else { 1.0 };
        let bass = (t * bf * std::f32::consts::TAU).sin() * (-step_frac * 5.0).exp() * (0.14 + energy * 0.22);

        let mut pad = 0.0;
        for f in chords[chord_idx] {
            pad += (t * f * std::f32::consts::TAU).sin();
        }
        let synth_pad = pad * 0.065 * (0.4 + energy * 0.8);

        (kick + hat + bass + synth_pad).tanh()
    }

    fn next_sample(&mut self) -> f32 {
        let mut s = 0.0f32;
        if self.playing {
            match self.mode {
                TrackMode::Off => {}
                TrackMode::DemoGroove => s = self.next_demo_sample() * 0.78,
                TrackMode::AudioFile => {
                    if !self.samples.is_empty() {
                        s = self.samples[self.pos % self.samples.len()] * 0.85;
                        self.pos = (self.pos + 1) % self.samples.len();
                    }
                }
            }
        }
        let out = (s * self.volume).clamp(-1.0, 1.0);
        let idx = self.out_write;
        self.out_ring[idx] = out;
        self.out_write = (idx + 1) % self.out_ring.len();
        out
    }
}

fn ffmpeg_bin() -> &'static str {
    ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"]
        .into_iter()
        .find(|p| Path::new(p).exists())
        .unwrap_or("ffmpeg")
}

pub struct MusicPlayer {
    state: Arc<Mutex<PlayerState>>,
    _out_stream: Option<cpal::Stream>,
    pub status: String,
    pub track_name: String,
    pub track_path: String,
    pub song_map: SongMap,
}

fn decode_audio_mono_48k(path: &str) -> Result<Vec<f32>, String> {
    // 1. Prefer ffmpeg piping raw f32le directly to stdout (zero /tmp files, supports all codecs)
    if let Ok(out) = Command::new(ffmpeg_bin())
        .args([
            "-v", "error", "-i", path, "-ac", "1", "-ar", "48000", "-f", "f32le", "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
    {
        if out.status.success() && out.stdout.len() >= 4 {
            return Ok(out
                .stdout
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect());
        }
    }

    // 2. Fallback on macOS: built-in /usr/bin/afconvert (works with zero Homebrew installs!)
    #[cfg(target_os = "macos")]
    {
        static TMP_SEQ: AtomicU64 = AtomicU64::new(1);
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_wav = std::env::temp_dir().join(format!("dithr-decode-{}-{}.wav", std::process::id(), seq));
        let status = Command::new("/usr/bin/afconvert")
            .args(["-f", "WAVE", "-d", "LEF32@48000", "-c", "1", path])
            .arg(&tmp_wav)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .status();
        let bytes = std::fs::read(&tmp_wav);
        let _ = std::fs::remove_file(&tmp_wav);

        if let (Ok(st), Ok(wav)) = (status, bytes) {
            if st.success() {
                if let Some(pcm) = parse_wav_f32_data(&wav) {
                    return Ok(pcm);
                }
            }
        }
    }

    Err("Could not decode audio file (install `brew install ffmpeg` for broader format support)".into())
}

#[cfg(target_os = "macos")]
fn parse_wav_f32_data(wav: &[u8]) -> Option<Vec<f32>> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let mut off = 12usize;
    while off + 8 <= wav.len() {
        let tag = &wav[off..off + 4];
        let sz = u32::from_le_bytes([wav[off + 4], wav[off + 5], wav[off + 6], wav[off + 7]]) as usize;
        let data_start = off + 8;
        let data_end = data_start.saturating_add(sz).min(wav.len());
        if tag == b"data" {
            let pcm: Vec<f32> = wav[data_start..data_end]
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect();
            return if pcm.is_empty() { None } else { Some(pcm) };
        }
        off = data_start.saturating_add(sz + (sz & 1));
    }
    None
}

impl MusicPlayer {
    pub fn new() -> Self {
        let state = Arc::new(Mutex::new(PlayerState::new()));
        let (stream, status) = match Self::open_output(state.clone()) {
            Ok((s, name)) => (Some(s), format!("Audio: {name}")),
            Err(e) => (None, format!("Audio unavailable: {e}")),
        };
        let mut player = Self {
            state,
            _out_stream: stream,
            status,
            track_name: String::new(),
            track_path: String::new(),
            song_map: SongMap::default(),
        };
        let mut candidates: Vec<String> = vec![
            "native/.local/track.wav".into(),
            "native/.local/track.mp3".into(),
            "native/.local/track.m4a".into(),
            ".local/track.wav".into(),
            ".local/track.mp3".into(),
        ];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(native_dir) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                for name in ["track.wav", "track.mp3", "track.m4a"] {
                    candidates.push(native_dir.join(".local").join(name).to_string_lossy().to_string());
                }
            }
        }
        for candidate in &candidates {
            if Path::new(candidate).exists() {
                let _ = player.load_file(candidate, false);
                break;
            }
        }
        player
    }

    fn open_output(state: Arc<Mutex<PlayerState>>) -> Result<(cpal::Stream, String), String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("No default output device")?;
        let name = device.name().unwrap_or_else(|_| "CoreAudio Out".into());
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let channels = config.channels() as usize;
        let err_fn = |err| eprintln!("CoreAudio output error: {err}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_output_stream(
                    &config.into(),
                    move |data: &mut [f32], _| {
                        if let Ok(mut st) = state.try_lock() {
                            for frame in data.chunks_mut(channels.max(1)) {
                                let v = st.next_sample();
                                for ch in frame.iter_mut() {
                                    *ch = v;
                                }
                            }
                        } else {
                            data.fill(0.0);
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())?,
            cpal::SampleFormat::I16 => device
                .build_output_stream(
                    &config.into(),
                    move |data: &mut [i16], _| {
                        if let Ok(mut st) = state.try_lock() {
                            for frame in data.chunks_mut(channels.max(1)) {
                                let v = (st.next_sample() * 32767.0) as i16;
                                for ch in frame.iter_mut() {
                                    *ch = v;
                                }
                            }
                        } else {
                            data.fill(0);
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())?,
            other => return Err(format!("Unsupported output format: {other:?}")),
        };
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, name))
    }

    pub fn mode(&self) -> TrackMode {
        self.state.lock().map(|s| s.mode).unwrap_or(TrackMode::Off)
    }

    pub fn set_mode(&self, mode: TrackMode) {
        if let Ok(mut s) = self.state.lock() {
            s.mode = mode;
        }
    }

    pub fn is_playing(&self) -> bool {
        self.state.lock().map(|s| s.playing).unwrap_or(false)
    }

    pub fn set_playing(&self, playing: bool) {
        if let Ok(mut s) = self.state.lock() {
            s.playing = playing;
        }
    }

    pub fn volume(&self) -> f32 {
        self.state.lock().map(|s| s.volume).unwrap_or(0.72)
    }

    pub fn set_volume(&self, vol: f32) {
        if let Ok(mut s) = self.state.lock() {
            s.volume = vol.clamp(0.0, 1.2);
        }
    }

    /// Returns (current_sec, total_sec) for the loaded audio file.
    pub fn decoded_samples(&self) -> Vec<f32> {
        self.state.lock().map(|g| g.samples.clone()).unwrap_or_default()
    }

    pub fn progress(&self) -> (f32, f32) {
        if let Ok(s) = self.state.lock() {
            if s.mode == TrackMode::AudioFile && !s.samples.is_empty() {
                return (s.pos as f32 / SAMPLE_RATE, s.samples.len() as f32 / SAMPLE_RATE);
            }
        }
        (0.0, 0.0)
    }

    pub fn seek_seconds(&self, sec: f32) {
        if let Ok(mut s) = self.state.lock() {
            if !s.samples.is_empty() {
                let idx = (sec.max(0.0) * SAMPLE_RATE) as usize;
                s.pos = idx.min(s.samples.len().saturating_sub(1));
            }
        }
    }

    pub fn load_file(&mut self, path: &str, autoplay: bool) -> Result<(), String> {
        let trimmed = path.trim();
        if trimmed.is_empty() || !Path::new(trimmed).exists() {
            return Err("File not found".into());
        }
        let samples = decode_audio_mono_48k(trimmed)?;
        if samples.is_empty() {
            return Err("Decoded track is empty".into());
        }
        let mut map = SongMap::analyze(&samples, SAMPLE_RATE);
        let mut display_title: Option<String> = crate::lyrics::probe_track_query(trimmed);
        // 1. Auto-apply sidecar .lrc next to audio file if present (instant, offline)
        if let Some(lrc) = crate::lyrics::load_sidecar_lrc(trimmed) {
            if display_title.is_none() {
                let mut ar = String::new();
                let mut ti = String::new();
                for line in lrc.lines() {
                    let t = line.trim();
                    if let Some(v) = t.strip_prefix("[ar:").and_then(|s| s.strip_suffix(']')) {
                        ar = v.trim().to_string();
                    } else if let Some(v) = t.strip_prefix("[ti:").and_then(|s| s.strip_suffix(']')) {
                        ti = v.trim().to_string();
                    }
                }
                if !ar.is_empty() && !ti.is_empty() {
                    display_title = Some(format!("{ar} - {ti}"));
                } else if !ti.is_empty() {
                    display_title = Some(ti);
                }
            }
            let _ = map.apply_lrc(&lrc, "Synced Lyrics + Beat Grid");
        } else {
            // 2. Auto-resolve synced lyrics (cache -> LRCLIB -> local whisper-cli) without manual input!
            let auto_q = display_title.clone().unwrap_or_else(|| {
                Path::new(trimmed)
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string()
            });
            if let Some((title, lrc)) = crate::lyrics::auto_resolve_lrc(&auto_q, map.duration_sec, Some(trimmed)) {
                if map.apply_lrc(&lrc, &format!("Lyrics ({title})")) {
                    let _ = std::fs::write(Path::new(trimmed).with_extension("lrc"), &lrc);
                }
            }
        }
        let n_sections = map.section_starts.len();
        if let Ok(mut s) = self.state.lock() {
            s.samples = samples;
            s.pos = 0;
            s.mode = TrackMode::AudioFile;
            s.playing = autoplay;
        }
        let src_note = map.lyrics_source.clone();
        self.song_map = map;
        self.track_path = trimmed.to_string();
        self.track_name = display_title.unwrap_or_else(|| {
            Path::new(trimmed)
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("Audio Track")
                .to_string()
        });
        self.status = format!("{} · {} sections ({})", self.track_name, n_sections, src_note);
        Ok(())
    }

    /// Look up synced lyrics on LRCLIB for the currently loaded track, fuse stanza boundaries
    /// with the Beat-1 downbeat grid, and cache as a sidecar `.lrc` file next to the audio.
    pub fn fetch_lyrics(&mut self, query: &str) -> Result<String, String> {
        if !self.song_map.is_ready() {
            return Err("Load an audio file first".into());
        }
        let (title, lrc) = crate::lyrics::fetch_lrclib_synced(query, self.song_map.duration_sec)?;
        if !self.song_map.apply_lrc(&lrc, &format!("Lyrics ({title})")) {
            return Err("Synced lyrics did not contain enough stanzas".into());
        }
        if !self.track_path.is_empty() {
            let _ = std::fs::write(Path::new(&self.track_path).with_extension("lrc"), &lrc);
        }
        let msg = format!(
            "{} · {} lyric sections snapped to {:.0} BPM downbeats",
            title,
            self.song_map.section_starts.len(),
            self.song_map.bpm
        );
        self.status = msg.clone();
        Ok(msg)
    }

    pub fn sample_song_map(&self, prev_sec: u32) -> Option<SongMapSample> {
        if self.mode() != TrackMode::AudioFile || !self.song_map.is_ready() {
            return None;
        }
        let (pos, _) = self.progress();
        Some(self.song_map.sample_at(pos, prev_sec))
    }

    pub fn copy_recent_output(&self, dst: &mut [f32; 1024]) -> bool {
        if let Ok(s) = self.state.lock() {
            if !s.playing {
                return false;
            }
            let n = s.out_ring.len();
            for (i, d) in dst.iter_mut().enumerate() {
                *d = s.out_ring[(s.out_write + i) % n];
            }
            return true;
        }
        false
    }
}
