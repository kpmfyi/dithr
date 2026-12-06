use crate::audio::{AudioEngine, SongPhase};
use crate::engine::RenderEngine;
use crate::palette::load_catalog;
use crate::sampler::{MusicPlayer, SAMPLE_RATE};
use crate::signal_bus::SignalBus;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

fn find_ffmpeg() -> &'static str {
    for cand in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "ffmpeg"] {
        if Command::new(cand).arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok() {
            return cand;
        }
    }
    "ffmpeg"
}

/// Renders an entire audio track offline into a razor-sharp 1080p 60fps MP4 music video
/// using headless Metal compute shaders, Beat-1 Song Journey choreography, Mood-Matched
/// Taste-Ranked Palettes, and real 4-stem FFT audio extraction — muxing the original audio via ffmpeg.
pub fn export_video(
    track_path: &str,
    out_mp4: &str,
    width: u32,
    height: u32,
    fps: u32,
    pixel_scale: u32,
    max_secs: Option<f32>,
    force_study_shader_id: Option<u32>,
) -> Result<String, String> {
    if !Path::new(track_path).exists() {
        return Err(format!("Track not found: {track_path}"));
    }
    let mut player = MusicPlayer::new();
    player.load_file(track_path, false)?;
    let samples = player.decoded_samples();
    let song_map = player.song_map.clone();
    if samples.len() < 1024 || !song_map.is_ready() {
        return Err("Track decoded empty or SongMap not ready".into());
    }

    let dur = match max_secs {
        Some(lim) if lim > 0.5 => song_map.duration_sec.min(lim),
        _ => song_map.duration_sec,
    };
    let total_frames = (dur * fps as f32).ceil() as u32;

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
    bus.pixel_scale = pixel_scale.clamp(1, 16);
    bus.song_journey = force_study_shader_id.is_none();
    bus.auto_mood_palette = true;
    let mood = song_map.song_mood();
    bus.apply_song_mood(&mood, &catalog);
    if let Some(sid) = force_study_shader_id {
        if let Some(idx) = crate::studies::STUDIES.iter().position(|s| s.shader_id == sid) {
            bus.study_idx = idx;
        }
    } else {
        let first_lbl = song_map.section_label(0).to_string();
        bus.apply_song_journey(&first_lbl, 0);
    }
    bus.scene_wipe = 0.0; // Start clean on frame 0!

    let mut engine = RenderEngine::new(&device, format, width, height, bus.pixel_scale);
    let mut audio = AudioEngine::new();

    // 2. Spawn ffmpeg encoding raw 60fps RGBA stdin + muxing original track audio
    let ffmpeg = find_ffmpeg();
    let mut cmd = Command::new(ffmpeg);
    cmd.args([
        "-y",
        "-f", "rawvideo",
        "-pix_fmt", "rgba",
        "-s", &format!("{width}x{height}"),
        "-r", &format!("{fps}"),
        "-i", "pipe:0",
        "-i", track_path,
        "-t", &format!("{dur:.3}"),
        "-map", "0:v:0",
        "-map", "1:a:0?",
        "-c:v", "libx264",
        "-preset", "fast",
        "-crf", "16",
        "-pix_fmt", "yuv420p",
        "-c:a", "aac",
        "-b:a", "256k",
        "-shortest",
        out_mp4,
    ])
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null());

    let mut child = cmd.spawn().map_err(|e| format!("Failed to launch {ffmpeg}: {e}"))?;
    let mut stdin = child.stdin.take().ok_or_else(|| "Failed to open ffmpeg stdin".to_string())?;

    let t_start = Instant::now();
    let dt = 1.0 / fps as f32;
    let mut sim_time = 0.0f32;
    let mut last_sec = 0u32;
    let mut pcm_win = [0.0f32; 1024];
    let mut tight_buf = vec![0u8; (width * height * 4) as usize];

    for f in 0..total_frames {
        let sec_pos = f as f32 * dt;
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

        let signals = bus.evaluate(af, sim_time);
        sim_time += dt * signals.time_scale;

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
    }

    drop(stdin);
    let status = child.wait().map_err(|e| format!("ffmpeg wait failed: {e}"))?;
    if !status.success() {
        return Err(format!("ffmpeg exited with status {status}"));
    }
    let elapsed = t_start.elapsed().as_secs_f32();
    let eff_fps = total_frames as f32 / elapsed.max(0.01);
    Ok(format!(
        "Exported {out_mp4} ({width}x{height} @ {fps}fps, {total_frames} frames in {elapsed:.1}s · {eff_fps:.0} fps)"
    ))
}
