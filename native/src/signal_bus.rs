use crate::audio::{AudioFrame, SongPhase};
use crate::palette::{
    compute_palette_metrics, forge_signal_palette, morph_palettes_oklch, PaletteMetrics,
    PalettePreset, SignalGrammar, SongMood, TasteProfile,
};
use crate::studies::{SUBMODULES, SUBMODULE_COUNT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmoduleRating {
    Neutral,
    Favorite,
    Culled,
}

pub const DITHER_NAMES: [&str; 5] = [
    "Dithr Signal",
    "Bayer 4×4",
    "Bayer 8×8",
    "IGN Stipple",
    "Threshold",
];

pub const SEDIMENT_NAMES: [&str; 4] = ["Off", "Crystallize", "Layer", "Erode"];

/// Resolved per-frame signals fed straight into the WGSL compute & compositor passes.
#[derive(Clone, Copy, Debug)]
pub struct FrameSignals {
    pub palette: [[f32; 4]; 5],
    pub palette_count: u32,
    pub role_shift: u32,
    pub intensity: f32,
    pub detail: f32,
    pub sediment: f32,
    pub time_scale: f32,
}

pub struct SignalBus {
    pub study_idx: usize,
    pub pixel_scale: u32,
    pub dither_mode: u32,
    pub sediment_mode: u32,
    pub sediment: f32,
    pub intensity: f32,
    pub detail: f32,
    pub speed: f32,
    pub audio_gain: f32,
    pub player_reactivity: f32,
    pub chroma_overdrive: f32,
    pub morph_enabled: bool,
    pub auto_role_shift: bool,
    pub auto_sediment_reset: bool,
    pub auto_next_study: bool,
    pub song_journey: bool,
    pub tension_to_morph: bool,
    pub scene_wipe: f32,
    pub palette_colors: Vec<String>,
    pub morph_target: Vec<String>,
    pub palette_metrics: Vec<PaletteMetrics>,
    pub taste: TasteProfile,
    pub editorial_palette_filter: bool,
    pub auto_mood_palette: bool,
    pub last_mood_signature: String,
    pub snap_palette_once: bool,
    pub role_shift: u32,
    pub seed: u32,
    pub sediment_reset_counter: u32,
    pub needs_reset: bool,
    pub solo_submodule: Option<u32>,
    pub submodule_ratings: [SubmoduleRating; SUBMODULE_COUNT],
    pub last_audio: AudioFrame,
    pub status_toast: String,
    display_palette: [[f32; 4]; 5],
    display_palette_init: bool,
    smoothed_tension: f32,
}

impl SignalBus {
    pub fn new(catalog: &[PalettePreset]) -> Self {
        let palette_metrics: Vec<PaletteMetrics> =
            catalog.iter().map(|p| compute_palette_metrics(&p.colors)).collect();
        let taste = TasteProfile::load_local();
        let ranked = taste.ranked_indices(catalog, &palette_metrics, true);
        let first = ranked
            .first()
            .and_then(|&idx| catalog.get(idx))
            .map(|p| p.colors.clone())
            .unwrap_or_else(|| forge_signal_palette(SignalGrammar::RadioactiveStock, 1337));
        let second = ranked
            .get(1)
            .and_then(|&idx| catalog.get(idx))
            .map(|p| p.colors.clone())
            .unwrap_or_else(|| forge_signal_palette(SignalGrammar::NocturneAcid, 7919));
        Self {
            study_idx: 2,
            pixel_scale: 4,
            dither_mode: 1, // Bayer 4x4 crisp flat halftone grid
            sediment_mode: 0, // Off by default for pure flat pixel grid
            sediment: 0.72,
            intensity: 1.0,
            detail: 0.5,
            speed: 1.0,
            audio_gain: 1.25,
            player_reactivity: 1.15,
            chroma_overdrive: 0.35,
            morph_enabled: false,
            auto_role_shift: true,
            auto_sediment_reset: true,
            auto_next_study: false,
            song_journey: false,
            tension_to_morph: true,
            scene_wipe: 0.0,
            palette_colors: first,
            morph_target: second,
            palette_metrics,
            taste,
            editorial_palette_filter: true,
            auto_mood_palette: true,
            last_mood_signature: String::new(),
            snap_palette_once: false,
            role_shift: 0,
            seed: 1337,
            sediment_reset_counter: 0,
            needs_reset: true,
            solo_submodule: None,
            submodule_ratings: [SubmoduleRating::Neutral; SUBMODULE_COUNT],
            last_audio: AudioFrame::default(),
            status_toast: "Ready · Tab hides rail · ←/→ studies · Space palette".into(),
            display_palette: [[0.0; 4]; 5],
            display_palette_init: false,
            smoothed_tension: 0.0,
        }
    }

    /// Matches a cohesive `(Verse, Chorus)` palette suite to the track's detected key, BPM,
    /// brightness, and lyric sentiment — filtered strictly through the user's Taste Rubric.
    pub fn apply_song_mood(&mut self, mood: &SongMood, catalog: &[PalettePreset]) -> Option<usize> {
        let (v_idx, c_idx) = self.taste.match_palette_suite(mood, catalog, &self.palette_metrics)?;
        self.palette_colors = catalog[v_idx].colors.clone();
        self.morph_target = catalog[c_idx].colors.clone();
        self.last_mood_signature = format!("{}|{}", mood.key_label, mood.mood_tag);
        self.status_toast = format!(
            "Mood matched ({}): {} → {}",
            mood.summary(),
            catalog[v_idx].name,
            catalog[c_idx].name
        );
        Some(v_idx)
    }

    /// Picks a taste-ranked random palette (top 35% when Editorial Filter is ON; never culled).
    pub fn pick_next_taste_palette(&mut self, catalog: &[PalettePreset]) -> Option<usize> {
        if catalog.is_empty() {
            return None;
        }
        let ranked = self.taste.ranked_indices(catalog, &self.palette_metrics, true);
        if ranked.is_empty() {
            return None;
        }
        let pool_len = if self.editorial_palette_filter {
            (ranked.len() * 35 / 100).clamp(24, ranked.len())
        } else {
            ranked.len()
        };
        self.seed = self.seed.wrapping_add(104729);
        let pick_idx = ranked[(self.seed as usize) % pool_len];
        self.palette_colors = catalog[pick_idx].colors.clone();
        // Also pair a compatible high-ranked morph target so tension morph stays crisp
        let morph_idx = ranked[((self.seed >> 5) as usize + 7) % pool_len];
        self.morph_target = catalog[morph_idx].colors.clone();
        self.status_toast = format!(
            "Palette: {} ({}) · score {:+.2}",
            catalog[pick_idx].name,
            catalog[pick_idx].collection,
            self.taste.score(&catalog[pick_idx].id, &self.palette_metrics[pick_idx])
        );
        Some(pick_idx)
    }

    pub fn active_algo_mask(&self) -> u32 {
        let mut mask = 0u32;
        for (i, r) in self.submodule_ratings.iter().enumerate() {
            if *r != SubmoduleRating::Culled {
                mask |= 1u32 << (i as u32);
            }
        }
        if mask == 0 {
            1u32 // Safety fallback: keep M01 if user culled everything
        } else {
            mask
        }
    }

    pub fn format_curation_summary(&self) -> String {
        let favs: Vec<String> = SUBMODULES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.submodule_ratings[*i] == SubmoduleRating::Favorite)
            .map(|(_, m)| format!("{} {}", m.code, m.name))
            .collect();
        let culls: Vec<String> = SUBMODULES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.submodule_ratings[*i] == SubmoduleRating::Culled)
            .map(|(_, m)| format!("{} {}", m.code, m.name))
            .collect();
        format!(
            "Favorites ({}): {} | Culled ({}): {}",
            favs.len(),
            if favs.is_empty() { "none".into() } else { favs.join(", ") },
            culls.len(),
            if culls.is_empty() { "none".into() } else { culls.join(", ") }
        )
    }

    /// Switches study cleanly with a smooth Beat-1 GPU ordered-dither curtain wipe.
    pub fn switch_study(&mut self, next_idx: usize) {
        let clamped = next_idx % crate::studies::STUDY_COUNT;
        if clamped != self.study_idx {
            self.study_idx = clamped;
            self.scene_wipe = 1.0;
        }
        self.needs_reset = true;
    }

    /// Auto-Directed Song Journey Choreographer: maps labeled song sections
    /// (Intro, Verse, Pre-Chorus, Chorus, Bridge, Outro) to a cohesive, escalating
    /// visual arc across Patchwork, Landscape, Monolith, and Orbital studies.
    pub fn apply_song_journey(&mut self, section_label: &str, section_id: u32) {
        if !self.song_journey || self.solo_submodule.is_some() {
            return;
        }
        let lbl = section_label.to_lowercase();
        let pick_by_shader = |shader_ids: &[u32]| -> usize {
            let sid = shader_ids[(section_id as usize + (self.seed as usize % 7)) % shader_ids.len()];
            crate::studies::STUDIES
                .iter()
                .position(|s| s.shader_id == sid)
                .unwrap_or(0)
        };
        let next_idx = if lbl.contains("intro") {
            pick_by_shader(&[120, 127, 136]) // Alpine Panorama, Arctic Fjord, Lunar Mare
        } else if lbl.contains("pre") {
            pick_by_shader(&[148, 130, 144, 149]) // Broken Aqueduct, Concrete Aqueduct, Shattered Alpine, Glitched Citadel
        } else if lbl.contains("chorus") {
            pick_by_shader(&[145, 135, 146, 150, 121]) // Warped Eclipse, Ringed Gas Giant, Sheared Storm, Fractured Saturn, Solar Eclipse
        } else if lbl.contains("bridge") {
            pick_by_shader(&[140, 138, 147, 151]) // Entropy Melt, Binary Eclipse, Eroded Canyon, Rebuilding Station
        } else if lbl.contains("outro") {
            pick_by_shader(&[139, 120, 143]) // Orbital Station, Alpine Panorama, Decay & Mend
        } else if lbl.contains("verse") {
            pick_by_shader(&[114, 141, 104, 115]) // Stem Console, Torn Tape, Monolith Grid, Drum & Lead Quilt
        } else {
            pick_by_shader(&[120, 114, 144, 145, 148, 150, 140, 135])
        };
        self.switch_study(next_idx);
        let st = crate::studies::study_info(self.study_idx);
        self.status_toast = format!(
            "Journey §{} ({}) → {}",
            section_id + 1,
            if section_label.is_empty() { "Section" } else { section_label },
            st.name
        );
    }

    pub fn on_section_transition(&mut self) {
        let info = crate::studies::study_info(self.study_idx);
        let is_quilt = (info.shader_id >= 100 && info.shader_id <= 109)
            || (info.shader_id >= 114 && info.shader_id <= 116)
            || (info.shader_id >= 120 && info.shader_id <= 169);
        // For all 10 Patchwork Quilts (100-109), do NOT wipe the whole canvas or globally shift all colors:
        // individual patches mutate their own algorithm & palette shift via `section_id` while
        // untouched patches keep running & accumulating across multiple song sections!
        if !is_quilt {
            self.seed = self.seed.wrapping_add(7919);
            if self.auto_sediment_reset {
                self.sediment_reset_counter = self.sediment_reset_counter.wrapping_add(1);
                if info.series == crate::studies::StudySeries::Arc {
                    self.needs_reset = true;
                }
            }
            if self.auto_role_shift {
                self.role_shift = (self.role_shift + 1) % 5;
            }
        }
        if self.auto_next_study && !self.song_journey {
            self.switch_study(self.study_idx + 1);
        }
        self.status_toast = format!(
            "Section §{} · {} · tension {:.0}%",
            self.last_audio.section_id + 1,
            self.last_audio.phase.label(),
            self.last_audio.tension * 100.0
        );
    }

    pub fn evaluate(&mut self, audio: AudioFrame, time_sec: f32) -> FrameSignals {
        self.last_audio = audio;
        if audio.just_changed {
            self.on_section_transition();
        }

        // Advance crisp Beat-1 GPU ordered-dither scene wipe (~0.8s glide at 60 FPS)
        if self.scene_wipe > 0.0 {
            self.scene_wipe = (self.scene_wipe - 0.022).max(0.0);
        }

        // Heavily smooth tension so audio ripples NEVER cause strobe, layout jumps, or flicker.
        self.smoothed_tension += (audio.tension.clamp(0.0, 1.0) - self.smoothed_tension) * 0.03;
        let smooth_t = self.smoothed_tension;

        // `detail` MUST remain 100% locked to the user's slider — feeding raw treble/tension into
        // `detail` causes integer grid splits & band counts to flip back and forth on hi-hat hits!
        let detail = self.detail.clamp(0.0, 1.0);
        let intensity = (self.intensity * (0.82 + smooth_t * 0.36)).clamp(0.2, 2.0);

        let (raw_pal, palette_count) = if self.morph_enabled || (self.tension_to_morph && smooth_t > 0.04) {
            let wave = (time_sec * 0.28).sin() * 0.5 + 0.5;
            let t = if !self.morph_enabled && self.tension_to_morph {
                (smooth_t * 0.85).clamp(0.0, 1.0)
            } else {
                (wave * 0.75 + smooth_t * 0.25).clamp(0.0, 1.0)
            };
            let boost = smooth_t * 0.30 * self.chroma_overdrive;
            morph_palettes_oklch(&self.palette_colors, &self.morph_target, t, boost)
        } else {
            morph_palettes_oklch(&self.palette_colors, &self.palette_colors, 0.0, 0.0)
        };

        // Pre-apply role_shift onto the target palette and smoothly crossfade `display_palette`
        // so section transitions, role rotations, and palette picks glide instead of snapping.
        let cnt = palette_count.clamp(2, 5) as usize;
        let mut target_pal = [[0.0f32; 4]; 5];
        for i in 0..cnt {
            target_pal[i] = raw_pal[(i + self.role_shift as usize) % cnt];
        }
        if !self.display_palette_init || self.snap_palette_once {
            self.display_palette = target_pal;
            self.display_palette_init = true;
            self.snap_palette_once = false;
        } else {
            let rate = 0.024f32; // ~2.2s velvety crossfade at 60 FPS
            for i in 0..cnt {
                for ch in 0..4 {
                    self.display_palette[i][ch] += (target_pal[i][ch] - self.display_palette[i][ch]) * rate;
                }
            }
        }
        let palette = self.display_palette;

        let still_calm = if matches!(audio.phase, SongPhase::Still) { 0.88 } else { 1.0 };
        // Constant-velocity feel: no raw `audio.onset` beat-lurching!
        let time_scale = (self.speed * (0.95 + smooth_t * 0.10) * still_calm).clamp(0.15, 2.5);

        FrameSignals {
            palette,
            palette_count,
            role_shift: 0,
            intensity,
            detail,
            sediment: self.sediment.clamp(0.0, 1.0),
            time_scale,
        }
    }
}
