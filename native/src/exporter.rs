use crate::audio::{AudioEngine, SongPhase};
use crate::engine::RenderEngine;
use crate::palette::load_catalog;
use crate::sampler::{MusicPlayer, SAMPLE_RATE};
use crate::signal_bus::SignalBus;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Curated non-media shapes for section-driven auto-choreography (skips Vinyl/Cassette).
pub fn choreo_mask_for_section(label: &str, section_id: u32, current: u32) -> u32 {
    let low = label.to_lowercase();
    let cand = if low.contains("intro") {
        0 // Liquid Spill
    } else if low.contains("outro") {
        10 // Pixel Erosion
    } else if low.contains("bridge") {
        4 // Gravity Swarm
    } else if low.contains("pre-chorus") || low.contains("build") {
        3 // Kinetic Louvers
    } else if low.contains("chorus") || low.contains("drop") {
        const CHORUS_SHAPES: [u32; 4] = [9, 8, 7, 1]; // Seismic Rift, Entropy Blocks, Torn Strata, Shattered Prism
        CHORUS_SHAPES[(section_id as usize) % CHORUS_SHAPES.len()]
    } else {
        const VERSE_SHAPES: [u32; 4] = [0, 7, 2, 10]; // Liquid Spill, Torn Strata, Cymatic Bloom, Pixel Erosion
        VERSE_SHAPES[(section_id as usize) % VERSE_SHAPES.len()]
    };
    if cand == current {
        const FALLBACK: [u32; 6] = [0, 7, 8, 9, 10, 1];
        let pos = FALLBACK.iter().position(|&m| m == current).unwrap_or(0);
        FALLBACK[(pos + 1) % FALLBACK.len()]
    } else {
        cand
    }
}

#[derive(Clone, Debug)]
pub struct ExportOptions {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub pixel_scale: u32,
    pub max_secs: Option<f32>,
    pub force_study_shader_id: Option<u32>,
    pub player_mask_mode: Option<u32>,
    pub player_reactivity: f32,
    /// True transparent ProRes 4444 `.mov` alpha channel (requires `player_mask_mode.is_some()`).
    pub transparent_alpha: bool,
    /// Optional exact active palette hex colors to lock WYSIWYG output (otherwise auto-mood).
    pub locked_palette: Option<Vec<String>>,
    /// Smoothly morph shapes across song sections / 4-bar phrases.
    pub auto_choreo: bool,
    /// Burn synced lyrics into the exported video when `.lrc` lines are available.
    pub burn_lyrics: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60,
            pixel_scale: 4,
            max_secs: None,
            force_study_shader_id: None,
            player_mask_mode: None,
            player_reactivity: 1.15,
            transparent_alpha: false,
            locked_palette: None,
            auto_choreo: false,
            burn_lyrics: false,
        }
    }
}

fn find_ffmpeg() -> Option<&'static str> {
    for cand in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "ffmpeg"] {
        if Command::new(cand).arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok() {
            return Some(cand);
        }
    }
    None
}

/// Renders an audio track (or 12s beat-synth loop when `track_path` is empty) offline into
/// H.264 MP4 or true transparent ProRes 4444 MOV using headless Metal compute shaders.
pub fn export_video(track_path: &str, out_path: &str, opts: &ExportOptions) -> Result<String, String> {
    export_video_with_progress(track_path, out_path, opts, None)
}

