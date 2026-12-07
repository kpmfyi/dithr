mod mac_menu;
mod ui;

use dithr_native::{
    audio, engine, exporter, live_audio, lyrics, palette, recipe, sampler, signal_bus, studies,
};

use audio::{AudioEngine, AudioFrame, SongPhase};
use engine::RenderEngine;
use live_audio::{LiveTransportCommand, NowPlayingMonitor, SystemAudioTap};
use mac_menu::{drain_menu_actions, install_macos_menu_bar, MenuAction};
use palette::{load_catalog, PalettePreset};
use recipe::{AppPreferences, NativeRecipe};
use sampler::MusicPlayer;
use signal_bus::SignalBus;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use studies::{study_info, STUDY_COUNT, SUBMODULE_COUNT};
use ui::{apply_player_mask_mode, draw_studio, ShellMode, UiState};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(target_os = "macos")]
use winit::platform::macos::WindowExtMacOS;
use winit::window::{Fullscreen, ResizeDirection, Window, WindowId, WindowLevel};

const PLAYER_DEFAULT_W: f64 = 720.0;
const PLAYER_DEFAULT_BLOB_H: f64 = 552.0;
const PLAYER_DOCK_STRIP_H: f64 = 62.0;
const PLAYER_PL_EXTRA_H: f64 = 164.0;

struct NativeApp {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    engine: RenderEngine,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    catalog: Vec<PalettePreset>,
    bus: SignalBus,
    audio: AudioEngine,
    player: MusicPlayer,
    ui_state: UiState,
    sim_time: f32,
    last_frame: Instant,
    fps_timer: Instant,
    fps_frames: u32,
    cpu_ms_accum: f64,
    ptr_x: f32,
    ptr_y: f32,
    ptr_down: bool,
    pcm_scratch: [f32; 1024],
    last_map_section: u32,
    last_shell_mode: ShellMode,
    last_playlist_open: bool,
    studio_window_size: LogicalSize<f64>,
    player_blob_w: f64,
    player_blob_h: f64,
    spill_bass: f32,
    spill_flow: f32,
    spill_energy: f32,
    spill_baseline: f32,
    spill_burst: f32,
    spill_burst_vel: f32,
    spill_swirl: f32,
    spill_swirl_vel: f32,
    spill_burst_cd: f32,
    prev_snare: f32,
    snare_dir: f32,
    last_spill_section: u32,
    last_spill_phrase: u32,
    system_tap: SystemAudioTap,
    now_playing: NowPlayingMonitor,
    live_lyrics_slot: Arc<Mutex<Option<(String, Vec<lyrics::LyricLine>)>>>,
    export_status_slot: Arc<Mutex<Option<(String, bool)>>>,
    export_progress: Option<(String, Arc<AtomicU32>)>,
    export_banner_until: Option<Instant>,
    last_live_query: String,
    prev_mask_mode: u32,
    active_mask_mode: u32,
    mask_morph_t: f32,
    last_always_on_top: bool,
    pointer_in_window: bool,
    last_pointer_move: Instant,
    last_live_seek_sent: Instant,
    last_live_vol_sent: Instant,
}

