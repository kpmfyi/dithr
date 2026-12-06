// =============================================================================
// Dithr Native — Physical Media Shaders (170..172)
//   170 = Vinyl Platter (33 1/3 RPM LP + S-shaped tonearm + headshell + strobe rim)
//   171 = Compact Disc  (spinning optical CD + diffraction fans + laser pickup sled)
//   172 = Cassette Deck (audiophile clear-shell cassette + spinning reels + rollers + head)
//
// Pure crisp-pixel flat-grid shading (`b = 2.0` Bayer 4x4 / `3.0` 1-bit),
// zero per-pixel strobe, exact 1:1 coordinate alignment with Disc & Cassette Player clip masks.
// =============================================================================

fn media_box_sdf(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn media_seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0);
    return length(pa - ba * h);
}

fn media_rot2(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}

// -----------------------------------------------------------------------------
// 170: Top-Down Spinning Vinyl Record Platter + Articulated S-Tonearm & Headshell
// -----------------------------------------------------------------------------
fn tonearm_sdf(q: vec2<f32>, sweep: f32) -> vec2<f32> {
    // Returns (tube_and_head_dist, stylus_tip_dist) in normalized disc space (r_disc = 1.0)
    // Gimbal pivot sits cleanly inside upper-right rim so 100% of gimbal + counterweight + S-wand
    // + headshell + stylus stays visible inside the circular Vinyl/CD clip mask!
    let pivot = vec2<f32>(0.64, -0.56);
    let arm_ang = 1.98 + sweep * 0.28; // sweeps gently inward across LP grooves

    // Transform into tonearm local frame (pivot at origin, +x pointing down-left along arm)
    let lp = media_rot2(q - pivot, -arm_ang);

    // Subtle S-curve bend in the tonearm wand
    let s_curve = sin(clamp(lp.x, 0.0, 0.82) * 5.6) * 0.038;
    let wand_p = vec2<f32>(lp.x, lp.y - s_curve);

    // Main tubular arm wand (x in 0.0 .. 0.74)
    let wand = media_seg_dist(wand_p, vec2<f32>(0.0, 0.0), vec2<f32>(0.74, 0.0)) - 0.020;

    // Rear counterweight cylinder behind pivot (x in -0.17 .. -0.04)
    let cw_d = media_box_sdf(lp - vec2<f32>(-0.11, 0.0), vec2<f32>(0.062, 0.044), 0.014);
    let rear_stub = media_seg_dist(lp, vec2<f32>(-0.07, 0.0), vec2<f32>(0.0, 0.0)) - 0.020;

    // Pivot gimbal ring assembly
    let gimbal = length(lp) - 0.088;

    // Angled Technics-style headshell at the end of the wand (x = 0.74..0.92)
    let head_origin = vec2<f32>(0.74, sin(0.74 * 5.6) * 0.038);
    let hp = media_rot2(lp - head_origin, 0.36);
    let headshell = media_box_sdf(hp - vec2<f32>(0.085, 0.0), vec2<f32>(0.085, 0.040), 0.013);
    // Finger-lift spur sticking off right side of headshell
    let lift_spur = media_seg_dist(hp, vec2<f32>(0.055, -0.036), vec2<f32>(0.10, -0.095)) - 0.009;
    // Stylus / cartridge tip
    let stylus_d = length(hp - vec2<f32>(0.168, 0.0)) - 0.020;

    let arm_all = min(min(wand, min(cw_d, rear_stub)), min(gimbal, min(headshell, lift_spur)));
    return vec2<f32>(arm_all, stylus_d);
}

