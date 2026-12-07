use crate::audio::{AudioEngine, AudioSourceKind};
use crate::palette::{forge_signal_palette, hex_to_srgb, PalettePreset, SignalGrammar};
use crate::sampler::{MusicPlayer, TrackMode};
use crate::signal_bus::{SignalBus, SubmoduleRating, DITHER_NAMES, SEDIMENT_NAMES};
use crate::studies::{study_info, StudySeries, STUDIES, STUDY_COUNT, SUBMODULES, SUBMODULE_COUNT};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellMode {
    Studio,
    Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelView {
    Music,
    Studies,
    Modules,
    Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleFilter {
    All,
    Favorites,
    Active,
    Culled,
}

pub struct UiState {
    pub visible: bool,
    pub shell_mode: ShellMode,
    pub show_diagnostics: bool,
    pub player_controls_open: bool,
    pub player_mask_mode: u32,
    pub trigger_mask_burst: bool,
    pub playlist: Vec<String>,
    pub playlist_idx: Option<usize>,
    pub playlist_open: bool,
    pub view: PanelView,
    pub series_filter: Option<StudySeries>,
    pub module_filter: ModuleFilter,
    pub palette_search: String,
    pub selected_palette_idx: usize,
    pub sort_palettes_by_taste: bool,
    pub duel_active: bool,
    pub duel_a: usize,
    pub duel_b: usize,
    pub duel_preview_b: bool,
    pub fps: f64,
    pub cpu_ms: f64,
    pub adapter_label: String,
    pub vsync: bool,
    pub toggle_vsync_requested: bool,
    pub toggle_fullscreen_requested: bool,
    pub start_window_drag: bool,
    pub start_resize_drag: Option<u8>,
    pub player_blob_h: f32,
    pub quit_requested: bool,
    pub custom_track_input: String,
    pub lyrics_query_input: String,
    pub last_theme_accent: Option<egui::Color32>,
    pub pending_track_pick: Arc<Mutex<Option<String>>>,
    pub open_track_picker_requested: bool,
    pub export_status_banner: String,
    pub live_audio_mode: bool,
    pub live_audio_toggle_requested: bool,
    pub live_app_name: String,
    pub live_artist: String,
    pub live_title: String,
    pub live_track_title: String,
    pub live_is_playing: bool,
    pub live_volume: f32,
    pub live_lyrics: Vec<crate::lyrics::LyricLine>,
    pub live_pos_sec: f32,
    pub live_dur_sec: f32,
    pub pending_live_cmd: Option<crate::live_audio::LiveTransportCommand>,
    pub auto_hide_dock_live: bool,
    pub dock_alpha: f32,
    pub auto_shape_choreo: bool,
    pub show_lyrics: bool,
    pub always_on_top: bool,
}

impl UiState {
    pub fn new(adapter_label: String) -> Self {
        Self {
            visible: true,
            shell_mode: ShellMode::Studio,
            show_diagnostics: false,
            player_controls_open: false,
            player_mask_mode: 0,
            trigger_mask_burst: false,
            playlist: Vec::new(),
            playlist_idx: None,
            playlist_open: false,
            view: PanelView::Music,
            series_filter: None,
            module_filter: ModuleFilter::All,
            palette_search: String::new(),
            selected_palette_idx: 0,
            sort_palettes_by_taste: true,
            duel_active: false,
            duel_a: 0,
            duel_b: 1,
            duel_preview_b: false,
            fps: 0.0,
            cpu_ms: 0.0,
            adapter_label,
            vsync: true,
            toggle_vsync_requested: false,
            toggle_fullscreen_requested: false,
            start_window_drag: false,
            start_resize_drag: None,
            player_blob_h: 552.0,
            quit_requested: false,
            custom_track_input: String::new(),
            lyrics_query_input: String::new(),
            last_theme_accent: None,
            pending_track_pick: Arc::new(Mutex::new(None)),
            open_track_picker_requested: false,
            export_status_banner: String::new(),
            live_audio_mode: false,
            live_audio_toggle_requested: false,
            live_app_name: String::new(),
            live_artist: String::new(),
            live_title: String::new(),
            live_track_title: String::new(),
            live_is_playing: false,
            live_volume: 0.8,
            live_lyrics: Vec::new(),
            live_pos_sec: 0.0,
            live_dur_sec: 0.0,
            pending_live_cmd: None,
            auto_hide_dock_live: true,
            dock_alpha: 1.0,
            auto_shape_choreo: true,
            show_lyrics: true,
            always_on_top: false,
        }
    }

    pub fn toggle_shell_mode(&mut self) {
        self.shell_mode = match self.shell_mode {
            ShellMode::Studio => ShellMode::Player,
            ShellMode::Player => ShellMode::Studio,
        };
        self.visible = true;
    }

    pub fn add_and_select_track(&mut self, path: &str) {
        if let Some(pos) = self.playlist.iter().position(|p| p == path) {
            self.playlist_idx = Some(pos);
        } else {
            self.playlist.push(path.to_string());
            self.playlist_idx = Some(self.playlist.len() - 1);
        }
    }

    pub fn open_audio_file_picker(&mut self) {
        self.open_track_picker_requested = true;
    }

    pub fn deal_duel_pair(&mut self, bus: &mut SignalBus, catalog: &[PalettePreset]) {
        let ranked = bus.taste.ranked_indices(catalog, &bus.palette_metrics, true);
        if ranked.len() < 2 {
            self.duel_active = false;
            return;
        }
        let top_pool = (ranked.len() * 45 / 100).clamp(2, ranked.len());
        let explore_pool = (ranked.len() * 85 / 100).clamp(2, ranked.len());
        bus.seed = bus.seed.wrapping_add(2654435761);
        let a = ranked[(bus.seed as usize) % top_pool];
        bus.seed = bus.seed.wrapping_add(1597334677);
        let mut b = ranked[(bus.seed as usize) % explore_pool];
        if b == a {
            b = ranked[(ranked.iter().position(|&x| x == a).unwrap_or(0) + 1) % ranked.len()];
        }
        self.duel_a = a;
        self.duel_b = b;
        self.duel_preview_b = false;
        self.apply_duel_preview(bus, catalog, false);
    }

    pub fn apply_duel_preview(&mut self, bus: &mut SignalBus, catalog: &[PalettePreset], show_b: bool) {
        self.duel_preview_b = show_b;
        let idx = if show_b { self.duel_b } else { self.duel_a };
        if let Some(p) = catalog.get(idx) {
            self.selected_palette_idx = idx;
            bus.palette_colors = p.colors.clone();
            bus.morph_target = p.colors.clone();
            bus.snap_palette_once = true;
        }
    }

    pub fn resolve_duel_pick(&mut self, bus: &mut SignalBus, catalog: &[PalettePreset], pick_b: bool) {
        if self.duel_a >= catalog.len() || self.duel_b >= catalog.len() {
            return;
        }
        let (win, lose) = if pick_b { (self.duel_b, self.duel_a) } else { (self.duel_a, self.duel_b) };
        let wm = bus.palette_metrics[win];
        let lm = bus.palette_metrics[lose];
        bus.taste.record_duel(&catalog[win].id, &catalog[lose].id, &wm, &lm);
        bus.status_toast = format!(
            "Duel #{}: {} beat {} · {}",
            bus.taste.comparisons,
            catalog[win].name,
            catalog[lose].name,
            bus.taste.describe_rubric()
        );
        self.deal_duel_pair(bus, catalog);
    }

    pub fn resolve_duel_both(&mut self, bus: &mut SignalBus, catalog: &[PalettePreset], star: bool) {
        for idx in [self.duel_a, self.duel_b] {
            if idx < catalog.len() {
                let m = bus.palette_metrics[idx];
                if star {
                    if !bus.taste.is_starred(&catalog[idx].id) {
                        bus.taste.toggle_star(&catalog[idx].id, &m);
                    }
                } else if !bus.taste.is_culled(&catalog[idx].id) {
                    bus.taste.toggle_cull(&catalog[idx].id, &m);
                }
            }
        }
        bus.status_toast = if star {
            format!("Starred both · {}", bus.taste.describe_rubric())
        } else {
            format!("Culled both · {}", bus.taste.describe_rubric())
        };
        self.deal_duel_pair(bus, catalog);
    }
}

fn color32_from_hex(hex: &str) -> egui::Color32 {
    let rgb = hex_to_srgb(hex);
    egui::Color32::from_rgb(
        (rgb[0] * 255.0) as u8,
        (rgb[1] * 255.0) as u8,
        (rgb[2] * 255.0) as u8,
    )
}

fn active_accent(colors: &[String]) -> egui::Color32 {
    let hex = colors.last().map(|s| s.as_str()).unwrap_or("#ff5a36");
    let c = color32_from_hex(hex);
    let luma = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if luma < 85.0 {
        egui::Color32::from_rgb(230, 234, 240)
    } else {
        c
    }
}

fn apply_dithr_theme(ctx: &egui::Context, accent: egui::Color32) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(7.0, 7.0);
    style.spacing.button_padding = egui::vec2(9.0, 5.0);
    style.spacing.slider_width = 175.0;
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = egui::Color32::from_rgba_unmultiplied(18, 19, 22, 244);
    style.visuals.window_fill = egui::Color32::from_rgb(22, 23, 27);
    style.visuals.extreme_bg_color = egui::Color32::from_rgb(13, 14, 16);
    style.visuals.faint_bg_color = egui::Color32::from_rgb(27, 29, 34);
    style.visuals.selection.bg_fill = accent.linear_multiply(0.32);
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, accent);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 33, 39);
    style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(28, 30, 35);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 51, 60));
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(42, 45, 53);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
    style.visuals.widgets.active.bg_fill = accent.linear_multiply(0.45);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(5);
    ctx.set_style(style);
}

fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(24, 26, 30))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 45, 53)))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(egui::Margin::same(10))
        .show(ui, add_contents);
}

fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(10.5)
            .strong()
            .color(egui::Color32::from_gray(145)),
    );
}

fn draw_palette_rail(ui: &mut egui::Ui, colors: &[String], width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width.max(30.0), height), egui::Sense::hover());
    let n = colors.len().max(1) as f32;
    let step = rect.width() / n;
    for (i, hex) in colors.iter().enumerate() {
        let r = egui::Rect::from_min_max(
            egui::pos2(rect.left() + i as f32 * step, rect.top()),
            egui::pos2(rect.left() + (i as f32 + 1.0) * step, rect.bottom()),
        );
        ui.painter().rect_filled(r, 0.0, color32_from_hex(hex));
    }
    ui.painter().rect_stroke(
        rect,
        2.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 59, 68)),
        egui::StrokeKind::Inside,
    );
}

fn draw_spectrum_strip(ui: &mut egui::Ui, spec: &[f32; 64], accent: egui::Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 28.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(13, 14, 17));
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(38, 41, 48)), egui::StrokeKind::Inside);
    let bars = 32usize;
    let pad = 3.0;
    let inner_w = (rect.width() - pad * 2.0).max(1.0);
    let bw = inner_w / bars as f32;
    for i in 0..bars {
        let v = ((spec[i * 2] + spec[i * 2 + 1]) * 0.5).clamp(0.0, 1.0);
        let h = (v * (rect.height() - 6.0)).max(2.0);
        let x0 = rect.left() + pad + i as f32 * bw + 0.8;
        let x1 = (x0 + bw - 1.6).max(x0 + 1.0);
        let bar_rect = egui::Rect::from_min_max(
            egui::pos2(x0, rect.bottom() - 3.0 - h),
            egui::pos2(x1, rect.bottom() - 3.0),
        );
        let col = if v > 0.72 { accent } else { egui::Color32::from_rgb(130, 138, 152) };
        painter.rect_filled(bar_rect, 1.0, col);
    }
}

fn draw_stem_meters(ui: &mut egui::Ui, stems: [f32; 4], accent: egui::Color32) {
    let labels = ["KICK", "SNARE", "VOCAL", "HAT"];
    ui.columns(4, |cols| {
        for i in 0..4 {
            let v = stems[i].clamp(0.0, 1.0);
            cols[i].vertical(|ui| {
                ui.label(
                    egui::RichText::new(labels[i])
                        .size(8.5)
                        .monospace()
                        .color(if v > 0.25 { egui::Color32::WHITE } else { egui::Color32::from_gray(125) }),
                );
                let w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 5.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 1.5, egui::Color32::from_rgb(14, 15, 18));
                let fw = (rect.width() * v).max(0.0);
                if fw > 0.5 {
                    let col = if v > 0.25 { accent } else { egui::Color32::from_rgb(110, 116, 128) };
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(rect.min, egui::vec2(fw, rect.height())),
                        1.5,
                        col,
                    );
                }
            });
        }
    });
}

