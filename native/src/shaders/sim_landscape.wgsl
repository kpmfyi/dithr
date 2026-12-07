// =============================================================================
// Series 1: LANDSCAPE PATCHWORK (Studies 120–129) — Shared-Panorama Lens Quilts
//
// Designed for immediate Frame-1 live-projection impact:
//   - Renders ONE monumental, full-screen 4-layer parallax natural panorama
//     (Alpine Peaks, Solar Eclipse Horizon, Storm Sea, Desert Monolith, Arctic Glacier)
//   - Slices that continuous panorama through a Brutalist patchwork grid where
//     each bay acts as a distinct optical/printmaking lens:
//       0: Base Halftone Print (Bayer 4x4)
//       1: Negative Ink Plate (Polarity-Inverted 1-Bit / Checker)
//       2: 1.85x Telephoto Horizon Crop (Magnified Ridge / Crest Detail)
//       3: Broken-LCD Pixel-Sort Tear (Live 10 Hz Horizontal Pixel-Sorting)
//       4: Film-Strip Parallax Offset (Clean Architectural Horizon Slip)
//       5: Swiss Topographic & Weather Plate (Contour Lines + Snow/Rain + Crosshairs)
//
// Zero flicker, sealed patch walls, Beat-1 tempo-locked parallax & selective
// ~1/3 per-section lens mutation with smooth 2.2s OKLCH palette crossfade.
// =============================================================================

// -----------------------------------------------------------------------------
// High-Craft Multi-Octave Geological & Atmospheric Noise Primitives
// -----------------------------------------------------------------------------

fn ridged_mtn(x: f32, rf: f32) -> f32 {
    let n1 = 1.0 - abs(noise2(vec2<f32>(x * 1.6 + rf, rf * 0.7)) * 2.0 - 1.0);
    let n2 = 1.0 - abs(noise2(vec2<f32>(x * 3.8 + rf * 1.7, rf * 1.3)) * 2.0 - 1.0);
    let n3 = 1.0 - abs(noise2(vec2<f32>(x * 8.5 + rf * 2.9, rf * 0.4)) * 2.0 - 1.0);
    let n4 = 1.0 - abs(noise2(vec2<f32>(x * 18.0 + rf * 4.1, rf * 1.9)) * 2.0 - 1.0);
    return clamp(n1 * 0.50 + n2 * 0.28 + n3 * 0.14 + n4 * 0.08, 0.0, 1.0);
}

fn pine_crest(x: f32, rf: f32) -> f32 {
    let base = noise2(vec2<f32>(x * 2.1 + rf, rf * 0.5)) * 0.18;
    let t_id = floor(x * 36.0 + rf * 7.0);
    let t_f = fract(x * 36.0 + rf * 7.0);
    let th = 0.025 + hash_f2(vec2<f32>(t_id, rf)) * 0.065;
    let spire = (1.0 - abs(t_f * 2.0 - 1.0)) * th;
    return base + spire;
}

fn mesa_terrace(x: f32, rf: f32) -> f32 {
    let raw = noise2(vec2<f32>(x * 2.4 + rf, rf * 0.9));
    // Crisp flat-topped plateau quantization
    let q = floor(raw * 4.0) / 4.0;
    let edge = smoothstep(0.0, 0.18, fract(raw * 4.0));
    return clamp(q + edge * 0.12, 0.0, 1.0);
}

fn ocean_swell(x: f32, bp: f32, speed: f32, freq: f32, rf: f32) -> f32 {
    let ph = x * freq + bp * speed + rf;
    let s1 = pow(0.5 + 0.5 * sin(ph), 2.0);
    let s2 = sin(ph * 2.13 + 1.4) * 0.22;
    return clamp(s1 * 0.78 + s2 * 0.22, 0.0, 1.0);
}

// -----------------------------------------------------------------------------
// 5 Monumental 4-Layer Parallax Panoramas (Instant Album-Cover Scale!)
// Returns crisp tonal value in [0.02..0.98] for any full-screen `uv`.
// -----------------------------------------------------------------------------