fn step_vinyl_platter(uv: vec2<f32>, aspect: f32) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let r_disc = 0.44 * min(1.0, aspect);
    let q = p / max(r_disc, 0.01); // normalized disc coords (disc radius = 1.0)
    let r = length(q);
    let ang = atan2(q.y, q.x);

    // Steady 33 1/3 RPM rotation (3.49 rad/s)
    let spin = u.time * 3.49;
    let rot_ang = ang - spin;

    // Gentle tracking progress of the tonearm across the LP surface
    let arm_sweep = fract(u.time * 0.012);

    var v = 0.05;

    // 1. Center spindle hole
    if (r < 0.145) {
        v = 0.05;
    } else if (r < 0.365) {
        // 2. Detailed rotating Swiss/editorial center label (0.145 .. 0.365)
        let ring_edge = smoothstep(0.345, 0.365, r) + smoothstep(0.168, 0.145, r);
        let top_half = select(0.0, 1.0, sin(rot_ang) > 0.0);
        // Printed label graphic bands, typographic registration bars & index marker
        let bar_a = select(0.0, 1.0, abs(sin(rot_ang)) < 0.15 && r > 0.195 && r < 0.325);
        let bar_b = select(0.0, 1.0, sin(rot_ang) < -0.25 && abs(cos(rot_ang)) < 0.38 && r > 0.23 && r < 0.27);
        let index_dot = select(0.0, 1.0, length(vec2<f32>(cos(rot_ang), sin(rot_ang)) * r - vec2<f32>(0.26, 0.0)) < 0.028);
        let fine_rings = select(0.0, 1.0, abs(r - 0.315) < 0.007 || abs(r - 0.21) < 0.006);
        let collar = smoothstep(0.175, 0.150, r);

        var lbl = mix(0.58, 0.84, top_half);
        lbl = mix(lbl, 0.16, bar_a * 0.86);
        lbl = mix(lbl, 0.22, bar_b * 0.72);
        lbl = mix(lbl, 0.96, max(index_dot, fine_rings * 0.75));
        lbl = mix(lbl, 0.88, collar * 0.45);
        lbl = mix(lbl, 0.10, clamp(ring_edge, 0.0, 1.0));
        v = lbl;
    } else if (r <= 1.02) {
        // 3. Grooved vinyl surface + 5 LP track dividers + outer strobe platter bevel
        let spec_band = sample_spec(clamp((r - 0.365) / 0.61, 0.0, 1.0));
        let groove_wobble = sin(rot_ang + r * 7.0) * 0.65 + spec_band * 1.6;
        let grooves = 0.5 + 0.5 * sin(r * 175.0 + groove_wobble);

        // 4 darker silent track-separator bands + glossy lead-out runout zone
        let g1 = 1.0 - smoothstep(0.0, 0.011, abs(r - 0.48));
        let g2 = 1.0 - smoothstep(0.0, 0.011, abs(r - 0.61));
        let g3 = 1.0 - smoothstep(0.0, 0.011, abs(r - 0.74));
        let g4 = 1.0 - smoothstep(0.0, 0.011, abs(r - 0.86));
        let track_gap = max(max(g1, g2), max(g3, g4));

        // Iconic anisotropic overhead lamp hourglass sheen (two opposing specular light wedges!)
        let sheen_ang = ang + 0.58;
        let primary_sheen = pow(abs(cos(sheen_ang)), 6.5);
        let secondary_sheen = pow(abs(cos(sheen_ang + 0.26)), 18.0) * 0.58;
        let glint = (primary_sheen * 0.64 + secondary_sheen) * (0.64 + 0.36 * grooves);

        let spin_shimmer = 0.08 * sin(rot_ang * 3.0 + r * 14.0) * (0.4 + spec_band * 1.3);
        let runout = smoothstep(0.415, 0.365, r) * 0.16;

        // Technics-style strobe dots around the outer machined rim (r in 0.945 .. 0.995)
        let is_strobe_band = r > 0.945 && r < 0.995;
        let strobe_dot = select(0.0, 1.0, is_strobe_band && sin(rot_ang * 60.0) > 0.45 && abs(r - 0.970) < 0.013);
        let outer_bevel = smoothstep(0.955, 0.998, r) * 0.38;

        v = 0.13 + grooves * 0.11 + glint * (0.78 + u.bass * 0.28) + spec_band * 0.16 + spin_shimmer + outer_bevel - runout;
        v = mix(v, 0.07, track_gap * 0.75);
        v = mix(v, 0.90, strobe_dot * 0.78);
    }

    // 4. Articulated S-Shaped Tonearm + Soft Cast Shadow onto the spinning vinyl!
    let arm_sh = tonearm_sdf(q - vec2<f32>(0.028, 0.036), arm_sweep);
    if (arm_sh.x < 0.028 && r <= 1.02) {
        let sh_a = smoothstep(0.028, -0.012, arm_sh.x);
        v = v * (1.0 - sh_a * 0.55);
    }

    let arm = tonearm_sdf(q, arm_sweep);
    if (arm.x < 0.0) {
        // Metallic brushed tonearm shading (bright specular ridge along center of tube)
        let edge_shade = smoothstep(-0.024, -0.002, arm.x);
        let metal = mix(0.92, 0.38, edge_shade);
        // Darken gimbal interior center ring slightly for mechanical contrast
        let pivot_d = length(q - vec2<f32>(0.64, -0.56));
        var arm_col = metal;
        if (pivot_d < 0.062) {
            arm_col = select(0.24, 0.78, pivot_d < 0.028);
        }
        v = arm_col;
    }
    if (arm.y < 0.0) {
        // Glowing cartridge stylus tip riding the groove with subtle audio sparkle
        v = clamp(0.88 + u.bass * 0.12, 0.0, 1.0);
    }

    return vec4<f32>(clamp(v, 0.0, 1.0), 0.0, 2.0, 1.0);
}

