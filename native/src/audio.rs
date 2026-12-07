use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

pub const SPECTRUM_BINS: usize = 64;
const FFT_SIZE: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioSourceKind {
    Off,
    BeatSynth,
    CoreAudio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongPhase {
    Still,
    Verse,
    Build,
    Chorus,
    Drop,
}

impl SongPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Still => "STILL",
            Self::Verse => "VERSE",
            Self::Build => "BUILD",
            Self::Chorus => "CHORUS",
            Self::Drop => "DROP",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AudioFrame {
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub onset: f32,
    pub level: f32,
    pub centroid: f32,
    /// Isolated instrument stem envelopes in [0, 1]: `[kick, snare, vocal, hat]`.
    pub stems: [f32; 4],
    pub spectrum: [f32; SPECTRUM_BINS],
    pub tension: f32,
    pub section_age: f32,
    pub section_id: u32,
    pub transition: f32,
    pub phase: SongPhase,
    pub just_changed: bool,
    /// Continuous beat counter phase-locked to Beat 1 of the track (`4.0` = 1 bar).
    pub beat_pos: f32,
}

impl Default for AudioFrame {
    fn default() -> Self {
        Self {
            bass: 0.0,
            mid: 0.0,
            treble: 0.0,
            onset: 0.0,
            level: 0.0,
            centroid: 0.0,
            stems: [0.0; 4],
            spectrum: [0.0; SPECTRUM_BINS],
            tension: 0.0,
            section_age: 0.0,
            section_id: 0,
            transition: 0.0,
            phase: SongPhase::Still,
            just_changed: false,
            beat_pos: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Fingerprint {
    bass: f32,
    mid: f32,
    treble: f32,
    centroid: f32,
    level: f32,
}

impl Fingerprint {
    fn blend(&mut self, other: Fingerprint, alpha: f32) {
        let inv = 1.0 - alpha;
        self.bass = self.bass * inv + other.bass * alpha;
        self.mid = self.mid * inv + other.mid * alpha;
        self.treble = self.treble * inv + other.treble * alpha;
        self.centroid = self.centroid * inv + other.centroid * alpha;
        self.level = self.level * inv + other.level * alpha;
    }

    fn dist(self, other: Fingerprint) -> f32 {
        let db = self.bass - other.bass;
        let dm = self.mid - other.mid;
        let dt = self.treble - other.treble;
        let dc = (self.centroid - other.centroid) * 0.7;
        let dl = (self.level - other.level) * 1.35;
        (db * db + dm * dm + dt * dt + dc * dc + dl * dl).sqrt()
    }
}

/// Multi-timescale musical form tracker (~2.4s phrase vs ~14s baseline).
pub struct SongFormTracker {
    medium: Fingerprint,
    slow: Fingerprint,
    primed: bool,
    elapsed: f32,
    section_elapsed: f32,
    cooldown: f32,
    tension: f32,
    transition: f32,
    section_id: u32,
    hold_above: f32,
    phase: SongPhase,
}

impl Default for SongFormTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SongFormTracker {
    pub fn new() -> Self {
        Self {
            medium: Fingerprint::default(),
            slow: Fingerprint::default(),
            primed: false,
            elapsed: 0.0,
            section_elapsed: 0.0,
            cooldown: 0.0,
            tension: 0.0,
            transition: 0.0,
            section_id: 0,
            hold_above: 0.0,
            phase: SongPhase::Still,
        }
    }

    fn fire_section_change(&mut self) {
        self.section_id = (self.section_id + 1) % 1024;
        self.section_elapsed = 0.0;
        self.transition = 1.0;
        self.cooldown = 5.5;
        self.hold_above = 0.0;
        self.slow.blend(self.medium, 0.58);
    }

    pub fn manual_reset(&mut self) -> (u32, f32, f32) {
        self.fire_section_change();
        self.tension = self.tension.min(0.2);
        (self.section_id, self.tension, self.transition)
    }

    pub fn update(&mut self, frame: &mut AudioFrame, dt: f32, sensitivity: f32) {
        let dt = dt.clamp(0.001, 0.25);
        let sens = sensitivity.clamp(0.4, 2.0);
        let cur = Fingerprint {
            bass: frame.bass.clamp(0.0, 1.0),
            mid: frame.mid.clamp(0.0, 1.0),
            treble: frame.treble.clamp(0.0, 1.0),
            centroid: frame.centroid.clamp(0.0, 1.0),
            level: frame.level.clamp(0.0, 1.0),
        };
        if !self.primed {
            self.medium = cur;
            self.slow = cur;
            self.primed = true;
        }
        let a_med = 1.0 - (-dt / 2.4).exp();
        let a_slow = 1.0 - (-dt / 14.0).exp();
        self.medium.blend(cur, a_med);
        self.slow.blend(cur, a_slow);

        self.elapsed += dt;
        self.section_elapsed += dt;
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.transition = (self.transition - dt * 0.65).max(0.0);

        let dist = self.medium.dist(self.slow);
        let energy_delta = self.medium.level - self.slow.level;

        let build_drive = (self.medium.level * 0.55
            + energy_delta.max(0.0) * 1.4
            + self.medium.centroid * 0.25
            + if frame.onset > 0.35 { 0.08 } else { 0.0 })
        .clamp(0.0, 1.0);
        let tau = if build_drive > self.tension { 4.5 } else { 7.5 };
        self.tension = (self.tension + (build_drive - self.tension) * (1.0 - (-dt / tau).exp())).clamp(0.0, 1.0);

        // Section transition detector: tuned for compressed real-world music (0.135 threshold + 0.3s hold).
        let threshold = 0.135 / sens;
        let mut just_changed = false;
        if self.elapsed > 3.0 && self.cooldown <= 0.0 && (self.medium.level > 0.04 || self.slow.level > 0.06) {
            if dist > threshold {
                self.hold_above += dt;
                if self.hold_above >= 0.30 {
                    self.fire_section_change();
                    just_changed = true;
                }
            } else {
                self.hold_above = (self.hold_above - dt * 1.5).max(0.0);
            }
        } else {
            self.hold_above = 0.0;
        }

        self.phase = if self.medium.level < 0.035 && cur.level < 0.05 {
            SongPhase::Still
        } else if self.transition > 0.45 && energy_delta > 0.05 {
            SongPhase::Drop
        } else if self.medium.level > 0.52 || (self.tension > 0.62 && energy_delta >= -0.02) {
            SongPhase::Chorus
        } else if energy_delta > 0.045 || (self.tension > 0.35 && cur.level > self.medium.level) {
            SongPhase::Build
        } else {
            SongPhase::Verse
        };

        frame.tension = self.tension;
        frame.section_age = (self.section_elapsed / 24.0).clamp(0.0, 1.0);
        frame.section_id = self.section_id;
        frame.transition = self.transition;
        frame.phase = self.phase;
        frame.just_changed = just_changed;
    }
}

struct RingBuffer {
    samples: [f32; FFT_SIZE],
    write_pos: usize,
    sample_rate: f32,
}

pub struct AudioEngine {
    pub source: AudioSourceKind,
    pub device_name: String,
    pub status_msg: String,
    pub synth_bpm: f32,
    stream: Option<cpal::Stream>,
    ring: Arc<Mutex<RingBuffer>>,
    fft: Arc<dyn rustfft::Fft<f32>>,
    window: [f32; FFT_SIZE],
    fft_buf: Vec<Complex<f32>>,
    avg_energy: f32,
    avg_sub: f32,
    avg_snap: f32,
    avg_hat: f32,
    stem_envs: [f32; 4],
    onset_env: f32,
    strike_env: f32,
    synth_phase: f32,
    pub song_form: SongFormTracker,
}

impl AudioEngine {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut window = [0.0f32; FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos());
        }
        Self {
            source: AudioSourceKind::Off,
            device_name: String::new(),
            status_msg: "Audio off".into(),
            synth_bpm: 124.0,
            stream: None,
            ring: Arc::new(Mutex::new(RingBuffer {
                samples: [0.0; FFT_SIZE],
                write_pos: 0,
                sample_rate: 48000.0,
            })),
            fft,
            window,
            fft_buf: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            avg_energy: 0.0,
            avg_sub: 0.0,
            avg_snap: 0.0,
            avg_hat: 0.0,
            stem_envs: [0.0; 4],
            onset_env: 0.0,
            strike_env: 0.0,
            synth_phase: 0.0,
            song_form: SongFormTracker::new(),
        }
    }

    pub fn set_source(&mut self, kind: AudioSourceKind) {
        self.stream = None;
        self.source = kind;
        match kind {
            AudioSourceKind::Off => {
                self.device_name.clear();
                self.status_msg = "Audio off".into();
            }
            AudioSourceKind::BeatSynth => {
                self.device_name = "Internal Beat Synth".into();
                self.status_msg = format!("Beat synth ({:.0} BPM)", self.synth_bpm);
            }
            AudioSourceKind::CoreAudio => {
                if let Err(err) = self.start_coreaudio() {
                    self.source = AudioSourceKind::Off;
                    self.status_msg = format!("CoreAudio error: {err}");
                }
            }
        }
    }

    fn start_coreaudio(&mut self) -> Result<(), String> {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or("No audio input device found")?;
        let name = device.name().unwrap_or_else(|_| "CoreAudio Input".into());
        let config = device.default_input_config().map_err(|e| e.to_string())?;
        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;
        if let Ok(mut guard) = self.ring.lock() {
            guard.sample_rate = sample_rate;
        }
        let ring = self.ring.clone();
        let err_fn = |err| eprintln!("CoreAudio stream error: {err}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_input_stream(
                    &config.into(),
                    move |data: &[f32], _| {
                        if let Ok(mut g) = ring.try_lock() {
                            for frame in data.chunks(channels.max(1)) {
                                let pos = g.write_pos;
                                g.samples[pos] = frame[0];
                                g.write_pos = (pos + 1) % FFT_SIZE;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())?,
            cpal::SampleFormat::I16 => device
                .build_input_stream(
                    &config.into(),
                    move |data: &[i16], _| {
                        if let Ok(mut g) = ring.try_lock() {
                            for frame in data.chunks(channels.max(1)) {
                                let pos = g.write_pos;
                                g.samples[pos] = frame[0] as f32 / 32768.0;
                                g.write_pos = (pos + 1) % FFT_SIZE;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| e.to_string())?,
            other => return Err(format!("Unsupported sample format: {other:?}")),
        };
        stream.play().map_err(|e| e.to_string())?;
        self.stream = Some(stream);
        self.device_name = name.clone();
        self.status_msg = format!("CoreAudio: {name} ({sample_rate:.0} Hz)");
        Ok(())
    }

    #[allow(dead_code)]
    pub fn strike(&mut self) {
        self.strike_env = 1.0;
    }

    /// Shared log-dB FFT feature extractor (matching Web Audio AnalyserNode -72 dB .. -14 dB dynamics).
    fn extract_fft_frame(&mut self, sr: f32, dt: f32, gain: f32, section_sensitivity: f32) -> AudioFrame {
        self.fft.process(&mut self.fft_buf);
        let mut frame = AudioFrame::default();
        let half = FFT_SIZE / 2;
        let bin_hz = (sr / 2.0) / half as f32;
        let scale = 1.0 / (FFT_SIZE as f32 * 0.25);

        let bin_db_norm = |c: Complex<f32>| -> f32 {
            let mag = (c.norm() * scale).max(1e-6);
            let db = 20.0 * mag.log10();
            // Map -66 dB .. -12 dB -> [0.0, 1.0] so pop/electronic music hits full dynamic range.
            ((db + 66.0) / 54.0).clamp(0.0, 1.0)
        };

        let band_avg = |lo_hz: f32, hi_hz: f32, buf: &[Complex<f32>]| -> f32 {
            let a = ((lo_hz / bin_hz).floor() as usize).min(half - 1);
            let b = ((hi_hz / bin_hz).ceil() as usize).clamp(a, half - 1);
            let mut sum = 0.0;
            for c in &buf[a..=b] {
                sum += bin_db_norm(*c);
            }
            sum / (b - a + 1) as f32
        };

        let bass_raw = band_avg(25.0, 180.0, &self.fft_buf);
        let mid_raw = band_avg(180.0, 2200.0, &self.fft_buf);
        let treble_raw = band_avg(2200.0, 12000.0, &self.fft_buf);

        // 4-stem instrument isolation (Kick, Snare, Vocal/Lead, Hi-Hat) with smooth envelopes:
        let sub_raw = band_avg(35.0, 105.0, &self.fft_buf);
        let snap_raw = band_avg(900.0, 3200.0, &self.fft_buf);
        let snare_body = band_avg(180.0, 360.0, &self.fft_buf);
        let vocal_raw = band_avg(360.0, 2600.0, &self.fft_buf);
        let hat_raw = band_avg(5500.0, 13000.0, &self.fft_buf);

        let g = gain.clamp(0.2, 2.5);
        let kick_flux = (sub_raw - self.avg_sub * 1.03).max(0.0) * 6.5 + (sub_raw - 0.55).max(0.0) * 1.4;
        self.avg_sub = self.avg_sub * 0.88 + sub_raw * 0.12;
        self.stem_envs[0] = (self.stem_envs[0] * (-dt * 7.5).exp()).max((kick_flux * g).clamp(0.0, 1.0));

        let snare_flux = ((snap_raw - self.avg_snap * 1.04).max(0.0) * 6.0 * (0.45 + snare_body * 0.85)).clamp(0.0, 1.0);
        self.avg_snap = self.avg_snap * 0.86 + snap_raw * 0.14;
        self.stem_envs[1] = (self.stem_envs[1] * (-dt * 8.5).exp()).max((snare_flux * g).clamp(0.0, 1.0));

        // Vocal / Lead: smooth sustained presence (zero twitchy flicker!)
        let vocal_target = ((vocal_raw - 0.18).max(0.0) * 1.45 * g).clamp(0.0, 1.0);
        self.stem_envs[2] = self.stem_envs[2] * 0.86 + vocal_target * 0.14;

        let hat_flux = (hat_raw - self.avg_hat * 1.03).max(0.0) * 6.8 + (hat_raw - 0.45).max(0.0) * 1.1;
        self.avg_hat = self.avg_hat * 0.86 + hat_raw * 0.14;
        self.stem_envs[3] = (self.stem_envs[3] * (-dt * 9.5).exp()).max((hat_flux * g).clamp(0.0, 1.0));

        frame.stems = self.stem_envs;

        let mut weighted = 0.0f32;
        let mut total = 0.0f32;
        for (i, c) in self.fft_buf[..half].iter().enumerate() {
            let m = bin_db_norm(*c);
            weighted += m * (i as f32 / half as f32);
            total += m;
        }
        let centroid = if total > 0.01 { (weighted / total * 2.1).clamp(0.0, 1.0) } else { 0.0 };

        // Sharp spectral-flux onset detector for kicks, snares, and vocal pad hits.
        let energy = bass_raw * 0.65 + mid_raw * 0.35;
        let flux = (energy - self.avg_energy * 1.04).max(0.0);
        self.avg_energy = self.avg_energy * 0.85 + energy * 0.15;
        self.onset_env = (self.onset_env * (-dt * 10.0).exp()).max((flux * 7.5 * g).clamp(0.0, 1.0));

        frame.bass = (bass_raw * g).max(self.strike_env * 0.95).clamp(0.0, 1.0);
        frame.mid = (mid_raw * g).max(self.strike_env * 0.65).clamp(0.0, 1.0);
        frame.treble = (treble_raw * g).max(self.strike_env * 0.55).clamp(0.0, 1.0);
        frame.onset = self.onset_env.max(self.strike_env).clamp(0.0, 1.0);
        frame.level = ((bass_raw * 0.45 + mid_raw * 0.35 + treble_raw * 0.2) * g)
            .max(self.strike_env * 0.9)
            .clamp(0.0, 1.0);
        frame.centroid = centroid;

        let lo_log = 30.0f32.ln();
        let hi_log = (sr * 0.45).min(14000.0).ln();
        for i in 0..SPECTRUM_BINS {
            let f0 = (lo_log + (hi_log - lo_log) * (i as f32 / SPECTRUM_BINS as f32)).exp();
            let f1 = (lo_log + (hi_log - lo_log) * ((i + 1) as f32 / SPECTRUM_BINS as f32)).exp();
            frame.spectrum[i] = (band_avg(f0, f1, &self.fft_buf) * g)
                .max(self.strike_env * (1.0 - i as f32 / SPECTRUM_BINS as f32) * 0.85)
                .clamp(0.0, 1.0);
        }
        self.song_form.update(&mut frame, dt, section_sensitivity);
        frame
    }

    /// Runs the 1024-pt FFT + onset + Song-Form tracker directly on an external 48 kHz mono PCM buffer (e.g. live track + sampler mix).
    pub fn sample_external_pcm(&mut self, samples: &[f32; FFT_SIZE], dt: f32, gain: f32, section_sensitivity: f32) -> AudioFrame {
        self.strike_env *= (-dt * 7.5).exp();
        if self.strike_env < 0.005 {
            self.strike_env = 0.0;
        }
        for i in 0..FFT_SIZE {
            self.fft_buf[i] = Complex::new(samples[i] * self.window[i], 0.0);
        }
        self.extract_fft_frame(48000.0, dt, gain, section_sensitivity)
    }

    pub fn sample(&mut self, dt: f32, gain: f32, section_sensitivity: f32) -> AudioFrame {
        self.strike_env *= (-dt * 7.5).exp();
        if self.strike_env < 0.005 {
            self.strike_env = 0.0;
        }
        let mut frame = AudioFrame::default();
        match self.source {
            AudioSourceKind::Off => {
                if self.strike_env > 0.0 {
                    let s = self.strike_env;
                    frame.bass = s * 0.9;
                    frame.mid = s * 0.55;
                    frame.treble = s * 0.45;
                    frame.onset = s;
                    frame.level = s * 0.85;
                    frame.centroid = 0.5;
                    for i in 0..SPECTRUM_BINS {
                        frame.spectrum[i] = s * (1.0 - i as f32 / SPECTRUM_BINS as f32) * 0.75;
                    }
                }
            }
            AudioSourceKind::BeatSynth => {
                let beats_per_sec = self.synth_bpm / 60.0;
                self.synth_phase = (self.synth_phase + dt * beats_per_sec) % 32.0; // 8-bar loop
                let beat_frac = self.synth_phase.fract();
                let bar = (self.synth_phase / 4.0).floor() as u32;
                // Simulate verse (bars 0..3) -> build (bar 3) -> chorus (bars 4..7)!
                let is_chorus = bar >= 4;
                let section_amp = if is_chorus { 1.0 } else { 0.42 };
                let kick = (-beat_frac * 9.0).exp() * section_amp;
                let hat = (-(beat_frac * 2.0).fract() * 14.0).exp() * if is_chorus { 0.75 } else { 0.28 };
                let mid = (0.3 + 0.35 * (self.synth_phase * 1.57).sin().abs()) * section_amp;
                let g = gain.clamp(0.2, 2.5);
                frame.bass = (kick * g).max(self.strike_env * 0.9).clamp(0.0, 1.0);
                frame.mid = (mid * g).max(self.strike_env * 0.55).clamp(0.0, 1.0);
                frame.treble = (hat * g).max(self.strike_env * 0.45).clamp(0.0, 1.0);
                frame.onset = (if beat_frac < 0.08 { section_amp } else { 0.0 })
                    .max(self.strike_env)
                    .clamp(0.0, 1.0);
                frame.level = ((frame.bass * 0.45 + frame.mid * 0.35 + frame.treble * 0.2) * 1.05).clamp(0.0, 1.0);
                frame.centroid = if is_chorus { 0.65 } else { 0.3 };
                for i in 0..SPECTRUM_BINS {
                    let frac = i as f32 / SPECTRUM_BINS as f32;
                    let v = frame.bass * (1.0 - frac).powf(2.0)
                        + frame.mid * (1.0 - (frac - 0.4).abs() * 2.5).max(0.0)
                        + frame.treble * frac.powf(1.5);
                    frame.spectrum[i] = v.clamp(0.0, 1.0);
                }
            }
            AudioSourceKind::CoreAudio => {
                let (samples, write_pos, sr) = {
                    let guard = self.ring.lock().unwrap();
                    (guard.samples, guard.write_pos, guard.sample_rate)
                };
                for i in 0..FFT_SIZE {
                    let s = samples[(write_pos + i) % FFT_SIZE] * self.window[i];
                    self.fft_buf[i] = Complex::new(s, 0.0);
                }
                return self.extract_fft_frame(sr, dt, gain, section_sensitivity);
            }
        }
        self.song_form.update(&mut frame, dt, section_sensitivity);
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_form_detects_verse_to_chorus_transition() {
        let mut tracker = SongFormTracker::new();
        let mut changes = 0u32;
        for _ in 0..240 {
            let mut f = AudioFrame { bass: 0.18, mid: 0.2, treble: 0.14, level: 0.18, centroid: 0.25, ..Default::default() };
            tracker.update(&mut f, 1.0 / 30.0, 1.0);
            if f.just_changed { changes += 1; }
        }
        assert_eq!(changes, 0);
        for _ in 0..120 {
            let mut f = AudioFrame { bass: 0.85, mid: 0.72, treble: 0.68, level: 0.82, centroid: 0.72, onset: 0.4, ..Default::default() };
            tracker.update(&mut f, 1.0 / 30.0, 1.0);
            if f.just_changed { changes += 1; }
        }
        assert_eq!(changes, 1);
    }
}
