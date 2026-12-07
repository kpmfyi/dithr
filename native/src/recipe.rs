//! Versioned native recipe & desktop app preference persistence.
//!
//! `NativeRecipe` captures the exact visual look (study by stable `shader_id`,
//! discrete 2–5 hex palette colors, dither/sediment/pixel-scale settings, and
//! organic shape mask) so presets remain portable across future forks and CLI
//! renders regardless of catalog ordering. All loaded values are validated and
//! clamped before use.

use crate::signal_bus::SignalBus;
use crate::studies::STUDIES;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const NATIVE_RECIPE_VERSION: &str = "1.0.0";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NativeRecipe {
    #[serde(default = "default_version")]
    pub version: String,
    pub shader_id: u32,
    pub palette_colors: Vec<String>,
    #[serde(default = "default_pixel_scale")]
    pub pixel_scale: u32,
    #[serde(default = "default_dither_mode")]
    pub dither_mode: u32,
    #[serde(default)]
    pub sediment_mode: u32,
    #[serde(default = "default_sediment")]
    pub sediment: f32,
    #[serde(default = "default_intensity")]
    pub intensity: f32,
    #[serde(default = "default_detail")]
    pub detail: f32,
    #[serde(default = "default_speed")]
    pub speed: f32,
    #[serde(default = "default_audio_gain")]
    pub audio_gain: f32,
    #[serde(default = "default_player_reactivity")]
    pub player_reactivity: f32,
    #[serde(default)]
    pub role_shift: u32,
    #[serde(default)]
    pub player_mask_mode: u32,
}

fn default_version() -> String {
    NATIVE_RECIPE_VERSION.into()
}
fn default_pixel_scale() -> u32 {
    4
}
fn default_dither_mode() -> u32 {
    1
}
fn default_sediment() -> f32 {
    0.72
}
fn default_intensity() -> f32 {
    1.0
}
fn default_detail() -> f32 {
    0.5
}
fn default_speed() -> f32 {
    1.0
}
fn default_audio_gain() -> f32 {
    1.25
}
fn default_player_reactivity() -> f32 {
    1.15
}

fn is_valid_hex_color(s: &str) -> bool {
    let hex = s.trim();
    hex.len() == 7 && hex.starts_with('#') && hex[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn clamp_finite(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        fallback
    }
}

impl NativeRecipe {
    pub fn from_bus(bus: &SignalBus, player_mask_mode: u32) -> Self {
        let sid = STUDIES
            .get(bus.study_idx)
            .map(|s| s.shader_id)
            .unwrap_or_else(|| STUDIES[0].shader_id);
        Self {
            version: NATIVE_RECIPE_VERSION.into(),
            shader_id: sid,
            palette_colors: bus.palette_colors.clone(),
            pixel_scale: bus.pixel_scale,
            dither_mode: bus.dither_mode,
            sediment_mode: bus.sediment_mode,
            sediment: bus.sediment,
            intensity: bus.intensity,
            detail: bus.detail,
            speed: bus.speed,
            audio_gain: bus.audio_gain,
            player_reactivity: bus.player_reactivity,
            role_shift: bus.role_shift,
            player_mask_mode,
        }
        .validated()
    }

    /// Sanitize untrusted recipe input (clamps numeric ranges, validates study ID & 2–5 hex colors).
    pub fn validated(mut self) -> Self {
        if self.version.trim().is_empty() {
            self.version = NATIVE_RECIPE_VERSION.into();
        }
        if !STUDIES.iter().any(|s| s.shader_id == self.shader_id) {
            self.shader_id = STUDIES[0].shader_id;
        }
        self.palette_colors = self
            .palette_colors
            .into_iter()
            .filter(|c| is_valid_hex_color(c))
            .take(5)
            .collect();
        self.pixel_scale = self.pixel_scale.clamp(1, 16);
        self.dither_mode = self.dither_mode.min(4);
        self.sediment_mode = self.sediment_mode.min(3);
        self.sediment = clamp_finite(self.sediment, 0.0, 1.0, default_sediment());
        self.intensity = clamp_finite(self.intensity, 0.1, 2.0, default_intensity());
        self.detail = clamp_finite(self.detail, 0.0, 1.0, default_detail());
        self.speed = clamp_finite(self.speed, 0.1, 3.0, default_speed());
        self.audio_gain = clamp_finite(self.audio_gain, 0.1, 4.0, default_audio_gain());
        self.player_reactivity = clamp_finite(self.player_reactivity, 0.25, 2.5, default_player_reactivity());
        self.role_shift %= 5;
        self.player_mask_mode = self.player_mask_mode.min(10);
        self
    }

    /// Apply a validated recipe onto a live `SignalBus`, returning the resolved `player_mask_mode`.
    pub fn apply_to_bus(&self, bus: &mut SignalBus) -> u32 {
        let r = self.clone().validated();
        if let Some(idx) = STUDIES.iter().position(|s| s.shader_id == r.shader_id) {
            bus.study_idx = idx;
            bus.needs_reset = true;
        }
        if r.palette_colors.len() >= 2 {
            bus.palette_colors = r.palette_colors;
            bus.snap_palette_once = true;
        }
        bus.pixel_scale = r.pixel_scale;
        bus.dither_mode = r.dither_mode;
        bus.sediment_mode = r.sediment_mode;
        bus.sediment = r.sediment;
        bus.intensity = r.intensity;
        bus.detail = r.detail;
        bus.speed = r.speed;
        bus.audio_gain = r.audio_gain;
        bus.player_reactivity = r.player_reactivity;
        bus.role_shift = r.role_shift;
        r.player_mask_mode
    }
}

/// Persisted desktop shell preferences + last active visual recipe.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppPreferences {
    pub recipe: NativeRecipe,
    #[serde(default)]
    pub player_mode: bool,
    #[serde(default)]
    pub live_audio_mode: bool,
    #[serde(default = "default_true")]
    pub auto_hide_dock_live: bool,
    #[serde(default = "default_true")]
    pub auto_shape_choreo: bool,
    #[serde(default = "default_true")]
    pub show_lyrics: bool,
    #[serde(default)]
    pub always_on_top: bool,
}

