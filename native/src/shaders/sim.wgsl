struct SimParams {
    size: vec2<u32>,
    study: u32,
    frame: u32,
    seed: u32,
    reset: u32,
    section_id: u32,
    solo_algo: u32,
    time: f32,
    intensity: f32,
    detail: f32,
    bass: f32,
    mid: f32,
    treble: f32,
    onset: f32,
    tension: f32,
    section_age: f32,
    transition: f32,
    centroid: f32,
    ptr_x: f32,
    ptr_y: f32,
    ptr_active: f32,
    algo_mask: u32,
    beat_pos: f32,
    stems: vec4<f32>,
    spectrum: array<vec4<f32>, 16>,
};

@group(0) @binding(0) var<uniform> u: SimParams;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var dst_tex: texture_storage_2d<rgba16float, write>;

fn hash_f2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise2(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let e = f * f * (vec2<f32>(3.0, 3.0) - f * 2.0);
    let a = hash_f2(cell);
    let b = hash_f2(cell + vec2<f32>(1.0, 0.0));
    let c = hash_f2(cell + vec2<f32>(0.0, 1.0));
    let d = hash_f2(cell + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, e.x), mix(c, d, e.x), e.y);
}

fn rot2(p: vec2<f32>, a: f32) -> vec2<f32> {
    let ca = cos(a);
    let sa = sin(a);
    return vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca);
}

fn hash_u32(n_in: u32) -> f32 {
    var n = n_in;
    n = (n ^ 61u) ^ (n >> 16u);
    n = n + (n << 3u);
    n = n ^ (n >> 4u);
    n = n * 0x27d4eb2du;
    n = n ^ (n >> 15u);
    return f32(n) / 4294967296.0;
}

fn hash2i(p: vec2<i32>, salt: u32) -> f32 {
    let x = u32(p.x & 0xffff);
    let y = u32(p.y & 0xffff);
    return hash_u32(x * 374761393u + y * 668265263u + salt * 2147483647u);
}

fn clamp_coord(p: vec2<i32>, sz: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0, 0), sz - vec2<i32>(1, 1));
}

fn wrap_coord(p: vec2<i32>, sz: vec2<i32>) -> vec2<i32> {
    return vec2<i32>((p.x % sz.x + sz.x) % sz.x, (p.y % sz.y + sz.y) % sz.y);
}

fn load_clamp(p: vec2<i32>, sz: vec2<i32>) -> vec4<f32> {
    return textureLoad(src_tex, clamp_coord(p, sz), 0);
}

fn load_wrap(p: vec2<i32>, sz: vec2<i32>) -> vec4<f32> {
    return textureLoad(src_tex, wrap_coord(p, sz), 0);
}

fn sample_spec(t: f32) -> f32 {
    let idx = u32(clamp(floor(t * 63.0), 0.0, 63.0));
    let v = u.spectrum[idx >> 2u];
    let lane = idx & 3u;
    if (lane == 0u) { return v.x; }
    if (lane == 1u) { return v.y; }
    if (lane == 2u) { return v.z; }
    return v.w;
}