fn draw_arc_bar(ui: &mut egui::Ui, label: &str, detail: &str, value: f32, accent: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(10.0).color(egui::Color32::from_gray(155)));
        let detail_w = if detail.is_empty() { 0.0 } else { 58.0 };
        let w = (ui.available_width() - detail_w).max(40.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 8.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 2.0, egui::Color32::from_rgb(14, 15, 18));
        ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(38, 41, 48)),
            egui::StrokeKind::Inside,
        );
        let fill_w = (rect.width() * value.clamp(0.0, 1.0)).max(0.0);
        if fill_w > 0.5 {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height())),
                2.0,
                accent,
            );
        }
        if !detail.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(detail).size(9.5).monospace().color(egui::Color32::from_gray(175)));
            });
        }
    });
}

/// Proportional section-blocks timeline: each detected song section is sized by its real duration
/// and fills left-to-right from 0% -> 100% as the playhead advances through it.
fn draw_section_blocks_bar(
    ui: &mut egui::Ui,
    player: &mut MusicPlayer,
    pos: f32,
    total: f32,
    active_sec: usize,
    accent: egui::Color32,
) {
    let n_sec = player.song_map.section_starts.len();
    if n_sec == 0 || total <= 1.0 {
        return;
    }
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 24.0), egui::Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(13, 14, 17));
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 43, 52)),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(2.0);
    let gap = 2.0;
    let mut hovered_tip: Option<String> = None;
    let hover_pos = resp.hover_pos();

    for i in 0..n_sec {
        let (s0, s1) = player.song_map.section_bounds(i);
        let dur = (s1 - s0).max(0.1);
        let avg_e = player.song_map.section_avg_tension(i);
        let f0 = (s0 / total).clamp(0.0, 1.0);
        let f1 = (s1 / total).clamp(f0, 1.0);
        let x0 = inner.left() + f0 * inner.width() + if i > 0 { gap * 0.5 } else { 0.0 };
        let x1 = (inner.left() + f1 * inner.width() - if i + 1 < n_sec { gap * 0.5 } else { 0.0 }).max(x0 + 3.0);
        let blk = egui::Rect::from_min_max(egui::pos2(x0, inner.top()), egui::pos2(x1, inner.bottom()));

        let sec_lbl = player.song_map.section_label(i);
        if let Some(hp) = hover_pos {
            if blk.contains(hp) {
                let bars = ((s1 - s0) / player.song_map.bar_sec.max(0.1)).round().max(1.0);
                hovered_tip = Some(format!(
                    "§{} {} · {}–{} ({:.0} bars) · energy {:.0}% · click to jump",
                    i + 1,
                    sec_lbl,
                    fmt_time(s0),
                    fmt_time(s1),
                    bars,
                    avg_e * 100.0
                ));
            }
        }

        // Base block tinted subtly by that section's average musical energy
        let base_luma = (24.0 + avg_e * 28.0) as u8;
        painter.rect_filled(blk, 2.5, egui::Color32::from_rgb(base_luma, base_luma + 2, base_luma + 6));

        if i < active_sec {
            // Completed section: filled muted accent
            painter.rect_filled(blk, 2.5, accent.linear_multiply(0.36));
        } else if i == active_sec {
            // Active section: fills progressively 0% -> 100% left-to-right!
            let frac = ((pos - s0) / dur).clamp(0.0, 1.0);
            let fill_rect = egui::Rect::from_min_max(
                blk.min,
                egui::pos2(blk.left() + blk.width() * frac, blk.bottom()),
            );
            painter.rect_filled(fill_rect, 2.0, accent.linear_multiply(0.85));
            painter.rect_stroke(
                blk,
                2.5,
                egui::Stroke::new(1.2_f32, egui::Color32::WHITE),
                egui::StrokeKind::Inside,
            );
            // Live leading edge
            let lx = blk.left() + blk.width() * frac;
            painter.line_segment(
                [egui::pos2(lx, blk.top()), egui::pos2(lx, blk.bottom())],
                egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
            );
        } else {
            painter.rect_stroke(
                blk,
                2.5,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(52, 56, 66)),
                egui::StrokeKind::Inside,
            );
        }

        if blk.width() >= 18.0 {
            let txt_col = if i == active_sec {
                egui::Color32::WHITE
            } else {
                egui::Color32::from_gray(185)
            };
            painter.text(
                blk.center(),
                egui::Align2::CENTER_CENTER,
                format!("§{}", i + 1),
                egui::FontId::monospace(9.0),
                txt_col,
            );
        }
    }

    if let Some(tip) = hovered_tip {
        resp.clone().on_hover_text(tip);
    }

    if resp.clicked() || resp.dragged() {
        if let Some(ptr) = resp.interact_pointer_pos() {
            let frac = ((ptr.x - inner.left()) / inner.width().max(1.0)).clamp(0.0, 1.0);
            player.seek_seconds(frac * total);
        }
    }
}

fn draw_song_arc_timeline(
    ui: &mut egui::Ui,
    player: &mut MusicPlayer,
    pos: f32,
    total: f32,
    accent: egui::Color32,
) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 46.0), egui::Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(13, 14, 17));
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 43, 52)),
        egui::StrokeKind::Inside,
    );

    let pad = 3.0;
    let inner = rect.shrink(pad);
    let curve = &player.song_map.tension_curve;
    if !curve.is_empty() && inner.width() > 4.0 {
        let cols = (inner.width() as usize).clamp(16, 120);
        let bw = inner.width() / cols as f32;
        let play_frac = (pos / total.max(0.01)).clamp(0.0, 1.0);
        for i in 0..cols {
            let f0 = i as f32 / cols as f32;
            let idx = ((f0 * curve.len() as f32) as usize).min(curve.len() - 1);
            let v = curve[idx].clamp(0.0, 1.0);
            let h = (v * (inner.height() - 2.0)).max(2.0);
            let x0 = inner.left() + i as f32 * bw;
            let x1 = (x0 + bw - 0.6).max(x0 + 1.0);
            let bar = egui::Rect::from_min_max(
                egui::pos2(x0, inner.bottom() - h),
                egui::pos2(x1, inner.bottom()),
            );
            let col = if f0 <= play_frac {
                accent.linear_multiply(0.85)
            } else {
                egui::Color32::from_rgb(76, 82, 94)
            };
            painter.rect_filled(bar, 0.5, col);
        }

        // Section boundary vertical markers (§1, §2, ...)
        for (si, &sec_t) in player.song_map.section_starts.iter().enumerate() {
            if si == 0 {
                continue;
            }
            let frac = (sec_t / total.max(0.01)).clamp(0.0, 1.0);
            let x = inner.left() + frac * inner.width();
            painter.line_segment(
                [egui::pos2(x, inner.top()), egui::pos2(x, inner.bottom())],
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(245, 246, 250)),
            );
            painter.text(
                egui::pos2(x + 2.0, inner.top() + 1.0),
                egui::Align2::LEFT_TOP,
                format!("§{}", si + 1),
                egui::FontId::monospace(8.5),
                egui::Color32::from_rgb(235, 238, 245),
            );
        }

        // Playhead line
        let px = inner.left() + play_frac * inner.width();
        painter.line_segment(
            [egui::pos2(px, rect.top() + 1.0), egui::pos2(px, rect.bottom() - 1.0)],
            egui::Stroke::new(2.0_f32, egui::Color32::WHITE),
        );
    }

    if resp.clicked() || resp.dragged() {
        if let Some(ptr) = resp.interact_pointer_pos() {
            let frac = ((ptr.x - inner.left()) / inner.width().max(1.0)).clamp(0.0, 1.0);
            player.seek_seconds(frac * total);
        }
    }
}

fn draw_dithr_glyph(ui: &mut egui::Ui, colors: &[String]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    let cell = 5.0;
    let gap = 1.5;
    for gy in 0..3 {
        for gx in 0..3 {
            let idx = (gy * 3 + gx) % colors.len().max(1);
            let r = egui::Rect::from_min_size(
                egui::pos2(rect.left() + gx as f32 * (cell + gap), rect.top() + gy as f32 * (cell + gap)),
                egui::vec2(cell, cell),
            );
            ui.painter().rect_filled(r, 1.0, color32_from_hex(&colors[idx]));
        }
    }
}

fn pill_button(ui: &mut egui::Ui, active: bool, text: &str, accent: egui::Color32) -> egui::Response {
    let fill = if active { accent.linear_multiply(0.28) } else { egui::Color32::from_rgb(30, 32, 38) };
    let stroke = if active { accent } else { egui::Color32::from_rgb(48, 51, 60) };
    let txt_col = if active { egui::Color32::WHITE } else { egui::Color32::from_gray(190) };
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(11.5).color(txt_col))
            .fill(fill)
            .stroke(egui::Stroke::new(1.0_f32, stroke)),
    )
}