fn eval_panorama(biome: u32, uv: vec2<f32>, sz: vec2<i32>, bp: f32, age: f32, rf: f32) -> f32 {
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    let drift_far = bp * 0.003;
    let drift_mid = bp * 0.007;
    let drift_fg  = bp * 0.013;

    // -------------------------------------------------------------------------
    // BIOME 0: ALPINE PANORAMA (4-Layer Receding Peaks + Moon Haze + Glacial Lake)
    // -------------------------------------------------------------------------
    if (biome == 0u) {
        let lake_y = 0.77;
        let is_lake = uv.y > lake_y;
        let sample_y = select(uv.y, lake_y - (uv.y - lake_y) * 1.45, is_lake);
        let ripple = select(0.0, sin(uv.y * 140.0 + bp * 0.4) * 0.006, is_lake);
        let sx = uv.x + ripple;

        // Atmospheric sky gradient (bright horizon haze -> deep zenith)
        var sig = clamp(0.18 + smoothstep(0.0, 0.76, sample_y) * 0.78, 0.06, 0.96);

        // Soft high moon disc
        let moon_d = length(vec2<f32>((sx - 0.72) * aspect, sample_y - 0.22));
        if (moon_d < 0.085) { sig = 0.97; }
        else if (moon_d < 0.14) { sig = max(sig, 0.74); }

        // Layer 1 (Far misty peaks): light halftone silhouette
        let far_h = 0.62 - ridged_mtn(sx * 1.1 + drift_far, rf) * 0.44;
        if (sample_y >= far_h) {
            sig = mix(0.68, 0.50, clamp((sample_y - far_h) * 4.0, 0.0, 1.0));
        }

        // Layer 2 (Mid alpine range): rich mid-dark ridge + crisp snow-lit crest
        let mid_h = 0.70 - ridged_mtn(sx * 1.45 + drift_mid, rf + 3.7) * 0.36;
        if (sample_y >= mid_h) {
            let rim = (sample_y - mid_h) < 0.028;
            sig = select(0.28, 0.92, rim);
        }

        // Layer 3 (Foreground pine/alpine silhouette): stark deep ink anchor
        let fg_h = 0.77 - pine_crest(sx + drift_fg, rf + 7.3) * 0.65;
        if (sample_y >= fg_h) {
            sig = 0.03;
        }

        // Glacial lake water darkening + crisp horizontal shoreline
        if (is_lake) {
            let scan_water = select(0.82, 0.55, (u32(floor(uv.y * 120.0)) & 1u) == 0u);
            sig = clamp(sig * scan_water, 0.03, 0.85);
            if (abs(uv.y - lake_y) < 0.005) { sig = 0.96; }
        }
        return sig;
    }

    // -------------------------------------------------------------------------
    // BIOME 1: SOLAR ECLIPSE HORIZON (Monumental Sun/Eclipse + Twin Ridges + Water)
    // -------------------------------------------------------------------------
    if (biome == 1u) {
        let hor_y = 0.70;
        let is_water = uv.y > hor_y;
        let sy = select(uv.y, hor_y - (uv.y - hor_y) * 1.3, is_water);
        let sx = uv.x + select(0.0, sin(uv.y * 120.0 + bp * 0.35) * 0.008, is_water);

        // Dramatic stepped twilight sky
        var sig = clamp(0.08 + smoothstep(0.05, 0.70, sy) * 0.62, 0.04, 0.78);

        // Monumental centered Sun / Eclipsed Corona Disc
        let sun_y = clamp(0.46 - age * 0.10, 0.30, 0.50);
        let dp = vec2<f32>((sx - 0.50) * aspect, sy - sun_y);
        let d_sun = length(dp);
        if (d_sun < 0.22) {
            // Crisp dark eclipse core with blazing bright corona ring!
            let core_r = 0.145;
            if (d_sun < core_r) { sig = 0.03; }
            else { sig = 0.97; }
        } else if (d_sun < 0.34) {
            sig = max(sig, mix(0.84, sig, (d_sun - 0.22) / 0.12));
        }

        // Far layered canyon silhouette
        let far_h = 0.66 - mesa_terrace(sx * 1.2 + drift_far, rf) * 0.26;
        if (sy >= far_h) { sig = 0.34; }

        // Foreground twin dark mountain shoulders framing the sun
        let shoulder = pow(abs(sx - 0.50) * 2.0, 1.6) * 0.26;
        let fg_h = 0.73 - shoulder - ridged_mtn(sx * 1.7 + drift_mid, rf + 5.1) * 0.16;
        if (sy >= fg_h) { sig = 0.03; }

        if (is_water) {
            // Shimmering vertical sun-path reflection across dark water
            let in_path = abs(uv.x - 0.50) < (0.14 + (uv.y - hor_y) * 0.22);
            let shimmer = sin(uv.y * 110.0 - bp * 0.5 + sin(uv.x * 24.0)) > 0.15;
            sig = select(sig * 0.52, select(0.50, 0.96, shimmer), in_path);
        }
        return sig;
    }

    // -------------------------------------------------------------------------
    // BIOME 2: STORM SEA (Cumulus Anvil Sky + 3-Layer Rolling Ocean Swells)
    // -------------------------------------------------------------------------
    if (biome == 2u) {
        let sea_y = 0.52;
        var sig = clamp(0.10 + smoothstep(0.0, 0.52, uv.y) * 0.65, 0.06, 0.80);

        // Massive billowing storm cloud deck in upper sky
        if (uv.y < sea_y) {
            let anvil = 0.44 - 0.28 * noise2(vec2<f32>(uv.x * 2.4 + drift_far * 2.0, rf))
                      - 0.14 * noise2(vec2<f32>(uv.x * 6.0 + drift_mid, uv.y * 3.0 + rf));
            if (uv.y > anvil && uv.y < 0.47) {
                let top_lit = (uv.y - anvil) < 0.05;
                sig = select(0.32, 0.92, top_lit);
            }
        }

        // Layer 1: Far ocean swell
        let w1 = 0.56 - ocean_swell(uv.x, bp, 0.06, 4.5, rf) * 0.08;
        if (uv.y >= w1) { sig = 0.54; }

        // Layer 2: Mid rolling swell with crisp foam crest
        let w2 = 0.68 - ocean_swell(uv.x, bp, -0.09, 6.2, rf + 2.3) * 0.13;
        if (uv.y >= w2) {
            let foam = (uv.y - w2) < 0.022;
            sig = select(0.26, 0.94, foam);
        }

        // Layer 3: Heavy foreground breaking wave
        let w3 = 0.84 - ocean_swell(uv.x, bp, 0.13, 3.8, rf + 6.1) * 0.18;
        if (uv.y >= w3) {
            let foam = (uv.y - w3) < 0.028;
            sig = select(0.03, 0.96, foam);
        }
        return sig;
    }

    // -------------------------------------------------------------------------
    // BIOME 3: DESERT MONOLITH (Cirrus Sky + Layered Mesas + Sweeping Sand Dunes)
    // -------------------------------------------------------------------------
    if (biome == 3u) {
        // High desert gradient sky + crisp cirrus wind streaks
        var sig = clamp(0.28 + smoothstep(0.0, 0.58, uv.y) * 0.68, 0.20, 0.96);
        let cirrus = noise2(vec2<f32>(uv.x * 3.0 + drift_far * 2.5, uv.y * 14.0 + rf));
        if (uv.y < 0.36 && cirrus > 0.64) { sig = 0.96; }

        // Layer 1: Far flat-topped Grand Canyon mesas with geological strata
        let mh = 0.54 - mesa_terrace(uv.x * 1.4 + drift_far, rf) * 0.30;
        if (uv.y >= mh) {
            let band = u32(floor(uv.y * 28.0)) % 3u;
            sig = select(select(0.46, 0.66, band == 1u), 0.30, band == 2u);
        }

        // Layer 2: Mid sweeping sunlit sand dune
        let d1 = 0.68 - (sin(uv.x * 4.5 + drift_mid * 6.0 + rf) * 0.11 + sin(uv.x * 9.0 + rf) * 0.03);
        if (uv.y >= d1) {
            let lit = (uv.y - d1) < 0.055;
            sig = select(0.32, 0.88, lit);
        }

        // Layer 3: Stark foreground dune ridge silhouette
        let d2 = 0.84 - (sin(uv.x * 3.2 - drift_fg * 6.0 + rf + 1.8) * 0.13);
        if (uv.y >= d2) {
            let rim = (uv.y - d2) < 0.018;
            sig = select(0.03, 0.72, rim);
        }
        return sig;
    }

    // -------------------------------------------------------------------------
    // BIOME 4: ARCTIC GLACIER & CLOUD SEA (Polar Aurora + Ice Cliffs + Fjord)
    // -------------------------------------------------------------------------
    let fjord_y = 0.76;
    var sig = 0.04;

    // Polar Aurora curtain shimmering slowly across dark arctic zenith
    if (uv.y < 0.56) {
        let a_y = 0.24 + 0.12 * sin(uv.x * 5.0 + drift_far * 4.0 + rf);
        let a_d = abs(uv.y - a_y);
        if (a_d < 0.16) {
            let rays = 0.5 + 0.5 * sin(uv.x * 42.0 + bp * 0.12 + rf);
            sig = max(sig, (1.0 - a_d / 0.16) * (0.45 + rays * 0.45));
        }
    }

    // Layer 1: Distant jagged glacier wall
    let g1 = 0.62 - ridged_mtn(uv.x * 1.3 + drift_far, rf + 1.1) * 0.38;
    if (uv.y >= g1 && uv.y < fjord_y) {
        let facet = noise2(vec2<f32>(floor(uv.x * 18.0), rf)) > 0.5;
        sig = select(0.56, 0.94, facet);
    }

    // Layer 2: Foreground dark granite/ice headland
    let g2 = 0.73 - ridged_mtn(uv.x * 1.9 + drift_mid, rf + 4.4) * 0.26;
    if (uv.y >= g2 && uv.y < fjord_y) {
        sig = select(0.04, 0.30, (uv.y - g2) < 0.03);
    }

    // Fjord water with drifting crisp ice shelves
    if (uv.y >= fjord_y) {
        let shelf = noise2(vec2<f32>(uv.x * 6.5 + drift_fg * 2.5, (uv.y - fjord_y) * 10.0 + rf));
        sig = select(0.04, 0.94, shelf > 0.66);
    }
    if (biome == 4u) {
        return sig;
    }

    // =========================================================================
    // BRUTALIST MEGASTRUCTURE PANORAMAS (Biomes 5..=9, Studies 130..=134)
    // =========================================================================

    // BIOME 5: CONCRETE AQUEDUCT (Multi-Tier Viaduct Arches Receding in Fog)
    if (biome == 5u) {
        var out_s = clamp(0.24 + smoothstep(0.0, 0.85, uv.y) * 0.68, 0.14, 0.94);
        // Far misty viaduct tier
        let far_x = fract(uv.x * 9.0 + drift_far * 4.0);
        let far_arch = length(vec2<f32>(far_x - 0.5, (uv.y - 0.52) * 2.2));
        if (uv.y > 0.34 && uv.y < 0.72 && (uv.y < 0.42 || far_arch > 0.34)) {
            out_s = 0.52;
        }
        // Foreground monumental concrete viaduct
        let fg_x = fract(uv.x * 4.0 + drift_mid * 3.0);
        let fg_arch = length(vec2<f32>(fg_x - 0.5, (uv.y - 0.64) * 1.6));
        if (uv.y > 0.44 && (uv.y < 0.52 || fg_arch > 0.34)) {
            let rim = abs(uv.y - 0.44) < 0.015 || abs(fg_arch - 0.34) < 0.02;
            out_s = select(0.04, 0.86, rim);
        }
        return out_s;
    }

    // BIOME 6: BRUTALIST CITADEL (Stepped Ziggurats & Cantilevered Concrete Towers)
    if (biome == 6u) {
        var out_s = clamp(0.18 + smoothstep(0.0, 0.80, uv.y) * 0.76, 0.10, 0.96);
        // Distant stepped skyline silhouette
        let b_far = floor((uv.x + drift_far) * 12.0);
        let h_far = 0.28 + hash_f2(vec2<f32>(b_far, rf)) * 0.42;
        if (uv.y >= h_far) { out_s = 0.54; }
        // Mid monolithic ziggurats
        let b_mid = floor((uv.x + drift_mid) * 6.5);
        let h_mid = 0.34 + hash_f2(vec2<f32>(b_mid, rf + 3.1)) * 0.38;
        if (uv.y >= h_mid) {
            let win = (u32(floor(uv.y * 55.0)) % 4u == 0u) && fract((uv.x + drift_mid) * 6.5) > 0.18 && fract((uv.x + drift_mid) * 6.5) < 0.82;
            out_s = select(0.24, 0.90, win);
        }
        // Foreground cantilevered brutalist megablock
        let b_fg = floor((uv.x + drift_fg) * 3.2);
        let h_fg = 0.52 + hash_f2(vec2<f32>(b_fg, rf + 7.7)) * 0.28;
        if (uv.y >= h_fg) {
            let ledge = (uv.y - h_fg) < 0.025;
            out_s = select(0.03, 0.88, ledge);
        }
        return out_s;
    }

    // BIOME 7: RADAR ARRAY (Giant Deep-Space Parabolic Dishes & Concrete Pylons)
    if (biome == 7u) {
        var out_s = clamp(0.12 + smoothstep(0.0, 0.78, uv.y) * 0.78, 0.06, 0.94);
        // Horizon concrete plateau
        if (uv.y > 0.78) { out_s = 0.04; }
        // 3 monumental parabolic dishes spaced across the horizon
        for (var k: i32 = 0; k < 3; k = k + 1) {
            let cx = fract(0.20 + f32(k) * 0.32 + drift_mid * 0.8);
            let cy = 0.54 + f32(k & 1) * 0.06;
            let rad = 0.14 + f32((k + 1) & 1) * 0.04;
            let dx = (uv.x - cx) * aspect;
            let dy = uv.y - cy;
            // Support pylon
            if (abs(dx) < 0.028 && uv.y > cy && uv.y < 0.82) { out_s = 0.05; }
            // Tilted parabolic dish bowl
            let r_d = length(vec2<f32>(dx, dy));
            let tilt = dx * 0.65 - dy * 0.75;
            if (r_d < rad && tilt < 0.04) {
                let rim = abs(r_d - rad) < 0.015 || abs(tilt - 0.04) < 0.014;
                out_s = select(0.32, 0.96, rim);
            }
            // Receiver feed mast
            if (abs(dx - dy * 0.85) < 0.008 && dy < 0.0 && dy > -rad * 1.15) {
                out_s = 0.96;
            }
        }
        return out_s;
    }

    // BIOME 8: DAM SPILLWAY (Towering Hydroelectric Wall + Vertical Water Chutes)
    if (biome == 8u) {
        var out_s = 0.22;
        if (uv.y < 0.20) {
            out_s = clamp(0.35 + uv.y * 2.5, 0.20, 0.92);
        } else {
            // Sloped concrete spillway bays
            let bay_x = fract(uv.x * 5.0 + drift_far * 2.0);
            let is_pier = bay_x < 0.16 || bay_x > 0.84;
            if (is_pier) {
                out_s = select(0.04, 0.30, bay_x < 0.08);
            } else {
                // Falling aerated water chute with crisp vertical foam streaks
                let streak = noise2(vec2<f32>(uv.x * 38.0, uv.y * 8.0 - bp * 0.35 + rf));
                out_s = clamp(0.42 + streak * 0.54, 0.25, 0.96);
            }
            // Top concrete crest walkway
            if (uv.y < 0.25) { out_s = 0.04; }
            // Boiling mist plume at base
            if (uv.y > 0.80) {
                let mist = noise2(vec2<f32>(uv.x * 7.0 + drift_mid, uv.y * 10.0 - bp * 0.15));
                out_s = select(0.54, 0.96, mist > 0.44);
            }
        }
        return out_s;
    }

    // BIOME 9: SKYBRIDGE SPAN (Colossal Suspension Towers & Geometric Cables)
    if (biome == 9u) {
        var out_s = clamp(0.14 + smoothstep(0.0, 0.72, uv.y) * 0.78, 0.08, 0.94);
        // Far canyon valley below
        if (uv.y > 0.82) { out_s = 0.12; }
        let deck_y = 0.64;
        // Main bridge deck girder
        if (abs(uv.y - deck_y) < 0.022) { out_s = 0.03; }
        // Twin colossal brutalist suspension towers at x = 0.24 and 0.76
        let t1 = abs(uv.x - 0.24);
        let t2 = abs(uv.x - 0.76);
        let in_t = (t1 < 0.032 || t2 < 0.032) && uv.y > 0.16;
        let cross_b = ((t1 < 0.045 || t2 < 0.045) && (abs(uv.y - 0.26) < 0.015 || abs(uv.y - 0.44) < 0.015));
        if (in_t || cross_b) { out_s = 0.03; }
        // Catenary suspension cable parabola between towers
        let span_u = (uv.x - 0.50) / 0.26;
        let cable_y = 0.18 + (1.0 - min(span_u * span_u, 1.0)) * 0.42;
        if (abs(uv.y - cable_y) < 0.008) { out_s = 0.96; }
        // Vertical suspender hairlines
        if (uv.y > cable_y && uv.y < deck_y && (u32(floor(uv.x * 64.0)) % 4u == 0u)) {
            out_s = 0.48;
        }
        return out_s;
    }

    // =========================================================================
    // ORBITAL & CELESTIAL CARTOGRAPHY PANORAMAS (Biomes 10..=14, Studies 135..=139)
    // =========================================================================

    // BIOME 10: RINGED GAS GIANT (Tilted Ringed Planet Over Stark Cratered Moon Rim)
    if (biome == 10u) {
        var out_s = 0.03;
        let star_p = vec2<i32>(i32(uv.x * f32(sz.x)) / 2, i32(uv.y * f32(sz.y)) / 2);
        if (hash2i(star_p, u32(rf * 100.0) + 17u) > 0.992) { out_s = 0.92; }
        let dp = vec2<f32>((uv.x - 0.54) * aspect, uv.y - 0.42);
        let r_p = length(dp);
        // Tilted planetary ring plane
        let rx = dp.x * 0.88 + dp.y * 0.47;
        let ry = (-dp.x * 0.47 + dp.y * 0.88) * 3.8;
        let r_ring = length(vec2<f32>(rx, ry));
        let in_ring = r_ring > 0.30 && r_ring < 0.56;
        if (in_ring) {
            let band = sin(r_ring * 85.0) * 0.5 + 0.5;
            out_s = select(0.46, 0.94, band > 0.42);
        }
        // Gas giant sphere with atmospheric bands + crescent terminator shadow
        if (r_p < 0.24 && !(in_ring && ry > 0.0)) {
            let lat = sin(dp.y * 42.0 + dp.x * 6.0) * 0.5 + 0.5;
            let lit = smoothstep(-0.18, 0.14, dp.x * 0.8 - dp.y * 0.5);
            out_s = clamp(lit * (0.45 + lat * 0.50), 0.04, 0.96);
        }
        // Stark foreground cratered moon horizon
        let moon_h = 0.78 - ridged_mtn(uv.x * 1.6 + drift_fg, rf) * 0.14;
        if (uv.y >= moon_h) {
            out_s = select(0.04, 0.74, (uv.y - moon_h) < 0.016);
        }
        return out_s;
    }

    // BIOME 11: LUNAR MARE (Terraced Lunar Crater Horizon + Earthrise Disc)
    if (biome == 11u) {
        var out_s = 0.03;
        let star_p = vec2<i32>(i32(uv.x * f32(sz.x)) / 2, i32(uv.y * f32(sz.y)) / 2);
        if (hash2i(star_p, u32(rf * 100.0) + 53u) > 0.991) { out_s = 0.94; }
        // Distant Earthrise disc in upper-left sky
        let de = vec2<f32>((uv.x - 0.30) * aspect, uv.y - 0.26);
        let re = length(de);
        if (re < 0.11) {
            let lit = smoothstep(-0.08, 0.06, de.x - de.y * 0.4);
            let clouds = noise2(de * 16.0 + vec2<f32>(drift_far * 3.0, rf));
            out_s = clamp(lit * (0.35 + clouds * 0.65), 0.04, 0.97);
        }
        // Sweeping curved lunar crater rim
        let rim_h = 0.60 + pow((uv.x - 0.55) * 1.4, 2.0) * 0.16 - ridged_mtn(uv.x * 2.2 + drift_mid, rf) * 0.14;
        if (uv.y >= rim_h) {
            let strata = noise2(vec2<f32>(uv.x * 9.0 + drift_fg, uv.y * 18.0));
            out_s = select(0.24, 0.64, strata > 0.55);
            if ((uv.y - rim_h) < 0.020) { out_s = 0.96; }
        }
        return out_s;
    }

    // BIOME 12: SOLAR PROMINENCE (Curving Plasma-Flare Arcs Off Halftone Solar Limb)
    if (biome == 12u) {
        var out_s = 0.03;
        let dp = vec2<f32>((uv.x - 0.50) * aspect, uv.y - 1.18);
        let r_s = length(dp);
        // Giant solar limb filling the bottom 30% of the frame
        if (r_s < 0.52) {
            let gran = noise2(uv * 24.0 + vec2<f32>(bp * 0.02, rf));
            out_s = clamp(0.72 + gran * 0.26, 0.55, 0.97);
        } else if (r_s < 0.60) {
            out_s = 0.44;
        }
        // Twin monumental plasma prominence loops erupting into dark space
        for (var k: i32 = 0; k < 2; k = k + 1) {
            let lx = select(0.32, 0.68, k == 1);
            let lp = vec2<f32>((uv.x - lx) * aspect, uv.y - 0.68);
            let lr = length(lp);
            let loop_r = 0.22 + f32(k) * 0.06 + sin(bp * 0.08 + f32(k)) * 0.02;
            if (uv.y < 0.74 && abs(lr - loop_r) < 0.035) {
                let core = abs(lr - loop_r) < 0.014;
                out_s = select(0.56, 0.97, core);
            }
        }
        return out_s;
    }

    // BIOME 13: BINARY ECLIPSE (Twin Overlapping Celestial Bodies + Stepped Light Rings)
    if (biome == 13u) {
        var out_s = 0.03;
        let sep = 0.12 + 0.06 * sin(bp * 0.05 + rf);
        let d1 = length(vec2<f32>((uv.x - (0.50 - sep)) * aspect, uv.y - 0.48));
        let d2 = length(vec2<f32>((uv.x - (0.50 + sep)) * aspect, uv.y - 0.48));
        // Stepped gravitational interference rings
        let ring_v = sin(min(d1, d2) * 34.0 - bp * 0.12) * 0.5 + 0.5;
        if (min(d1, d2) < 0.55 && ring_v > 0.72) { out_s = 0.42; }
        // Bright star body 1
        if (d1 < 0.22) { out_s = 0.96; }
        // Dark eclipsing body 2 with blazing corona edge
        if (d2 < 0.19) { out_s = 0.03; }
        else if (d2 < 0.215) { out_s = 0.97; }
        return out_s;
    }

    // BIOME 14: ORBITAL STATION (Rotating Ring-Habitat & Docking Spire Over Planet Limb)
    var out_s = 0.03;
    let star_p = vec2<i32>(i32(uv.x * f32(sz.x)) / 2, i32(uv.y * f32(sz.y)) / 2);
    if (hash2i(star_p, u32(rf * 100.0) + 91u) > 0.992) { out_s = 0.92; }
    // Curved planetary limb along bottom
    let limb = length(vec2<f32>((uv.x - 0.50) * aspect, uv.y - 1.38));
    if (limb < 0.72) {
        out_s = select(0.32, 0.96, limb > 0.695);
    }
    // Monumental tilted orbital ring-station centered at (0.50, 0.42)
    let sp = vec2<f32>((uv.x - 0.50) * aspect, uv.y - 0.42);
    let rx = sp.x * 0.92 + sp.y * 0.39;
    let ry = (-sp.x * 0.39 + sp.y * 0.92) * 2.4;
    let sr = length(vec2<f32>(rx, ry));
    if (sr > 0.24 && sr < 0.30) {
        let seg = fract(atan2(ry, rx) * 3.82 + bp * 0.03);
        out_s = select(0.46, 0.96, seg > 0.22);
    }
    // Central docking hub & vertical spine
    if (abs(sp.x) < 0.016 && abs(sp.y) < 0.26) { out_s = 0.92; }
    if (length(sp) < 0.065) { out_s = 0.04; }
    else if (length(sp) < 0.078) { out_s = 0.96; }
    return out_s;
}