// -----------------------------------------------------------------------------
// 171: Top-Down Spinning Iridescent Optical Compact Disc + Laser Pickup Sled
// -----------------------------------------------------------------------------
fn step_compact_disc(uv: vec2<f32>, aspect: f32) -> vec4<f32> {
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let r_disc = 0.44 * min(1.0, aspect);
    let q = p / max(r_disc, 0.01);
    let r = length(q);
    let ang = atan2(q.y, q.x);

    // Crisp optical CD spin
    let spin = u.time * 5.2;
    let rot_ang = ang - spin;

    // Active laser read radius smoothly sweeping outward across the data zone
    let laser_r = 0.38 + fract(u.beat_pos * 0.012) * 0.54;

    if (r < 0.145) {
        return vec4<f32>(0.05, 0.0, 3.0, 1.0);
    }

    var v = 0.05;

    // 1. Clear polycarbonate clamping hub ring + molded stacking ribs + matrix barcode (0.145 .. 0.335)
    if (r < 0.335) {
        let clamp_bevel = smoothstep(0.312, 0.335, r) * 0.48 + smoothstep(0.175, 0.145, r) * 0.36;
        let stacking_ring = smoothstep(0.008, 0.0, abs(r - 0.255)) * 0.45;
        let hub_ribs = select(0.0, 0.24, sin(rot_ang * 16.0) > 0.45 && r > 0.185 && r < 0.235);
        // Authentic inner matrix barcode ticks (r in 0.285 .. 0.315)
        let matrix_code = select(0.0, 0.34, r > 0.285 && r < 0.312 && sin(rot_ang * 48.0 + sin(rot_ang * 7.0) * 3.0) > 0.2);
        let glass_sheen = pow(abs(cos(ang - 0.65)), 6.0) * 0.34;
        v = 0.20 + clamp_bevel + stacking_ring + hub_ribs + matrix_code + glass_sheen;
    } else if (r <= 1.02) {
        // 2. Reflective aluminum & multi-order prismatic diffraction surface (0.335 .. 1.0)
        let spec_r = sample_spec(clamp((r - 0.335) / 0.65, 0.0, 1.0));

        // Twin primary holographic V-beams + crisp secondary interference fans
        let fan1 = pow(abs(cos(ang * 2.0 + 0.52 + sin(u.time * 0.42) * 0.22)), 5.0);
        let fan2 = pow(abs(cos(ang * 2.0 - 0.38 - u.mid * 0.42)), 9.5);
        let fan3 = pow(abs(cos(ang * 4.0 + 1.15 + r * 2.6 - u.time * 0.35)), 6.5) * 0.46;
        let fan4 = pow(abs(cos(ang * 6.0 - 0.7 + r * 4.2)), 11.0) * 0.28;

        // Fine concentric optical data tracks + sweeping active laser-read track arc
        let data_tracks = 0.5 + 0.5 * sin(r * 220.0 - u.time * 6.5);
        let active_track = smoothstep(0.009, 0.0, abs(r - laser_r)) * 0.36;

        // Minimalist rotating printed CD graphic arc & index tick near inner/outer data rim
        let print_arc = select(0.0, 1.0, abs(r - 0.89) < 0.012 && sin(rot_ang) > 0.35);
        let print_tick = select(0.0, 1.0, abs(sin(rot_ang)) < 0.032 && r > 0.34 && r < 0.42);
        let outer_rim = smoothstep(0.96, 0.996, r) * 0.48;

        v = 0.21 + fan1 * 0.46 + fan2 * 0.36 + fan3 + fan4 + data_tracks * 0.08 + spec_r * 0.22 + active_track + outer_rim;
        v = mix(v, 0.94, max(print_arc * 0.65, print_tick * 0.72));

        // 3. Radial Optical Laser Pickup Sled & Glowing Laser Lens along bottom-right axis!
        let sled_p = media_rot2(q, -0.58); // angled cleanly along lower-right radius
        let rail_a = media_seg_dist(sled_p, vec2<f32>(0.34, -0.055), vec2<f32>(0.96, -0.055)) - 0.009;
        let rail_b = media_seg_dist(sled_p, vec2<f32>(0.34,  0.055), vec2<f32>(0.96,  0.055)) - 0.009;
        let carriage = media_box_sdf(sled_p - vec2<f32>(laser_r, 0.0), vec2<f32>(0.068, 0.082), 0.018);
        let lens_d = length(sled_p - vec2<f32>(laser_r, 0.0)) - 0.032;

        // Subtle semi-transparent optical sled visible beneath/over the polycarbonate data layer
        if (min(rail_a, rail_b) < 0.0) {
            v = mix(v, 0.72, 0.48);
        }
        if (carriage < 0.0) {
            v = mix(v, 0.16, 0.68);
        }
        if (lens_d < 0.0) {
            let core_glow = smoothstep(0.032, 0.0, lens_d + 0.032);
            v = clamp(0.75 + core_glow * 0.25 + u.treble * 0.2, 0.0, 1.0);
        }
    }

    return vec4<f32>(clamp(v, 0.0, 1.0), 0.0, 2.0, 1.0);
}