fn fmt_time(sec: f32) -> String {
    let s = sec.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn draw_studio(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    bus: &mut SignalBus,
    audio: &mut AudioEngine,
    player: &mut MusicPlayer,
    catalog: &[PalettePreset],
) {
    if !player.track_path.is_empty() && !ui_state.playlist.iter().any(|p| p == &player.track_path) {
        ui_state.add_and_select_track(&player.track_path);
    }

    // Check if the async macOS Finder file picker returned a chosen audio track
    let picked = ui_state
        .pending_track_pick
        .lock()
        .ok()
        .and_then(|mut g| g.take());
    if let Some(path) = picked {
        ui_state.custom_track_input = path.clone();
        match player.load_file(&path, true) {
            Ok(()) => {
                ui_state.add_and_select_track(&path);
                bus.last_mood_signature.clear();
                bus.status_toast = player.status.clone();
            }
            Err(e) => bus.status_toast = format!("Load error: {e}"),
        }
    }

    let accent = active_accent(&bus.palette_colors);
    if ui_state.last_theme_accent != Some(accent) {
        apply_dithr_theme(ctx, accent);
        ui_state.last_theme_accent = Some(accent);
    }
    if !ui_state.visible {
        return;
    }

    if ui_state.shell_mode == ShellMode::Player {
        draw_winamp_player(ctx, ui_state, bus, player, catalog, accent);
        return;
    }

    egui::SidePanel::right("dithr_panel")
        .resizable(true)
        .default_width(356.0)
        .min_width(328.0)
        .max_width(440.0)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                draw_dithr_glyph(ui, &bus.palette_colors);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("DITHR").size(14.5).strong().color(egui::Color32::WHITE));
                    ui.label(
                        egui::RichText::new(format!("{:.0} FPS · {:.2}ms · {}", ui_state.fps, ui_state.cpu_ms, ui_state.adapter_label))
                            .size(10.0)
                            .monospace()
                            .color(egui::Color32::from_gray(140)),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Tab").on_hover_text("Hide rail").clicked() {
                        ui_state.visible = false;
                    }
                    if pill_button(ui, false, "Player", accent).on_hover_text("Switch to floating organic Winamp Player (P)").clicked() {
                        ui_state.shell_mode = ShellMode::Player;
                    }
                    if ui.small_button("FS").on_hover_text("Fullscreen (F)").clicked() {
                        ui_state.toggle_fullscreen_requested = true;
                    }
                    if pill_button(ui, !ui_state.vsync, if ui_state.vsync { "VSync" } else { "Max" }, accent).clicked() {
                        ui_state.toggle_vsync_requested = true;
                    }
                });
            });

            ui.add_space(4.0);

            // Active Study + Musical Arc Telemetry Card
            let cur_study = study_info(bus.study_idx);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("{:02}/{}", bus.study_idx + 1, STUDY_COUNT)).size(11.0).monospace().color(accent));
                            ui.label(egui::RichText::new(cur_study.name).size(14.0).strong().color(egui::Color32::WHITE));
                        });
                        ui.label(egui::RichText::new(format!("{} · {}", cur_study.series.label(), cur_study.subtitle)).size(10.5).color(egui::Color32::from_gray(150)));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("›").on_hover_text("Next study (→)").clicked() {
                            bus.solo_submodule = None;
                            bus.switch_study(bus.study_idx + 1);
                        }
                        if ui.button("‹").on_hover_text("Previous study (←)").clicked() {
                            bus.solo_submodule = None;
                            bus.switch_study(bus.study_idx + STUDY_COUNT - 1);
                        }
                    });
                });
                if let Some(mid) = bus.solo_submodule {
                    let m_idx = (mid as usize).min(SUBMODULE_COUNT - 1);
                    let m = SUBMODULES[m_idx];
                    let rating = bus.submodule_ratings[m_idx];
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(accent.linear_multiply(0.18))
                        .stroke(egui::Stroke::new(1.0_f32, accent))
                        .corner_radius(egui::CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("SOLO {} · {}", m.code, m.name))
                                        .size(11.5)
                                        .strong()
                                        .color(egui::Color32::WHITE),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Exit").on_hover_text("Exit solo isolation (Esc)").clicked() {
                                        bus.solo_submodule = None;
                                        bus.needs_reset = true;
                                    }
                                    if ui.small_button("›").on_hover_text("Next submodule (→)").clicked() {
                                        bus.solo_submodule = Some(((m_idx + 1) % SUBMODULE_COUNT) as u32);
                                        bus.needs_reset = true;
                                    }
                                    if ui.small_button("‹").on_hover_text("Previous submodule (←)").clicked() {
                                        bus.solo_submodule = Some(((m_idx + SUBMODULE_COUNT - 1) % SUBMODULE_COUNT) as u32);
                                        bus.needs_reset = true;
                                    }
                                });
                            });
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(format!("{} · {}", m.tier.label(), m.note)).size(9.5).color(egui::Color32::from_gray(200)));
                            });
                            ui.horizontal(|ui| {
                                if pill_button(ui, rating == SubmoduleRating::Favorite, "★ Favorite", accent).clicked() {
                                    bus.submodule_ratings[m_idx] = if rating == SubmoduleRating::Favorite {
                                        SubmoduleRating::Neutral
                                    } else {
                                        SubmoduleRating::Favorite
                                    };
                                }
                                if pill_button(ui, rating == SubmoduleRating::Culled, "✕ Cull", egui::Color32::from_rgb(220, 90, 90)).clicked() {
                                    bus.submodule_ratings[m_idx] = if rating == SubmoduleRating::Culled {
                                        SubmoduleRating::Neutral
                                    } else {
                                        SubmoduleRating::Culled
                                    };
                                }
                            });
                        });
                }
                ui.add_space(4.0);
                draw_spectrum_strip(ui, &bus.last_audio.spectrum, accent);
                ui.add_space(3.0);
                draw_stem_meters(ui, bus.last_audio.stems, accent);
                ui.add_space(4.0);
                let af = bus.last_audio;
                let (pos, total) = player.progress();
                let n_sec = player.song_map.section_starts.len();
                let active_sec = (af.section_id as usize).min(n_sec.saturating_sub(1));
                ui.horizontal(|ui| {
                    let header = if player.song_map.is_ready() && player.mode() == TrackMode::AudioFile {
                        let (s0, s1) = player.song_map.section_bounds(active_sec);
                        let bars = ((s1 - s0) / player.song_map.bar_sec.max(0.1)).round().max(1.0);
                        let sec_lbl = player.song_map.section_label(active_sec);
                        let name = if sec_lbl.is_empty() || sec_lbl.starts_with("Section ") {
                            af.phase.label()
                        } else {
                            sec_lbl
                        };
                        format!(
                            "§{}/{} · {} · {:.0}b · {:.0} BPM",
                            active_sec + 1,
                            n_sec,
                            name,
                            bars,
                            player.song_map.bpm
                        )
                    } else {
                        format!("{} · §{}", af.phase.label(), af.section_id + 1)
                    };
                    ui.label(egui::RichText::new(header).size(11.0).monospace().strong().color(accent));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("↻ Section (C)").on_hover_text("Trigger clean section transition").clicked() {
                            audio.song_form.manual_reset();
                            bus.on_section_transition();
                        }
                        let playing = if ui_state.live_audio_mode {
                            ui_state.live_is_playing
                        } else {
                            player.is_playing()
                        };
                        let play_lbl = if ui_state.live_audio_mode {
                            if playing { "⏸ Pause" } else { "▶ Play" }
                        } else if playing {
                            "⏹ Stop"
                        } else {
                            "▶ Play"
                        };
                        if pill_button(ui, playing, play_lbl, accent).clicked() {
                            if ui_state.live_audio_mode {
                                ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PlayPause);
                            } else {
                                player.set_playing(!playing);
                            }
                        }
                    });
                });
                if player.song_map.is_ready() && player.mode() == TrackMode::AudioFile && total > 1.0 {
                    ui.add_space(3.0);
                    draw_section_blocks_bar(ui, player, pos, total, active_sec, accent);
                }
                ui.add_space(3.0);
                let fill_detail = if player.song_map.is_ready() && player.mode() == TrackMode::AudioFile {
                    let (s0, s1) = player.song_map.section_bounds(active_sec);
                    let elapsed = (pos - s0).clamp(0.0, (s1 - s0).max(0.1));
                    format!("{:.0}s/{:.0}s", elapsed, (s1 - s0).max(1.0))
                } else {
                    format!("{:.0}%", af.section_age * 100.0)
                };
                draw_arc_bar(ui, "Section Fill", &fill_detail, af.section_age, egui::Color32::from_rgb(230, 235, 244));
                draw_arc_bar(ui, "Song Tension", &format!("{:.0}%", af.tension * 100.0), af.tension, accent);
            });

            ui.add_space(4.0);

            // 4 Calm Views: Music | Studies | Modules | Color
            ui.columns(4, |cols| {
                for (i, (v, lbl)) in [
                    (PanelView::Music, "Music"),
                    (PanelView::Studies, "Studies"),
                    (PanelView::Modules, "Modules"),
                    (PanelView::Color, "Color"),
                ].iter().enumerate() {
                    let active = ui_state.view == *v;
                    if cols[i].add_sized(
                        [cols[i].available_width(), 26.0],
                        egui::Button::new(egui::RichText::new(*lbl).size(11.0).strong().color(if active { egui::Color32::WHITE } else { egui::Color32::from_gray(165) }))
                            .fill(if active { accent.linear_multiply(0.28) } else { egui::Color32::from_rgb(24, 26, 30) })
                            .stroke(egui::Stroke::new(1.0_f32, if active { accent } else { egui::Color32::from_rgb(42, 45, 53) })),
                    ).clicked() {
                        ui_state.view = *v;
                    }
                }
            });

            ui.add_space(4.0);

            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                match ui_state.view {
                    PanelView::Music => draw_music_view(ui, ui_state, bus, audio, player, accent),
                    PanelView::Studies => draw_studies_view(ui, ui_state, bus, accent),
                    PanelView::Modules => draw_modules_view(ui, ui_state, bus, accent),
                    PanelView::Color => draw_color_view(ui, ui_state, bus, player, catalog),
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(&bus.status_toast).size(10.5).color(egui::Color32::from_gray(135)));
            });
        });
}

fn draw_music_view(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    bus: &mut SignalBus,
    audio: &mut AudioEngine,
    player: &mut MusicPlayer,
    accent: egui::Color32,
) {
    card(ui, |ui| {
        section_label(ui, "Audio Source");
        let mode = player.mode();
        let playing = if ui_state.live_audio_mode {
            ui_state.live_is_playing
        } else {
            player.is_playing()
        };
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, playing, if playing { "⏸ Pause" } else { "▶ Play" }, accent).clicked() {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PlayPause);
                } else {
                    player.set_playing(!playing);
                }
            }
            if pill_button(ui, ui_state.live_audio_mode, "Live Audio (L)", egui::Color32::from_rgb(72, 214, 134)).clicked() {
                ui_state.live_audio_toggle_requested = true;
            }
            if !player.track_path.is_empty() && pill_button(ui, !ui_state.live_audio_mode && mode == TrackMode::AudioFile, "Loaded Track", accent).clicked() {
                if ui_state.live_audio_mode {
                    ui_state.live_audio_toggle_requested = true;
                }
                player.set_mode(TrackMode::AudioFile);
                player.set_playing(true);
            }
            if pill_button(ui, !ui_state.live_audio_mode && mode == TrackMode::DemoGroove, "16-Bar Demo Arc", accent).clicked() {
                if ui_state.live_audio_mode {
                    ui_state.live_audio_toggle_requested = true;
                }
                player.set_mode(TrackMode::DemoGroove);
                player.set_playing(true);
            }
            if pill_button(ui, audio.source == AudioSourceKind::CoreAudio, "Mic / Line In", accent).clicked() {
                let next = if audio.source == AudioSourceKind::CoreAudio { AudioSourceKind::Off } else { AudioSourceKind::CoreAudio };
                audio.set_source(next);
            }
        });
        if ui_state.live_audio_mode {
            let np_lbl = if !ui_state.live_track_title.is_empty() {
                if ui_state.live_app_name.is_empty() {
                    format!("● LIVE · {}", ui_state.live_track_title)
                } else {
                    format!("● {} · {}", ui_state.live_app_name, ui_state.live_track_title)
                }
            } else {
                "● LIVE · System Audio (Play Apple Music, Spotify, or any app)".to_string()
            };
            ui.label(egui::RichText::new(np_lbl).size(10.5).strong().color(egui::Color32::from_rgb(122, 232, 168)));
        } else {
            ui.label(egui::RichText::new(&player.status).size(10.5).color(egui::Color32::from_gray(150)));
        }
        if player.song_map.is_ready() {
            let mood = player.song_map.song_mood();
            ui.label(
                egui::RichText::new(format!("🎵 {}", mood.summary()))
                    .size(10.0)
                    .monospace()
                    .color(accent),
            );
        }

        // Visual Song-Arc Timeline with section markers (§2, §3…) and click/drag seek
        let (pos, total) = player.progress();
        if total > 1.0 {
            draw_song_arc_timeline(ui, player, pos, total, accent);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(fmt_time(pos)).size(10.5).monospace());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(fmt_time(total)).size(10.5).monospace());
                    if player.song_map.section_starts.len() > 1 {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} analyzed sections · click to jump",
                                player.song_map.section_starts.len()
                            ))
                            .size(9.5)
                            .color(egui::Color32::from_gray(135)),
                        );
                    }
                });
            });
            // Clickable section breakdown chips showing exact start time & duration of each section
            let n_sec = player.song_map.section_starts.len();
            if n_sec > 1 {
                let active_sec = (bus.last_audio.section_id as usize).min(n_sec - 1);
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    for i in 0..n_sec {
                        let (s0, s1) = player.song_map.section_bounds(i);
                        let bars = ((s1 - s0) / player.song_map.bar_sec.max(0.1)).round().max(1.0);
                        let sec_lbl = player.song_map.section_label(i);
                        let lbl = if sec_lbl.is_empty() || sec_lbl.starts_with("Section ") {
                            format!("§{} {} ({:.0}b)", i + 1, fmt_time(s0), bars)
                        } else {
                            format!("{} {} ({:.0}b)", sec_lbl, fmt_time(s0), bars)
                        };
                        if pill_button(ui, i == active_sec, &lbl, accent).clicked() {
                            player.seek_seconds(s0);
                            player.set_playing(true);
                        }
                    }
                });
            }
        }

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ui_state.custom_track_input)
                    .hint_text("Click Browse or paste .mp3 / .wav / .m4a")
                    .desired_width((ui.available_width() - 114.0).max(80.0)),
            );
            if ui.button("Browse…").on_hover_text("Open macOS Finder to pick an audio file").clicked() {
                ui_state.open_audio_file_picker();
                bus.status_toast = "Opening macOS Finder file picker…".into();
            }
            if ui.button("Load").on_hover_text("Load typed path, or open Finder if empty").clicked() {
                let p = ui_state.custom_track_input.trim().to_string();
                if p.is_empty() {
                    ui_state.open_audio_file_picker();
                    bus.status_toast = "Opening macOS Finder file picker…".into();
                } else {
                    match player.load_file(&p, true) {
                        Ok(()) => {
                            bus.last_mood_signature.clear();
                            bus.status_toast = player.status.clone();
                        }
                        Err(e) => bus.status_toast = format!("Load error: {e}"),
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ui_state.lyrics_query_input)
                    .hint_text("Artist - Track (sync lyrics → sections)")
                    .desired_width(ui.available_width() - 84.0),
            );
            if ui.button("Sync Lyrics").clicked() {
                match player.fetch_lyrics(&ui_state.lyrics_query_input) {
                    Ok(msg) => bus.status_toast = msg,
                    Err(e) => bus.status_toast = format!("Lyrics: {e}"),
                }
            }
        });

        let mut vol = player.volume();
        if ui.add(egui::Slider::new(&mut vol, 0.0..=1.2).text("Volume")).changed() {
            player.set_volume(vol);
        }
        ui.add(egui::Slider::new(&mut bus.audio_gain, 0.2..=2.5).text("Shader Reactivity"));
        ui.add(egui::Slider::new(&mut bus.player_reactivity, 0.25..=2.5).text("Player Dance Sensitivity"));
    });

    ui.add_space(6.0);

    card(ui, |ui| {
        section_label(ui, "Section-Transition Choreography");
        ui.label(
            egui::RichText::new("Instead of twitching on every beat, patterns accumulate over 4–16 bar builds and transform cleanly on major verse→chorus changes.")
                .size(10.5)
                .color(egui::Color32::from_gray(150)),
        );
        ui.add_space(4.0);
        ui.checkbox(&mut bus.song_journey, "Auto-Directed Song Journey (choreographs studies per section)");
        ui.checkbox(&mut bus.auto_role_shift, "Rotate palette roles on section change");
        ui.checkbox(&mut bus.auto_sediment_reset, "Cleave accumulated sediment on section change");
        ui.checkbox(&mut bus.tension_to_morph, "Morph palette in OKLCH across song buildup");
        ui.checkbox(&mut bus.auto_next_study, "Advance sequentially (when Song Journey is off)");
        ui.checkbox(&mut ui_state.show_diagnostics, "Show Player diagnostics (EQ, sections, BPM, FPS · key I)");
        if !player.track_path.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("🎬 Export 1080p60").on_hover_text("Offline Metal 1080p60 MP4 + original audio").clicked() {
                    let src = player.track_path.clone();
                    let out_p = std::path::Path::new(&src)
                        .with_extension("dithr-1080p.mp4")
                        .to_string_lossy()
                        .to_string();
                    let ps = bus.pixel_scale;
                    let pal = Some(bus.palette_colors.clone());
                    let burn_lyrics = ui_state.show_lyrics;
                    bus.status_toast = format!("Exporting 1080p60 MP4 → {out_p}...");
                    std::thread::spawn(move || {
                        let opts = crate::exporter::ExportOptions {
                            width: 1920,
                            height: 1080,
                            fps: 60,
                            pixel_scale: ps,
                            locked_palette: pal,
                            burn_lyrics,
                            ..Default::default()
                        };
                        match crate::exporter::export_video(&src, &out_p, &opts) {
                            Ok(msg) => eprintln!("[dithr-export] {msg}"),
                            Err(e) => eprintln!("[dithr-export] error: {e}"),
                        }
                    });
                }
                if ui.button("⚡ Export 4K60").on_hover_text("Offline Metal 3840x2160 60fps MP4 showcase + original audio").clicked() {
                    let src = player.track_path.clone();
                    let out_p = std::path::Path::new(&src)
                        .with_extension("dithr-4k60.mp4")
                        .to_string_lossy()
                        .to_string();
                    let pal = Some(bus.palette_colors.clone());
                    let burn_lyrics = ui_state.show_lyrics;
                    bus.status_toast = format!("Exporting 4K60 MP4 → {out_p}...");
                    std::thread::spawn(move || {
                        let opts = crate::exporter::ExportOptions {
                            width: 3840,
                            height: 2160,
                            fps: 60,
                            pixel_scale: 2,
                            locked_palette: pal,
                            burn_lyrics,
                            ..Default::default()
                        };
                        match crate::exporter::export_video(&src, &out_p, &opts) {
                            Ok(msg) => eprintln!("[dithr-export] {msg}"),
                            Err(e) => eprintln!("[dithr-export] error: {e}"),
                        }
                    });
                }
            });
        }
    });
}