impl NativeApp {
    fn new(window: Arc<Window>, force_player: bool, force_live: bool) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone()).expect("create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("find GPU adapter");
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
            .expect("request device");

        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        let alpha_mode = caps
            .alpha_modes
            .iter()
            .copied()
            .find(|m| matches!(m, wgpu::CompositeAlphaMode::PreMultiplied))
            .or_else(|| {
                caps.alpha_modes
                    .iter()
                    .copied()
                    .find(|m| matches!(m, wgpu::CompositeAlphaMode::PostMultiplied))
            })
            .unwrap_or(caps.alpha_modes[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &config);

        let catalog = load_catalog();
        let mut bus = SignalBus::new(&catalog);
        let saved_prefs = AppPreferences::load();
        let restored_mask = if let Some(ref prefs) = saved_prefs {
            prefs.recipe.apply_to_bus(&mut bus)
        } else {
            0
        };
        let engine = RenderEngine::new(&device, format, config.width, config.height, bus.pixel_scale);
        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);
        let audio = AudioEngine::new();
        let player = MusicPlayer::new();
        let mut ui_state = UiState::new(format!("{:?} · {}", info.backend, info.name));
        ui_state.player_mask_mode = restored_mask;
        let mut want_live = force_live;
        if let Some(ref prefs) = saved_prefs {
            ui_state.shell_mode = if force_player || prefs.player_mode {
                ShellMode::Player
            } else {
                ShellMode::Studio
            };
            ui_state.auto_hide_dock_live = prefs.auto_hide_dock_live;
            ui_state.auto_shape_choreo = prefs.auto_shape_choreo;
            ui_state.show_lyrics = prefs.show_lyrics;
            ui_state.always_on_top = prefs.always_on_top;
            want_live = want_live || prefs.live_audio_mode;
        } else if force_player {
            ui_state.shell_mode = ShellMode::Player;
        }
        let now = Instant::now();

        let mut app = Self {
            window,
            surface,
            config,
            device,
            queue,
            engine,
            egui_ctx,
            egui_state,
            egui_renderer,
            catalog,
            bus,
            audio,
            player,
            ui_state,
            sim_time: 0.0,
            last_frame: now,
            fps_timer: now,
            fps_frames: 0,
            cpu_ms_accum: 0.0,
            ptr_x: 0.5,
            ptr_y: 0.5,
            ptr_down: false,
            pcm_scratch: [0.0; 1024],
            last_map_section: 0,
            last_shell_mode: ShellMode::Studio,
            last_playlist_open: false,
            studio_window_size: LogicalSize::new(1440.0, 900.0),
            player_blob_w: PLAYER_DEFAULT_W,
            player_blob_h: PLAYER_DEFAULT_BLOB_H,
            spill_bass: 0.0,
            spill_flow: 0.0,
            spill_energy: 0.25,
            spill_baseline: 0.22,
            spill_burst: 0.0,
            spill_burst_vel: 0.0,
            spill_swirl: 0.0,
            spill_swirl_vel: 0.0,
            spill_burst_cd: 0.0,
            prev_snare: 0.0,
            snare_dir: 1.0,
            last_spill_section: 0,
            last_spill_phrase: 0,
            system_tap: SystemAudioTap::new(),
            now_playing: NowPlayingMonitor::new(),
            live_lyrics_slot: Arc::new(Mutex::new(None)),
            export_status_slot: Arc::new(Mutex::new(None)),
            export_progress: None,
            export_banner_until: None,
            last_live_query: String::new(),
            prev_mask_mode: restored_mask,
            active_mask_mode: restored_mask,
            mask_morph_t: 1.0,
            last_always_on_top: false,
            pointer_in_window: false,
            last_pointer_move: Instant::now(),
            last_live_seek_sent: Instant::now() - std::time::Duration::from_secs(5),
            last_live_vol_sent: Instant::now() - std::time::Duration::from_secs(5),
        };
        if want_live {
            app.toggle_live_audio();
        }
        app
    }

    fn save_preferences(&self) {
        let prefs = AppPreferences {
            recipe: NativeRecipe::from_bus(&self.bus, self.ui_state.player_mask_mode),
            player_mode: self.ui_state.shell_mode == ShellMode::Player,
            live_audio_mode: self.ui_state.live_audio_mode,
            auto_hide_dock_live: self.ui_state.auto_hide_dock_live,
            auto_shape_choreo: self.ui_state.auto_shape_choreo,
            show_lyrics: self.ui_state.show_lyrics,
            always_on_top: self.ui_state.always_on_top,
        };
        prefs.save();
    }

    fn dispatch_live_cmd(&mut self, cmd: LiveTransportCommand) {
        match cmd {
            LiveTransportCommand::Seek(_) => {
                if self.last_live_seek_sent.elapsed().as_millis() < 160 {
                    return;
                }
                self.last_live_seek_sent = Instant::now();
            }
            LiveTransportCommand::SetVolume(_) => {
                if self.last_live_vol_sent.elapsed().as_millis() < 110 {
                    return;
                }
                self.last_live_vol_sent = Instant::now();
            }
            LiveTransportCommand::PlayPause => {
                self.ui_state.live_is_playing = !self.ui_state.live_is_playing;
            }
            LiveTransportCommand::PrevTrack | LiveTransportCommand::NextTrack => {}
        }
        self.now_playing.send_command(cmd);
    }

    fn toggle_live_audio(&mut self) {
        if self.ui_state.live_audio_mode {
            self.ui_state.live_audio_mode = false;
            self.system_tap.stop();
            self.now_playing.set_enabled(false);
            self.ui_state.live_app_name.clear();
            self.ui_state.live_artist.clear();
            self.ui_state.live_title.clear();
            self.ui_state.live_track_title.clear();
            self.ui_state.live_is_playing = false;
            self.ui_state.live_pos_sec = 0.0;
            self.ui_state.live_dur_sec = 0.0;
            self.ui_state.live_lyrics.clear();
            self.last_live_query.clear();
            self.bus.status_toast = "Live System Audio stopped".into();
        } else {
            self.player.set_playing(false);
            match self.system_tap.start() {
                Ok(()) => {
                    self.ui_state.live_audio_mode = true;
                    self.now_playing.set_enabled(true);
                    self.bus.status_toast = "Live System Audio active (Apple Music / Spotify / DAW)".into();
                }
                Err(e) => {
                    // Graceful fallback to CoreAudio input device (BlackHole / Loopback / Mic)
                    self.audio.set_source(audio::AudioSourceKind::CoreAudio);
                    self.ui_state.live_audio_mode = true;
                    self.now_playing.set_enabled(true);
                    self.bus.status_toast = format!("Live Audio via CoreAudio ({e})");
                }
            }
        }
    }

    fn trigger_export(&mut self, w: u32, h: u32, ps: u32, suffix: &'static str, transparent_alpha: bool) {
        let src = self.player.track_path.clone();
        let has_track = !src.is_empty();
        let sid = study_info(self.bus.study_idx).shader_id;
        let study_slug: String = study_info(self.bus.study_idx)
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let mask_opt = if self.ui_state.shell_mode == ShellMode::Player || transparent_alpha {
            Some(self.ui_state.player_mask_mode)
        } else {
            None
        };
        let ext = if transparent_alpha { "mov" } else { "mp4" };
        let stem = if has_track {
            std::path::Path::new(&src)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("dithr")
                .to_string()
        } else {
            format!("dithr-{study_slug}")
        };
        let default_name = format!("{stem}-{suffix}.{ext}");
        let prompt = if has_track {
            format!("Export Dithr {suffix} Video with Audio")
        } else {
            format!("Export Dithr {suffix} (12s Visual Loop)")
        };

        let Some(mut dst) = mac_menu::show_save_panel(&prompt, &default_name) else {
            self.bus.status_toast = "Export cancelled".into();
            return;
        };
        let dot_ext = format!(".{ext}");
        if !dst.ends_with(&dot_ext) {
            dst.push_str(&dot_ext);
        }

        let opts = exporter::ExportOptions {
            width: w,
            height: h,
            fps: 60,
            pixel_scale: ps,
            max_secs: if has_track { None } else { Some(12.0) },
            force_study_shader_id: Some(sid),
            player_mask_mode: mask_opt,
            player_reactivity: self.bus.player_reactivity,
            transparent_alpha,
            locked_palette: Some(self.bus.palette_colors.clone()),
            auto_choreo: self.ui_state.auto_shape_choreo && mask_opt.is_some(),
            burn_lyrics: has_track && self.ui_state.show_lyrics && !transparent_alpha,
        };

        let short_name = std::path::Path::new(&dst)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&default_name)
            .to_string();
        let start_msg = format!("Exporting {short_name}… 0%");
        self.bus.status_toast = start_msg.clone();
        self.ui_state.export_status_banner = start_msg;
        self.export_banner_until = None;
        let pct_counter = Arc::new(AtomicU32::new(0));
        self.export_progress = Some((short_name.clone(), Arc::clone(&pct_counter)));

        let status_slot = Arc::clone(&self.export_status_slot);
        std::thread::spawn(move || {
            eprintln!("[dithr-export] Starting {w}x{h}60 ({suffix}) export -> {dst}");
            match exporter::export_video_with_progress(&src, &dst, &opts, Some(pct_counter)) {
                Ok(msg) => {
                    eprintln!("[dithr-export] {msg}");
                    if let Ok(mut g) = status_slot.lock() {
                        *g = Some((format!("Exported {short_name}"), true));
                    }
                    // Reveal the exported file in Finder so it's immediately easy to find
                    let _ = std::process::Command::new("/usr/bin/open")
                        .args(["-R", &dst])
                        .status();
                }
                Err(e) => {
                    eprintln!("[dithr-export] error: {e}");
                    if let Ok(mut g) = status_slot.lock() {
                        *g = Some((format!("Export error: {e}"), true));
                    }
                }
            }
        });
    }

    fn handle_dropped_path(&mut self, path: &std::path::Path) {
        const AUDIO_EXTS: &[&str] = &["wav", "mp3", "m4a", "flac", "aiff", "aif", "ogg", "aac", "opus"];
        let mut files: Vec<String> = Vec::new();
        if path.is_dir() {
            if let Ok(rd) = std::fs::read_dir(path) {
                let mut entries: Vec<std::path::PathBuf> = rd.flatten().map(|e| e.path()).collect();
                entries.sort();
                for p in entries {
                    if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                        if AUDIO_EXTS.contains(&ext.to_lowercase().as_str()) {
                            files.push(p.to_string_lossy().to_string());
                        }
                    }
                }
            }
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if AUDIO_EXTS.contains(&ext.to_lowercase().as_str()) {
                files.push(path.to_string_lossy().to_string());
            }
        }
        if files.is_empty() {
            self.bus.status_toast = "Drop an audio file or folder (.wav, .mp3, .m4a, .flac)".into();
            return;
        }
        if self.ui_state.live_audio_mode {
            self.toggle_live_audio();
        }
        let first = files[0].clone();
        for f in &files {
            if !self.ui_state.playlist.contains(f) {
                self.ui_state.playlist.push(f.clone());
            }
        }
        if self.player.load_file(&first, true).is_ok() {
            self.ui_state.add_and_select_track(&first);
            self.bus.last_mood_signature.clear();
            self.bus.status_toast = format!("Queued {} track(s) · Playing {}", files.len(), self.player.track_name);
        }
    }

    fn sync_shell_window(&mut self) {
        if self.ui_state.shell_mode != self.last_shell_mode {
            match self.ui_state.shell_mode {
                ShellMode::Player => {
                    if self.window.fullscreen().is_some() {
                        self.window.set_fullscreen(None);
                    }
                    let sf = self.window.scale_factor().max(1.0);
                    let cur = self.window.inner_size();
                    self.studio_window_size = LogicalSize::new(
                        (cur.width as f64 / sf).max(640.0),
                        (cur.height as f64 / sf).max(480.0),
                    );
                    self.window.set_decorations(false);
                    self.window.set_resizable(true);
                    self.window.set_min_inner_size(Some(LogicalSize::new(230.0, 260.0)));
                    #[cfg(target_os = "macos")]
                    self.window.set_has_shadow(false);
                    let extra = PLAYER_DOCK_STRIP_H + if self.ui_state.playlist_open { PLAYER_PL_EXTRA_H } else { 0.0 };
                    let _ = self.window.request_inner_size(LogicalSize::new(
                        self.player_blob_w,
                        self.player_blob_h + extra,
                    ));
                    self.ui_state.player_blob_h = self.player_blob_h as f32;
                }
                ShellMode::Studio => {
                    self.window.set_decorations(true);
                    self.window.set_resizable(true);
                    self.window.set_min_inner_size(Some(LogicalSize::new(640.0, 480.0)));
                    #[cfg(target_os = "macos")]
                    self.window.set_has_shadow(true);
                    let _ = self.window.request_inner_size(self.studio_window_size);
                }
            }
            self.last_shell_mode = self.ui_state.shell_mode;
            self.last_playlist_open = self.ui_state.playlist_open;
        } else if self.ui_state.shell_mode == ShellMode::Player
            && self.ui_state.playlist_open != self.last_playlist_open
        {
            let extra = PLAYER_DOCK_STRIP_H + if self.ui_state.playlist_open { PLAYER_PL_EXTRA_H } else { 0.0 };
            let _ = self.window.request_inner_size(LogicalSize::new(
                self.player_blob_w,
                self.player_blob_h + extra,
            ));
            self.last_playlist_open = self.ui_state.playlist_open;
        }

        if self.ui_state.always_on_top != self.last_always_on_top {
            self.window.set_window_level(if self.ui_state.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            });
            self.last_always_on_top = self.ui_state.always_on_top;
        }

        if let Some(dir_code) = self.ui_state.start_resize_drag.take() {
            let dir = match dir_code {
                1 => ResizeDirection::SouthEast,
                2 => ResizeDirection::SouthWest,
                3 => ResizeDirection::NorthEast,
                _ => ResizeDirection::NorthWest,
            };
            let _ = self.window.drag_resize_window(dir);
        } else if self.ui_state.start_window_drag {
            self.ui_state.start_window_drag = false;
            let _ = self.window.drag_window();
        }

        if self.ui_state.shell_mode == ShellMode::Player {
            let sf = self.window.scale_factor() as f32;
            let w = self.config.width as f32;
            let extra_px = (PLAYER_DOCK_STRIP_H as f32
                + if self.ui_state.playlist_open { PLAYER_PL_EXTRA_H as f32 } else { 0.0 })
                * sf;
            let body_h = (self.config.height as f32 - extra_px).max(160.0 * sf);
            self.ui_state.player_blob_h = body_h / sf;
            let pad = 14.0 * sf;
            self.engine.player_mask_rect = [
                w * 0.5,
                body_h * 0.5 - 2.0 * sf,
                (w * 0.5 - pad).max(40.0),
                (body_h * 0.5 - pad).max(40.0),
            ];
        } else {
            self.engine.player_mask_rect = [0.0; 4];
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        if self.engine.resize(&self.device, width, height, self.bus.pixel_scale) {
            self.bus.needs_reset = true;
        }
        if self.ui_state.shell_mode == ShellMode::Player && self.last_shell_mode == ShellMode::Player {
            let sf = self.window.scale_factor().max(1.0);
            let extra = PLAYER_DOCK_STRIP_H + if self.ui_state.playlist_open { PLAYER_PL_EXTRA_H } else { 0.0 };
            self.player_blob_w = (width as f64 / sf).max(230.0);
            self.player_blob_h = ((height as f64 / sf) - extra).max(160.0);
            self.ui_state.player_blob_h = self.player_blob_h as f32;
        }
    }

    fn toggle_vsync(&mut self) {
        self.ui_state.vsync = !self.ui_state.vsync;
        self.config.present_mode = if self.ui_state.vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        self.surface.configure(&self.device, &self.config);
    }

    fn render(&mut self) {
        let t0 = Instant::now();
        let dt = t0.saturating_duration_since(self.last_frame).as_secs_f32().clamp(0.0005, 0.05);
        self.last_frame = t0;

        for act in drain_menu_actions() {
            match act {
                MenuAction::PlayPause => {
                    if self.ui_state.live_audio_mode {
                        self.dispatch_live_cmd(LiveTransportCommand::PlayPause);
                    } else {
                        let p = self.player.is_playing();
                        self.player.set_playing(!p);
                    }
                }
                MenuAction::PrevTrack => {
                    if self.ui_state.live_audio_mode {
                        self.dispatch_live_cmd(LiveTransportCommand::PrevTrack);
                    } else if !self.ui_state.playlist.is_empty() {
                        let cur = self.ui_state.playlist_idx.unwrap_or(0);
                        let prev = (cur + self.ui_state.playlist.len() - 1) % self.ui_state.playlist.len();
                        let path = self.ui_state.playlist[prev].clone();
                        if self.player.load_file(&path, true).is_ok() {
                            self.ui_state.playlist_idx = Some(prev);
                            self.bus.last_mood_signature.clear();
                        }
                    } else {
                        self.player.seek_seconds(0.0);
                    }
                }
                MenuAction::NextTrack => {
                    if self.ui_state.live_audio_mode {
                        self.dispatch_live_cmd(LiveTransportCommand::NextTrack);
                    } else if !self.ui_state.playlist.is_empty() {
                        let cur = self.ui_state.playlist_idx.unwrap_or(0);
                        let next = (cur + 1) % self.ui_state.playlist.len();
                        let path = self.ui_state.playlist[next].clone();
                        if self.player.load_file(&path, true).is_ok() {
                            self.ui_state.playlist_idx = Some(next);
                            self.bus.last_mood_signature.clear();
                        }
                    }
                }
                MenuAction::OpenTrack => self.ui_state.open_audio_file_picker(),
                MenuAction::ToggleLiveAudio => self.toggle_live_audio(),
                MenuAction::Export1080p => {
                    let ps = self.bus.pixel_scale.clamp(2, 6);
                    self.trigger_export(1920, 1080, ps, "1080p60", false);
                }
                MenuAction::ExportSquare => {
                    let ps = self.bus.pixel_scale.clamp(2, 6);
                    self.trigger_export(1080, 1080, ps, "square-1x1", false);
                }
                MenuAction::ExportVertical => {
                    let ps = self.bus.pixel_scale.clamp(2, 6);
                    self.trigger_export(1080, 1920, ps, "vertical-9x16", false);
                }
                MenuAction::ExportAlphaProRes => {
                    let ps = self.bus.pixel_scale.clamp(2, 6);
                    self.trigger_export(1080, 1080, ps, "alpha-prores4444", true);
                }
                MenuAction::Export4k => {
                    self.trigger_export(3840, 2160, 2, "4k60", false);
                }
                MenuAction::ToggleAutoChoreo => {
                    self.ui_state.auto_shape_choreo = !self.ui_state.auto_shape_choreo;
                    self.bus.status_toast = if self.ui_state.auto_shape_choreo {
                        "Auto Shape Choreography ON".into()
                    } else {
                        "Auto Shape Choreography OFF".into()
                    };
                }
                MenuAction::ToggleAlwaysOnTop => {
                    self.ui_state.always_on_top = !self.ui_state.always_on_top;
                    self.bus.status_toast = if self.ui_state.always_on_top {
                        "Pinned Always on Top".into()
                    } else {
                        "Unpinned window".into()
                    };
                }
                MenuAction::ToggleLyrics => {
                    self.ui_state.show_lyrics = !self.ui_state.show_lyrics;
                }
                MenuAction::NextVisual => {
                    self.bus.solo_submodule = None;
                    self.bus.switch_study(self.bus.study_idx + 1);
                }
                MenuAction::PrevVisual => {
                    self.bus.solo_submodule = None;
                    self.bus.switch_study(self.bus.study_idx + STUDY_COUNT - 1);
                }
                MenuAction::NextMask => {
                    let next = self.ui_state.player_mask_mode + 1;
                    apply_player_mask_mode(&mut self.ui_state, &mut self.bus, next);
                }
                MenuAction::SetMask(m) => {
                    apply_player_mask_mode(&mut self.ui_state, &mut self.bus, m);
                }
                MenuAction::ShufflePalette => {
                    if let Some(idx) = self.bus.pick_next_taste_palette(&self.catalog) {
                        self.ui_state.selected_palette_idx = idx;
                    }
                }
                MenuAction::ToggleControlsHud => {
                    if self.ui_state.shell_mode == ShellMode::Player {
                        self.ui_state.player_controls_open = !self.ui_state.player_controls_open;
                        self.ui_state.visible = true;
                    } else {
                        self.ui_state.visible = !self.ui_state.visible;
                    }
                }
                MenuAction::ToggleShellMode => {
                    self.ui_state.player_controls_open = false;
                    self.ui_state.toggle_shell_mode();
                }
                MenuAction::ToggleDiagnostics => {
                    self.ui_state.show_diagnostics = !self.ui_state.show_diagnostics;
                }
                MenuAction::ToggleFullscreen => {
                    self.ui_state.toggle_fullscreen_requested = true;
                }
            }
        }

        self.sync_shell_window();

        if self.ui_state.open_track_picker_requested {
            self.ui_state.open_track_picker_requested = false;
            if let Some(chosen) = mac_menu::show_open_audio_panel() {
                if let Ok(mut guard) = self.ui_state.pending_track_pick.lock() {
                    *guard = Some(chosen);
                }
            }
        }

        if let Some((ref name, ref pct)) = self.export_progress {
            let p = pct.load(Ordering::Relaxed);
            self.ui_state.export_status_banner = format!("Exporting {name}… {p}%");
        }
        if let Ok(mut guard) = self.export_status_slot.try_lock() {
            if let Some((msg, finished)) = guard.take() {
                self.bus.status_toast = msg.clone();
                self.ui_state.export_status_banner = msg;
                if finished {
                    self.export_progress = None;
                    self.export_banner_until = Some(Instant::now() + std::time::Duration::from_secs(5));
                }
            }
        }
        if let Some(until) = self.export_banner_until {
            if Instant::now() >= until {
                self.ui_state.export_status_banner.clear();
                self.export_banner_until = None;
            }
        }

        if self.ui_state.live_audio_toggle_requested {
            self.ui_state.live_audio_toggle_requested = false;
            self.toggle_live_audio();
        }

        if self.ui_state.toggle_vsync_requested {
            self.ui_state.toggle_vsync_requested = false;
            self.toggle_vsync();
        }
        if self.ui_state.toggle_fullscreen_requested {
            self.ui_state.toggle_fullscreen_requested = false;
            let fs = if self.window.fullscreen().is_some() {
                None
            } else {
                Some(Fullscreen::Borderless(None))
            };
            self.window.set_fullscreen(fs);
        }

        if let Some(cmd) = self.ui_state.pending_live_cmd.take() {
            self.dispatch_live_cmd(cmd);
        }

        // Poll Live Now Playing (Apple Music / Spotify) & auto-fetch synced lyrics in background
        if self.ui_state.live_audio_mode {
            if let Ok(mut guard) = self.live_lyrics_slot.try_lock() {
                if let Some((_q, lines)) = guard.take() {
                    self.ui_state.live_lyrics = lines;
                }
            }
            if let Some(np) = self.now_playing.current() {
                self.ui_state.live_app_name = np.app_display_name().to_string();
                self.ui_state.live_artist = np.artist.clone();
                self.ui_state.live_title = np.title.clone();
                self.ui_state.live_track_title = np.display_title();
                self.ui_state.live_is_playing = np.is_playing;
                self.ui_state.live_pos_sec = np.interpolated_position();
                self.ui_state.live_dur_sec = np.duration_sec;
                if self.last_live_vol_sent.elapsed().as_millis() > 500 {
                    self.ui_state.live_volume = np.volume;
                }
                let q = np.query_string();
                if !q.is_empty() && q != self.last_live_query {
                    self.last_live_query = q.clone();
                    self.ui_state.live_lyrics.clear();
                    let dur = np.duration_sec;
                    let slot = Arc::clone(&self.live_lyrics_slot);
                    std::thread::spawn(move || {
                        if let Some((_title, lrc)) = lyrics::auto_resolve_lrc(&q, dur, None) {
                            let lines = lyrics::parse_lrc(&lrc);
                            if !lines.is_empty() {
                                if let Ok(mut g) = slot.lock() {
                                    *g = Some((q, lines));
                                }
                            }
                        }
                    });
                }
            } else {
                self.ui_state.live_app_name.clear();
                self.ui_state.live_artist.clear();
                self.ui_state.live_title.clear();
                self.ui_state.live_is_playing = false;
                self.ui_state.live_pos_sec = 0.0;
                self.ui_state.live_dur_sec = 0.0;
                if let Some(err) = self.now_playing.last_error() {
                    self.ui_state.live_track_title = err.clone();
                    self.bus.status_toast = err;
                } else {
                    self.ui_state.live_track_title.clear();
                }
            }
        }

        let mut audio_frame: AudioFrame = if self.ui_state.live_audio_mode && self.system_tap.is_active() {
            if self.system_tap.read_window(&mut self.pcm_scratch) {
                self.audio.sample_external_pcm(&self.pcm_scratch, dt, self.bus.audio_gain, 1.0)
            } else {
                self.audio.sample(dt, self.bus.audio_gain, 1.0)
            }
        } else if self.player.copy_recent_output(&mut self.pcm_scratch) {
            self.audio.sample_external_pcm(&self.pcm_scratch, dt, self.bus.audio_gain, 1.0)
        } else {
            self.audio.sample(dt, self.bus.audio_gain, 1.0)
        };
        if let Some(ms) = self.player.sample_song_map(self.last_map_section) {
            if self.bus.auto_mood_palette && !self.ui_state.duel_active && self.player.song_map.is_ready() {
                let mood = self.player.song_map.song_mood();
                let sig = format!("{}|{}", mood.key_label, mood.mood_tag);
                if sig != self.bus.last_mood_signature {
                    if let Some(idx) = self.bus.apply_song_mood(&mood, &self.catalog) {
                        self.ui_state.selected_palette_idx = idx;
                    }
                }
            }
            audio_frame.tension = ms.tension;
            audio_frame.section_age = ms.section_age;
            audio_frame.section_id = ms.section_id;
            audio_frame.transition = ms.transition;
            audio_frame.just_changed = ms.just_changed;
            audio_frame.beat_pos = ms.beat_pos;
            if ms.just_changed && self.bus.song_journey {
                let sec_lbl = self.player.song_map.section_label(ms.section_id as usize).to_string();
                self.bus.apply_song_journey(&sec_lbl, ms.section_id);
            }
            audio_frame.phase = if ms.transition > 0.35 {
                SongPhase::Drop
            } else if ms.tension > 0.62 {
                SongPhase::Chorus
            } else if ms.tension > 0.30 {
                SongPhase::Build
            } else {
                SongPhase::Verse
            };
            self.last_map_section = ms.section_id;
        } else {
            audio_frame.beat_pos = self.sim_time * (self.audio.synth_bpm / 60.0);
        }
        if self.bus.pixel_scale != self.engine.pixel_scale
            && self.engine.resize(&self.device, self.config.width, self.config.height, self.bus.pixel_scale)
        {
            self.bus.needs_reset = true;
        }
        let signals = self.bus.evaluate(audio_frame, self.sim_time);
        self.sim_time += dt * signals.time_scale;

        // Modern pop 4-stem dance physics (Kick bounce, Snare backbeat whip, Vocal sway, Hat shimmer)
        let sens = self.bus.player_reactivity.clamp(0.2, 2.5);
        let kick = audio_frame.stems[0];
        let snare = audio_frame.stems[1];
        let vocal = audio_frame.stems[2];
        let hat = audio_frame.stems[3];

        // Slow adaptive loudness baseline (~4s) so quiet verses stay expressive & chorus drops bloom!
        let inst_loud = (audio_frame.bass * 0.45 + audio_frame.mid * 0.35 + audio_frame.treble * 0.20).clamp(0.0, 1.5);
        self.spill_baseline += (inst_loud - self.spill_baseline) * (1.0 - (-dt * 0.28).exp());
        let rel_lift = (inst_loud - self.spill_baseline * 0.72).max(0.0);

        // 1. Kick & Sub-Bass elastic bounce (snappy attack, bouncy fluid release)
        let target_bass = ((audio_frame.bass * 0.55 + kick * 0.85 + rel_lift * 0.45) * sens).clamp(0.0, 1.8);
        let bass_rate = if target_bass > self.spill_bass { 18.0 } else { 4.8 };
        self.spill_bass += (target_bass - self.spill_bass) * (1.0 - (-dt * bass_rate).exp());

        // 2. Vocal & Lead Melody continuous fluid sway (speeds up in soaring choruses, relaxes in verses)
        let flow_vel = 0.35 + (audio_frame.mid * 0.85 + vocal * 1.25 + hat * 0.40) * sens;
        self.spill_flow += dt * flow_vel;

        // 3. Overall dance energy (tension + relative loudness lift + percussive hat shimmer)
        let target_energy = ((audio_frame.tension * 0.52 + rel_lift * 0.75 + hat * 0.35) * sens).clamp(0.0, 1.45);
        self.spill_energy += (target_energy - self.spill_energy) * (1.0 - (-dt * 3.2).exp());

        // 4. Snare / Clap backbeat whip (alternating left/right sway + crisp micro-flick on beats 2 & 4!)
        let snare_rise = (snare - self.prev_snare).max(0.0);
        self.prev_snare = snare;
        if snare_rise > 0.16 && snare > 0.34 {
            self.snare_dir = -self.snare_dir;
            self.spill_swirl_vel += self.snare_dir * (0.52 * sens * snare.clamp(0.3, 1.2));
            self.spill_burst_vel = self.spill_burst_vel.max(0.0) + (0.85 * sens * snare_rise.clamp(0.15, 0.7));
        }

        self.spill_burst_cd = (self.spill_burst_cd - dt).max(0.0);
        let cur_phrase = (audio_frame.beat_pos / 16.0).floor().max(0.0) as u32;
        if audio_frame.just_changed || audio_frame.section_id != self.last_spill_section {
            // Heavy droplet impact impulse on song section transition / restart (zero instant jump!)
            self.spill_burst_vel = self.spill_burst_vel.max(0.0) + 4.0 * sens.sqrt();
            self.spill_swirl_vel += self.snare_dir * 1.25 * sens.sqrt();
            self.spill_burst_cd = 1.4;
            self.last_spill_section = audio_frame.section_id;
            self.last_spill_phrase = cur_phrase;
            // Section-driven Auto Shape Choreography (skips physical media shapes 5 & 6 when user picked them)
            if self.ui_state.shell_mode == ShellMode::Player
                && self.ui_state.auto_shape_choreo
                && self.ui_state.player_mask_mode != 5
                && self.ui_state.player_mask_mode != 6
            {
                let sec_lbl = if !self.ui_state.live_audio_mode && self.player.song_map.is_ready() {
                    self.player.song_map.section_label(audio_frame.section_id as usize)
                } else {
                    audio_frame.phase.label()
                };
                let next_m = exporter::choreo_mask_for_section(
                    sec_lbl,
                    audio_frame.section_id,
                    self.ui_state.player_mask_mode,
                );
                apply_player_mask_mode(&mut self.ui_state, &mut self.bus, next_m);
            }
        } else if cur_phrase != self.last_spill_phrase && cur_phrase > 0 {
            // Expressive splash impulse on every 4-bar musical phrase boundary
            self.spill_burst_vel = self.spill_burst_vel.max(0.0) + 2.9 * sens.sqrt();
            self.spill_swirl_vel += self.snare_dir * 0.80 * sens.sqrt();
            self.spill_burst_cd = 1.2;
            self.last_spill_phrase = cur_phrase;
        } else if self.spill_burst_cd <= 0.0
            && (audio_frame.transition > 0.28
                || (audio_frame.onset > 0.44 && (kick + snare) > 0.78))
        {
            // Dynamic impact ripple on drops, fills, or big kick+snare punches
            self.spill_burst_vel = self.spill_burst_vel.max(0.0) + 2.4 * sens.sqrt();
            self.spill_swirl_vel += self.snare_dir * 0.65 * sens.sqrt();
            self.spill_burst_cd = 1.5;
        }
        if self.ui_state.trigger_mask_burst {
            self.ui_state.trigger_mask_burst = false;
            self.spill_burst_vel = self.spill_burst_vel.max(0.0) + 3.4;
            self.spill_swirl_vel += 1.0;
        }

        // Smooth 2nd-order fluid spring-damper: impact velocity smoothly accelerates outward splash
        // over ~0.28s, crests organically, and coalesces back without any frame-reset snap!
        let spring_k = 4.6;
        let damping = 3.7;
        let accel = -spring_k * self.spill_burst - damping * self.spill_burst_vel;
        self.spill_burst_vel += accel * dt;
        self.spill_burst = (self.spill_burst + self.spill_burst_vel * dt).clamp(0.0, 1.35);
        if self.spill_burst < 0.001 && self.spill_burst_vel.abs() < 0.005 {
            self.spill_burst = 0.0;
            self.spill_burst_vel = 0.0;
        }

        // Viscous angular swirl momentum (continuously sways & rotates with zero teleporting!)
        self.spill_swirl += self.spill_swirl_vel * dt;
        self.spill_swirl_vel *= (-dt * 1.85).exp();

        // Smooth SDF shape morph transition whenever player_mask_mode changes
        if self.ui_state.player_mask_mode != self.active_mask_mode {
            self.prev_mask_mode = self.active_mask_mode;
            self.active_mask_mode = self.ui_state.player_mask_mode;
            self.mask_morph_t = 0.0;
        }
        if self.mask_morph_t < 1.0 {
            self.mask_morph_t = (self.mask_morph_t + dt * 1.15).min(1.0);
        }

        if self.ui_state.shell_mode == ShellMode::Player {
            // Smoothly auto-hide Liquid Glass dock pills when HUD is open or when idle in Live Audio mode
            let pointer_in_dock = self.pointer_in_window && self.ptr_y > 0.78;
            let want_dock = if self.ui_state.player_controls_open || !self.ui_state.visible {
                0.0_f32
            } else if self.ui_state.live_audio_mode && self.ui_state.auto_hide_dock_live {
                let idle_sec = self.last_pointer_move.elapsed().as_secs_f32();
                if self.pointer_in_window && (idle_sec < 2.2 || pointer_in_dock) {
                    1.0
                } else {
                    0.0
                }
            } else {
                1.0
            };
            let rate = if want_dock > self.ui_state.dock_alpha { 14.0 } else { 5.0 };
            self.ui_state.dock_alpha += (want_dock - self.ui_state.dock_alpha) * (1.0 - (-dt * rate).exp());
            if (want_dock - self.ui_state.dock_alpha).abs() < 0.004 {
                self.ui_state.dock_alpha = want_dock;
            }

            let sf = self.window.scale_factor() as f32;
            let sid = study_info(self.bus.study_idx).shader_id;
            // Encode `.25` fractional flag when Vinyl/CD shader is active (its grooves/label already
            // spin at 33 1/3 RPM while its tonearm/laser sled stays anchored); all other 76 shaders
            // rotate as a full spinning picture-disc LP inside the Disc mask!
            let self_spinning_disc = self.ui_state.player_mask_mode == 5 && (sid == 170 || sid == 171);
            let mode_packed = self.ui_state.player_mask_mode as f32 + if self_spinning_disc { 0.25 } else { 0.0 };
            self.engine.player_mask_meta = [
                sf,
                mode_packed,
                self.sim_time,
                self.spill_swirl,
            ];
            self.engine.player_mask_audio = [
                self.spill_bass,
                self.spill_flow,
                self.spill_energy,
                self.spill_burst,
            ];
            self.engine.player_mask_morph = [
                self.prev_mask_mode as f32,
                self.mask_morph_t,
                0.0,
                self.ui_state.dock_alpha,
            ];
        }

        let output = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(_) => return,
        };
        let target_view = output.texture.create_view(&Default::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("dithr_frame"),
        });

        let ptr_active = if self.ptr_down && !self.egui_ctx.wants_pointer_input() { 1.0 } else { 0.0 };
        self.engine.encode_frame(
            &self.queue,
            &mut encoder,
            &target_view,
            &mut self.bus,
            &signals,
            &audio_frame,
            self.sim_time,
            [self.ptr_x, self.ptr_y, ptr_active],
        );

        if self.ui_state.visible {
            let raw_input = self.egui_state.take_egui_input(&self.window);
            let full_output = self.egui_ctx.run(raw_input, |ctx| {
                draw_studio(ctx, &mut self.ui_state, &mut self.bus, &mut self.audio, &mut self.player, &self.catalog);
            });
            self.egui_state.handle_platform_output(&self.window, full_output.platform_output);
            let tris = self.egui_ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
            for (id, delta) in &full_output.textures_delta.set {
                self.egui_renderer.update_texture(&self.device, &self.queue, *id, delta);
            }
            let screen = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [self.config.width, self.config.height],
                pixels_per_point: self.window.scale_factor() as f32,
            };
            self.egui_renderer.update_buffers(&self.device, &self.queue, &mut encoder, &tris, &screen);
            {
                let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui_overlay"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &target_view,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                let mut rpass_static = rpass.forget_lifetime();
                self.egui_renderer.render(&mut rpass_static, &tris, &screen);
            }
            for id in &full_output.textures_delta.free {
                self.egui_renderer.free_texture(id);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        self.cpu_ms_accum += t0.elapsed().as_secs_f64() * 1000.0;
        self.fps_frames += 1;
        let since = self.fps_timer.elapsed().as_secs_f64();
        if since >= 0.5 {
            self.ui_state.fps = self.fps_frames as f64 / since;
            self.ui_state.cpu_ms = self.cpu_ms_accum / self.fps_frames as f64;
            // Avoid waking WindowServer with title bar updates in borderless Player mode
            if self.ui_state.shell_mode == ShellMode::Studio {
                self.window.set_title(&format!(
                    "Dithr · {:02}/{} {} · {:.0} FPS",
                    self.bus.study_idx + 1,
                    STUDY_COUNT,
                    study_info(self.bus.study_idx).name,
                    self.ui_state.fps,
                ));
            }
            self.fps_timer = Instant::now();
            self.fps_frames = 0;
            self.cpu_ms_accum = 0.0;
        }
    }
}

