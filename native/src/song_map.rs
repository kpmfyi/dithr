use rustfft::{num_complex::Complex, FftPlanner};

/// Pre-analyzed structural map of a loaded audio track (computed in ~25–45 ms on load).
/// Tracks exact BPM + Beat-1 bar downbeats from a 50 Hz spectral-flux onset envelope,
/// then detects verse / pre-chorus / chorus / bridge boundaries directly on the bar grid
/// so every section transition lands cleanly on a musical downbeat.
#[derive(Clone, Debug, Default)]
pub struct SongMap {
    pub duration_sec: f32,
    pub frame_hz: f32,
    pub bpm: f32,
    pub bar_sec: f32,
    /// Exact Beat-1 downbeat timestamps for every bar in the track.
    pub bar_times: Vec<f32>,
    /// Per-frame normalized buildup/tension in [0, 1] (0 = quietest verse, 1 = loudest chorus).
    pub tension_curve: Vec<f32>,
    /// Per-bar novelty score in [0, 1].
    #[allow(dead_code)]
    pub novelty_curve: Vec<f32>,
    /// Detected section boundary timestamps in seconds, snapped to Beat-1 bar downbeats.
    pub section_starts: Vec<f32>,
    /// Optional semantic section labels (Intro, Verse 1, Pre-Chorus, Chorus 1, Bridge, Outro) from synced lyrics.
    pub section_labels: Vec<String>,
    /// Label describing how sections were derived ("Audio Grid" or "Lyrics + Beat Grid (...)").
    pub lyrics_source: String,
    /// Detected musical key (e.g. "Ab Major", "F Minor") via 12-bin chromagram + Krumhansl-Schmuckler.
    pub key_label: String,
    /// Harmonic valence in [-1, 1] (negative = minor/dark, positive = major/bright).
    pub mode_valence: f32,
    /// Spectral brightness in [0, 1] (0 = dark sub/bass heavy, 1 = bright/airy).
    pub brightness: f32,
    /// Energy / tempo arousal in [0, 1].
    pub arousal: f32,
    /// Optional lyric sentiment valence in [-1, 1] when `.lrc` lyrics are fused.
    pub lyric_valence: Option<f32>,
    /// Optional lyric mood tag ("Euphoric", "Warm", "Nocturnal", "Melancholic", "Stark").
    pub lyric_mood: String,
    /// Parsed time-synced lyric lines for kinetic display & video subtitle burn-in.
    pub lyric_lines: Vec<crate::lyrics::LyricLine>,
}

#[derive(Clone, Copy, Debug)]
pub struct SongMapSample {
    pub tension: f32,
    pub section_age: f32,
    pub section_id: u32,
    pub transition: f32,
    pub just_changed: bool,
    pub beat_pos: f32,
}

fn sample_linear(arr: &[f32], pos: f32) -> f32 {
    if arr.is_empty() || pos < 0.0 {
        return 0.0;
    }
    let i0 = pos.floor() as usize;
    if i0 >= arr.len() {
        return 0.0;
    }
    let i1 = (i0 + 1).min(arr.len() - 1);
    let frac = pos - i0 as f32;
    arr[i0] * (1.0 - frac) + arr[i1] * frac
}