fn draw_studies_view(ui: &mut egui::Ui, ui_state: &mut UiState, bus: &mut SignalBus, accent: egui::Color32) {
    card(ui, |ui| {
        section_label(ui, "Crisp Look & Memory");
        ui.add(egui::Slider::new(&mut bus.pixel_scale, 1..=16).text("Pixel Size (px)"));
        ui.add(egui::Slider::new(&mut bus.intensity, 0.2..=2.0).text("Intensity"));
        ui.add(egui::Slider::new(&mut bus.detail, 0.0..=1.0).text("Detail"));
        ui.add(egui::Slider::new(&mut bus.speed, 0.15..=2.5).text("Speed"));
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            for (i, name) in DITHER_NAMES.iter().enumerate() {
                if pill_button(ui, bus.dither_mode == i as u32, name, accent).clicked() {
                    bus.dither_mode = i as u32;
                }
            }
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            for (i, name) in SEDIMENT_NAMES.iter().enumerate() {
                if pill_button(ui, bus.sediment_mode == i as u32, name, accent).clicked() {
                    bus.sediment_mode = i as u32;
                }
            }
        });
        if bus.sediment_mode != 0 {
            ui.add(egui::Slider::new(&mut bus.sediment, 0.0..=1.0).text("Memory"));
        }
    });

    ui.add_space(6.0);

    card(ui, |ui| {
        section_label(ui, "75 Curated Metal Studies");
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, ui_state.series_filter.is_none(), "All 75", accent).clicked() {
                ui_state.series_filter = None;
            }
            for s in StudySeries::ALL {
                if pill_button(ui, ui_state.series_filter == Some(s), s.label(), accent).clicked() {
                    ui_state.series_filter = Some(s);
                }
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for (idx, st) in STUDIES.iter().enumerate() {
                if let Some(sf) = ui_state.series_filter {
                    if st.series != sf {
                        continue;
                    }
                }
                let is_cur = bus.study_idx == idx && bus.solo_submodule.is_none();
                egui::Frame::new()
                    .fill(if is_cur { accent.linear_multiply(0.22) } else { egui::Color32::from_rgb(29, 31, 37) })
                    .stroke(egui::Stroke::new(1.0_f32, if is_cur { accent } else { egui::Color32::from_rgb(42, 45, 52) }))
                    .corner_radius(egui::CornerRadius::same(5))
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        let resp = ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{:02} · {}", idx + 1, st.name))
                                    .size(12.0)
                                    .strong()
                                    .color(if is_cur { egui::Color32::WHITE } else { egui::Color32::from_gray(220) }),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(st.series.label()).size(10.0).color(egui::Color32::from_gray(140)));
                            });
                        }).response;
                        ui.label(egui::RichText::new(st.subtitle).size(10.0).color(egui::Color32::from_gray(145)));
                        if resp.interact(egui::Sense::click()).clicked() {
                            bus.solo_submodule = None;
                            bus.switch_study(idx);
                        }
                    });
                ui.add_space(3.0);
            }
        });
    });
}

fn draw_modules_view(ui: &mut egui::Ui, ui_state: &mut UiState, bus: &mut SignalBus, accent: egui::Color32) {
    let fav_count = bus.submodule_ratings.iter().filter(|r| **r == SubmoduleRating::Favorite).count();
    let cull_count = bus.submodule_ratings.iter().filter(|r| **r == SubmoduleRating::Culled).count();
    let active_count = SUBMODULE_COUNT - cull_count;
    let cull_red = egui::Color32::from_rgb(220, 92, 92);

    card(ui, |ui| {
        section_label(ui, "Patchwork Submodule Inspector (M01–M24)");
        ui.label(
            egui::RichText::new("Solo any submodule fullscreen to inspect it (←/→ steps through all 24, Esc exits). Culled (✕) submodules are removed live from all 10 Patchwork quilts.")
                .size(10.0)
                .color(egui::Color32::from_gray(150)),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(format!("★ {} Fav · {} Active · ✕ {} Culled", fav_count, active_count, cull_count))
                    .size(10.5)
                    .monospace()
                    .color(egui::Color32::from_gray(205)),
            );
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("📋 Copy Picks").on_hover_text("Copy Favorite & Culled submodule list to clipboard").clicked() {
                let summary = bus.format_curation_summary();
                ui.ctx().copy_text(summary.clone());
                bus.status_toast = format!("Copied: {summary}");
            }
            if bus.solo_submodule.is_some() && ui.small_button("Exit Solo").clicked() {
                bus.solo_submodule = None;
                bus.needs_reset = true;
            }
            if (fav_count > 0 || cull_count > 0) && ui.small_button("Reset Ratings").clicked() {
                bus.submodule_ratings = [SubmoduleRating::Neutral; SUBMODULE_COUNT];
                bus.status_toast = "Reset all 24 submodule ratings".into();
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, ui_state.module_filter == ModuleFilter::All, "All 24", accent).clicked() {
                ui_state.module_filter = ModuleFilter::All;
            }
            if pill_button(ui, ui_state.module_filter == ModuleFilter::Favorites, &format!("★ Fav ({fav_count})"), accent).clicked() {
                ui_state.module_filter = ModuleFilter::Favorites;
            }
            if pill_button(ui, ui_state.module_filter == ModuleFilter::Active, &format!("Active ({active_count})"), accent).clicked() {
                ui_state.module_filter = ModuleFilter::Active;
            }
            if pill_button(ui, ui_state.module_filter == ModuleFilter::Culled, &format!("✕ Culled ({cull_count})"), cull_red).clicked() {
                ui_state.module_filter = ModuleFilter::Culled;
            }
        });
    });

    ui.add_space(6.0);

    card(ui, |ui| {
        egui::ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
            for (idx, m) in SUBMODULES.iter().enumerate() {
                let rating = bus.submodule_ratings[idx];
                let show = match ui_state.module_filter {
                    ModuleFilter::All => true,
                    ModuleFilter::Favorites => rating == SubmoduleRating::Favorite,
                    ModuleFilter::Active => rating != SubmoduleRating::Culled,
                    ModuleFilter::Culled => rating == SubmoduleRating::Culled,
                };
                if !show {
                    continue;
                }
                let is_solo = bus.solo_submodule == Some(m.id);
                let is_fav = rating == SubmoduleRating::Favorite;
                let is_culled = rating == SubmoduleRating::Culled;

                let fill = if is_solo {
                    accent.linear_multiply(0.24)
                } else if is_culled {
                    egui::Color32::from_rgb(24, 21, 23)
                } else {
                    egui::Color32::from_rgb(29, 31, 37)
                };
                let stroke_col = if is_solo {
                    accent
                } else if is_fav {
                    egui::Color32::from_rgb(218, 178, 72)
                } else if is_culled {
                    egui::Color32::from_rgb(95, 48, 48)
                } else {
                    egui::Color32::from_rgb(42, 45, 52)
                };

                egui::Frame::new()
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0_f32, stroke_col))
                    .corner_radius(egui::CornerRadius::same(5))
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let code_col = if is_culled {
                                egui::Color32::from_gray(105)
                            } else if is_fav {
                                egui::Color32::from_rgb(238, 198, 86)
                            } else {
                                accent
                            };
                            ui.label(egui::RichText::new(m.code).size(11.0).monospace().strong().color(code_col));
                            ui.label(
                                egui::RichText::new(m.name)
                                    .size(12.0)
                                    .strong()
                                    .color(if is_culled { egui::Color32::from_gray(115) } else { egui::Color32::WHITE }),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(m.tier.label()).size(9.5).color(egui::Color32::from_gray(140)));
                            });
                        });
                        ui.label(
                            egui::RichText::new(m.note)
                                .size(10.0)
                                .color(if is_culled { egui::Color32::from_gray(100) } else { egui::Color32::from_gray(150) }),
                        );
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            if pill_button(ui, is_solo, if is_solo { "● Soloing" } else { "Solo" }, accent).clicked() {
                                bus.solo_submodule = if is_solo { None } else { Some(m.id) };
                                bus.needs_reset = true;
                            }
                            if pill_button(ui, is_fav, "★ Fav", egui::Color32::from_rgb(218, 178, 72)).clicked() {
                                bus.submodule_ratings[idx] = if is_fav {
                                    SubmoduleRating::Neutral
                                } else {
                                    SubmoduleRating::Favorite
                                };
                            }
                            if pill_button(ui, is_culled, "✕ Cull", cull_red).clicked() {
                                bus.submodule_ratings[idx] = if is_culled {
                                    SubmoduleRating::Neutral
                                } else {
                                    SubmoduleRating::Culled
                                };
                            }
                        });
                    });
                ui.add_space(3.0);
            }
        });
    });
}