impl Drop for NativeApp {
    fn drop(&mut self) {
        self.save_preferences();
    }
}

struct Launcher {
    app: Option<NativeApp>,
    next_frame_at: Instant,
    window_occluded: bool,
    force_player: bool,
    force_live: bool,
}

impl ApplicationHandler for Launcher {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Dithr")
                .with_transparent(true)
                .with_inner_size(LogicalSize::new(1440.0, 900.0));
            let win = Arc::new(event_loop.create_window(attrs).expect("create window"));
            install_macos_menu_bar();
            self.app = Some(NativeApp::new(win, self.force_player, self.force_live));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(app) = self.app.as_mut() else { return };
        // Track cursor presence/activity before egui consumes hover events so dock auto-hide stays responsive
        match &event {
            WindowEvent::CursorEntered { .. } => {
                app.pointer_in_window = true;
                app.last_pointer_move = Instant::now();
            }
            WindowEvent::CursorLeft { .. } => {
                app.pointer_in_window = false;
            }
            WindowEvent::CursorMoved { position, .. } => {
                let sz = app.window.inner_size();
                app.ptr_x = (position.x as f32 / sz.width.max(1) as f32).clamp(0.0, 1.0);
                app.ptr_y = (position.y as f32 / sz.height.max(1) as f32).clamp(0.0, 1.0);
                app.pointer_in_window = true;
                app.last_pointer_move = Instant::now();
            }
            _ => {}
        }
        if app.ui_state.visible {
            let resp = app.egui_state.on_window_event(&app.window, &event);
            if resp.consumed && !matches!(event, WindowEvent::Resized(_) | WindowEvent::RedrawRequested) {
                return;
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                app.save_preferences();
                event_loop.exit();
            }
            WindowEvent::Occluded(occ) => {
                self.window_occluded = occ;
                if !occ {
                    self.next_frame_at = Instant::now();
                    app.window.request_redraw();
                }
            }
            WindowEvent::Resized(sz) => app.resize(sz.width, sz.height),
            WindowEvent::CursorMoved { .. } => {}
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                app.ptr_down = state == ElementState::Pressed;
                if app.ptr_down
                    && app.ui_state.shell_mode == ShellMode::Player
                    && !app.egui_ctx.wants_pointer_input()
                {
                    // Corner drag -> smooth resize of the liquid-spill blob; elsewhere -> move window
                    let edge = 0.085;
                    let resize_dir = if app.ptr_x > 1.0 - edge && app.ptr_y > 1.0 - edge {
                        Some(ResizeDirection::SouthEast)
                    } else if app.ptr_x < edge && app.ptr_y > 1.0 - edge {
                        Some(ResizeDirection::SouthWest)
                    } else if app.ptr_x > 1.0 - edge && app.ptr_y < edge {
                        Some(ResizeDirection::NorthEast)
                    } else if app.ptr_x < edge && app.ptr_y < edge {
                        Some(ResizeDirection::NorthWest)
                    } else {
                        None
                    };
                    if let Some(dir) = resize_dir {
                        let _ = app.window.drag_resize_window(dir);
                    } else {
                        let _ = app.window.drag_window();
                    }
                }
            }
            WindowEvent::DroppedFile(path) => {
                app.handle_dropped_path(&path);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if app.egui_ctx.wants_keyboard_input() {
                    return;
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::Escape => {
                            if app.ui_state.player_controls_open {
                                app.ui_state.player_controls_open = false;
                            } else if app.bus.solo_submodule.is_some() {
                                app.bus.solo_submodule = None;
                                app.bus.needs_reset = true;
                            } else {
                                event_loop.exit();
                            }
                        }
                        KeyCode::Tab => app.ui_state.visible = !app.ui_state.visible,
                        KeyCode::KeyP => {
                            app.ui_state.player_controls_open = false;
                            app.ui_state.toggle_shell_mode();
                        }
                        KeyCode::KeyK => {
                            if app.ui_state.shell_mode == ShellMode::Player {
                                app.ui_state.player_controls_open = !app.ui_state.player_controls_open;
                                app.ui_state.visible = true;
                            }
                        }
                        KeyCode::BracketLeft => {
                            if app.ui_state.live_audio_mode {
                                app.dispatch_live_cmd(LiveTransportCommand::PrevTrack);
                            } else if !app.ui_state.playlist.is_empty() {
                                let cur = app.ui_state.playlist_idx.unwrap_or(0);
                                let prev = (cur + app.ui_state.playlist.len() - 1) % app.ui_state.playlist.len();
                                let path = app.ui_state.playlist[prev].clone();
                                if app.player.load_file(&path, true).is_ok() {
                                    app.ui_state.playlist_idx = Some(prev);
                                    app.bus.last_mood_signature.clear();
                                }
                            } else {
                                app.player.seek_seconds(0.0);
                            }
                        }
                        KeyCode::BracketRight => {
                            if app.ui_state.live_audio_mode {
                                app.dispatch_live_cmd(LiveTransportCommand::NextTrack);
                            } else if !app.ui_state.playlist.is_empty() {
                                let cur = app.ui_state.playlist_idx.unwrap_or(0);
                                let next = (cur + 1) % app.ui_state.playlist.len();
                                let path = app.ui_state.playlist[next].clone();
                                if app.player.load_file(&path, true).is_ok() {
                                    app.ui_state.playlist_idx = Some(next);
                                    app.bus.last_mood_signature.clear();
                                }
                            }
                        }
                        KeyCode::KeyM => {
                            let next = app.ui_state.player_mask_mode + 1;
                            apply_player_mask_mode(&mut app.ui_state, &mut app.bus, next);
                        }
                        KeyCode::KeyL => app.toggle_live_audio(),
                        KeyCode::KeyT => {
                            app.ui_state.always_on_top = !app.ui_state.always_on_top;
                            app.bus.status_toast = if app.ui_state.always_on_top {
                                "Pinned Always on Top".into()
                            } else {
                                "Unpinned window".into()
                            };
                        }
                        KeyCode::KeyY => app.ui_state.show_lyrics = !app.ui_state.show_lyrics,
                        KeyCode::KeyI => app.ui_state.show_diagnostics = !app.ui_state.show_diagnostics,
                        KeyCode::KeyC => {
                            app.audio.song_form.manual_reset();
                            app.bus.on_section_transition();
                            app.bus.seed = app.bus.seed.wrapping_add(7919);
                            app.spill_burst_vel = app.spill_burst_vel.max(0.0) + 4.4;
                            app.spill_swirl_vel += 1.35;
                        }
                        KeyCode::KeyD => app.bus.dither_mode = (app.bus.dither_mode + 1) % 5,
                        KeyCode::KeyR => app.bus.role_shift = (app.bus.role_shift + 1) % 5,
                        KeyCode::KeyV => app.toggle_vsync(),
                        KeyCode::KeyF => app.ui_state.toggle_fullscreen_requested = true,
                        KeyCode::KeyG => {
                            if let Some(idx) = app.bus.pick_next_taste_palette(&app.catalog) {
                                app.ui_state.selected_palette_idx = idx;
                            }
                        }
                        KeyCode::Space => {
                            if app.ui_state.live_audio_mode {
                                app.dispatch_live_cmd(LiveTransportCommand::PlayPause);
                            } else {
                                let p = app.player.is_playing();
                                app.player.set_playing(!p);
                            }
                        }
                        KeyCode::Digit1 if app.ui_state.duel_active => {
                            app.ui_state.apply_duel_preview(&mut app.bus, &app.catalog, false);
                        }
                        KeyCode::Digit2 if app.ui_state.duel_active => {
                            app.ui_state.apply_duel_preview(&mut app.bus, &app.catalog, true);
                        }
                        KeyCode::KeyA if app.ui_state.duel_active => {
                            app.ui_state.resolve_duel_pick(&mut app.bus, &app.catalog, false);
                        }
                        KeyCode::KeyB if app.ui_state.duel_active => {
                            app.ui_state.resolve_duel_pick(&mut app.bus, &app.catalog, true);
                        }
                        KeyCode::KeyS if app.ui_state.duel_active => {
                            app.ui_state.resolve_duel_both(&mut app.bus, &app.catalog, true);
                        }
                        KeyCode::KeyX if app.ui_state.duel_active => {
                            app.ui_state.resolve_duel_both(&mut app.bus, &app.catalog, false);
                        }
                        KeyCode::ArrowRight => {
                            if let Some(mid) = app.bus.solo_submodule {
                                app.bus.solo_submodule = Some((mid + 1) % SUBMODULE_COUNT as u32);
                                app.bus.needs_reset = true;
                            } else {
                                app.bus.switch_study(app.bus.study_idx + 1);
                            }
                        }
                        KeyCode::ArrowLeft => {
                            if let Some(mid) = app.bus.solo_submodule {
                                app.bus.solo_submodule = Some((mid + SUBMODULE_COUNT as u32 - 1) % SUBMODULE_COUNT as u32);
                                app.bus.needs_reset = true;
                            } else {
                                app.bus.switch_study(app.bus.study_idx + STUDY_COUNT - 1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                app.render();
                if app.ui_state.quit_requested {
                    event_loop.exit();
                    return;
                }
                if app.ui_state.vsync {
                    // Pace cleanly to 60 FPS so ProMotion 120Hz laptops don't burn 2x GPU/CPU power
                    self.next_frame_at = Instant::now() + std::time::Duration::from_micros(16_400);
                } else {
                    app.window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(app) = self.app.as_ref() else { return };
        if self.window_occluded {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        if !app.ui_state.vsync {
            event_loop.set_control_flow(ControlFlow::Poll);
            app.window.request_redraw();
            return;
        }
        let now = Instant::now();
        if now >= self.next_frame_at {
            app.window.request_redraw();
            self.next_frame_at = now + std::time::Duration::from_micros(16_400);
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame_at));
    }
}

fn run_bench() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .expect("find GPU adapter");
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
        .expect("request device");

    let (w, h) = (1920u32, 1080u32);
    let format = wgpu::TextureFormat::Bgra8Unorm;
    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench_out"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let out_view = out_tex.create_view(&Default::default());
    let catalog = load_catalog();
    let mut bus = SignalBus::new(&catalog);
    bus.study_idx = 2; // Harmonic Bloom (3x Gray-Scott + Chladni Arc study!)
    bus.sediment_mode = 1;
    let mut engine = RenderEngine::new(&device, format, w, h, 4);
    let mut audio = AudioEngine::new();
    audio.set_source(audio::AudioSourceKind::BeatSynth);

    let frames = 240u32;
    let start = Instant::now();
    for f in 0..frames {
        let af = audio.sample(1.0 / 60.0, 1.2, 1.0);
        let sig = bus.evaluate(af, f as f32 / 60.0);
        let mut enc = device.create_command_encoder(&Default::default());
        engine.encode_frame(&queue, &mut enc, &out_view, &mut bus, &sig, &af, f as f32 / 60.0, [0.5, 0.5, 0.0]);
        queue.submit(std::iter::once(enc.finish()));
    }
    device.poll(wgpu::Maintain::Wait);
    let secs = start.elapsed().as_secs_f64();
    println!("Dithr Native Arc Benchmark ({:?} · {})", info.backend, info.name);
    println!("1920x1080 @ 4px Crisp Grid (Harmonic Bloom 3x + Sediment + Signal Dither):");
    println!("{} frames in {:.2} ms  |  {:.3} ms/frame  |  {:.1} FPS", frames, secs * 1000.0, (secs * 1000.0) / frames as f64, frames as f64 / secs);
}

fn run_bench_ultra() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    })).expect("find GPU adapter");
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None)).expect("device");

    let (w, h) = (3840u32, 2160u32); // True 4K UHD!
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench_4k"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let out_view = out_tex.create_view(&Default::default());
    let catalog = load_catalog();
    let mut bus = SignalBus::new(&catalog);
    bus.pixel_scale = 2; // 1920x1080 real 3D raymarch compute cells -> 4K crisp output!
    let mut engine = RenderEngine::new(&device, format, w, h, 2);
    let mut audio = AudioEngine::new();
    audio.set_source(audio::AudioSourceKind::BeatSynth);

    println!("Dithr Native ULTRA 4K Benchmark ({:?} · {})", info.backend, info.name);
    for (sid, label) in [(160u32, "Menger Cathedral"), (161, "Gargantua Lens"), (162, "Volumetric Alps"), (163, "Mandelbulb Spire")] {
        bus.study_idx = studies::STUDIES.iter().position(|s| s.shader_id == sid).unwrap_or(0);
        bus.needs_reset = true;
        let frames = 60u32;
        let start = Instant::now();
        for f in 0..frames {
            let af = audio.sample(1.0 / 60.0, 1.2, 1.0);
            let sig = bus.evaluate(af, f as f32 / 60.0);
            let mut enc = device.create_command_encoder(&Default::default());
            engine.encode_frame(&queue, &mut enc, &out_view, &mut bus, &sig, &af, f as f32 / 60.0, [0.5, 0.5, 0.0]);
            queue.submit(std::iter::once(enc.finish()));
        }
        device.poll(wgpu::Maintain::Wait);
        let secs = start.elapsed().as_secs_f64();
        println!(
            "  3840x2160 @ 2px ({:<17}): {} frames in {:6.2} ms | {:5.2} ms/f | {:6.1} FPS",
            label, frames, secs * 1000.0, (secs * 1000.0) / frames as f64, frames as f64 / secs
        );
    }
}