fn estimate_key_and_mode(samples: &[f32], sample_rate: f32) -> (String, f32) {
    // Krumhansl-Schmuckler tonal hierarchy templates (C..B)
    const MAJ: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
    const MIN: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];
    const NAMES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

    let fft_sz = 4096usize;
    if samples.len() < fft_sz {
        return ("Unknown".into(), 0.0);
    }
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(fft_sz);
    let mut win = vec![0.0f32; fft_sz];
    for (i, w) in win.iter_mut().enumerate() {
        *w = 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 / (fft_sz - 1) as f32).cos());
    }
    let mut buf = vec![Complex::new(0.0f32, 0.0); fft_sz];
    let mut chroma = [0.0f32; 12];

    // Sample up to ~120 evenly spaced frames across the track (< 3 ms total)
    let step = ((samples.len() - fft_sz) / 120).max(fft_sz / 2);
    let bin_hz = sample_rate / fft_sz as f32;
    let min_bin = (110.0 / bin_hz).ceil() as usize;
    let max_bin = ((2600.0 / bin_hz).floor() as usize).min(fft_sz / 2 - 1);

    let mut pos = 0usize;
    while pos + fft_sz <= samples.len() {
        for i in 0..fft_sz {
            buf[i] = Complex::new(samples[pos + i] * win[i], 0.0);
        }
        fft.process(&mut buf);
        for b in min_bin..=max_bin {
            let mag = buf[b].norm();
            if mag < 1e-4 {
                continue;
            }
            let freq = b as f32 * bin_hz;
            let midi = 69.0 + 12.0 * (freq / 440.0).log2();
            let pc = (midi.round() as i32).rem_euclid(12) as usize;
            chroma[pc] += mag * mag;
        }
        pos += step;
    }

    let c_mean: f32 = chroma.iter().sum::<f32>() / 12.0;
    let c_var: f32 = chroma.iter().map(|v| (v - c_mean) * (v - c_mean)).sum::<f32>().sqrt();
    if c_var < 1e-6 {
        return ("Atonal".into(), 0.0);
    }

    let corr = |tmpl: &[f32; 12], shift: usize| -> f32 {
        let tm: f32 = tmpl.iter().sum::<f32>() / 12.0;
        let tv: f32 = tmpl.iter().map(|v| (v - tm) * (v - tm)).sum::<f32>().sqrt().max(1e-6);
        let mut num = 0.0f32;
        for i in 0..12 {
            num += (chroma[(i + shift) % 12] - c_mean) * (tmpl[i] - tm);
        }
        num / (c_var * tv)
    };

    let mut best_maj = (-2.0f32, 0usize);
    let mut best_min = (-2.0f32, 0usize);
    for shift in 0..12 {
        let rm = corr(&MAJ, shift);
        if rm > best_maj.0 {
            best_maj = (rm, shift);
        }
        let rn = corr(&MIN, shift);
        if rn > best_min.0 {
            best_min = (rn, shift);
        }
    }
    let margin = (best_maj.0 - best_min.0).clamp(-0.5, 0.5);
    let valence = (margin * 2.4).clamp(-1.0, 1.0);
    let label = if best_maj.0 >= best_min.0 {
        format!("{} Major", NAMES[best_maj.1])
    } else {
        format!("{} Minor", NAMES[best_min.1])
    };
    (label, valence)
}