fn draw_color_view(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    bus: &mut SignalBus,
    player: &MusicPlayer,
    catalog: &[PalettePreset],
) {
    let accent = active_accent(&bus.palette_colors);
    let gold = egui::Color32::from_rgb(218, 178, 72);
    let cull_red = egui::Color32::from_rgb(220, 92, 92);

    // Rapid A/B Palette Taste Duel Card
    card(ui, |ui| {
        ui.horizontal(|ui| {
            section_label(ui, "⚡ A/B Palette Taste Duel");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_button(ui, ui_state.duel_active, if ui_state.duel_active { "Exit Duel" } else { "Start A/B" }, accent).clicked() {
                    ui_state.duel_active = !ui_state.duel_active;
                    if ui_state.duel_active {
                        ui_state.deal_duel_pair(bus, catalog);
                    }
                }
            });
        });
        ui.label(
            egui::RichText::new(bus.taste.describe_rubric())
                .size(10.0)
                .color(egui::Color32::from_gray(185)),
        );
        ui.label(
            egui::RichText::new(format!(
                "{} duels · ★ {} starred · ✕ {} culled",
                bus.taste.comparisons,
                bus.taste.starred.len(),
                bus.taste.culled.len()
            ))
            .size(9.5)
            .monospace()
            .color(egui::Color32::from_gray(140)),
        );

        if ui_state.duel_active && ui_state.duel_a < catalog.len() && ui_state.duel_b < catalog.len() {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Keys: [1]/[2] instant live preview · [A]/[B] pick winner · [S] star both · [X] cull both")
                    .size(9.5)
                    .color(egui::Color32::from_gray(145)),
            );
            ui.add_space(3.0);
            let pa = &catalog[ui_state.duel_a];
            let pb = &catalog[ui_state.duel_b];
            let sa = bus.taste.score(&pa.id, &bus.palette_metrics[ui_state.duel_a]);
            let sb = bus.taste.score(&pb.id, &bus.palette_metrics[ui_state.duel_b]);

            // Candidate A
            let a_active = !ui_state.duel_preview_b;
            egui::Frame::new()
                .fill(if a_active { accent.linear_multiply(0.18) } else { egui::Color32::from_rgb(28, 30, 36) })
                .stroke(egui::Stroke::new(1.0_f32, if a_active { accent } else { egui::Color32::from_rgb(44, 47, 56) }))
                .corner_radius(egui::CornerRadius::same(5))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("A · {}", pa.name)).size(11.5).strong().color(egui::Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("{} · {:+.1}", pa.collection, sa)).size(9.5).monospace().color(egui::Color32::from_gray(150)));
                        });
                    });
                    draw_palette_rail(ui, &pa.colors, ui.available_width(), 16.0);
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, a_active, "Preview A (1)", accent).clicked() {
                            ui_state.apply_duel_preview(bus, catalog, false);
                        }
                        if ui.button("✓ Pick A (A)").clicked() {
                            ui_state.resolve_duel_pick(bus, catalog, false);
                        }
                    });
                });

            ui.add_space(3.0);

            // Candidate B
            let b_active = ui_state.duel_preview_b;
            egui::Frame::new()
                .fill(if b_active { accent.linear_multiply(0.18) } else { egui::Color32::from_rgb(28, 30, 36) })
                .stroke(egui::Stroke::new(1.0_f32, if b_active { accent } else { egui::Color32::from_rgb(44, 47, 56) }))
                .corner_radius(egui::CornerRadius::same(5))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("B · {}", pb.name)).size(11.5).strong().color(egui::Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("{} · {:+.1}", pb.collection, sb)).size(9.5).monospace().color(egui::Color32::from_gray(150)));
                        });
                    });
                    draw_palette_rail(ui, &pb.colors, ui.available_width(), 16.0);
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, b_active, "Preview B (2)", accent).clicked() {
                            ui_state.apply_duel_preview(bus, catalog, true);
                        }
                        if ui.button("✓ Pick B (B)").clicked() {
                            ui_state.resolve_duel_pick(bus, catalog, true);
                        }
                    });
                });

            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                if pill_button(ui, false, "★ Star Both (S)", gold).clicked() {
                    ui_state.resolve_duel_both(bus, catalog, true);
                }
                if pill_button(ui, false, "✕ Cull Both (X)", cull_red).clicked() {
                    ui_state.resolve_duel_both(bus, catalog, false);
                }
                if ui.small_button("Skip").clicked() {
                    ui_state.deal_duel_pair(bus, catalog);
                }
            });
        }
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("📋 Copy Top 15").clicked() {
                let ranked = bus.taste.ranked_indices(catalog, &bus.palette_metrics, true);
                let top: Vec<String> = ranked
                    .iter()
                    .take(15)
                    .map(|&i| format!("{} ({})", catalog[i].name, catalog[i].collection))
                    .collect();
                let summary = format!("{} | Top 15: {}", bus.taste.describe_rubric(), top.join(", "));
                ui.ctx().copy_text(summary.clone());
                bus.status_toast = "Copied taste rubric & Top 15 palettes".into();
            }
            if (bus.taste.comparisons > 0 || !bus.taste.starred.is_empty() || !bus.taste.culled.is_empty())
                && ui.small_button("Reset Taste").clicked()
            {
                bus.taste.reset();
                bus.status_toast = "Reset palette taste profile".into();
            }
        });
    });

    ui.add_space(6.0);

    card(ui, |ui| {
        section_label(ui, "Palette & Signal Forge (Luminance-Sorted)");
        draw_palette_rail(ui, &bus.palette_colors, ui.available_width(), 22.0);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("🎲 Taste Random (G)").clicked() {
                if let Some(idx) = bus.pick_next_taste_palette(catalog) {
                    ui_state.selected_palette_idx = idx;
                }
            }
            if ui.button("↻ Rotate (R)").clicked() {
                bus.role_shift = (bus.role_shift + 1) % 5;
            }
        });
        ui.checkbox(&mut bus.editorial_palette_filter, "Editorial quality filter (skip muddy olive/low-contrast on G)");
        ui.horizontal(|ui| {
            ui.checkbox(&mut bus.auto_mood_palette, "Auto-match palette to song key, BPM & lyrics");
            if player.song_map.is_ready() && ui.small_button("Match Now").clicked() {
                let mood = player.song_map.song_mood();
                if let Some(idx) = bus.apply_song_mood(&mood, catalog) {
                    ui_state.selected_palette_idx = idx;
                }
            }
        });
        if player.song_map.is_ready() {
            let mood = player.song_map.song_mood();
            ui.label(
                egui::RichText::new(format!("Detected: {}", mood.summary()))
                    .size(9.5)
                    .monospace()
                    .color(egui::Color32::from_gray(155)),
            );
        }
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            for g in SignalGrammar::ALL {
                if ui.button(g.label()).clicked() {
                    bus.seed = bus.seed.wrapping_add(2654435761);
                    bus.palette_colors = forge_signal_palette(g, bus.seed);
                }
            }
        });
        ui.checkbox(&mut bus.morph_enabled, "Continuous OKLCH Morph");
        ui.add(egui::Slider::new(&mut bus.chroma_overdrive, 0.0..=1.0).text("Chroma"));
    });

    ui.add_space(6.0);

    card(ui, |ui| {
        ui.horizontal(|ui| {
            section_label(ui, "1,000 OKLCH Palettes");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut ui_state.sort_palettes_by_taste, "Sort by Taste");
            });
        });
        ui.add(egui::TextEdit::singleline(&mut ui_state.palette_search).hint_text("Search name or collection…").desired_width(ui.available_width()));
        ui.add_space(4.0);
        let q = ui_state.palette_search.to_lowercase();
        let ordered: Vec<usize> = if ui_state.sort_palettes_by_taste {
            bus.taste.ranked_indices(catalog, &bus.palette_metrics, false)
        } else {
            (0..catalog.len()).collect()
        };
        let filtered: Vec<usize> = ordered
            .into_iter()
            .filter(|&i| {
                let p = &catalog[i];
                q.is_empty() || p.name.to_lowercase().contains(&q) || p.collection.to_lowercase().contains(&q)
            })
            .collect();
        egui::ScrollArea::vertical().max_height(320.0).show_rows(ui, 24.0, filtered.len(), |ui, row_range| {
            for row in row_range {
                let i = filtered[row];
                let p = &catalog[i];
                let is_star = bus.taste.is_starred(&p.id);
                let is_cull = bus.taste.is_culled(&p.id);
                ui.horizontal(|ui| {
                    draw_palette_rail(ui, &p.colors, 58.0, 14.0);
                    let lbl_col = if is_cull {
                        egui::Color32::from_gray(95)
                    } else if is_star {
                        gold
                    } else {
                        egui::Color32::from_gray(220)
                    };
                    if ui
                        .selectable_label(
                            ui_state.selected_palette_idx == i,
                            egui::RichText::new(&p.name).size(11.0).color(lbl_col),
                        )
                        .clicked()
                    {
                        ui_state.selected_palette_idx = i;
                        bus.palette_colors = p.colors.clone();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(egui::RichText::new("✕").color(if is_cull { cull_red } else { egui::Color32::from_gray(120) }))
                            .on_hover_text("Cull palette")
                            .clicked()
                        {
                            let m = bus.palette_metrics[i];
                            bus.taste.toggle_cull(&p.id, &m);
                        }
                        if ui
                            .small_button(egui::RichText::new("★").color(if is_star { gold } else { egui::Color32::from_gray(120) }))
                            .on_hover_text("Star favorite")
                            .clicked()
                        {
                            let m = bus.palette_metrics[i];
                            bus.taste.toggle_star(&p.id, &m);
                        }
                    });
                });
            }
        });
    });
}

fn short_track_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
        .to_string()
}

#[derive(Clone, Copy)]
enum MacIcon {
    Prev,
    Next,
    Play,
    Pause,
    ChevronL,
    ChevronR,
    Palette,
    MaskShape,
    Playlist,
    Studio,
    Close,
    Plus,
}

pub const PLAYER_MASK_COUNT: u32 = 11;

pub fn player_mask_name(mode: u32) -> &'static str {
    match mode % PLAYER_MASK_COUNT {
        0 => "Liquid Spill",
        1 => "Shattered Prism",
        2 => "Cymatic Bloom",
        3 => "Kinetic Louvers",
        4 => "Gravity Swarm",
        5 => "Vinyl / CD Disc",
        6 => "Cassette Shell",
        7 => "Torn Strata",
        8 => "Entropy Blocks",
        9 => "Seismic Rift",
        _ => "Pixel Erosion",
    }
}

/// Helper to switch to a specific shader_id when pairing physical media masks (Vinyl / Cassette).
pub fn switch_to_shader_id(bus: &mut SignalBus, sid: u32) {
    if let Some(idx) = STUDIES.iter().position(|s| s.shader_id == sid) {
        bus.solo_submodule = None;
        bus.switch_study(idx);
    }
}

/// Applies a new Player clip-mask mode, pairing Vinyl/Cassette shaders when entering those shapes
/// and automatically returning to `Brutalist Quilt` (102) when leaving Vinyl/CD/Cassette shapes.
pub fn apply_player_mask_mode(ui_state: &mut UiState, bus: &mut SignalBus, next_mode: u32) {
    let m = next_mode % PLAYER_MASK_COUNT;
    ui_state.player_mask_mode = m;
    ui_state.trigger_mask_burst = true;
    if m == 5 {
        switch_to_shader_id(bus, 170); // Vinyl Platter
    } else if m == 6 {
        switch_to_shader_id(bus, 172); // Cassette Deck
    } else {
        let cur_sid = study_info(bus.study_idx).shader_id;
        if cur_sid == 170 || cur_sid == 171 || cur_sid == 172 {
            switch_to_shader_id(bus, 102); // Brutalist Quilt
        }
    }
}