// -----------------------------------------------------------------------------
// Faithful WGSL port of Dithr's original First 5 (Signal):
//   0 = Broken LCD, 1 = Crosscurrent, 2 = Undertow, 3 = Downpour, 4 = Faultline
// Output channels: R = sorted signal [0..1], G = slow difference echo [0..1]
// -----------------------------------------------------------------------------
fn step_signal_family(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let t = u.time;
    let s = f32(u.seed % 997u) * 0.137;
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    let row_spec = sample_spec(1.0 - uv.y);
    let col_spec = sample_spec(uv.x);

    // Unequal row spans (exact broken-lcd.ts / pixel-sorters.ts carrier lines)
    let rows = mix(65.0, 125.0, u.detail);
    let row = floor(uv.y * rows);
    let span = hash_f2(vec2<f32>(row, s)) * 2.7 + 1.2;
    let offset = hash_f2(vec2<f32>(row + 71.0, s));
    let line_p = vec2<f32>(floor(uv.x * span + offset) / span, row / rows);
    let line_noise = noise2(line_p * vec2<f32>(4.5, 15.0) + vec2<f32>(s, t * 1.9 + u.bass * 1.4));
    let lines = sin(line_noise * 23.0 + row * 0.72 + t * 4.1 + u.onset * 5.0) * 0.5 + 0.5;

    // Nonperiodic elongated warped noise + fract contours
    let drift_xy = vec2<f32>(sin(t * 0.17 + s) * 2.4, cos(t * 0.13 + s * 1.3) * 2.4);
    let drift_z = sin(t * 0.09 + s * 0.7) * 0.85;
    let drift_w = 1.15 + 0.45 * cos(t * 0.11 + s);
    let warp_x = 0.75 + 0.45 * sin(t * 0.19) + u.bass * 0.85;
    let warp_y = 0.5 + 0.4 * sin(t * 0.14 + s);
    let warp_z = fract(t * 0.12 + u.tension * 0.5);
    let warp_w = fract(sin(floor(t * 0.35) * 12.9898 + s) * 43758.5453);

    let rain = u.study == 3u;
    let fault = u.study == 4u;
    let curl = u.study == 2u;
    let cross = u.study == 1u;

    let orient = drift_z + select(0.0, 1.36, rain) + select(0.0, -0.56, fault);
    let cp = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
    let q = rot2(cp * (2.6 + u.detail * 2.4), orient) * vec2<f32>(drift_w, 1.0);
    let bend = noise2(q * vec2<f32>(1.1, 2.1) + drift_xy + vec2<f32>(s, s));
    let field_p = q + vec2<f32>((bend - 0.5) * warp_x, (bend - 0.5) * warp_x * 0.7);
    let long_field = noise2(field_p * select(vec2<f32>(0.85, 4.3), vec2<f32>(2.1, 2.7), curl) + drift_xy + vec2<f32>(s, 0.0));
    let islands = noise2(field_p * vec2<f32>(2.8, 2.2) - drift_xy.yx * 0.73 + vec2<f32>(s, s));
    let shape = (mix(long_field, islands, warp_y) - 0.5) * 3.1 + 0.5;
    let contour_p = select(
        rot2(cp, orient * 0.65) * select(vec2<f32>(4.8, 5.3), vec2<f32>(7.1, 2.9), rain),
        field_p * vec2<f32>(2.8, 3.1),
        curl
    );
    let eddies = noise2(contour_p + drift_xy * 0.37 + vec2<f32>(s, s));
    let contours = fract(eddies * mix(5.0, 9.0, u.detail) + warp_z);

    // Visceral pointer / 4-corner pad burst + live audio spectrum injection!
    let p_delta = (uv - vec2<f32>(u.ptr_x, u.ptr_y)) * vec2<f32>(aspect, 1.0);
    let p_foot = (1.0 - smoothstep(0.02, 0.24, length(p_delta))) * u.ptr_active;

    let source = clamp(
        mix(mix(lines, shape, select(7.2, 6.5, curl)), contours, select(0.55, 0.64, curl))
            + row_spec * (lines - 0.5) * 2.6
            + (u.onset * 1.9 + u.bass * 1.1) * (contours - 0.5)
            + p_foot * 1.85,
        -0.5, 1.5
    );

    if (u.reset == 1u) {
        let init_s = clamp(source, 0.0, 1.0);
        return vec4<f32>(init_s, 0.12, init_s, 1.0);
    }

    // Odd/even compare-exchange pixel sorting + integer-pixel transport!
    let horiz_pass = warp_w > 0.48;
    var axis = vec2<i32>(0, 1);
    var coord = p.y;
    if (cross && horiz_pass) {
        axis = vec2<i32>(1, 0);
        coord = p.x;
    } else if (fault) {
        axis = vec2<i32>(1, select(-1, 1, horiz_pass));
        coord = p.x;
    }
    let parity = (coord + i32(u.frame)) & 1;
    let dir = 1 - parity * 2;
    let order = abs(f32(parity) - select(0.0, 1.0, warp_w > 0.5));

    // Integer-pixel velocity transport (keeps fractured edges razor-sharp!)
    var vel = vec2<f32>(0.0, 0.0);
    let kick_boost = 1.0 + u.bass * 2.2 + u.onset * 3.5;
    if (cross) {
        let cur = noise2(vec2<f32>(uv.y * 11.0 + s, drift_xy.x + drift_xy.y)) - 0.5;
        vel = vec2<f32>(cur * 7.5 * kick_boost + (row_spec - 0.35) * 4.5, (bend - 0.5) * 1.4);
    } else if (curl) {
        let r = length(cp);
        let wake = 1.0 - smoothstep(0.12, 0.85, r);
        let spin = cp / (r + 0.12);
        vel = vec2<f32>(-spin.y, spin.x) * (wake * 4.8 * kick_boost)
            + vec2<f32>((bend - 0.5) * 2.6, (islands - 0.5) * 2.6);
    } else if (rain) {
        let chute = noise2(vec2<f32>(uv.x * 17.0 + s, drift_xy.y * 0.6));
        vel = vec2<f32>((bend - 0.5) * 1.5, (chute * 3.8 + 0.65 + col_spec * 3.2) * kick_boost);
    } else if (fault) {
        let slip = noise2(field_p * vec2<f32>(2.2, 3.7) + drift_xy.yx);
        let rel = smoothstep(0.28, 0.68, slip) * 2.0 - 1.0;
        vel = vec2<f32>(rel * 3.7 * kick_boost, (rel * 2.4 + (bend - 0.5)) * kick_boost);
    }

    // Add pointer/corner burst swirl velocity
    if (p_foot > 0.01) {
        vel += normalize(p_delta + vec2<f32>(0.001, 0.001)) * (p_foot * 7.0);
    }

    let offset_px = vec2<i32>(i32(round(vel.x)), i32(round(vel.y)));
    let old = load_clamp(p - offset_px, sz);
    let neighbor = load_clamp(p - offset_px + axis * dir, sz);

    let eligible = select(0.0, 1.0, min(old.r, neighbor.r) > 0.09);
    let sorted = mix(old.r, mix(min(old.r, neighbor.r), max(old.r, neighbor.r), order), eligible);
    let blend_in = 0.22 + u.onset * 0.24 + p_foot * 0.55;
    let signal = clamp((mix(sorted, source, blend_in) - 0.5) * 1.055 + 0.5, 0.0, 1.0);
    let delta_sig = abs(signal - old.r) + p_foot * 0.35 + u.onset * 0.08 * row_spec;
    let echo = clamp(mix(old.g, delta_sig, 0.085), 0.0, 1.0);

    return vec4<f32>(signal, echo, signal, 1.0);
}