impl SongMap {
    pub fn analyze(samples: &[f32], sample_rate: f32) -> Self {
        if samples.len() < 48000 || sample_rate <= 0.0 {
            return Self::default();
        }
        let duration_sec = samples.len() as f32 / sample_rate;

        // 1. High-resolution 50 Hz (20 ms hop) 6-band log-spectral + onset extraction.
        let fast_hz = 50.0f32;
        let hop = ((sample_rate / fast_hz).round() as usize).max(1);
        let actual_fast_hz = sample_rate / hop as f32;
        let fft_size = 512usize;
        let n_fast = samples.len().saturating_sub(fft_size) / hop;
        if n_fast < 120 {
            return Self::default();
        }

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let mut window = vec![0.0f32; fft_size];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 / (fft_size - 1) as f32).cos());
        }

        let mut feats: Vec<[f32; 6]> = Vec::with_capacity(n_fast);
        let mut rms_fast: Vec<f32> = Vec::with_capacity(n_fast);
        let mut onset: Vec<f32> = Vec::with_capacity(n_fast);
        let mut prev_bands = [0.0f32; 6];
        let mut buf = vec![Complex::new(0.0f32, 0.0); fft_size];
        let half = fft_size / 2;
        let bin_hz = (sample_rate / 2.0) / half as f32;
        let edges = [30.0f32, 120.0, 300.0, 750.0, 1800.0, 4500.0, 12000.0];

        for f in 0..n_fast {
            let start = f * hop;
            let mut sq_sum = 0.0f32;
            for i in 0..fft_size {
                let s = samples[start + i];
                sq_sum += s * s;
                buf[i] = Complex::new(s * window[i], 0.0);
            }
            rms_fast.push((sq_sum / fft_size as f32).sqrt());
            fft.process(&mut buf);

            let mut bands = [0.0f32; 6];
            for b in 0..6 {
                let a = ((edges[b] / bin_hz).floor() as usize).min(half - 1);
                let c = ((edges[b + 1] / bin_hz).ceil() as usize).clamp(a, half - 1);
                let mut sum = 0.0f32;
                for bin in &buf[a..=c] {
                    sum += bin.norm();
                }
                let avg = (sum / (c - a + 1) as f32 / (fft_size as f32 * 0.25)).max(1e-6);
                bands[b] = ((20.0 * avg.log10() + 66.0) / 54.0).clamp(0.0, 1.0);
            }

            let mut flux = 0.0f32;
            let weights = [1.4f32, 1.3, 0.9, 0.8, 1.1, 0.9];
            for b in 0..6 {
                flux += (bands[b] - prev_bands[b]).max(0.0) * weights[b];
            }
            onset.push(flux);
            prev_bands = bands;
            feats.push(bands);
        }

        // Subtract short local mean (~0.3s) from onset so only crisp rhythmic transients remain.
        let mut onset_clean = vec![0.0f32; n_fast];
        let local_r = 7usize;
        for i in 0..n_fast {
            let lo = i.saturating_sub(local_r);
            let hi = (i + local_r).min(n_fast - 1);
            let mean: f32 = onset[lo..=hi].iter().sum::<f32>() / (hi - lo + 1) as f32;
            onset_clean[i] = (onset[i] - mean).max(0.0);
        }

        // 2. Estimate exact BPM (75..165 BPM) via onset autocorrelation + global beat-comb refinement.
        let min_lag = ((actual_fast_hz * 60.0 / 165.0).floor() as usize).max(8);
        let max_lag = ((actual_fast_hz * 60.0 / 75.0).ceil() as usize).min(n_fast / 4);
        let mut best_lag = (actual_fast_hz * 60.0 / 120.0) as f32;
        let mut best_ac = -1.0f32;
        for lag in min_lag..=max_lag {
            let mut sum = 0.0f32;
            let n = n_fast - lag;
            for i in 0..n {
                sum += onset_clean[i] * onset_clean[i + lag];
            }
            let bpm_cand = 60.0 * actual_fast_hz / lag as f32;
            // Gentle perceptual tempo prior peaking at 116 BPM to avoid half/double-time aliasing
            let prior = (-0.5 * ((bpm_cand / 116.0).ln() / 0.38).powi(2)).exp();
            let score = (sum / n as f32) * (0.75 + 0.25 * prior);
            if score > best_ac {
                best_ac = score;
                best_lag = lag as f32;
            }
        }
        let coarse_bpm = (60.0 * actual_fast_hz / best_lag).clamp(75.0, 165.0);

        // Fine-tune BPM (+/- 2.0 BPM, 0.05 BPM steps) + beat phase (10 ms steps) across whole track!
        let mut best_bpm = coarse_bpm;
        let mut best_phase = 0.0f32;
        let mut best_comb = -1.0f32;
        let mut bpm_step = -2.0f32;
        while bpm_step <= 2.01 {
            let cand_bpm = (coarse_bpm + bpm_step).clamp(72.0, 168.0);
            let period_f = actual_fast_hz * 60.0 / cand_bpm;
            let n_phases = (period_f * 2.0).ceil() as usize; // 0.5-frame (10 ms) resolution
            for p_idx in 0..n_phases {
                let phase = p_idx as f32 * 0.5;
                let mut pos = phase;
                let mut acc = 0.0f32;
                let mut cnt = 0.0f32;
                while pos < (n_fast - 1) as f32 {
                    acc += sample_linear(&onset_clean, pos);
                    pos += period_f;
                    cnt += 1.0;
                }
                let score = acc / cnt.max(1.0);
                if score > best_comb {
                    best_comb = score;
                    best_bpm = cand_bpm;
                    best_phase = phase;
                }
            }
            bpm_step += 0.05;
        }

        let beat_sec = 60.0 / best_bpm;
        let bar_sec = beat_sec * 4.0;
        let beat0_sec = best_phase / actual_fast_hz;

        // 3. Pick which of the 4 beat phases (0, 1, 2, 3) is Beat 1 (the bar downbeat!)
        //    Beat 1 has the sharpest pre-vs-post 120ms raw-sample RMS attack contrast across
        //    the entire track (bars breathe slightly at the end of Beat 4 and land on Beat 1).
        let mut best_downbeat_offset = 0usize;
        let mut best_db_score = f32::NEG_INFINITY;
        let win_samp = ((0.12 * sample_rate).round() as usize).max(64);
        for m in 0..4 {
            let start_sec = beat0_sec + m as f32 * beat_sec;
            let n_bars = ((duration_sec - start_sec) / bar_sec).floor() as usize;
            if n_bars < 4 {
                continue;
            }
            let mut rms_jump_sum = 0.0f32;
            for b in 0..n_bars {
                let t0 = start_sec + b as f32 * bar_sec;
                let s0 = ((t0 * sample_rate).round() as usize).min(samples.len());
                let pre_lo = s0.saturating_sub(win_samp);
                let post_hi = (s0 + win_samp).min(samples.len());
                let pre_r = if s0 > pre_lo {
                    let sq: f32 = samples[pre_lo..s0].iter().map(|&x| x * x).sum();
                    (sq / (s0 - pre_lo) as f32).sqrt()
                } else {
                    0.0
                };
                let post_r = if post_hi > s0 {
                    let sq: f32 = samples[s0..post_hi].iter().map(|&x| x * x).sum();
                    (sq / (post_hi - s0) as f32).sqrt()
                } else {
                    0.0
                };
                rms_jump_sum += post_r - pre_r;
            }
            let score = rms_jump_sum / n_bars as f32;
            if score > best_db_score {
                best_db_score = score;
                best_downbeat_offset = m;
            }
        }

        let downbeat0_sec = beat0_sec + best_downbeat_offset as f32 * beat_sec;

        // 4. Build bar-synchronous feature sequence + musicality cues (drum fills & phrase-ending breaths).
        let n_bars = ((duration_sec - downbeat0_sec) / bar_sec).floor().max(1.0) as usize;
        let mut bar_times: Vec<f32> = Vec::with_capacity(n_bars);
        let mut bar_feats: Vec<[f32; 6]> = Vec::with_capacity(n_bars);
        let mut bar_rms: Vec<f32> = Vec::with_capacity(n_bars);
        let mut bar_fill_cue: Vec<f32> = Vec::with_capacity(n_bars);
        let mut bar_breath_cue: Vec<f32> = Vec::with_capacity(n_bars);
        for b in 0..n_bars {
            let t0 = downbeat0_sec + b as f32 * bar_sec;
            let t1 = (t0 + bar_sec).min(duration_sec);
            let i0 = ((t0 * actual_fast_hz).round() as usize).min(n_fast - 1);
            let i1 = ((t1 * actual_fast_hz).round() as usize).clamp(i0 + 1, n_fast);
            let mut bf = [0.0f32; 6];
            let mut br = 0.0f32;
            for i in i0..i1 {
                for band in 0..6 {
                    bf[band] += feats[i][band];
                }
                br += rms_fast[i];
            }
            let inv = 1.0 / (i1 - i0) as f32;
            for band in 0..6 {
                bf[band] *= inv;
            }
            let mid_i = (i0 + i1) / 2;
            let q3_i = i0 + ((i1 - i0) * 3) / 4;
            // Drum-fill cue: elevated onset transient density in final 2 beats relative to first 2 beats
            let first_half_on: f32 = onset_clean[i0..mid_i.max(i0 + 1)].iter().sum::<f32>()
                / (mid_i.saturating_sub(i0).max(1)) as f32;
            let last_half_on: f32 = onset_clean[mid_i..i1].iter().sum::<f32>()
                / (i1.saturating_sub(mid_i).max(1)) as f32;
            let fill_ratio = (last_half_on / (first_half_on + 0.05) - 1.15).clamp(0.0, 1.0);

            // Phrase-ending breath cue: RMS drop in beat 4 relative to beats 1..3 (stop-time / vocal breath)
            let body_r: f32 = rms_fast[i0..q3_i.max(i0 + 1)].iter().sum::<f32>()
                / (q3_i.saturating_sub(i0).max(1)) as f32;
            let tail_r: f32 = rms_fast[q3_i..i1].iter().sum::<f32>()
                / (i1.saturating_sub(q3_i).max(1)) as f32;
            let breath = ((body_r - tail_r) / (body_r + 0.02) - 0.12).clamp(0.0, 1.0);

            bar_times.push(t0);
            bar_feats.push(bf);
            bar_rms.push(br * inv);
            bar_fill_cue.push(fill_ratio);
            bar_breath_cue.push(breath);
        }

        // 5. Gaussian-tapered 4-bar vs 4-bar Foote novelty directly on the bar grid,
        //    reinforced by drum fills and phrase-ending cadence breaths in bar b-1!
        let k_bars = 4usize;
        let k_weights = [1.0f32, 0.72, 0.45, 0.25];
        let k_wsum: f32 = k_weights.iter().sum();
        let mut bar_nov_raw = vec![0.0f32; n_bars];
        if n_bars > k_bars * 2 {
            for b in k_bars..(n_bars - k_bars) {
                let mut prev = [0.0f32; 6];
                let mut next = [0.0f32; 6];
                let mut prev_r = 0.0f32;
                let mut next_r = 0.0f32;
                for k in 0..k_bars {
                    let w = k_weights[k] / k_wsum;
                    for band in 0..6 {
                        prev[band] += bar_feats[b - 1 - k][band] * w;
                        next[band] += bar_feats[b + k][band] * w;
                    }
                    prev_r += bar_rms[b - 1 - k] * w;
                    next_r += bar_rms[b + k] * w;
                }
                let mut p_norm = 0.0001f32;
                let mut n_norm = 0.0001f32;
                for band in 0..6 {
                    p_norm += prev[band] * prev[band];
                    n_norm += next[band] * next[band];
                }
                p_norm = p_norm.sqrt();
                n_norm = n_norm.sqrt();

                let mut dist2 = 0.0f32;
                let mut shape2 = 0.0f32;
                for band in 0..6 {
                    let d = next[band] - prev[band];
                    dist2 += d * d;
                    let ds = (next[band] / n_norm) - (prev[band] / p_norm);
                    shape2 += ds * ds;
                }
                let dr = (next_r - prev_r) * 3.0;
                let base_nov = (dist2 + shape2 * 1.8 + dr * dr).sqrt();
                let musicality_boost = 1.0 + bar_fill_cue[b - 1] * 0.35 + bar_breath_cue[b - 1] * 0.30;
                bar_nov_raw[b] = base_nov * musicality_boost;
            }
        }

        let mut nov_sorted: Vec<f32> = bar_nov_raw.iter().copied().filter(|&v| v > 0.0).collect();
        nov_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p90 = if nov_sorted.is_empty() {
            0.001
        } else {
            nov_sorted[((nov_sorted.len() as f32 * 0.90) as usize).min(nov_sorted.len() - 1)].max(0.001)
        };
        let novelty_curve: Vec<f32> = bar_nov_raw.iter().map(|&v| (v / p90).clamp(0.0, 1.0)).collect();

        // 6. Discover the song's 4-bar hypermetric phrase phase (0..4) by summing novelty on each phase,
        //    then evaluate novelty on that 4-bar downbeat grid (aggregating +/- 1 bar so vocal pickups
        //    or 1-bar drum fills reinforce the true 4-bar downbeat instead of triggering mid-verse).
        let mut phase_score = [0.0f32; 4];
        for (b, &v) in novelty_curve.iter().enumerate() {
            if v > 0.35 {
                phase_score[b % 4] += v * v;
            }
        }
        let best_hyper = (0..4)
            .max_by(|&a, &b| phase_score[a].partial_cmp(&phase_score[b]).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(0);

        let mut section_starts = vec![0.0f32];
        let mut grid_bars: Vec<usize> = Vec::new();
        let mut b = best_hyper;
        while b < n_bars.saturating_sub(2) {
            if b >= k_bars {
                grid_bars.push(b);
            }
            b += 4;
        }
        let grid_scores: Vec<f32> = grid_bars
            .iter()
            .map(|&gb| {
                let c = novelty_curve[gb];
                let prev = if gb > 0 { novelty_curve[gb - 1] * 0.85 } else { 0.0 };
                let next = if gb + 1 < n_bars { novelty_curve[gb + 1] * 0.85 } else { 0.0 };
                c.max(prev).max(next)
            })
            .collect();

        let mut last_gb = 0usize;
        for (gi, &gb) in grid_bars.iter().enumerate() {
            let v = grid_scores[gi];
            if v < 0.56 {
                continue;
            }
            let prev_v = if gi > 0 { grid_scores[gi - 1] } else { 0.0 };
            let next_v = if gi + 1 < grid_scores.len() { grid_scores[gi + 1] } else { 0.0 };
            // Allow adjacent 4-bar phrases (e.g. 4-bar Pre-Chorus -> Chorus) when strongly above threshold,
            // otherwise require local peak among neighboring 4-bar boundaries.
            let is_peak = (v >= prev_v && v >= next_v) || v >= 0.78;
            if is_peak && gb >= last_gb + 4 {
                section_starts.push(bar_times[gb]);
                last_gb = gb;
            }
        }

        // 7. Build smooth 4 Hz tension curve (10th..95th percentile self-normalized) for UI & shaders.
        let frame_hz = 4.0f32;
        let n_ui = (duration_sec * frame_hz).ceil().max(1.0) as usize;
        let mut raw_tension = vec![0.0f32; n_ui];
        for i in 0..n_ui {
            let f_idx = ((i as f32 / frame_hz) * actual_fast_hz).round() as usize;
            let lo = f_idx.saturating_sub(6).min(n_fast - 1);
            let hi = (f_idx + 6).min(n_fast - 1);
            let mut acc = 0.0f32;
            for k in lo..=hi {
                let bright = (feats[k][3] + feats[k][4] + feats[k][5]) / 3.0;
                acc += rms_fast[k] * 2.2 + bright * 0.45 + feats[k][0] * 0.35;
            }
            raw_tension[i] = acc / (hi - lo + 1) as f32;
        }
        let mut sorted = raw_tension.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p10 = sorted[(n_ui as f32 * 0.10) as usize];
        let p95 = sorted[((n_ui as f32 * 0.95) as usize).min(n_ui - 1)];
        let span = (p95 - p10).max(0.05);

        let mut tension_curve = vec![0.0f32; n_ui];
        let mut smooth_t = 0.0f32;
        for i in 0..n_ui {
            let norm = ((raw_tension[i] - p10) / span).clamp(0.0, 1.0);
            smooth_t = smooth_t * 0.82 + norm * 0.18;
            tension_curve[i] = smooth_t;
        }

        let section_labels = (0..section_starts.len())
            .map(|i| format!("Section {}", i + 1))
            .collect();

        let (key_label, mode_valence) = estimate_key_and_mode(samples, sample_rate);
        let avg_low: f32 = feats.iter().map(|f| (f[0] + f[1]) * 0.5).sum::<f32>() / feats.len().max(1) as f32;
        let avg_hi: f32 = feats.iter().map(|f| (f[3] + f[4] + f[5]) / 3.0).sum::<f32>() / feats.len().max(1) as f32;
        let brightness = ((avg_hi / (avg_low + avg_hi + 0.05)) * 1.45 - 0.15).clamp(0.0, 1.0);
        let avg_tens: f32 = tension_curve.iter().sum::<f32>() / tension_curve.len().max(1) as f32;
        let bpm_norm = ((best_bpm - 72.0) / 76.0).clamp(0.0, 1.0);
        let arousal = (bpm_norm * 0.65 + avg_tens * 0.35).clamp(0.0, 1.0);

        Self {
            duration_sec,
            frame_hz,
            bpm: best_bpm,
            bar_sec,
            bar_times,
            tension_curve,
            novelty_curve,
            section_starts,
            section_labels,
            lyrics_source: "Audio Beat Grid".to_string(),
            key_label,
            mode_valence,
            brightness,
            arousal,
            lyric_valence: None,
            lyric_mood: String::new(),
            lyric_lines: Vec::new(),
        }
    }

    /// Snap a lyric stanza start timestamp to the Beat-1 downbeat of the bar it begins in.
    /// Synced `.lrc` lines typically timestamp the vocal entrance ~0.3–1.4s after Beat 1.
    pub fn snap_to_downbeat(&self, raw_sec: f32) -> f32 {
        if raw_sec <= 0.5 || self.bar_times.is_empty() {
            return 0.0;
        }
        // Pick the latest Beat-1 downbeat <= raw_sec + 0.35s (the downbeat of the bar that line enters on)
        let cutoff = raw_sec + 0.35;
        let mut best = self.bar_times[0];
        for &bt in &self.bar_times {
            if bt <= cutoff {
                best = bt;
            } else {
                break;
            }
        }
        best
    }

    /// Fuse time-synced `.lrc` lyrics with our Beat-1 downbeat grid to produce
    /// semantically labeled, downbeat-snapped song sections.
    pub fn apply_lrc(&mut self, lrc_text: &str, source_label: &str) -> bool {
        let lines = crate::lyrics::parse_lrc(lrc_text);
        if !lines.is_empty() {
            self.lyric_lines = lines.clone();
        }
        let bar_s = if self.bar_sec > 0.5 { self.bar_sec } else { 2.0 };
        let grouped = crate::lyrics::group_lyrics_into_sections(&lines, self.duration_sec, bar_s);
        if grouped.len() < 2 {
            return !lines.is_empty();
        }
        let mut starts: Vec<f32> = Vec::with_capacity(grouped.len());
        let mut labels: Vec<String> = Vec::with_capacity(grouped.len());
        for sec in grouped {
            let snapped = if sec.start_sec <= 0.5 {
                0.0
            } else {
                self.snap_to_downbeat(sec.start_sec)
            };
            if let Some(&prev) = starts.last() {
                if snapped <= prev + bar_s * 1.5 {
                    continue;
                }
            }
            starts.push(snapped);
            labels.push(sec.label);
        }
        if starts.len() < 2 {
            return false;
        }
        let (lv, ltag) = crate::lyrics::score_lyric_sentiment(&lines);
        self.lyric_valence = Some(lv);
        self.lyric_mood = ltag.to_string();
        self.section_starts = starts;
        self.section_labels = labels;
        self.lyrics_source = source_label.to_string();
        true
    }

    pub fn song_mood(&self) -> crate::palette::SongMood {
        let valence = match self.lyric_valence {
            Some(lv) => (self.mode_valence * 0.55 + lv * 0.45).clamp(-1.0, 1.0),
            None => self.mode_valence,
        };
        let tag = if !self.lyric_mood.is_empty() && self.lyric_mood != "Neutral" {
            self.lyric_mood.clone()
        } else if valence > 0.2 && self.arousal > 0.55 {
            "Electric / Bright".into()
        } else if valence > 0.15 {
            "Warm / Clear".into()
        } else if valence < -0.2 && self.arousal > 0.55 {
            "Nocturnal / Driving".into()
        } else if valence < -0.15 {
            "Dark / Moody".into()
        } else {
            "Minimal / Balanced".into()
        };
        crate::palette::SongMood {
            valence,
            arousal: self.arousal,
            brightness: self.brightness,
            bpm: self.bpm,
            key_label: self.key_label.clone(),
            mood_tag: tag,
        }
    }

    pub fn section_label(&self, sec_idx: usize) -> &str {
        self.section_labels
            .get(sec_idx)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn is_ready(&self) -> bool {
        !self.tension_curve.is_empty() && self.duration_sec > 1.0
    }

    pub fn section_bounds(&self, sec_idx: usize) -> (f32, f32) {
        if self.section_starts.is_empty() {
            return (0.0, self.duration_sec);
        }
        let idx = sec_idx.min(self.section_starts.len() - 1);
        let start = self.section_starts[idx];
        let end = self.section_starts.get(idx + 1).copied().unwrap_or(self.duration_sec);
        (start, end.max(start + 0.1))
    }

    pub fn section_avg_tension(&self, sec_idx: usize) -> f32 {
        if self.tension_curve.is_empty() {
            return 0.0;
        }
        let (start, end) = self.section_bounds(sec_idx);
        let i0 = ((start * self.frame_hz) as usize).min(self.tension_curve.len() - 1);
        let i1 = ((end * self.frame_hz) as usize).clamp(i0 + 1, self.tension_curve.len());
        let sum: f32 = self.tension_curve[i0..i1].iter().sum();
        (sum / (i1 - i0) as f32).clamp(0.0, 1.0)
    }

    pub fn sample_at(&self, sec: f32, prev_section_id: u32) -> SongMapSample {
        if !self.is_ready() {
            return SongMapSample { tension: 0.0, section_age: 0.0, section_id: 0, transition: 0.0, just_changed: false, beat_pos: 0.0 };
        }
        let s = sec.clamp(0.0, self.duration_sec);
        let idx = ((s * self.frame_hz) as usize).min(self.tension_curve.len() - 1);
        let tension = self.tension_curve[idx];

        let mut sec_idx = 0usize;
        for (i, &start) in self.section_starts.iter().enumerate() {
            if s >= start {
                sec_idx = i;
            } else {
                break;
            }
        }
        let (sec_start, sec_end) = self.section_bounds(sec_idx);
        let sec_dur = (sec_end - sec_start).max(1.0);
        let elapsed_in_sec = (s - sec_start).max(0.0);
        let section_age = (elapsed_in_sec / sec_dur).clamp(0.0, 1.0);
        let transition = if sec_idx > 0 && elapsed_in_sec < 2.0 {
            (1.0 - elapsed_in_sec / 2.0).powf(1.5)
        } else {
            0.0
        };
        let section_id = sec_idx as u32;
        let just_changed = section_id != prev_section_id;
        let beat_sec = (self.bar_sec / 4.0).max(0.25);
        let downbeat_0 = self.bar_times.first().copied().unwrap_or(0.0);
        let beat_pos = ((s - downbeat_0) / beat_sec).max(0.0);
        SongMapSample { tension, section_age, section_id, transition, just_changed, beat_pos }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_map_detects_sections_on_synthetic_verse_chorus() {
        // 48s synthetic 120 BPM track (24 bars, 2.0s/bar):
        // Bars 0..8 (0..16s): quiet low bass pulse (verse)
        // Bars 8..16 (16..32s): loud bright chords + kick (chorus)
        // Bars 16..24 (32..48s): quiet verse again
        let sr = 48000.0f32;
        let dur = 48usize;
        let mut samples = vec![0.0f32; dur * 48000];
        for (i, out) in samples.iter_mut().enumerate() {
            let t = i as f32 / sr;
            let beat_phase = (t * 2.0).fract(); // 120 BPM = 2 beats/sec
            let kick = (-beat_phase * 18.0).exp() * (t * 65.0 * std::f32::consts::TAU).sin() * 0.45;
            if t < 16.0 || t >= 32.0 {
                *out = kick * 0.4 + (t * 110.0 * std::f32::consts::TAU).sin() * 0.08;
            } else {
                let chord = (t * 220.0 * std::f32::consts::TAU).sin() * 0.25
                    + (t * 880.0 * std::f32::consts::TAU).sin() * 0.22
                    + (t * 2640.0 * std::f32::consts::TAU).sin() * 0.18;
                *out = kick + chord;
            }
        }
        let map = SongMap::analyze(&samples, sr);
        assert!(map.is_ready());
        assert!((map.bpm - 120.0).abs() < 2.0, "expected ~120 BPM, got {}", map.bpm);
        assert!(map.section_starts.len() >= 2, "expected >= 2 sections, got {:?}", map.section_starts);
        let verse = map.sample_at(8.0, 0);
        let chorus = map.sample_at(24.0, 0);
        assert!(chorus.tension > verse.tension + 0.3, "chorus {} vs verse {}", chorus.tension, verse.tension);
    }
}