/// Draws a crisp Retina SF-Symbol-style vector icon inside `r`.
fn paint_mac_icon(p: &egui::Painter, r: egui::Rect, icon: MacIcon, col: egui::Color32) {
    let c = r.center();
    let s = r.width().min(r.height()) * 0.28;
    let st = egui::Stroke::new(1.5_f32, col);
    match icon {
        MacIcon::Prev => {
            p.line_segment(
                [egui::pos2(c.x - s * 0.9, c.y - s * 0.78), egui::pos2(c.x - s * 0.9, c.y + s * 0.78)],
                egui::Stroke::new(1.8_f32, col),
            );
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x + s * 0.85, c.y - s * 0.78),
                    egui::pos2(c.x - s * 0.55, c.y),
                    egui::pos2(c.x + s * 0.85, c.y + s * 0.78),
                ],
                col,
                egui::Stroke::NONE,
            ));
        }
        MacIcon::Next => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - s * 0.85, c.y - s * 0.78),
                    egui::pos2(c.x + s * 0.55, c.y),
                    egui::pos2(c.x - s * 0.85, c.y + s * 0.78),
                ],
                col,
                egui::Stroke::NONE,
            ));
            p.line_segment(
                [egui::pos2(c.x + s * 0.9, c.y - s * 0.78), egui::pos2(c.x + s * 0.9, c.y + s * 0.78)],
                egui::Stroke::new(1.8_f32, col),
            );
        }
        MacIcon::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - s * 0.62, c.y - s * 0.92),
                    egui::pos2(c.x + s * 0.95, c.y),
                    egui::pos2(c.x - s * 0.62, c.y + s * 0.92),
                ],
                col,
                egui::Stroke::NONE,
            ));
        }
        MacIcon::Pause => {
            let bw = s * 0.48;
            let bh = s * 1.65;
            let gap = s * 0.36;
            p.rect_filled(
                egui::Rect::from_center_size(egui::pos2(c.x - gap - bw * 0.5, c.y), egui::vec2(bw, bh)),
                1.5,
                col,
            );
            p.rect_filled(
                egui::Rect::from_center_size(egui::pos2(c.x + gap + bw * 0.5, c.y), egui::vec2(bw, bh)),
                1.5,
                col,
            );
        }
        MacIcon::ChevronL => {
            p.line_segment([egui::pos2(c.x + s * 0.35, c.y - s * 0.72), egui::pos2(c.x - s * 0.42, c.y)], st);
            p.line_segment([egui::pos2(c.x - s * 0.42, c.y), egui::pos2(c.x + s * 0.35, c.y + s * 0.72)], st);
        }
        MacIcon::ChevronR => {
            p.line_segment([egui::pos2(c.x - s * 0.35, c.y - s * 0.72), egui::pos2(c.x + s * 0.42, c.y)], st);
            p.line_segment([egui::pos2(c.x + s * 0.42, c.y), egui::pos2(c.x - s * 0.35, c.y + s * 0.72)], st);
        }
        MacIcon::Palette => {
            let d = s * 0.62;
            for (dx, dy) in [(0.0, -d), (d, 0.0), (0.0, d), (-d, 0.0)] {
                p.circle_filled(egui::pos2(c.x + dx, c.y + dy), 2.0, col);
            }
        }
        MacIcon::MaskShape => {
            let d = s * 0.82;
            p.add(egui::Shape::closed_line(
                vec![
                    egui::pos2(c.x, c.y - d),
                    egui::pos2(c.x + d * 0.85, c.y),
                    egui::pos2(c.x, c.y + d),
                    egui::pos2(c.x - d * 0.85, c.y),
                ],
                egui::Stroke::new(1.35_f32, col),
            ));
            p.circle_filled(egui::pos2(c.x + d * 0.72, c.y - d * 0.68), 1.7, col);
        }
        MacIcon::Playlist => {
            for dy in [-s * 0.62, 0.0, s * 0.62] {
                p.line_segment(
                    [egui::pos2(c.x - s * 0.85, c.y + dy), egui::pos2(c.x + s * 0.85, c.y + dy)],
                    st,
                );
            }
        }
        MacIcon::Plus => {
            let d = s * 0.66;
            p.line_segment([egui::pos2(c.x - d, c.y), egui::pos2(c.x + d, c.y)], st);
            p.line_segment([egui::pos2(c.x, c.y - d), egui::pos2(c.x, c.y + d)], st);
        }
        MacIcon::Studio => {
            // Minimal macOS sidebar/expand glyph
            let box_r = egui::Rect::from_center_size(c, egui::vec2(s * 1.9, s * 1.5));
            p.rect_stroke(box_r, 2.5, egui::Stroke::new(1.3_f32, col), egui::StrokeKind::Middle);
            let split_x = box_r.right() - box_r.width() * 0.34;
            p.line_segment(
                [egui::pos2(split_x, box_r.top() + 0.5), egui::pos2(split_x, box_r.bottom() - 0.5)],
                egui::Stroke::new(1.2_f32, col),
            );
        }
        MacIcon::Close => {
            let d = s * 0.58;
            p.line_segment([egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)], st);
            p.line_segment([egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)], st);
        }
    }
}

/// Frameless modern macOS icon button: transparent at rest, soft translucent circular halo on hover.
fn mac_icon_button(
    ui: &mut egui::Ui,
    icon: MacIcon,
    active: bool,
    opacity: f32,
    size: f32,
    accent: egui::Color32,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    if hovered || active {
        let halo_a = if hovered { 42 } else { 24 };
        p.circle_filled(rect.center(), size * 0.48, egui::Color32::from_rgba_unmultiplied(255, 255, 255, halo_a));
    }
    let alpha = ((if hovered || active { 1.0 } else { opacity }) * 255.0) as u8;
    let base_col = if active {
        accent
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
    };
    // Subtle dark drop shadow behind frameless white vector glyph for crisp contrast over bright shaders
    paint_mac_icon(p, rect.translate(egui::vec2(0.0, 0.8)), icon, egui::Color32::from_rgba_unmultiplied(0, 0, 0, (alpha as f32 * 0.45) as u8));
    paint_mac_icon(p, rect, icon, base_col);
    resp.on_hover_text(tooltip)
}

/// Luminous palette-harmonized modern macOS circular Play / Pause primary button.
fn mac_play_button(ui: &mut egui::Ui, playing: bool, accent: egui::Color32) -> egui::Response {
    let size = 32.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.48;
    // Soft diffused shadow beneath the button
    p.circle_filled(c + egui::vec2(0.0, 2.0), r + 0.5, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 100));
    let fill = if resp.hovered() {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 238)
    };
    p.circle_filled(c, r, fill);
    let ink = egui::Color32::from_rgb(12, 14, 18);
    if playing {
        let bw = 3.0;
        let bh = 11.0;
        let gap = 2.2;
        p.rect_filled(
            egui::Rect::from_center_size(egui::pos2(c.x - gap - bw * 0.5, c.y), egui::vec2(bw, bh)),
            1.4,
            ink,
        );
        p.rect_filled(
            egui::Rect::from_center_size(egui::pos2(c.x + gap + bw * 0.5, c.y), egui::vec2(bw, bh)),
            1.4,
            ink,
        );
    } else {
        p.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(c.x - 3.8, c.y - 5.8),
                egui::pos2(c.x + 6.0, c.y),
                egui::pos2(c.x - 3.8, c.y + 5.8),
            ],
            ink,
            egui::Stroke::NONE,
        ));
    }
    resp.on_hover_text("Play / Pause")
}

/// Draws crisp floating Retina text with a soft dark drop-shadow (legible with zero wrapper box).
fn paint_floating_text(ui: &mut egui::Ui, text: &str, font_id: egui::FontId, color: egui::Color32) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_id.clone(), color);
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let shadow = ui.painter().layout_no_wrap(
        text.to_string(),
        font_id,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 170),
    );
    ui.painter().galley(rect.min + egui::vec2(0.0, 1.0), shadow, egui::Color32::TRANSPARENT);
    ui.painter().galley(rect.min, galley, egui::Color32::TRANSPARENT);
}

