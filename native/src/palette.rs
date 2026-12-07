use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct SongMood {
    /// -1.0 (minor / dark / nocturnal) .. +1.0 (major / bright / warm)
    pub valence: f32,
    /// 0.0 (slow / calm) .. 1.0 (fast / high energy)
    pub arousal: f32,
    /// 0.0 (sub-heavy / dark) .. 1.0 (bright / airy)
    pub brightness: f32,
    pub bpm: f32,
    pub key_label: String,
    pub mood_tag: String,
}

impl SongMood {
    pub fn summary(&self) -> String {
        format!(
            "{} · {:.0} BPM · {} (val {:+.2}, energy {:.0}%)",
            if self.key_label.is_empty() { "Analyzing" } else { &self.key_label },
            self.bpm,
            if self.mood_tag.is_empty() { "Balanced" } else { &self.mood_tag },
            self.valence,
            self.arousal * 100.0
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PalettePreset {
    pub id: String,
    pub name: String,
    pub collection: String,
    pub colors: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct PaletteMetrics {
    pub min_l: f32,
    pub max_l: f32,
    pub l_span: f32,
    pub swamp_ratio: f32,
    pub neutral_ratio: f32,
    pub max_chroma: f32,
    pub mean_chroma: f32,
    pub warmth: f32,
    pub editorial_base: f32,
}

impl PaletteMetrics {
    /// 8 normalized OKLCH features used by the online A/B Taste Rubric.
    pub fn features(&self) -> [f32; 8] {
        [
            (self.l_span - 0.65) * 2.0,               // 0: contrast span
            (0.25 - self.min_l) * 3.0,                // 1: deep dark ink anchor
            -self.swamp_ratio * 2.5,                  // 2: anti-olive / anti-brown
            (self.neutral_ratio - 0.35) * 2.0,        // 3: monochrome / neutral discipline
            (self.max_chroma - 0.14) * 4.0,           // 4: peak accent punch
            (0.10 - self.mean_chroma) * 4.0,          // 5: low average chroma (restraint)
            self.warmth,                              // 6: warm (+1) vs cool (-1)
            (self.max_l - 0.80) * 2.5,                // 7: crisp bright highlight/paper
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalGrammar {
    RadioactiveStock,
    ChromaticShadow,
    MineralTension,
    NocturneAcid,
}

impl SignalGrammar {
    pub const ALL: [SignalGrammar; 4] = [
        SignalGrammar::RadioactiveStock,
        SignalGrammar::ChromaticShadow,
        SignalGrammar::MineralTension,
        SignalGrammar::NocturneAcid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::RadioactiveStock => "Radioactive stock",
            Self::ChromaticShadow => "Chromatic shadow",
            Self::MineralTension => "Mineral tension",
            Self::NocturneAcid => "Nocturne acid",
        }
    }
}

/// Sorts palette hex stops strictly ascending by OKLCH Lightness (dark ink -> bright highlight).
/// Eliminates optical mud from scrambled Bayer dithering and mid-morph gray collapse!
pub fn sort_palette_by_lightness(colors: &[String]) -> Vec<String> {
    let mut keyed: Vec<(f32, String)> = colors
        .iter()
        .map(|hex| (srgb_to_oklch(hex_to_srgb(hex))[0], hex.clone()))
        .collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    keyed.into_iter().map(|(_, hex)| hex).collect()
}

/// Computes perceptual OKLCH metrics & default editorial score for any 2–5 color palette.
pub fn compute_palette_metrics(colors: &[String]) -> PaletteMetrics {
    if colors.is_empty() {
        return PaletteMetrics {
            min_l: 0.0,
            max_l: 1.0,
            l_span: 1.0,
            swamp_ratio: 0.0,
            neutral_ratio: 1.0,
            max_chroma: 0.0,
            mean_chroma: 0.0,
            warmth: 0.0,
            editorial_base: 0.0,
        };
    }
    let lchs: Vec<[f32; 3]> = colors.iter().map(|c| srgb_to_oklch(hex_to_srgb(c))).collect();
    let n = lchs.len() as f32;
    let min_l = lchs.iter().map(|x| x[0]).fold(1.0f32, f32::min);
    let max_l = lchs.iter().map(|x| x[0]).fold(0.0f32, f32::max);
    let l_span = (max_l - min_l).clamp(0.0, 1.0);
    let max_chroma = lchs.iter().map(|x| x[1]).fold(0.0f32, f32::max);
    let mean_chroma = lchs.iter().map(|x| x[1]).sum::<f32>() / n;
    let neutral_count = lchs.iter().filter(|x| x[1] < 0.065).count() as f32;
    let neutral_ratio = neutral_count / n;

    // Olive / ochre / swamp-green mud zone: H in [55..145], mid-low L [0.18..0.74], mid C [0.035..0.18]
    let swamp_count = lchs
        .iter()
        .filter(|x| x[2] >= 55.0 && x[2] <= 145.0 && x[0] >= 0.18 && x[0] <= 0.74 && x[1] >= 0.035 && x[1] <= 0.18)
        .count() as f32;
    let swamp_ratio = swamp_count / n;

    // Warm (+1: red/orange/yellow ~20..85 deg) vs Cool (-1: cyan/blue/indigo ~195..275 deg)
    let mut warm_sum = 0.0f32;
    let mut chroma_sum = 0.001f32;
    for lch in &lchs {
        let rad = (lch[2] - 45.0).to_radians();
        warm_sum += rad.cos() * lch[1];
        chroma_sum += lch[1];
    }
    let warmth = (warm_sum / chroma_sum).clamp(-1.0, 1.0);

    // Default Editorial / Brutalist Quality Prior:
    // + rewards crisp contrast span, deep dark ink anchor, neutral discipline
    // - strongly penalizes olive/brown swamp tones, washed-out no-dark palettes, and all-clashing saturation
    let dark_bonus = if min_l <= 0.22 { 0.75 } else { -(min_l - 0.22) * 3.5 };
    let contrast_bonus = (l_span - 0.58) * 2.2;
    let swamp_penalty = swamp_ratio * 3.2;
    let clash_penalty = if mean_chroma > 0.14 { (mean_chroma - 0.14) * 6.0 } else { 0.0 };
    let editorial_base = dark_bonus + contrast_bonus + neutral_ratio * 0.45 - swamp_penalty - clash_penalty;

    PaletteMetrics {
        min_l,
        max_l,
        l_span,
        swamp_ratio,
        neutral_ratio,
        max_chroma,
        mean_chroma,
        warmth,
        editorial_base,
    }
}

/// Persistent A/B Palette Taste Rubric (saved locally under `native/.local/palette_taste.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TasteProfile {
    pub weights: [f32; 8],
    pub elo: HashMap<String, f32>,
    pub starred: HashSet<String>,
    pub culled: HashSet<String>,
    pub comparisons: u32,
}

impl TasteProfile {
    fn local_path() -> PathBuf {
        let mut p = PathBuf::from("native/.local");
        if !PathBuf::from("native").exists() {
            p = PathBuf::from(".local");
        }
        p.join("palette_taste.json")
    }

    pub fn load_local() -> Self {
        let path = Self::local_path();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(prof) = serde_json::from_str::<Self>(&raw) {
                return prof;
            }
        }
        Self::default()
    }

    pub fn save_local(&self) {
        let path = Self::local_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, json);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
        self.save_local();
    }

    pub fn is_starred(&self, id: &str) -> bool {
        self.starred.contains(id)
    }

    pub fn is_culled(&self, id: &str) -> bool {
        self.culled.contains(id)
    }

    pub fn score(&self, id: &str, m: &PaletteMetrics) -> f32 {
        if self.culled.contains(id) {
            return -10.0;
        }
        let feats = m.features();
        let learned: f32 = self.weights.iter().zip(feats.iter()).map(|(w, f)| w * f).sum();
        let elo_delta = (self.elo.get(id).copied().unwrap_or(1000.0) - 1000.0) * 0.004;
        let star_bonus = if self.starred.contains(id) { 1.4 } else { 0.0 };
        m.editorial_base + learned + elo_delta + star_bonus
    }

    /// Updates Elo and nudges the 8-feature OKLCH taste vector toward winner and away from loser.
    pub fn record_duel(
        &mut self,
        winner_id: &str,
        loser_id: &str,
        wm: &PaletteMetrics,
        lm: &PaletteMetrics,
    ) {
        let rw = self.elo.get(winner_id).copied().unwrap_or(1000.0);
        let rl = self.elo.get(loser_id).copied().unwrap_or(1000.0);
        let expected_w = 1.0 / (1.0 + 10.0f32.powf((rl - rw) / 400.0));
        let k = 32.0;
        self.elo.insert(winner_id.to_string(), rw + k * (1.0 - expected_w));
        self.elo.insert(loser_id.to_string(), rl - k * (1.0 - expected_w));

        let wf = wm.features();
        let lf = lm.features();
        let lr = 0.12f32;
        for i in 0..8 {
            self.weights[i] = (self.weights[i] + lr * (wf[i] - lf[i])).clamp(-2.5, 2.5);
        }
        self.culled.remove(winner_id);
        self.comparisons = self.comparisons.saturating_add(1);
        self.save_local();
    }

    pub fn toggle_star(&mut self, id: &str, m: &PaletteMetrics) -> bool {
        if self.starred.remove(id) {
            self.save_local();
            return false;
        }
        self.culled.remove(id);
        self.starred.insert(id.to_string());
        let f = m.features();
        for i in 0..8 {
            self.weights[i] = (self.weights[i] + 0.09 * f[i]).clamp(-2.5, 2.5);
        }
        self.save_local();
        true
    }

    pub fn toggle_cull(&mut self, id: &str, m: &PaletteMetrics) -> bool {
        if self.culled.remove(id) {
            self.save_local();
            return false;
        }
        self.starred.remove(id);
        self.culled.insert(id.to_string());
        let f = m.features();
        for i in 0..8 {
            self.weights[i] = (self.weights[i] - 0.11 * f[i]).clamp(-2.5, 2.5);
        }
        self.save_local();
        true
    }

    /// Plain-English summary of what the A/B taste rubric has learned so far.
    pub fn describe_rubric(&self) -> String {
        if self.comparisons == 0 && self.starred.is_empty() && self.culled.is_empty() {
            return "Editorial prior active: high contrast · deep ink · anti-olive".into();
        }
        let mut traits = Vec::new();
        if self.weights[0] > 0.12 { traits.push("High contrast"); }
        if self.weights[1] > 0.12 { traits.push("Deep ink"); }
        if self.weights[2] > 0.08 { traits.push("Anti-olive/brown"); }
        if self.weights[3] > 0.12 { traits.push("Monochrome discipline"); }
        else if self.weights[3] < -0.15 { traits.push("Chromatic"); }
        if self.weights[4] > 0.12 { traits.push("Punchy accent"); }
        if self.weights[5] > 0.12 { traits.push("Restrained saturation"); }
        if self.weights[6] > 0.15 { traits.push("Warm hues"); }
        else if self.weights[6] < -0.15 { traits.push("Cool hues"); }
        if traits.is_empty() {
            format!("Learning ({} duels · ★{} · ✕{})", self.comparisons, self.starred.len(), self.culled.len())
        } else {
            format!("Prefers: {}", traits.join(" · "))
        }
    }

    /// Selects a cohesive `(verse_idx, chorus_idx)` palette suite matched to the track's
    /// musical key, tempo/arousal, spectral brightness, and lyric sentiment — strictly
    /// filtered through the user's top non-culled taste-ranked palettes.
    pub fn match_palette_suite(
        &self,
        mood: &SongMood,
        catalog: &[PalettePreset],
        metrics: &[PaletteMetrics],
    ) -> Option<(usize, usize)> {
        let ranked = self.ranked_indices(catalog, metrics, true);
        if ranked.is_empty() {
            return None;
        }
        // Restrict strictly to the user's top 35% taste-approved palettes (never ugly/culled!)
        let pool_len = (ranked.len() * 35 / 100).clamp(12, ranked.len());
        let pool = &ranked[..pool_len];

        let target_warmth = mood.valence * 0.75;
        let verse_chroma = 0.06 + mood.arousal * 0.10;
        let chorus_chroma = (verse_chroma + 0.07).min(0.28);
        let target_min_l = 0.08 + mood.brightness * 0.10;

        let mut best_verse = (f32::NEG_INFINITY, pool[0]);
        for &idx in pool {
            let m = &metrics[idx];
            let taste_s = self.score(&catalog[idx].id, m) * 0.35;
            let warm_fit = 1.0 - (m.warmth - target_warmth).abs();
            let chroma_fit = 1.0 - ((m.max_chroma - verse_chroma).abs() * 3.5).min(1.5);
            let dark_fit = 1.0 - ((m.min_l - target_min_l).abs() * 4.0).min(1.2);
            let total = taste_s + warm_fit * 0.85 + chroma_fit * 0.75 + dark_fit * 0.55;
            if total > best_verse.0 {
                best_verse = (total, idx);
            }
        }

        // Pick a cohesive Chorus sibling: similar hue temperature, stronger accent & contrast
        let vm = &metrics[best_verse.1];
        let mut best_chorus = (f32::NEG_INFINITY, best_verse.1);
        for &idx in pool {
            if idx == best_verse.1 {
                continue;
            }
            let m = &metrics[idx];
            let taste_s = self.score(&catalog[idx].id, m) * 0.30;
            let sibling_warm = 1.0 - (m.warmth - vm.warmth).abs();
            let punch_fit = 1.0 - ((m.max_chroma - chorus_chroma).abs() * 3.5).min(1.5);
            let contrast_lift = (m.l_span - vm.l_span).clamp(-0.1, 0.25) * 1.6;
            let total = taste_s + sibling_warm * 1.1 + punch_fit * 0.9 + contrast_lift;
            if total > best_chorus.0 {
                best_chorus = (total, idx);
            }
        }
        Some((best_verse.1, best_chorus.1))
    }

    /// Returns catalog indices sorted descending by taste score (excluding culled if `exclude_culled`).
    pub fn ranked_indices(
        &self,
        catalog: &[PalettePreset],
        metrics: &[PaletteMetrics],
        exclude_culled: bool,
    ) -> Vec<usize> {
        let mut pairs: Vec<(usize, f32)> = catalog
            .iter()
            .enumerate()
            .filter(|(_, p)| !exclude_culled || !self.culled.contains(&p.id))
            .map(|(i, p)| (i, self.score(&p.id, &metrics[i])))
            .collect();
        pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
        pairs.into_iter().map(|(i, _)| i).collect()
    }
}

pub fn load_catalog() -> Vec<PalettePreset> {
    let raw = include_str!("../assets/palettes.json");
    let mut pals: Vec<PalettePreset> = serde_json::from_str(raw).unwrap_or_else(|_| {
        vec![PalettePreset {
            id: "fallback".into(),
            name: "Signal Default".into(),
            collection: "signal".into(),
            colors: vec![
                "#101216".into(),
                "#2c3442".into(),
                "#667891".into(),
                "#d4dde8".into(),
                "#ff4d2e".into(),
            ],
        }]
    });
    // Sort every palette strictly ascending by OKLCH Lightness so Bayer 4x4 dithering
    // and OKLCH palette morphs are 100% luminance-monotonic (zero optical brown mud!).
    for p in &mut pals {
        p.colors = sort_palette_by_lightness(&p.colors);
    }
    pals
}

pub fn hex_to_srgb(hex: &str) -> [f32; 3] {
    let s = hex.trim_start_matches('#');
    if s.len() < 6 {
        return [0.0, 0.0, 0.0];
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0) as f32 / 255.0;
    [r, g, b]
}

pub fn srgb_to_hex(rgb: [f32; 3]) -> String {
    let r = (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn srgb_to_lin(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn lin_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_to_oklch(rgb: [f32; 3]) -> [f32; 3] {
    let r = srgb_to_lin(rgb[0]);
    let g = srgb_to_lin(rgb[1]);
    let b = srgb_to_lin(rgb[2]);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let big_l = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let bk = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let c = (a * a + bk * bk).sqrt();
    let mut h = bk.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    [big_l, c, h]
}

pub fn oklch_to_srgb(lch: [f32; 3]) -> [f32; 3] {
    let big_l = lch[0].clamp(0.0, 1.0);
    let c = lch[1].max(0.0);
    let h_rad = lch[2].to_radians();
    let a = c * h_rad.cos();
    let bk = c * h_rad.sin();
    let l_ = big_l + 0.3963377774 * a + 0.2158037573 * bk;
    let m_ = big_l - 0.1055613458 * a - 0.0638541728 * bk;
    let s_ = big_l - 0.0894841775 * a - 1.2914855480 * bk;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
    [lin_to_srgb(r), lin_to_srgb(g), lin_to_srgb(b)]
}

/// Morphs two 2–5 color palettes smoothly in OKLCH space with optional chroma overdrive.
/// Both palettes are luminance-aligned before morphing to prevent mid-transition brown/gray mud.
pub fn morph_palettes_oklch(
    a: &[String],
    b: &[String],
    t: f32,
    chroma_boost: f32,
) -> ([[f32; 4]; 5], u32) {
    let t = t.clamp(0.0, 1.0);
    let count = a.len().clamp(2, 5);
    let sa = sort_palette_by_lightness(a);
    let sb = sort_palette_by_lightness(b);
    let mut out = [[0.0, 0.0, 0.0, 1.0]; 5];
    for i in 0..5 {
        let idx_a = i.min(sa.len().saturating_sub(1));
        let idx_b = i.min(sb.len().saturating_sub(1));
        let ca = srgb_to_oklch(hex_to_srgb(&sa[idx_a]));
        let cb = srgb_to_oklch(hex_to_srgb(&sb[idx_b]));
        let mut dh = cb[2] - ca[2];
        if dh > 180.0 {
            dh -= 360.0;
        }
        if dh < -180.0 {
            dh += 360.0;
        }
        let l = ca[0] + (cb[0] - ca[0]) * t;
        let c = ((ca[1] + (cb[1] - ca[1]) * t) * (1.0 + chroma_boost.clamp(0.0, 1.0) * 0.65))
            .min(0.37);
        let h = (ca[2] + dh * t).rem_euclid(360.0);
        let rgb = oklch_to_srgb([l, c, h]);
        out[i] = [rgb[0], rgb[1], rgb[2], 1.0];
    }
    (out, count as u32)
}

/// Deterministic Signal Palette Forge generating 5-color asymmetrical palettes in OKLCH.
pub fn forge_signal_palette(grammar: SignalGrammar, seed: u32) -> Vec<String> {
    let mut state = seed ^ 0x9e3779b9;
    let mut next_f = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.0
    };
    let base_hue = next_f() * 360.0;
    let specs: [[f32; 3]; 5] = match grammar {
        SignalGrammar::RadioactiveStock => [
            [0.14, 0.015, base_hue],
            [0.29, 0.03, (base_hue + 14.0) % 360.0],
            [0.54, 0.04, (base_hue + 28.0) % 360.0],
            [0.72, 0.26, (base_hue + 172.0) % 360.0],
            [0.86, 0.03, (base_hue + 40.0) % 360.0],
        ],
        SignalGrammar::ChromaticShadow => [
            [0.16, 0.09, base_hue],
            [0.32, 0.14, (base_hue + 24.0) % 360.0],
            [0.52, 0.16, (base_hue + 52.0) % 360.0],
            [0.76, 0.11, (base_hue + 195.0) % 360.0],
            [0.94, 0.06, (base_hue + 210.0) % 360.0],
        ],
        SignalGrammar::MineralTension => [
            [0.15, 0.02, base_hue],
            [0.36, 0.045, (base_hue + 18.0) % 360.0],
            [0.58, 0.055, (base_hue + 32.0) % 360.0],
            [0.74, 0.22, (base_hue + 145.0) % 360.0],
            [0.86, 0.04, (base_hue + 45.0) % 360.0],
        ],
        SignalGrammar::NocturneAcid => [
            [0.11, 0.03, base_hue],
            [0.24, 0.08, (base_hue + 35.0) % 360.0],
            [0.46, 0.14, (base_hue + 70.0) % 360.0],
            [0.78, 0.19, (base_hue + 110.0) % 360.0],
            [0.92, 0.24, (base_hue + 125.0) % 360.0],
        ],
    };
    let raw: Vec<String> = specs.iter().map(|&lch| srgb_to_hex(oklch_to_srgb(lch))).collect();
    sort_palette_by_lightness(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_1000_luminance_sorted_palettes() {
        let cat = load_catalog();
        assert_eq!(cat.len(), 1000);
        for p in &cat {
            assert!(p.colors.len() >= 2 && p.colors.len() <= 5);
            let ls: Vec<f32> = p.colors.iter().map(|c| srgb_to_oklch(hex_to_srgb(c))[0]).collect();
            for w in ls.windows(2) {
                assert!(w[0] <= w[1] + 1e-4, "palette {} not luminance-sorted: {:?}", p.name, ls);
            }
        }
    }

    #[test]
    fn editorial_prior_penalizes_swamp_and_rewards_crisp_contrast() {
        let crisp = vec!["#0a0b0d".into(), "#30343c".into(), "#7c8491".into(), "#e8ecf2".into(), "#ff3b2e".into()];
        let swamp = vec!["#42392f".into(), "#685c32".into(), "#8a7f4d".into(), "#a2965a".into(), "#beb278".into()];
        let mc = compute_palette_metrics(&crisp);
        let ms = compute_palette_metrics(&swamp);
        assert!(mc.editorial_base > ms.editorial_base + 1.0, "crisp={} swamp={}", mc.editorial_base, ms.editorial_base);
    }

    #[test]
    fn oklch_morph_and_forge_produce_valid_colors() {
        let p1 = forge_signal_palette(SignalGrammar::NocturneAcid, 42);
        let p2 = forge_signal_palette(SignalGrammar::RadioactiveStock, 99);
        assert_eq!(p1.len(), 5);
        let (morphed, count) = morph_palettes_oklch(&p1, &p2, 0.5, 0.4);
        assert_eq!(count, 5);
        for rgba in morphed {
            assert!(rgba.iter().all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0));
        }
    }
}