fn run_analyze(path: &str, lyrics_query: Option<&str>) {
    let mut player = MusicPlayer::new();
    match player.load_file(path, false) {
        Ok(()) => {
            if let Some(q) = lyrics_query {
                match player.fetch_lyrics(q) {
                    Ok(msg) => println!("Lyrics: {msg}"),
                    Err(e) => eprintln!("Lyrics lookup warning: {e}"),
                }
            }
            let m = &player.song_map;
            let mood = m.song_mood();
            println!(
                "Analyzed: {} ({:.1}s) · {:.2} BPM · {:.3}s/bar · [{}]",
                player.track_name, m.duration_sec, m.bpm, m.bar_sec, m.lyrics_source
            );
            println!("Mood: {}", mood.summary());
            let catalog = load_catalog();
            let bus = SignalBus::new(&catalog);
            if let Some((v_idx, c_idx)) = bus.taste.match_palette_suite(&mood, &catalog, &bus.palette_metrics) {
                println!(
                    "Matched Palette Suite (Taste-Filtered): Verse={} ({}) → Chorus={} ({})",
                    catalog[v_idx].name, catalog[v_idx].collection,
                    catalog[c_idx].name, catalog[c_idx].collection
                );
            }
            println!("Detected {} downbeat-snapped sections:", m.section_starts.len());
            for (i, &t) in m.section_starts.iter().enumerate() {
                let (s0, s1) = m.section_bounds(i);
                let bars = ((s1 - s0) / m.bar_sec.max(0.1)).round();
                let s = m.sample_at(t + 1.0, i as u32);
                println!(
                    "  §{:02} {:<11} @ {:>2}:{:05.2} ({:6.2}s)  {:>2.0} bars ({:4.1}s)  tension={:.2}",
                    i + 1,
                    m.section_label(i),
                    (t as u32) / 60,
                    t % 60.0,
                    t,
                    bars,
                    s1 - s0,
                    s.tension
                );
            }
        }
        Err(e) => eprintln!("Analyze failed: {e}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--bench-ultra") {
        run_bench_ultra();
        return;
    }
    if args.iter().any(|a| a == "--bench") {
        run_bench();
        return;
    }
    if let Some(idx) = args.iter().position(|a| a == "--analyze") {
        let path = args.get(idx + 1).map(|s| s.as_str()).unwrap_or("native/.local/track.wav");
        let lyr_q = args
            .iter()
            .position(|a| a == "--lyrics")
            .and_then(|i| args.get(i + 1))
            .map(|s| s.as_str());
        run_analyze(path, lyr_q);
        return;
    }
    if let Some(idx) = args.iter().position(|a| a == "--render") {
        let track = args.get(idx + 1).map(|s| s.as_str()).unwrap_or("native/.local/track.wav");
        let out_file = args.get(idx + 2).map(|s| s.as_str()).unwrap_or("native/.local/render.mp4");
        let is_4k = args.iter().any(|a| a == "--4k");
        let is_square = args.iter().any(|a| a == "--square");
        let is_vertical = args.iter().any(|a| a == "--vertical");
        let is_alpha = args.iter().any(|a| a == "--alpha");
        let auto_choreo = args.iter().any(|a| a == "--choreo");
        let burn_lyrics = args.iter().any(|a| a == "--lyrics");
        let (w, h, ps) = if is_4k {
            (3840, 2160, 2)
        } else if is_square {
            (1080, 1080, 4)
        } else if is_vertical {
            (1080, 1920, 4)
        } else {
            (1920, 1080, 4)
        };
        let max_secs = args
            .iter()
            .position(|a| a == "--max-secs")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<f32>().ok());
        let force_sid = args
            .iter()
            .position(|a| a == "--study")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<u32>().ok());
        let mask_mode = args
            .iter()
            .position(|a| a == "--mask")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<u32>().ok())
            .or(if is_alpha { Some(0) } else { None });
        let opts = exporter::ExportOptions {
            width: w,
            height: h,
            fps: 60,
            pixel_scale: ps,
            max_secs,
            force_study_shader_id: force_sid,
            player_mask_mode: mask_mode,
            player_reactivity: 1.15,
            transparent_alpha: is_alpha,
            locked_palette: None,
            auto_choreo,
            burn_lyrics,
        };
        match exporter::export_video(track, out_file, &opts) {
            Ok(msg) => println!("{msg}"),
            Err(e) => {
                eprintln!("Export failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let force_player = args.iter().any(|a| a == "--player");
    let force_live = args.iter().any(|a| a == "--live");
    let event_loop = EventLoop::new().expect("create event loop");
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut launcher = Launcher {
        app: None,
        next_frame_at: Instant::now(),
        window_occluded: false,
        force_player,
        force_live,
    };
    event_loop.run_app(&mut launcher).expect("run event loop");
}