// -----------------------------------------------------------------------------
// 6 Brutalist Optical Lenses Slicing the Shared Panorama
// Returns `vec2<f32>(signal, dither_grammar)`
// -----------------------------------------------------------------------------

fn apply_panorama_lens(
    lens: u32,
    biome: u32,
    p: vec2<i32>,
    sz: vec2<i32>,
    uv: vec2<f32>,
    qp: QuiltPatch,
    c: vec4<f32>,
    rseed: u32,
    bp: f32,
    age: f32,
    rf: f32,
) -> vec2<f32> {
    // Lens 0: Base Halftone Print (Bayer 4x4) — pure monumental landscape
    if (lens == 0u) {
        let sig = eval_panorama(biome, uv, sz, bp, age, rf);
        return vec2<f32>(sig, 2.0);
    }

    // Lens 1: Negative Ink Plate (Polarity-Inverted 1-Bit / Checker Cut!)
    if (lens == 1u) {
        let sig = 1.0 - eval_panorama(biome, uv, sz, bp, age, rf);
        let tex = select(3.0, 4.0, (qp.rid & 1u) == 0u);
        return vec2<f32>(sig, tex);
    }

    // Lens 2: 1.85x Telephoto Horizon Crop (Magnifies the focal ridge / sun / crest!)
    if (lens == 2u) {
        let center = vec2<f32>(0.50, 0.56);
        let crop_uv = clamp(center + (uv - center) * 0.54, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
        let sig = eval_panorama(biome, crop_uv, sz, bp, age, rf);
        return vec2<f32>(sig, 2.0);
    }

    // Lens 3: Broken-LCD Horizontal Pixel-Sort Tear (Live 10 Hz Pixel-Sorting on the Landscape!)
    if (lens == 3u) {
        let base_sig = eval_panorama(biome, uv, sz, bp, age, rf);
        if (u.reset == 1u) {
            return vec2<f32>(base_sig, 5.0);
        }
        if ((u.frame % 6u) != 0u) {
            return vec2<f32>(c.r, 5.0);
        }
        let tick = i32(u.frame / 6u);
        let parity = (p.x + tick) & 1;
        let off = vec2<i32>(1 - parity * 2, 0);
        var sorted = c.r;
        if (patch_neighbor_ok(qp, off, sz)) {
            let nb = load_wrap(p + off, sz).r;
            let ascend = (qp.rid & 1u) == 0u;
            sorted = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        }
        // Gently feed fresh horizon silhouette along the leading edge so streaks flow off the peaks!
        let on_seam = qp.ruv.x < 0.03 || qp.ruv.x > 0.97 || abs(base_sig - c.r) > 0.65;
        let out_sig = select(sorted, mix(sorted, base_sig, 0.14), on_seam);
        return vec2<f32>(out_sig, 5.0); // Horizontal print hatch
    }

    // Lens 4: Architectural Film-Strip Offset (Clean Beat-Locked Horizontal Horizon Slip!)
    if (lens == 4u) {
        let bar_step = floor(bp * 0.125); // Shifts calmly on 2-bar downbeats
        let slip = (hash_f2(vec2<f32>(f32(qp.rid), bar_step)) - 0.5) * 0.22;
        let off_uv = vec2<f32>(fract(uv.x + slip), uv.y);
        let sig = eval_panorama(biome, off_uv, sz, bp, age, rf);
        return vec2<f32>(sig, 6.0); // Vertical curtain hatch
    }

    // Lens 5: Swiss Topographic & Weather Plate (Contour Hairlines + Calm Snow/Rain + Crosshairs)
    var sig = eval_panorama(biome, uv, sz, bp, age, rf);
    // Crisp 1-px topographic elevation contour bands
    let contour = fract(sig * 5.0);
    if (contour < 0.07) {
        sig = select(0.96, 0.03, sig > 0.5);
    }
    // Calm tempo-locked snowfall / diagonal rain drifting across the bay
    let fall_y = i32(floor(bp * 2.5));
    let slant_x = select(0, fall_y / 2, biome == 2u);
    let drop_p = vec2<i32>((p.x - slant_x) / 2, (p.y - fall_y) / 2);
    if (hash2i(drop_p, rseed + 31u) > 0.986) {
        sig = select(0.03, 0.96, sig < 0.5);
    }
    // Minimal Swiss corner registration ticks inside the bay
    let lp = vec2<i32>(i32(qp.ruv.x * f32(sz.x) * qp.size.x), i32(qp.ruv.y * f32(sz.y) * qp.size.y));
    let lsz = max(vec2<i32>(i32(f32(sz.x) * qp.size.x), i32(f32(sz.y) * qp.size.y)), vec2<i32>(8, 8));
    let dx = min(lp.x, lsz.x - 1 - lp.x);
    let dy = min(lp.y, lsz.y - 1 - lp.y);
    if ((dx == 3 && dy >= 3 && dy <= 10) || (dy == 3 && dx >= 3 && dx <= 10)) {
        sig = select(0.03, 0.96, sig < 0.5);
    }
    return vec2<f32>(sig, 7.0); // IGN Print Stipple
}

// Curates which optical lens each bay gets so ~45% stay clean Base Print (instant readability!),
// while ~55% create bold Negative Ink, Telephoto Crop, Pixel-Sort, Offset, and Topo accents!
fn pick_lens_for_bay(qp: QuiltPatch, base_s: u32, epoch: u32, study: u32) -> u32 {
    let area = qp.size.x * qp.size.y;
    let h = hash_u32(qp.rid * 1597u + base_s + epoch * 3571u + study * 97u);
    // Largest anchor bays stay mostly Base Print or Topo Plate so the monumental landscape always reads!
    if (area > 0.24) {
        if (h < 0.58) { return 0u; } // Base Halftone Print
        if (h < 0.80) { return 5u; } // Swiss Topo + Weather
        return 1u;                   // Dramatic Negative Ink Plate
    }
    if (h < 0.28) { return 0u; } // Base Halftone Print
    if (h < 0.48) { return 1u; } // Negative Ink Plate
    if (h < 0.64) { return 2u; } // 1.85x Telephoto Crop
    if (h < 0.78) { return 3u; } // Broken-LCD Pixel-Sort Tear
    if (h < 0.90) { return 4u; } // Film-Strip Horizon Offset
    return 5u;                   // Swiss Topographic & Weather
}

fn finish_landscape_pixel(
    res: vec2<f32>,
    c: vec4<f32>,
    epoch: u32,
    rid_salt: u32,
    ptr_hit: bool,
) -> vec4<f32> {
    let out_r = select(res.x, 1.0 - res.x, ptr_hit);
    let pp = (epoch + rid_salt) % 4u;
    let col_shift = select(4u - pp, pp, pp <= 2u);
    let tgt_a = f32(col_shift) * 0.2;
    let out_a = select(tgt_a, mix(c.a, tgt_a, 0.022), c.a < 0.95);
    return vec4<f32>(out_r, 0.0, res.y, out_a);
}

// =============================================================================
// MAIN DISPATCHER: 10 Shared-Panorama Lens Quilts (120–129)
// =============================================================================

fn step_landscape(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let sec = u.section_id;
    let bp = u.beat_pos;
    let age = clamp(u.section_age, 0.0, 1.0);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.09;

    // Assign each of the 10 studies a monumental biome panorama + distinct architectural grid!
    var biome: u32 = 0u;
    var base_s = u.seed + 1201u;
    var qp = QuiltPatch(1u, uv, vec2<f32>(1.0, 1.0));

    if (u.study == 120u) {
        // 120: ALPINE SNOWFALL — Triptych / Ledger Lens Quilt over 4-Layer Alpine Panorama
        biome = 0u;
        base_s = u.seed + 1201u;
        qp = ledger_grid(uv, base_s, u.detail * 0.6);
    } else if (u.study == 121u) {
        // 121: SOLAR HORIZON — Monolith Column Lens Quilt over Solar Eclipse Horizon
        biome = 1u;
        base_s = u.seed + 2203u;
        qp = monolith_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 122u) {
        // 122: DUNE DRIFT — Horizontal-First BSP Lens Quilt over Desert Monolith Panorama
        biome = 3u;
        base_s = u.seed + 3307u;
        qp = bsp_quilt(uv, base_s, 3 + i32(floor(u.detail * 1.2)), 0.62);
    } else if (u.study == 123u) {
        // 123: PINE RIDGE MIST — Cantilever Cross Lens Quilt over Alpine / Forest Panorama
        biome = 0u;
        base_s = u.seed + 4421u;
        qp = cantilever_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 124u) {
        // 124: MONSOON VALLEY — Blade-Rack Lens Quilt over Storm Sea Panorama
        biome = 2u;
        base_s = u.seed + 5501u;
        qp = rack_bus_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 125u) {
        // 125: TIDAL BREAK — Asymmetric BSP Lens Quilt over 3-Layer Rolling Storm Sea
        biome = 2u;
        base_s = u.seed + 6607u;
        qp = bsp_quilt(uv, base_s, 3 + i32(floor(u.detail * 1.2)), 0.32);
    } else if (u.study == 126u) {
        // 126: CANYON STRATA — Monolith Column Lens Quilt over Layered Desert Mesas
        biome = 3u;
        base_s = u.seed + 7703u;
        qp = monolith_grid(uv, base_s, u.detail * 0.6);
    } else if (u.study == 127u) {
        // 127: GLACIER CALVING — Coffered Vault Lens Quilt over Arctic Glacier & Aurora
        biome = 4u;
        base_s = u.seed + 8803u;
        qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 128u) {
        // 128: CLOUD DECK — Editorial Ledger Lens Quilt over Polar Aurora & Glacier Peaks
        biome = 4u;
        base_s = u.seed + 9901u;
        qp = ledger_grid(uv, base_s, u.detail * 0.6);
    } else if (u.study == 129u) {
        // 129: ECLIPSE ARCH — Coffered Vault Lens Quilt framing Monumental Solar Eclipse
        biome = 1u;
        base_s = u.seed + 10903u;
        qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 130u) {
        // 130: CONCRETE AQUEDUCT — Monolith Columns over Multi-Tier Viaduct Arches
        biome = 5u;
        base_s = u.seed + 11101u;
        qp = monolith_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 131u) {
        // 131: BRUTALIST CITADEL — Cantilever Cross over Stepped Concrete Towers
        biome = 6u;
        base_s = u.seed + 12107u;
        qp = cantilever_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 132u) {
        // 132: RADAR ARRAY — Editorial Ledger over Parabolic Deep-Space Dishes
        biome = 7u;
        base_s = u.seed + 13109u;
        qp = ledger_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 133u) {
        // 133: DAM SPILLWAY — Blade-Rack Slots over Towering Hydroelectric Spillway
        biome = 8u;
        base_s = u.seed + 14107u;
        qp = rack_bus_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 134u) {
        // 134: SKYBRIDGE SPAN — Coffered Vault over Colossal Suspension Bridge
        biome = 9u;
        base_s = u.seed + 15101u;
        qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 135u) {
        // 135: RINGED GAS GIANT — Monolith Columns over Tilted Ringed Planet
        biome = 10u;
        base_s = u.seed + 16103u;
        qp = monolith_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 136u) {
        // 136: LUNAR MARE — Editorial Ledger over Lunar Crater Rim & Earthrise
        biome = 11u;
        base_s = u.seed + 17107u;
        qp = ledger_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 137u) {
        // 137: SOLAR PROMINENCE — Coffered Vault over Curving Plasma-Flare Arcs
        biome = 12u;
        base_s = u.seed + 18119u;
        qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
    } else if (u.study == 138u) {
        // 138: BINARY ECLIPSE — Cantilever Cross over Twin Celestial Bodies
        biome = 13u;
        base_s = u.seed + 19121u;
        qp = cantilever_grid(uv, base_s, u.detail * 0.5);
    } else {
        // 139: ORBITAL STATION — Swiss BSP over Rotating Ring-Habitat & Planet Limb
        biome = 14u;
        base_s = u.seed + 20101u;
        qp = bsp_quilt(uv, base_s, 3 + i32(floor(u.detail * 1.2)), 0.35);
    }

    let evo = patch_evolution(qp.rid, base_s, sec);
    let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
    let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
    let lens = pick_lens_for_bay(qp, base_s, evo.x, u.study);

    let res = apply_panorama_lens(lens, biome, p, sz, uv, qp, c, rseed, bp, age, rf);
    return finish_landscape_pixel(res, c, evo.x, qp.rid & 1u, ptr_hit);
}