fn default_true() -> bool {
    true
}

impl AppPreferences {
    pub fn state_path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        #[cfg(target_os = "macos")]
        {
            Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Dithr")
                    .join("state.json"),
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            Some(PathBuf::from(home).join(".config").join("dithr").join("state.json"))
        }
    }

    pub fn load() -> Option<Self> {
        let path = Self::state_path()?;
        let raw = std::fs::read_to_string(path).ok()?;
        let mut prefs: Self = serde_json::from_str(&raw).ok()?;
        prefs.recipe = prefs.recipe.validated();
        Some(prefs)
    }

    pub fn save(&self) {
        let Some(path) = Self::state_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut clean = self.clone();
        clean.recipe = clean.recipe.validated();
        if let Ok(json) = serde_json::to_string_pretty(&clean) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_untrusted_recipe_ranges_and_colors() {
        let bad = NativeRecipe {
            version: "".into(),
            shader_id: 999_999,
            palette_colors: vec![
                "#101218".into(),
                "not-a-color".into(),
                "#f45c42".into(),
                "#f6f4ee".into(),
                "#112233".into(),
                "#445566".into(),
                "#778899".into(),
            ],
            pixel_scale: 0,
            dither_mode: 99,
            sediment_mode: 99,
            sediment: f32::NAN,
            intensity: 50.0,
            detail: -2.0,
            speed: f32::INFINITY,
            audio_gain: 0.0,
            player_reactivity: 9.0,
            role_shift: 7,
            player_mask_mode: 42,
        };
        let clean = bad.validated();
        assert_eq!(clean.version, NATIVE_RECIPE_VERSION);
        assert_eq!(clean.shader_id, STUDIES[0].shader_id);
        assert_eq!(clean.palette_colors.len(), 5);
        assert!(clean.palette_colors.iter().all(|c| is_valid_hex_color(c)));
        assert_eq!(clean.pixel_scale, 1);
        assert_eq!(clean.dither_mode, 4);
        assert_eq!(clean.sediment_mode, 3);
        assert!((clean.sediment - 0.72).abs() < 1e-5);
        assert!((clean.intensity - 2.0).abs() < 1e-5);
        assert!((clean.detail - 0.0).abs() < 1e-5);
        assert!((clean.speed - 1.0).abs() < 1e-5);
        assert!((clean.audio_gain - 0.1).abs() < 1e-5);
        assert!((clean.player_reactivity - 2.5).abs() < 1e-5);
        assert_eq!(clean.role_shift, 2);
        assert_eq!(clean.player_mask_mode, 10);
    }

    #[test]
    fn recipe_roundtrips_json() {
        let r = NativeRecipe {
            version: NATIVE_RECIPE_VERSION.into(),
            shader_id: STUDIES[2].shader_id,
            palette_colors: vec!["#101218".into(), "#f45c42".into(), "#f6f4ee".into()],
            pixel_scale: 4,
            dither_mode: 1,
            sediment_mode: 0,
            sediment: 0.72,
            intensity: 1.0,
            detail: 0.5,
            speed: 1.0,
            audio_gain: 1.25,
            player_reactivity: 1.15,
            role_shift: 0,
            player_mask_mode: 5,
        };
        let json = serde_json::to_string(&r).unwrap();
        let parsed: NativeRecipe = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.validated(), r);
    }
}