@compute @workgroup_size(16, 16)
fn cs_sim(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.size.x || gid.y >= u.size.y) { return; }
    let sz = vec2<i32>(i32(u.size.x), i32(u.size.y));
    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let uv = vec2<f32>(f32(gid.x) / f32(u.size.x), f32(gid.y) / f32(u.size.y));

    // Solo Submodule Isolation Mode (1..=24) or Studies 100..116 (13 Patchwork + 4 Arc)
    if (u.solo_algo > 0u || (u.study >= 100u && u.study <= 116u)) {
        textureStore(dst_tex, p, step_arc(p, sz, uv));
        return;
    }
    // Studies 120..139: 10 Landscape + 5 Monolith + 5 Orbital Shared-Panorama Lens Quilts
    if (u.study >= 120u && u.study <= 139u) {
        textureStore(dst_tex, p, step_landscape(p, sz, uv));
        return;
    }
    // Studies 140..151: 12 Fracture & Self-Rebuilding Entropy/Landscape/Monolith/Orbital Worlds
    if (u.study >= 140u && u.study <= 151u) {
        textureStore(dst_tex, p, step_fracture(p, sz, uv));
        return;
    }
    // Studies 160..169: 10 Heavyweight Ultra 4K 3D Raymarched, Flythrough & Fractal Worlds
    if (u.study >= 160u && u.study <= 169u) {
        textureStore(dst_tex, p, step_ultra(p, sz, uv));
        return;
    }
    // Studies 170..172: Physical Media Shaders (Vinyl Platter, Compact Disc, Cassette Deck)
    if (u.study >= 170u && u.study <= 172u) {
        textureStore(dst_tex, p, step_media(p, sz, uv));
        return;
    }
    // Studies 0..4: Faithful Dithr Signal family (Broken LCD, Crosscurrent, Undertow, Downpour, Faultline)
    if (u.study <= 4u) {
        let res = step_signal_family(p, sz, uv);
        textureStore(dst_tex, p, res);
        return;
    }
    // Studies 12..61: 50 Native Rust/WGSL Compute Studies across 5 Series
    if (u.study >= 12u && u.study <= 21u) {
        textureStore(dst_tex, p, step_lattice(p, sz, uv));
        return;
    }
    if (u.study >= 22u && u.study <= 31u) {
        textureStore(dst_tex, p, step_automata(p, sz, uv));
        return;
    }
    if (u.study >= 32u && u.study <= 41u) {
        textureStore(dst_tex, p, step_kinetic(p, sz, uv));
        return;
    }
    if (u.study >= 42u && u.study <= 51u) {
        textureStore(dst_tex, p, step_attractor(p, sz, uv));
        return;
    }
    if (u.study >= 52u) {
        textureStore(dst_tex, p, step_stage(p, sz, uv));
        return;
    }

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + 17u);
        if (u.study == 5u || u.study == 9u) {
            let cell = p / 8;
            let ch = hash2i(cell, u.seed + 31u);
            let cd = length(uv - vec2<f32>(0.5, 0.5));
            let v_init = select(0.0, 1.0, (ch > 0.82 && h > 0.35) || (cd < 0.08 && h > 0.45));
            textureStore(dst_tex, p, vec4<f32>(v_init, 0.15, 1.0 - v_init * 0.5, v_init));
            return;
        } else if (u.study == 6u) {
            let st = floor(h * 5.0) / 4.0;
            textureStore(dst_tex, p, vec4<f32>(st, 0.12, st, 1.0));
            return;
        } else {
            let band = fract(uv.y * 6.0 + sin(uv.x * 8.0 + f32(u.seed % 97u)) * 0.25);
            textureStore(dst_tex, p, vec4<f32>(h, 0.15, band, fract(h + band)));
            return;
        }
    }

    let c = load_wrap(p, sz);
    let ptr_dist = length(uv - vec2<f32>(u.ptr_x, u.ptr_y));
    let ptr_hit = u.ptr_active > 0.5 && ptr_dist < 0.12;
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);

    // 5: Turing Coral (Gray-Scott reaction-diffusion in zw, crisp signal+echo in rg)
    if (u.study == 5u) {
        let n  = load_wrap(p + vec2<i32>( 0, -1), sz);
        let s  = load_wrap(p + vec2<i32>( 0,  1), sz);
        let w  = load_wrap(p + vec2<i32>(-1,  0), sz);
        let e  = load_wrap(p + vec2<i32>( 1,  0), sz);
        let nw = load_wrap(p + vec2<i32>(-1, -1), sz);
        let ne = load_wrap(p + vec2<i32>( 1, -1), sz);
        let sw = load_wrap(p + vec2<i32>(-1,  1), sz);
        let se = load_wrap(p + vec2<i32>( 1,  1), sz);
        let lap_a = (n.z + s.z + w.z + e.z) * 0.2 + (nw.z + ne.z + sw.z + se.z) * 0.05 - c.z;
        let lap_b = (n.w + s.w + w.w + e.w) * 0.2 + (nw.w + ne.w + sw.w + se.w) * 0.05 - c.w;
        let wave = sin(uv.x * 6.28318 + u.time * 0.45) * cos(uv.y * 6.28318 - u.time * 0.31);
        let feed = 0.036 + wave * 0.008 + u.bass * 0.018 + u.onset * 0.02;
        let kill = 0.0615 - wave * 0.002 - u.detail * 0.003;
        let ab2 = c.z * c.w * c.w;
        var a = clamp(c.z + (lap_a - ab2 + feed * (1.0 - c.z)), 0.0, 1.0);
        var b = clamp(c.w + (0.5 * lap_b + ab2 - (kill + feed) * c.w), 0.0, 1.0);
        if (ptr_hit || (u.onset > 0.5 && hash2i(p, u.frame + u.seed) > 0.992)) {
            a = 0.2; b = 0.96;
        }
        let sig = smoothstep(0.08, 0.40, b);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + u.bass * 0.18 * spec_x, 0.08), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(sig, echo, a, b));
        return;
    }

    // 6: RPS Vortex (5-state cyclic cellular automaton)
    if (u.study == 6u) {
        let cur_s = i32(round(c.r * 4.0));
        let pred_s = (cur_s + 1) % 5;
        var count: i32 = 0;
        for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
            for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
                if (dx == 0 && dy == 0) { continue; }
                let nb = load_wrap(p + vec2<i32>(dx, dy), sz);
                if (i32(round(nb.r * 4.0)) == pred_s) { count = count + 1; }
            }
        }
        let thresh = select(3, 2, u.onset > 0.4 || spec_y > 0.72);
        var next_s = select(cur_s, pred_s, count >= thresh);
        if (ptr_hit) { next_s = i32((u.frame + u32(p.x + p.y)) % 5u); }
        let sig = f32(next_s) / 4.0;
        let echo = clamp(mix(c.g, select(0.0, 0.85, next_s != cur_s), 0.08), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(sig, echo, sig, 1.0));
        return;
    }

    // 7: BZ Spiral (Belousov-Zhabotinsky chemical wave)
    if (u.study == 7u) {
        let avg = (
            c +
            load_wrap(p + vec2<i32>( 1,  0), sz) +
            load_wrap(p + vec2<i32>(-1,  0), sz) +
            load_wrap(p + vec2<i32>( 0,  1), sz) +
            load_wrap(p + vec2<i32>( 0, -1), sz)
        ) * 0.2;
        let k = 1.08 + u.detail * 0.22 + u.bass * 0.35;
        var na = clamp(avg.r + avg.r * (k * avg.z - avg.w) * 0.35, 0.0, 1.0);
        var nb = clamp(avg.z + avg.z * (k * avg.w - avg.r) * 0.35, 0.0, 1.0);
        var nc = clamp(avg.w + avg.w * (k * avg.r - avg.z) * 0.35, 0.0, 1.0);
        if (ptr_hit || (u.onset > 0.55 && abs(uv.x - fract(u.time * 0.4)) < 0.02)) {
            na = 1.0; nb = 0.0; nc = 0.4;
        }
        let echo = clamp(mix(c.g, abs(na - c.r) * 4.0 + u.treble * 0.2, 0.07), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(na, echo, nb, nc));
        return;
    }

    // 8: Shock Cleave (horizontal fault-line shear + strong bass/onset fracture)
    if (u.study == 8u) {
        let band_h = i32(10.0 + (1.0 - u.detail) * 28.0);
        let band_id = p.y / max(1, band_h);
        let bh = hash_u32(u32(band_id + 100) + (u.frame >> 3u) * 31u + u.seed);
        let shift = i32((bh - 0.5) * (4.0 + u.onset * 34.0 + u.bass * 20.0));
        let shifted = load_wrap(p + vec2<i32>(shift, 0), sz);
        let seam = select(0.0, 1.0, abs(bh - 0.5) > (0.44 - u.onset * 0.16));
        let sig = clamp(shifted.r * 0.94 + seam * (0.35 + u.onset * 0.65) + spec_x * 0.28, 0.0, 1.0);
        let out_sig = select(sig, 1.0 - sig, ptr_hit);
        let echo = clamp(mix(shifted.g, abs(out_sig - c.r) * 2.5 + seam * 0.4, 0.09), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(out_sig, echo, out_sig, 1.0));
        return;
    }

    // 9: Lichen Bloom (anisotropic dendritic crystal growth)
    if (u.study == 9u) {
        let n = load_wrap(p + vec2<i32>(0, -1), sz).r;
        let s = load_wrap(p + vec2<i32>(0,  1), sz).r;
        let e = load_wrap(p + vec2<i32>(1,  0), sz).r;
        let w = load_wrap(p + vec2<i32>(-1, 0), sz).r;
        let sum = n + s + e + w;
        let h = hash2i(p, u.frame + u.seed);
        let grow = sum > 0.85 && sum < 2.35 && h < (0.14 + u.bass * 0.35 + u.onset * 0.4);
        var sig = select(c.r * 0.994, clamp(c.r + 0.48, 0.0, 1.0), grow);
        if (sig > 0.97 && h < (0.02 + u.onset * 0.06)) { sig = 0.08; }
        if (ptr_hit) { sig = 1.0; }
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_y * 0.15, 0.07), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(sig, echo, sig, 1.0));
        return;
    }

    // 10: Strobe Stamp (rhythmic architectural stamps + audio pulse)
    if (u.study == 10u) {
        let cell_sz = 14.0 + (1.0 - u.detail) * 36.0;
        let gp = floor(vec2<f32>(f32(p.x), f32(p.y)) / cell_sz);
        let lp = fract(vec2<f32>(f32(p.x), f32(p.y)) / cell_sz) - vec2<f32>(0.5, 0.5);
        let gh = hash2i(vec2<i32>(i32(gp.x), i32(gp.y)), (u.frame >> 2u) + u.seed);
        let box_d = max(abs(lp.x), abs(lp.y));
        let ring = select(0.0, 1.0, abs(box_d - (0.15 + u.bass * 0.32)) < 0.075);
        let hit = select(0.0, ring, gh < (0.22 + u.onset * 0.72 + spec_x * 0.3));
        let sig = clamp(max(c.r * 0.94, hit) + select(0.0, 0.85, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, hit * 0.8 + abs(sig - c.r) * 2.0, 0.09), 0.0, 1.0);
        textureStore(dst_tex, p, vec4<f32>(sig, echo, sig, 1.0));
        return;
    }

    // 11: Voronoi Lattice (crisp cellular distance-field ridges + bass pulse)
    let scale = 4.0 + u.detail * 9.0;
    let guv = uv * scale;
    let ip = vec2<i32>(i32(floor(guv.x)), i32(floor(guv.y)));
    let fp = fract(guv);
    var d1 = 10.0;
    var d2 = 10.0;
    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            let nb = ip + vec2<i32>(dx, dy);
            let hx = hash2i(nb, u.seed + 11u);
            let hy = hash2i(nb, u.seed + 73u);
            let pt = vec2<f32>(f32(dx), f32(dy)) + vec2<f32>(
                0.5 + 0.38 * sin(u.time * 0.7 + hx * 6.28318 + u.bass * 2.2),
                0.5 + 0.38 * cos(u.time * 0.58 + hy * 6.28318 + u.mid * 2.2)
            );
            let dist = length(pt - fp);
            if (dist < d1) { d2 = d1; d1 = dist; }
            else if (dist < d2) { d2 = dist; }
        }
    }
    let ridge = smoothstep(0.12, 0.88, clamp(1.0 - (d2 - d1) * (3.2 + u.intensity * 2.2 + u.onset * 2.5), 0.0, 1.0));
    let sig = select(ridge, 1.0 - ridge, ptr_hit);
    let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_y * 0.25, 0.08), 0.0, 1.0);
    textureStore(dst_tex, p, vec4<f32>(sig, echo, sig, 1.0));
}