// -----------------------------------------------------------------------------
// 172: Front-Facing Audiophile Clear-Shell Cassette Deck
//      (Spinning 6-tooth hubs, wound tape packs, corner rollers, moving tape & read head)
// -----------------------------------------------------------------------------
fn step_cassette_deck(uv: vec2<f32>, aspect: f32) -> vec4<f32> {
    let p_raw = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let scale_h = min(0.84, (aspect * 0.88) / 1.58);
    let ch = scale_h * 0.5;
    // Normalized cassette space: x in [-1.58, 1.58], y in [-1.0, 1.0]
    let q = p_raw / max(ch, 0.01);

    let shell_d = media_box_sdf(q, vec2<f32>(1.56, 0.98), 0.12);
    let trap_w = 1.08 - max(0.0, q.y - 0.58) * 0.36;
    let head_d = media_box_sdf(q - vec2<f32>(0.0, 0.78), vec2<f32>(trap_w, 0.24), 0.07);
    let body_d = min(shell_d, head_d);

    if (body_d > 0.02) {
        return vec4<f32>(0.05, 0.0, 2.0, 1.0);
    }

    // Smooth reel transfer progression (supply left shrinks while take-up right grows)
    let tape_prog = fract(u.time * 0.016);
    let left_pack_r = mix(0.56, 0.31, tape_prog);
    let right_pack_r = mix(0.31, 0.56, tape_prog);
    let spin_l = -u.time * 2.25;
    let spin_r = -u.time * 2.95;

    let l_hub = vec2<f32>(-0.66, -0.05);
    let r_hub = vec2<f32>( 0.66, -0.05);
    let dl = length(q - l_hub);
    let dr = length(q - r_hub);
    let al = atan2(q.y - l_hub.y, q.x - l_hub.x) - spin_l;
    let ar = atan2(q.y - r_hub.y, q.x - r_hub.x) - spin_r;

    // 1. Two 6-tooth spinning sprocket hub cutouts
    let tooth_l = select(0.0, 0.055, sin(al * 6.0) > 0.25);
    let tooth_r = select(0.0, 0.055, sin(ar * 6.0) > 0.25);
    if (dl < 0.19 - tooth_l || dr < 0.19 - tooth_r) {
        return vec4<f32>(0.05, 0.0, 3.0, 1.0);
    }

    // 2. Molded audiophile translucent shell housing + tactile side grip ribs
    var v = 0.24 + 0.08 * smoothstep(0.20, -0.95, q.y);
    let outer_edge = smoothstep(-0.045, 0.0, body_d);
    v = mix(v, 0.66, outer_edge * 0.68);

    // Molded horizontal grip ridges on left & right flanks
    if (abs(q.x) > 1.38 && abs(q.y + 0.05) < 0.36) {
        let rib = 0.5 + 0.5 * sin(q.y * 52.0);
        v = mix(v, 0.44, rib * 0.45);
    }

    // 3. Top Editorial Audiophile Label (SIDE A badge + ruled lines + live twin-channel VU meter!)
    let label_d = media_box_sdf(q - vec2<f32>(0.0, -0.64), vec2<f32>(1.36, 0.22), 0.05);
    if (label_d < 0.0) {
        // Cream/bright printed label stock
        v = 0.80;
        // Bold horizontal graphic racing stripes
        if (abs(q.y + 0.51) < 0.024) { v = 0.20; }
        if (abs(q.y + 0.57) < 0.012) { v = 0.42; }
        // Left "SIDE A" dark graphic badge box
        let badge_l = media_box_sdf(q - vec2<f32>(-1.14, -0.69), vec2<f32>(0.14, 0.10), 0.02);
        if (badge_l < 0.0) {
            v = 0.15;
            // Crisp geometric 'A' glyph mark inside badge
            let ap = q - vec2<f32>(-1.14, -0.69);
            let a_stroke = min(
                media_seg_dist(ap, vec2<f32>(-0.055, 0.055), vec2<f32>(0.0, -0.055)),
                min(
                    media_seg_dist(ap, vec2<f32>(0.0, -0.055), vec2<f32>(0.055, 0.055)),
                    media_seg_dist(ap, vec2<f32>(-0.03, 0.015), vec2<f32>(0.03, 0.015))
                )
            );
            if (a_stroke < 0.016) { v = 0.94; }
        }
        // Right "CrO2 / 90" index pill
        let badge_r = media_box_sdf(q - vec2<f32>(1.14, -0.69), vec2<f32>(0.14, 0.10), 0.02);
        if (badge_r < 0.0) {
            v = select(0.28, 0.88, abs(q.x - 1.14) < 0.08 && abs(q.y + 0.69) < 0.025);
        }
        // Center live twin-channel segmented VU meter (L = bass/kick, R = mid/vocal)
        if (abs(q.x) < 0.88 && q.y > -0.78 && q.y < -0.62) {
            let nx = (q.x + 0.88) / 1.76; // 0..1 left-to-right
            let seg = fract(nx * 18.0) < 0.72;
            let l_lvl = clamp(0.18 + u.bass * 0.72 + u.stems.x * 0.35, 0.0, 1.0);
            let r_lvl = clamp(0.18 + u.mid * 0.72 + u.stems.z * 0.35, 0.0, 1.0);
            if (q.y < -0.71 && q.y > -0.765) {
                v = select(0.58, 0.14, seg && nx < l_lvl);
            } else if (q.y > -0.69 && q.y < -0.635) {
                v = select(0.58, 0.14, seg && nx < r_lvl);
            }
        }
    }

    // 4. Four slotted corner screws + two lower alignment holes
    for (var sy = -1; sy <= 1; sy = sy + 2) {
        for (var sx = -1; sx <= 1; sx = sx + 2) {
            let sc = vec2<f32>(f32(sx) * 1.41, f32(sy) * 0.83);
            let sd = length(q - sc);
            if (sd < 0.064) {
                let sp = q - sc;
                let slot = abs(sp.x + sp.y) < 0.012 || abs(sp.x - sp.y) < 0.012;
                v = select(0.58, 0.14, sd < 0.044 && slot);
            }
        }
    }
    if (length(q - vec2<f32>(-0.76, 0.86)) < 0.045 || length(q - vec2<f32>(0.76, 0.86)) < 0.045) {
        v = 0.09;
    }

    // 5. Recessed Transparent Central Viewing Window (spools, moving tape & graduation scale)
    let win_d = media_box_sdf(q - vec2<f32>(0.0, -0.05), vec2<f32>(1.18, 0.35), 0.18);
    if (win_d < 0.0) {
        v = 0.08;

        // Visible corner guide rollers inside the lower corners of the clear window
        let roller_l = vec2<f32>(-1.05, 0.21);
        let roller_r = vec2<f32>( 1.05, 0.21);

        // Moving taut magnetic tape ribbons from bottom of both spools -> guide rollers
        let tap_l = media_seg_dist(q, l_hub + vec2<f32>(-left_pack_r * 0.62, left_pack_r * 0.75), roller_l);
        let tap_r = media_seg_dist(q, r_hub + vec2<f32>(right_pack_r * 0.62, right_pack_r * 0.75), roller_r);
        if (tap_l < 0.030 || tap_r < 0.030) {
            let flux = 0.5 + 0.5 * sin((q.x + q.y) * 48.0 - u.time * 26.0);
            v = 0.36 + flux * 0.34;
        }

        // Left & right wound magnetic tape spools with concentric wrap rings & spinning radial grain
        if (dl < left_pack_r) {
            let wraps = 0.5 + 0.5 * sin(dl * 92.0);
            let radial_grain = 0.5 + 0.5 * sin(al * 12.0 + dl * 18.0);
            let outer_band = smoothstep(left_pack_r - 0.03, left_pack_r, dl) * 0.22;
            v = 0.20 + wraps * 0.16 + radial_grain * 0.18 + outer_band + u.bass * 0.12;
        }
        if (dr < right_pack_r) {
            let wraps = 0.5 + 0.5 * sin(dr * 92.0);
            let radial_grain = 0.5 + 0.5 * sin(ar * 12.0 + dr * 18.0);
            let outer_band = smoothstep(right_pack_r - 0.03, right_pack_r, dr) * 0.22;
            v = 0.20 + wraps * 0.16 + radial_grain * 0.18 + outer_band + u.mid * 0.12;
        }

        // Rotating corner guide rollers (spinning axles!)
        let rl_d = length(q - roller_l);
        let rr_d = length(q - roller_r);
        if (rl_d < 0.075) {
            let ra = atan2(q.y - roller_l.y, q.x - roller_l.x) + u.time * 5.0;
            v = select(0.76, 0.34, rl_d < 0.035 || sin(ra * 3.0) > 0.6);
        }
        if (rr_d < 0.075) {
            let ra = atan2(q.y - roller_r.y, q.x - roller_r.x) + u.time * 5.0;
            v = select(0.76, 0.34, rr_d < 0.035 || sin(ra * 3.0) > 0.6);
        }

        // Spinning molded white 6-spoke reel hubs
        if (dl < 0.258) {
            let spoke = select(0.0, 1.0, sin(al * 6.0) > 0.15);
            v = mix(0.52, 0.96, spoke);
        }
        if (dr < 0.258) {
            let spoke = select(0.0, 1.0, sin(ar * 6.0) > 0.15);
            v = mix(0.52, 0.96, spoke);
        }

        // Precision center graduation ticks (0 ··· 50 ··· 100 tape remaining scale)
        if (abs(q.x) < 0.26 && abs(q.y + 0.05) < 0.06) {
            let is_major = abs(q.x) < 0.014 || abs(abs(q.x) - 0.12) < 0.012 || abs(abs(q.x) - 0.24) < 0.012;
            let is_minor = fract((q.x + 0.26) * 20.0) < 0.20 && abs(q.y + 0.05) < 0.032;
            if (is_major || is_minor) {
                v = max(v, select(0.68, 0.92, is_major));
            }
        }

        // Subtle diagonal acrylic glass glare across window
        let glare = smoothstep(0.18, 0.0, abs((q.x * 0.58 + q.y) - 0.12));
        v = v + glare * 0.13;
    }
    if (abs(win_d) < 0.024) {
        v = 0.70;
    }

    // 6. Lower Magnetic Tape Head-Bridge Bay (moving magnetic tape + read/write head + pinch rollers!)
    let bridge_d = media_box_sdf(q - vec2<f32>(0.0, 0.72), vec2<f32>(0.90, 0.15), 0.04);
    if (bridge_d < 0.0) {
        v = 0.10;
        // Horizontal moving magnetic tape ribbon streaming smoothly left -> right past the head!
        if (abs(q.y - 0.72) < 0.058) {
            let flux_move = 0.5 + 0.5 * sin(q.x * 42.0 - u.time * 30.0);
            let spec_t = sample_spec(clamp((q.x + 0.88) / 1.76, 0.0, 1.0));
            v = 0.26 + flux_move * 0.28 + spec_t * 0.36;
        }
        // Center chrome Read/Write Magnetic Head + felt pressure pad
        let head_box = media_box_sdf(q - vec2<f32>(0.0, 0.77), vec2<f32>(0.11, 0.065), 0.02);
        if (head_box < 0.0) {
            let head_gap = abs(q.x) < 0.014;
            v = select(0.84, 0.18, head_gap);
        }
        // Left erase head & right capstan pinch roller
        let erase_d = media_box_sdf(q - vec2<f32>(-0.46, 0.76), vec2<f32>(0.06, 0.055), 0.015);
        if (erase_d < 0.0) { v = 0.68; }
        let pinch_d = length(q - vec2<f32>(0.48, 0.75));
        if (pinch_d < 0.072) {
            let pa = atan2(q.y - 0.75, q.x - 0.48) - u.time * 6.0;
            v = select(0.24, 0.82, pinch_d < 0.032 || sin(pa * 4.0) > 0.7);
        }
    }

    return vec4<f32>(clamp(v, 0.0, 1.0), 0.0, 2.0, 1.0);
}

fn step_media(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    if (u.study == 170u) {
        return step_vinyl_platter(uv, aspect);
    }
    if (u.study == 171u) {
        return step_compact_disc(uv, aspect);
    }
    return step_cassette_deck(uv, aspect);
}