/// Same as `export_video`, optionally updating `progress_pct` (0..=100) after each rendered frame.
pub fn export_video_with_progress(
    track_path: &str,
    out_path: &str,
    opts: &ExportOptions,
    progress_pct: Option<Arc<AtomicU32>>,
) -> Result<String, String> {
    let has_track = !track_path.trim().is_empty();
    if has_track && !Path::new(track_path).exists() {
        return Err(format!("Track not found: {track_path}"));
    }
    if let Some(parent) = Path::new(out_path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let width = opts.width;
    let height = opts.height;
    let fps = opts.fps;
    let alpha_mode = opts.transparent_alpha && opts.player_mask_mode.is_some();

    let (samples, song_map, dur) = if has_track {
        let mut player = MusicPlayer::new();
        player.load_file(track_path, false)?;
        let samples = player.decoded_samples();
        let song_map = player.song_map.clone();
        if samples.len() < 1024 || !song_map.is_ready() {
            return Err("Track decoded empty or SongMap not ready".into());
        }
        let dur = match opts.max_secs {
            Some(lim) if lim > 0.5 => song_map.duration_sec.min(lim),
            _ => song_map.duration_sec,
        };
        (samples, song_map, dur)
    } else {
        let dur = opts.max_secs.unwrap_or(12.0).max(1.0);
        (Vec::new(), crate::song_map::SongMap::default(), dur)
    };
    let total_frames = (dur * fps as f32).ceil() as u32;

    // Optional synced lyrics ASS subtitle burn-in (unique per export, cleaned up on exit)
    static ASS_SEQ: AtomicU64 = AtomicU64::new(1);
    let ass_tmp = std::env::temp_dir().join(format!(
        "dithr-export-lyrics-{}-{}.ass",
        std::process::id(),
        ASS_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let use_lyrics_filter = if has_track && opts.burn_lyrics && !song_map.lyric_lines.is_empty() && !alpha_mode {
        crate::lyrics::write_ass_subtitles(&song_map.lyric_lines, width, height, &ass_tmp).is_ok()
    } else {
        false
    };

    // 1. Initialize headless Metal GPU device & RenderEngine
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .ok_or_else(|| "No Metal GPU adapter found for offline render".to_string())?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
        .map_err(|e| format!("GPU device init failed: {e}"))?;

    // Rgba8Unorm is directly consumable by ffmpeg `-pix_fmt rgba` (no channel swizzle!)
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("export_out"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let out_view = out_tex.create_view(&Default::default());

    let bytes_per_row = ((width * 4 + 255) / 256) * 256;
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("export_staging"),
        size: (bytes_per_row as u64) * (height as u64),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let catalog = load_catalog();
    let mut bus = SignalBus::new(&catalog);
    bus.pixel_scale = opts.pixel_scale.clamp(1, 16);
    bus.song_journey = opts.force_study_shader_id.is_none();
    if let Some(ref pal) = opts.locked_palette {
        if pal.len() >= 2 {
            bus.palette_colors = pal.clone();
            bus.auto_mood_palette = false;
            bus.snap_palette_once = true;
        }
    } else if has_track {
        bus.auto_mood_palette = true;
        let mood = song_map.song_mood();
        bus.apply_song_mood(&mood, &catalog);
    }
    if let Some(sid) = opts.force_study_shader_id {
        if let Some(idx) = crate::studies::STUDIES.iter().position(|s| s.shader_id == sid) {
            bus.study_idx = idx;
        }
    } else if has_track {
        let first_lbl = song_map.section_label(0).to_string();
        bus.apply_song_journey(&first_lbl, 0);
    }
    bus.scene_wipe = 0.0;

    let mut engine = RenderEngine::new(&device, format, width, height, bus.pixel_scale);
    let mut audio = AudioEngine::new();
    if !has_track {
        audio.set_source(crate::audio::AudioSourceKind::BeatSynth);
    }

    // 2. Spawn ffmpeg encoding raw 60fps RGBA stdin (+ optional track audio)
    let ffmpeg = find_ffmpeg().ok_or_else(|| {
        "ffmpeg not found — install via `brew install ffmpeg` to export MP4 or ProRes 4444 video".to_string()
    })?;
    let mut cmd = Command::new(ffmpeg);
    cmd.args([
        "-y",
        "-f", "rawvideo",
        "-pix_fmt", "rgba",
        "-s", &format!("{width}x{height}"),
        "-r", &format!("{fps}"),
        "-i", "pipe:0",
    ]);
    if has_track {
        cmd.args([
            "-i", track_path,
            "-t", &format!("{dur:.3}"),
            "-map", "0:v:0",
            "-map", "1:a:0?",
        ]);
    } else {
        cmd.args(["-t", &format!("{dur:.3}"), "-map", "0:v:0"]);
    }
    if use_lyrics_filter {
        let vf = format!("ass={}", ass_tmp.to_string_lossy());
        cmd.args(["-vf", &vf]);
    }
    if alpha_mode {
        // ProRes 4444 with genuine 10-bit alpha channel (yuva444p10le)
        cmd.args([
            "-c:v", "prores_ks",
            "-profile:v", "4",
            "-vendor", "apl0",
            "-bits_per_mb", "8000",
            "-pix_fmt", "yuva444p10le",
        ]);
        if has_track {
            cmd.args(["-c:a", "pcm_s16le", "-shortest"]);
        }
        cmd.arg(out_path);
    } else {
        cmd.args([
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "16",
            "-pix_fmt", "yuv420p",
        ]);
        if has_track {
            cmd.args(["-c:a", "aac", "-b:a", "256k", "-shortest"]);
        }
        cmd.arg(out_path);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Failed to launch {ffmpeg}: {e}"))?;
    let mut stdin = child.stdin.take().ok_or_else(|| "Failed to open ffmpeg stdin".to_string())?;
    let stderr_handle = child.stderr.take().map(|mut se| {
        std::thread::spawn(move || {
            let mut s = String::new();
            let _ = se.read_to_string(&mut s);
            s
        })
    });

    let t_start = Instant::now();
    let dt = 1.0 / fps as f32;
    let mut sim_time = 0.0f32;
    let mut last_sec = 0u32;
    let mut pcm_win = [0.0f32; 1024];
    let mut tight_buf = vec![0u8; (width * height * 4) as usize];

    // 4-stem modern-pop dance physics & smooth SDF shape morphing state
    let sens = opts.player_reactivity.clamp(0.2, 2.5);
    let mut spill_bass = 0.0f32;
    let mut spill_flow = 0.0f32;
    let mut spill_energy = 0.25f32;
    let mut spill_baseline = 0.22f32;
    let mut spill_burst = 0.0f32;
    let mut spill_burst_vel = 0.0f32;
    let mut spill_swirl = 0.0f32;
    let mut spill_swirl_vel = 0.0f32;
    let mut spill_burst_cd = 0.0f32;
    let mut prev_snare = 0.0f32;
    let mut snare_dir = 1.0f32;
    let mut last_spill_phrase = 0u32;

    let mut cur_mask = opts.player_mask_mode.unwrap_or(0);
    let mut prev_mask = cur_mask;
    let mut morph_t = 1.0f32;

    let v_scale = (width.min(height) as f32 / 552.0).max(1.0);
    if opts.player_mask_mode.is_some() {
        let wf = width as f32;
        let hf = height as f32;
        let pad = 28.0 * v_scale;
        // For tall 9:16 vertical canvases, keep sculpture comfortably centered with room for lyrics below
        let rx = (wf * 0.5 - pad).max(60.0);
        let ry = if height > width {
            (wf * 0.54).min(hf * 0.42)
        } else {
            (hf * 0.5 - pad).max(60.0)
        };
        engine.player_mask_rect = [
            wf * 0.5,
            hf * 0.5 - if use_lyrics_filter { 24.0 * v_scale } else { 2.0 * v_scale },
            rx,
            ry,
        ];
    }

    for f in 0..total_frames {
        let sec_pos = f as f32 * dt;
        let af = if has_track {
            let sample_end = ((sec_pos * SAMPLE_RATE) as usize).min(samples.len());
            let sample_start = sample_end.saturating_sub(1024);
            pcm_win.fill(0.0);
            let len = sample_end - sample_start;
            pcm_win[1024 - len..].copy_from_slice(&samples[sample_start..sample_end]);

            let mut af = audio.sample_external_pcm(&pcm_win, dt, bus.audio_gain, 1.0);
            let ms = song_map.sample_at(sec_pos, last_sec);
            af.tension = ms.tension;
            af.section_age = ms.section_age;
            af.section_id = ms.section_id;
            af.transition = ms.transition;
            af.just_changed = ms.just_changed;
            af.beat_pos = ms.beat_pos;
            af.phase = if ms.transition > 0.35 {
                SongPhase::Drop
            } else if ms.tension > 0.62 {
                SongPhase::Chorus
            } else if ms.tension > 0.30 {
                SongPhase::Build
            } else {
                SongPhase::Verse
            };
            if ms.just_changed && f > 0 && bus.song_journey {
                let lbl = song_map.section_label(ms.section_id as usize).to_string();
                bus.apply_song_journey(&lbl, ms.section_id);
            }
            last_sec = ms.section_id;
            af
        } else {
            audio.sample(dt, bus.audio_gain, 1.0)
        };

        let signals = bus.evaluate(af, sim_time);
        sim_time += dt * signals.time_scale;

        if opts.player_mask_mode.is_some() {
            let kick = af.stems[0];
            let snare = af.stems[1];
            let vocal = af.stems[2];
            let hat = af.stems[3];
            let inst_loud = (af.bass * 0.45 + af.mid * 0.35 + af.treble * 0.20).clamp(0.0, 1.5);
            spill_baseline += (inst_loud - spill_baseline) * (1.0 - (-dt * 0.28).exp());
            let rel_lift = (inst_loud - spill_baseline * 0.72).max(0.0);

            let target_bass = ((af.bass * 0.55 + kick * 0.85 + rel_lift * 0.45) * sens).clamp(0.0, 1.8);
            let bass_rate = if target_bass > spill_bass { 18.0 } else { 4.8 };
            spill_bass += (target_bass - spill_bass) * (1.0 - (-dt * bass_rate).exp());

            spill_flow += dt * (0.35 + (af.mid * 0.85 + vocal * 1.25 + hat * 0.40) * sens);
            let target_energy = ((af.tension * 0.52 + rel_lift * 0.75 + hat * 0.35) * sens).clamp(0.0, 1.45);
            spill_energy += (target_energy - spill_energy) * (1.0 - (-dt * 3.2).exp());

            let snare_rise = (snare - prev_snare).max(0.0);
            prev_snare = snare;
            if snare_rise > 0.16 && snare > 0.34 {
                snare_dir = -snare_dir;
                spill_swirl_vel += snare_dir * (0.52 * sens * snare.clamp(0.3, 1.2));
                spill_burst_vel = spill_burst_vel.max(0.0) + (0.85 * sens * snare_rise.clamp(0.15, 0.7));
            }
            spill_burst_cd = (spill_burst_cd - dt).max(0.0);
            let cur_phrase = (af.beat_pos / 16.0).floor().max(0.0) as u32;
            if af.just_changed && f > 0 {
                spill_burst_vel = spill_burst_vel.max(0.0) + 4.0 * sens.sqrt();
                spill_swirl_vel += snare_dir * 1.25 * sens.sqrt();
                spill_burst_cd = 1.4;
                last_spill_phrase = cur_phrase;
                if opts.auto_choreo {
                    let lbl = if has_track {
                        song_map.section_label(af.section_id as usize)
                    } else {
                        af.phase.label()
                    };
                    let next_m = choreo_mask_for_section(lbl, af.section_id, cur_mask);
                    if next_m != cur_mask {
                        prev_mask = cur_mask;
                        cur_mask = next_m;
                        morph_t = 0.0;
                    }
                }
            } else if cur_phrase != last_spill_phrase && cur_phrase > 0 {
                spill_burst_vel = spill_burst_vel.max(0.0) + 2.9 * sens.sqrt();
                spill_swirl_vel += snare_dir * 0.80 * sens.sqrt();
                spill_burst_cd = 1.2;
                last_spill_phrase = cur_phrase;
                // Also morph cleanly every 4-bar phrase in short/choreo exports so motion evolves!
                if opts.auto_choreo && cur_phrase % 2 == 1 {
                    let lbl = if has_track {
                        song_map.section_label(af.section_id as usize)
                    } else {
                        af.phase.label()
                    };
                    let next_m = choreo_mask_for_section(lbl, cur_phrase, cur_mask);
                    if next_m != cur_mask {
                        prev_mask = cur_mask;
                        cur_mask = next_m;
                        morph_t = 0.0;
                    }
                }
            } else if spill_burst_cd <= 0.0
                && (af.transition > 0.28 || (af.onset > 0.44 && (kick + snare) > 0.78))
            {
                spill_burst_vel = spill_burst_vel.max(0.0) + 2.4 * sens.sqrt();
                spill_swirl_vel += snare_dir * 0.65 * sens.sqrt();
                spill_burst_cd = 1.5;
            }

            if morph_t < 1.0 {
                morph_t = (morph_t + dt * 1.05).min(1.0);
            }

            let accel = -4.6 * spill_burst - 3.7 * spill_burst_vel;
            spill_burst_vel += accel * dt;
            spill_burst = (spill_burst + spill_burst_vel * dt).clamp(0.0, 1.35);
            spill_swirl += spill_swirl_vel * dt;
            spill_swirl_vel *= (-dt * 1.85).exp();

            let sid = crate::studies::study_info(bus.study_idx).shader_id;
            let self_spin = cur_mask == 5 && (sid == 170 || sid == 171);
            let mode_packed = cur_mask as f32 + if self_spin { 0.75 } else { 0.50 };
            engine.player_mask_meta = [v_scale, mode_packed, sim_time, spill_swirl];
            engine.player_mask_audio = [spill_bass, spill_flow, spill_energy, spill_burst];
            engine.player_mask_morph = [prev_mask as f32, morph_t, if alpha_mode { 1.0 } else { 0.0 }, 0.0];
        }

        let mut encoder = device.create_command_encoder(&Default::default());
        engine.encode_frame(&queue, &mut encoder, &out_view, &mut bus, &signals, &af, sim_time, [0.5, 0.5, 0.0]);
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &out_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::Maintain::Wait);
        {
            let mapped = slice.get_mapped_range();
            let row_bytes = (width * 4) as usize;
            if bytes_per_row as usize == row_bytes {
                stdin.write_all(&mapped).map_err(|e| format!("ffmpeg pipe write failed: {e}"))?;
            } else {
                for y in 0..height as usize {
                    let src_off = y * bytes_per_row as usize;
                    let dst_off = y * row_bytes;
                    tight_buf[dst_off..dst_off + row_bytes].copy_from_slice(&mapped[src_off..src_off + row_bytes]);
                }
                stdin.write_all(&tight_buf).map_err(|e| format!("ffmpeg pipe write failed: {e}"))?;
            }
        }
        staging.unmap();
        if let Some(ref pct) = progress_pct {
            let p = (((f + 1) as u64 * 100) / (total_frames.max(1) as u64)).min(100) as u32;
            pct.store(p, Ordering::Relaxed);
        }
    }

    drop(stdin);
    let status = child.wait().map_err(|e| format!("ffmpeg wait failed: {e}"))?;
    if use_lyrics_filter {
        let _ = std::fs::remove_file(&ass_tmp);
    }
    let stderr_text = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    if !status.success() {
        let detail = stderr_text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .unwrap_or_else(|| format!("exit status {status}"));
        return Err(format!("ffmpeg failed: {detail}"));
    }
    if let Some(ref pct) = progress_pct {
        pct.store(100, Ordering::Relaxed);
    }
    let elapsed = t_start.elapsed().as_secs_f32();
    let eff_fps = total_frames as f32 / elapsed.max(0.01);
    let fmt_tag = if alpha_mode { "ProRes 4444 Alpha" } else { "H.264 MP4" };
    Ok(format!(
        "Exported {out_path} ({fmt_tag}, {width}x{height} @ {fps}fps, {total_frames} frames in {elapsed:.1}s · {eff_fps:.0} fps)"
    ))
}