/// Modern macOS ambient floating shader sculpture player.
/// At rest: 100% pure living shader sculpture + whisper-sleek embedded scrolling track marquee &
/// hairline timeline. Zero hover clutter or detached control strips — use the native macOS top menu
/// bar (`Playback`, `Visuals`, `View`) or press `K` when focused to show/hide a big centered Controls HUD.
fn draw_winamp_player(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    bus: &mut SignalBus,
    player: &mut MusicPlayer,
    catalog: &[PalettePreset],
    accent: egui::Color32,
) {
    let screen = ctx.screen_rect();
    let blob_h = ui_state.player_blob_h.clamp(160.0, screen.height());
    let diag = ui_state.show_diagnostics;
    let now_t = ctx.input(|i| i.time) as f32;
    let (pos, total) = if ui_state.live_audio_mode {
        (ui_state.live_pos_sec, ui_state.live_dur_sec)
    } else {
        player.progress()
    };
    let raw_title = if ui_state.live_audio_mode {
        if !ui_state.live_track_title.is_empty() {
            format!("● LIVE · {}", ui_state.live_track_title)
        } else {
            "● LIVE · System Audio".into()
        }
    } else if !player.track_name.is_empty() && player.mode() == TrackMode::AudioFile {
        player.track_name.clone()
    } else {
        "Dithr Groove".into()
    };

    // 1. Resting Ambient Marquee + Kinetic Synced Lyrics + Hairline Timeline (when HUD is closed)
    if !ui_state.player_controls_open {
        let has_live_meta = ui_state.live_audio_mode && (!ui_state.live_title.is_empty() || !ui_state.live_artist.is_empty());
        let mq_w = if has_live_meta {
            (screen.width() * 0.62).clamp(176.0, 340.0)
        } else {
            (screen.width() * 0.44).clamp(118.0, 220.0)
        };
        let mq_h = if has_live_meta { 38.0_f32 } else { 25.0_f32 };
        let mq_x = (screen.width() - mq_w) * 0.5;
        let mq_y = (blob_h * 0.78).min(blob_h - mq_h - 14.0).max(24.0);

        // Kinetic Synced Lyrics floating cleanly above the marquee
        if ui_state.show_lyrics {
            let lyric_slice: &[crate::lyrics::LyricLine] = if ui_state.live_audio_mode {
                &ui_state.live_lyrics
            } else {
                &player.song_map.lyric_lines
            };
            if let Some((cur_line, next_line, age)) = crate::lyrics::active_lyric_pair(lyric_slice, pos) {
                let fade_in = (age / 0.22).clamp(0.0, 1.0);
                let lyr_w = (screen.width() * 0.78).clamp(180.0, 560.0);
                let lyr_x = (screen.width() - lyr_w) * 0.5;
                let lyr_y = (mq_y - 46.0 - (1.0 - fade_in) * 5.0).max(16.0);
                egui::Area::new(egui::Id::new("dithr_kinetic_lyrics"))
                    .fixed_pos(egui::pos2(lyr_x, lyr_y))
                    .interactable(false)
                    .show(ctx, |ui| {
                        ui.set_width(lyr_w);
                        ui.vertical_centered(|ui| {
                            let a_main = (242.0 * fade_in) as u8;
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(10, 12, 16, (150.0 * fade_in) as u8))
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(12, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(cur_line)
                                            .size(13.5)
                                            .strong()
                                            .color(egui::Color32::from_rgba_unmultiplied(248, 250, 255, a_main)),
                                    );
                                    if let Some(nxt) = next_line {
                                        ui.label(
                                            egui::RichText::new(nxt)
                                                .size(10.0)
                                                .color(egui::Color32::from_rgba_unmultiplied(215, 220, 232, (135.0 * fade_in) as u8)),
                                        );
                                    }
                                });
                        });
                    });
            }
        }
        egui::Area::new(egui::Id::new("dithr_rest_marquee"))
            .fixed_pos(egui::pos2(mq_x, mq_y))
            .interactable(false)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(mq_w, mq_h), egui::Sense::hover());
                let p = ui.painter();

                let corner_r = if has_live_meta { 15.0 } else { 12.5 };
                p.rect_filled(rect, corner_r, egui::Color32::from_rgba_unmultiplied(10, 12, 16, 174));
                p.rect_stroke(
                    rect,
                    corner_r,
                    egui::Stroke::new(0.75_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 32)),
                    egui::StrokeKind::Inside,
                );

                let paint_marquee_line = |clip: egui::Rect, text: &str, font: egui::FontId, col: egui::Color32, speed: f32| {
                    let cp = p.with_clip_rect(clip);
                    let g_single = cp.layout_no_wrap(text.to_string(), font.clone(), col);
                    let ty = clip.center().y - g_single.size().y * 0.5;
                    if g_single.size().x <= clip.width() {
                        let tx = clip.center().x - g_single.size().x * 0.5;
                        cp.galley(egui::pos2(tx, ty), g_single, egui::Color32::TRANSPARENT);
                    } else {
                        let loop_str = format!("{}   ·   ", text);
                        let g_unit = cp.layout_no_wrap(loop_str.clone(), font.clone(), col);
                        let stride = g_unit.size().x.max(1.0);
                        let offset = (now_t * speed) % stride;
                        let start_x = clip.left() - offset;
                        cp.galley(egui::pos2(start_x, ty), g_unit, egui::Color32::TRANSPARENT);
                        let g_unit2 = cp.layout_no_wrap(loop_str, font, col);
                        cp.galley(egui::pos2(start_x + stride, ty), g_unit2, egui::Color32::TRANSPARENT);
                    }
                };

                if has_live_meta {
                    let title_clip = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 12.0, rect.top() + 3.0),
                        egui::pos2(rect.right() - 12.0, rect.top() + 18.0),
                    );
                    let artist_clip = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 12.0, rect.top() + 18.0),
                        egui::pos2(rect.right() - 12.0, rect.bottom() - 6.0),
                    );
                    let primary = if !ui_state.live_title.is_empty() {
                        ui_state.live_title.as_str()
                    } else {
                        ui_state.live_artist.as_str()
                    };
                    let secondary = if !ui_state.live_artist.is_empty() {
                        format!("● {}", ui_state.live_artist)
                    } else if !ui_state.live_app_name.is_empty() {
                        format!("● {}", ui_state.live_app_name)
                    } else {
                        "● LIVE".to_string()
                    };
                    let sub_col = if ui_state.live_is_playing {
                        egui::Color32::from_rgba_unmultiplied(150, 236, 185, 224)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(195, 202, 214, 196)
                    };
                    paint_marquee_line(
                        title_clip,
                        primary,
                        egui::FontId::proportional(11.5),
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 246),
                        22.0,
                    );
                    paint_marquee_line(
                        artist_clip,
                        &secondary,
                        egui::FontId::proportional(9.5),
                        sub_col,
                        18.0,
                    );
                } else {
                    let text_clip = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 10.0, rect.top() + 2.0),
                        egui::pos2(rect.right() - 10.0, rect.bottom() - 6.0),
                    );
                    paint_marquee_line(
                        text_clip,
                        &raw_title,
                        egui::FontId::proportional(10.5),
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 240),
                        24.0,
                    );
                }

                let bar_y = rect.bottom() - 4.0;
                let track = egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 11.0, bar_y - 1.0),
                    egui::pos2(rect.right() - 11.0, bar_y + 1.0),
                );
                p.rect_filled(track, 1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 38));
                let frac = if total > 0.1 { (pos / total).clamp(0.0, 1.0) } else { 0.0 };
                if frac > 0.002 {
                    let fill = egui::Rect::from_min_max(
                        track.min,
                        egui::pos2(track.left() + track.width() * frac, track.max.y),
                    );
                    p.rect_filled(fill, 1.0, accent);
                }
            });

        if !ui_state.export_status_banner.is_empty() {
            let msg = ui_state.export_status_banner.clone();
            egui::Area::new(egui::Id::new("dithr_export_banner"))
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 14.0))
                .interactable(false)
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(12, 15, 20, 215))
                        .stroke(egui::Stroke::new(1.0, accent))
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(msg)
                                    .size(11.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            );
                        });
                });
        }

        if diag {
            egui::Area::new(egui::Id::new("dithr_diag_badge"))
                .fixed_pos(egui::pos2(16.0, 14.0))
                .interactable(false)
                .show(ctx, |ui| {
                    let cur_study = study_info(bus.study_idx);
                    paint_floating_text(
                        ui,
                        &format!(
                            "{:02} {} · {} · {:.0} FPS",
                            bus.study_idx + 1,
                            cur_study.name,
                            player_mask_name(ui_state.player_mask_mode),
                            ui_state.fps
                        ),
                        egui::FontId::monospace(9.5),
                        egui::Color32::from_gray(235),
                    );
                });
        }

        // 2. Frameless Retina SF-Symbol-style vector icons centered 1:1 over the GPU Liquid Glass pills!
        let dock_alpha = ui_state.dock_alpha.clamp(0.0, 1.0);
        let cx = screen.width() * 0.5;
        let dock_cy = blob_h + 28.0;
        let playing = if ui_state.live_audio_mode {
            ui_state.live_is_playing
        } else {
            player.is_playing()
        };
        let target_label = if !ui_state.live_app_name.is_empty() {
            ui_state.live_app_name.clone()
        } else {
            "Apple Music / Spotify".to_string()
        };
        let glass_btn = |ctx: &egui::Context, id_tag: &str, x: f32, y: f32, sz: f32, icon: MacIcon, lit: bool, tip: &str| -> bool {
            let mut clicked = false;
            egui::Area::new(egui::Id::new(id_tag))
                .fixed_pos(egui::pos2(x - sz * 0.5, y - sz * 0.5))
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(sz, sz), egui::Sense::click());
                    let hovered = resp.hovered();
                    if hovered || lit {
                        let ha = ((if hovered { 38.0 } else { 22.0 }) * dock_alpha) as u8;
                        ui.painter().circle_filled(
                            r.center(),
                            sz * 0.46,
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, ha),
                        );
                    }
                    let col = if lit {
                        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (255.0 * dock_alpha) as u8)
                    } else if hovered {
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * dock_alpha) as u8)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(245, 247, 252, (224.0 * dock_alpha) as u8)
                    };
                    paint_mac_icon(ui.painter(), r, icon, col);
                    if resp.on_hover_text(tip).clicked() {
                        clicked = true;
                    }
                });
            clicked
        };

        if dock_alpha > 0.02 && screen.width() >= 360.0 {
            // Left Liquid Glass Pill (cx - 126): Visuals, Palette & Shape Mask
            if glass_btn(ctx, "lg_vis_l", cx - 162.0, dock_cy, 24.0, MacIcon::ChevronL, false, "Previous visual (←)") {
                bus.solo_submodule = None;
                bus.switch_study(bus.study_idx + STUDY_COUNT - 1);
            }
            if glass_btn(ctx, "lg_vis_r", cx - 138.0, dock_cy, 24.0, MacIcon::ChevronR, false, "Next visual (→)") {
                bus.solo_submodule = None;
                bus.switch_study(bus.study_idx + 1);
            }
            if glass_btn(ctx, "lg_pal", cx - 114.0, dock_cy, 24.0, MacIcon::Palette, false, "Shuffle palette (G)") {
                if let Some(idx) = bus.pick_next_taste_palette(catalog) {
                    ui_state.selected_palette_idx = idx;
                }
            }
            let mask_tip = format!("Shape: {} (M)", player_mask_name(ui_state.player_mask_mode));
            if glass_btn(ctx, "lg_mask", cx - 90.0, dock_cy, 24.0, MacIcon::MaskShape, false, &mask_tip) {
                apply_player_mask_mode(ui_state, bus, ui_state.player_mask_mode + 1);
            }

            // Center Hero Liquid Glass Pill (cx): Prev · Play/Pause · Next
            let prev_tip = if ui_state.live_audio_mode {
                format!("Previous track in {target_label} ([)")
            } else {
                "Previous track ([)".to_string()
            };
            let play_tip = if ui_state.live_audio_mode {
                format!("Play / Pause {target_label}")
            } else {
                "Play / Pause".to_string()
            };
            let next_tip = if ui_state.live_audio_mode {
                format!("Next track in {target_label} (])")
            } else {
                "Next track (])".to_string()
            };
            if glass_btn(ctx, "lg_prev", cx - 38.0, dock_cy, 28.0, MacIcon::Prev, false, &prev_tip) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PrevTrack);
                } else if !ui_state.playlist.is_empty() {
                    let cur = ui_state.playlist_idx.unwrap_or(0);
                    let prev = (cur + ui_state.playlist.len() - 1) % ui_state.playlist.len();
                    let p = ui_state.playlist[prev].clone();
                    if player.load_file(&p, true).is_ok() {
                        ui_state.playlist_idx = Some(prev);
                        bus.last_mood_signature.clear();
                    }
                } else {
                    player.seek_seconds(0.0);
                }
            }
            if glass_btn(
                ctx,
                "lg_play",
                cx,
                dock_cy,
                34.0,
                if playing { MacIcon::Pause } else { MacIcon::Play },
                false,
                &play_tip,
            ) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PlayPause);
                } else {
                    player.set_playing(!playing);
                }
            }
            if glass_btn(ctx, "lg_next", cx + 38.0, dock_cy, 28.0, MacIcon::Next, false, &next_tip) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::NextTrack);
                } else if !ui_state.playlist.is_empty() {
                    let cur = ui_state.playlist_idx.unwrap_or(0);
                    let next = (cur + 1) % ui_state.playlist.len();
                    let p = ui_state.playlist[next].clone();
                    if player.load_file(&p, true).is_ok() {
                        ui_state.playlist_idx = Some(next);
                        bus.last_mood_signature.clear();
                    }
                }
            }

            // Right Liquid Glass Pill (cx + 114): Open Track · Controls/Queue · Studio
            if glass_btn(ctx, "lg_open", cx + 90.0, dock_cy, 24.0, MacIcon::Plus, false, "Open audio track… (⌘O)") {
                ui_state.open_audio_file_picker();
            }
            if glass_btn(ctx, "lg_hud", cx + 114.0, dock_cy, 24.0, MacIcon::Playlist, ui_state.player_controls_open, "Controls & Up Next (K)") {
                ui_state.player_controls_open = !ui_state.player_controls_open;
            }
            if glass_btn(ctx, "lg_studio", cx + 138.0, dock_cy, 24.0, MacIcon::Studio, false, "Studio View (P)") {
                ui_state.shell_mode = ShellMode::Studio;
            }
        } else if dock_alpha > 0.02 {
            // Compact Corner Mode: single centered Liquid Glass pill
            let prev_tip = if ui_state.live_audio_mode {
                format!("Previous track in {target_label} ([)")
            } else {
                "Previous track ([)".to_string()
            };
            let play_tip = if ui_state.live_audio_mode {
                format!("Play / Pause {target_label}")
            } else {
                "Play / Pause".to_string()
            };
            let next_tip = if ui_state.live_audio_mode {
                format!("Next track in {target_label} (])")
            } else {
                "Next track (])".to_string()
            };
            if glass_btn(ctx, "lg_prev_c", cx - 58.0, dock_cy, 24.0, MacIcon::Prev, false, &prev_tip) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PrevTrack);
                } else {
                    player.seek_seconds(0.0);
                }
            }
            if glass_btn(
                ctx,
                "lg_play_c",
                cx - 24.0,
                dock_cy,
                30.0,
                if playing { MacIcon::Pause } else { MacIcon::Play },
                false,
                &play_tip,
            ) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PlayPause);
                } else {
                    player.set_playing(!playing);
                }
            }
            if glass_btn(ctx, "lg_next_c", cx + 10.0, dock_cy, 24.0, MacIcon::Next, false, &next_tip) {
                if ui_state.live_audio_mode {
                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::NextTrack);
                } else if !ui_state.playlist.is_empty() {
                    let cur = ui_state.playlist_idx.unwrap_or(0);
                    let next = (cur + 1) % ui_state.playlist.len();
                    let p = ui_state.playlist[next].clone();
                    if player.load_file(&p, true).is_ok() {
                        ui_state.playlist_idx = Some(next);
                        bus.last_mood_signature.clear();
                    }
                }
            }
            let mask_tip = format!("Shape: {} (M)", player_mask_name(ui_state.player_mask_mode));
            if glass_btn(ctx, "lg_mask_c", cx + 38.0, dock_cy, 24.0, MacIcon::MaskShape, false, &mask_tip) {
                apply_player_mask_mode(ui_state, bus, ui_state.player_mask_mode + 1);
            }
            if glass_btn(ctx, "lg_hud_c", cx + 64.0, dock_cy, 24.0, MacIcon::Playlist, ui_state.player_controls_open, "Controls & Up Next (K)") {
                ui_state.player_controls_open = !ui_state.player_controls_open;
            }
        }

        // Subtle hover-only corner resize grip (bottom-right) so resizing stays effortless
        if ctx.input(|i| i.pointer.hover_pos()).is_some() {
            let grip_sz = 18.0;
            let grip_pos = egui::pos2(screen.right() - grip_sz - 6.0, screen.bottom() - grip_sz - 6.0);
            egui::Area::new(egui::Id::new("dithr_resize_grip"))
                .fixed_pos(grip_pos)
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(grip_sz, grip_sz), egui::Sense::drag());
                    let alpha = if resp.hovered() || resp.dragged() { 190 } else { 65 };
                    let st = egui::Stroke::new(1.3_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha));
                    let p = ui.painter();
                    p.line_segment([egui::pos2(r.right() - 4.0, r.bottom() - 10.0), egui::pos2(r.right() - 10.0, r.bottom() - 4.0)], st);
                    p.line_segment([egui::pos2(r.right() - 4.0, r.bottom() - 5.0), egui::pos2(r.right() - 5.0, r.bottom() - 4.0)], st);
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                    }
                    if resp.drag_started() {
                        ui_state.start_resize_drag = Some(1);
                    }
                });
        }
        return;
    }

    // 2. Big Centered Controls HUD (toggled with `K` or macOS top menu `View -> Toggle Controls Overlay`)
    let hud_w = (screen.width() - 36.0).clamp(240.0, 380.0);
    egui::Area::new(egui::Id::new("dithr_centered_controls_hud"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_width(hud_w);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(15, 17, 22, 240))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 38)))
                .corner_radius(egui::CornerRadius::same(20))
                .shadow(egui::Shadow {
                    offset: [0, 12],
                    blur: 32,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 160),
                })
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    // Header: Track title + Studio + Close HUD
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&raw_title)
                                .size(13.5)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if mac_icon_button(ui, MacIcon::Close, false, 0.85, 22.0, accent, "Hide Controls (K / Esc)").clicked() {
                                ui_state.player_controls_open = false;
                            }
                            if mac_icon_button(ui, MacIcon::Studio, false, 0.85, 22.0, accent, "Studio View (P)").clicked() {
                                ui_state.player_controls_open = false;
                                ui_state.shell_mode = ShellMode::Studio;
                            }
                        });
                    });

                    ui.add_space(6.0);

                    // Full interactive scrubber + time
                    {
                        let w = ui.available_width();
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 12.0), egui::Sense::click_and_drag());
                        let p = ui.painter();
                        let cy = rect.center().y;
                        let track = egui::Rect::from_min_max(
                            egui::pos2(rect.left(), cy - 2.0),
                            egui::pos2(rect.right(), cy + 2.0),
                        );
                        p.rect_filled(track, 2.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 42));
                        let frac = if total > 0.1 { (pos / total).clamp(0.0, 1.0) } else { 0.0 };
                        if frac > 0.002 {
                            let fill = egui::Rect::from_min_max(
                                track.min,
                                egui::pos2(track.left() + track.width() * frac, track.max.y),
                            );
                            p.rect_filled(fill, 2.0, accent);
                            p.circle_filled(egui::pos2(fill.right(), cy), 4.0, egui::Color32::WHITE);
                        }
                        if (resp.clicked() || resp.dragged()) && total > 0.1 {
                            if let Some(pt) = resp.interact_pointer_pos() {
                                let t = ((pt.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) * total;
                                if ui_state.live_audio_mode {
                                    ui_state.live_pos_sec = t;
                                    ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::Seek(t));
                                } else {
                                    player.seek_seconds(t);
                                }
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(fmt_time(pos)).size(9.5).monospace().color(egui::Color32::from_gray(165)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(fmt_time(total)).size(9.5).monospace().color(egui::Color32::from_gray(145)));
                        });
                    });

                    ui.add_space(6.0);

                    // Transport + Volume + Open Track
                    ui.horizontal(|ui| {
                        let playing = if ui_state.live_audio_mode {
                            ui_state.live_is_playing
                        } else {
                            player.is_playing()
                        };
                        if mac_icon_button(ui, MacIcon::Prev, false, 0.9, 26.0, accent, "Previous Track ([)").clicked() {
                            if ui_state.live_audio_mode {
                                ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PrevTrack);
                            } else if !ui_state.playlist.is_empty() {
                                let cur = ui_state.playlist_idx.unwrap_or(0);
                                let prev = (cur + ui_state.playlist.len() - 1) % ui_state.playlist.len();
                                let p = ui_state.playlist[prev].clone();
                                if player.load_file(&p, true).is_ok() {
                                    ui_state.playlist_idx = Some(prev);
                                    bus.last_mood_signature.clear();
                                }
                            } else {
                                player.seek_seconds(0.0);
                            }
                        }
                        if mac_play_button(ui, playing, accent).clicked() {
                            if ui_state.live_audio_mode {
                                ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::PlayPause);
                            } else {
                                player.set_playing(!playing);
                            }
                        }
                        if mac_icon_button(ui, MacIcon::Next, false, 0.9, 26.0, accent, "Next Track (])").clicked() {
                            if ui_state.live_audio_mode {
                                ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::NextTrack);
                            } else if !ui_state.playlist.is_empty() {
                                let cur = ui_state.playlist_idx.unwrap_or(0);
                                let next = (cur + 1) % ui_state.playlist.len();
                                let p = ui_state.playlist[next].clone();
                                if player.load_file(&p, true).is_ok() {
                                    ui_state.playlist_idx = Some(next);
                                    bus.last_mood_signature.clear();
                                }
                            }
                        }
                        ui.add_space(8.0);
                        ui.spacing_mut().slider_width = 76.0;
                        if ui_state.live_audio_mode {
                            let mut vol = ui_state.live_volume;
                            let vol_tip = if ui_state.live_app_name.is_empty() {
                                "System Player Volume".to_string()
                            } else {
                                format!("{} Volume", ui_state.live_app_name)
                            };
                            if ui.add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false)).on_hover_text(vol_tip).changed() {
                                ui_state.live_volume = vol;
                                ui_state.pending_live_cmd = Some(crate::live_audio::LiveTransportCommand::SetVolume(vol));
                            }
                        } else {
                            let mut vol = player.volume();
                            if ui.add(egui::Slider::new(&mut vol, 0.0..=1.2).show_value(false)).on_hover_text("Volume").changed() {
                                player.set_volume(vol);
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("+ Open…").on_hover_text("Open Audio Track (⌘O)").clicked() {
                                ui_state.open_audio_file_picker();
                            }
                        });
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Dance Sensitivity").size(10.5).color(egui::Color32::from_gray(180)));
                        ui.spacing_mut().slider_width = (ui.available_width() - 42.0).max(80.0);
                        ui.add(egui::Slider::new(&mut bus.player_reactivity, 0.25..=2.5).fixed_decimals(2));
                    });

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if pill_button(ui, ui_state.live_audio_mode, "Live Audio (L)", egui::Color32::from_rgb(72, 214, 134)).clicked() {
                            ui_state.live_audio_toggle_requested = true;
                        }
                        if pill_button(ui, ui_state.auto_hide_dock_live, "Auto-Hide Dock", accent).clicked() {
                            ui_state.auto_hide_dock_live = !ui_state.auto_hide_dock_live;
                        }
                        if pill_button(ui, ui_state.auto_shape_choreo, "Auto Morph (C)", accent).clicked() {
                            ui_state.auto_shape_choreo = !ui_state.auto_shape_choreo;
                        }
                        if pill_button(ui, ui_state.show_lyrics, "Lyrics (Y)", accent).clicked() {
                            ui_state.show_lyrics = !ui_state.show_lyrics;
                        }
                        if pill_button(ui, ui_state.always_on_top, "Pin on Top (T)", accent).clicked() {
                            ui_state.always_on_top = !ui_state.always_on_top;
                        }
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // Visual & Palette row
                    let cur_study = study_info(bus.study_idx);
                    ui.horizontal(|ui| {
                        if ui.small_button("‹").on_hover_text("Previous Visual (←)").clicked() {
                            bus.solo_submodule = None;
                            bus.switch_study(bus.study_idx + STUDY_COUNT - 1);
                        }
                        ui.label(
                            egui::RichText::new(format!("{:02} {}", bus.study_idx + 1, cur_study.name))
                                .size(11.0)
                                .strong()
                                .color(egui::Color32::from_gray(230)),
                        );
                        if ui.small_button("›").on_hover_text("Next Visual (→)").clicked() {
                            bus.solo_submodule = None;
                            bus.switch_study(bus.study_idx + 1);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Palette").on_hover_text("Shuffle Palette (G)").clicked() {
                                if let Some(idx) = bus.pick_next_taste_palette(catalog) {
                                    ui_state.selected_palette_idx = idx;
                                }
                            }
                        });
                    });

                    ui.add_space(6.0);

                    // Shape Mask Selector (all 11 modes)
                    ui.horizontal_wrapped(|ui| {
                        for m in 0..PLAYER_MASK_COUNT {
                            let active = ui_state.player_mask_mode == m;
                            if pill_button(ui, active, player_mask_name(m), accent).clicked() {
                                apply_player_mask_mode(ui_state, bus, m);
                            }
                        }
                    });

                    // Compact Up Next track list when tracks are queued
                    if !ui_state.playlist.is_empty() {
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);
                        let mut remove_idx: Option<usize> = None;
                        let mut select_idx: Option<usize> = None;
                        egui::ScrollArea::vertical().max_height(84.0).show(ui, |ui| {
                            for (i, path) in ui_state.playlist.iter().enumerate() {
                                let is_cur = ui_state.playlist_idx == Some(i);
                                let row_w = ui.available_width();
                                let (row_rect, row_resp) = ui.allocate_exact_size(egui::vec2(row_w, 24.0), egui::Sense::click());
                                let hovered = row_resp.hovered();
                                if is_cur || hovered {
                                    ui.painter().rect_filled(
                                        row_rect,
                                        7.0,
                                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, if is_cur { 22 } else { 12 }),
                                    );
                                }
                                if is_cur {
                                    ui.painter().circle_filled(
                                        egui::pos2(row_rect.left() + 10.0, row_rect.center().y),
                                        3.0,
                                        accent,
                                    );
                                }
                                ui.painter().text(
                                    egui::pos2(row_rect.left() + 22.0, row_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    short_track_name(path),
                                    egui::FontId::proportional(11.0),
                                    if is_cur { egui::Color32::WHITE } else { egui::Color32::from_gray(190) },
                                );
                                let close_rect = egui::Rect::from_center_size(
                                    egui::pos2(row_rect.right() - 12.0, row_rect.center().y),
                                    egui::vec2(18.0, 18.0),
                                );
                                let close_resp = ui.interact(close_rect, ui.id().with(("hud_rm", i)), egui::Sense::click());
                                paint_mac_icon(
                                    ui.painter(),
                                    close_rect,
                                    MacIcon::Close,
                                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, if close_resp.hovered() { 230 } else { 85 }),
                                );
                                if close_resp.clicked() {
                                    remove_idx = Some(i);
                                } else if row_resp.clicked() {
                                    select_idx = Some(i);
                                }
                            }
                        });
                        if let Some(i) = select_idx {
                            let p = ui_state.playlist[i].clone();
                            if player.load_file(&p, true).is_ok() {
                                ui_state.playlist_idx = Some(i);
                                bus.last_mood_signature.clear();
                            }
                        }
                        if let Some(i) = remove_idx {
                            ui_state.playlist.remove(i);
                            if ui_state.playlist_idx == Some(i) {
                                ui_state.playlist_idx = None;
                            }
                        }
                    }

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Press K or Esc to hide · Use macOS top menu bar anytime")
                            .size(9.5)
                            .color(egui::Color32::from_gray(125)),
                    );
                });
        });
}
