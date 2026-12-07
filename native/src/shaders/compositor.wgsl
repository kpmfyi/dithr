struct CompParams {
    size: vec2<u32>,
    dither_mode: u32,   // 0=Dithr Signal (2x2 stochastic), 1=Bayer4, 2=Bayer8, 3=IGN, 4=Threshold
    sediment_mode: u32, // 0=Off, 1=Crystallize, 2=Layer, 3=Erode
    sediment_reset: u32,
    role_shift: u32,
    palette_count: u32,
    pixel_scale: u32,
    sediment: f32,
    tick: f32,
    scene_wipe: f32,
    _pad1: f32,
    palette: array<vec4<f32>, 5>,
    // Player-mode organic mask in physical pixels: (cx, cy, rx, ry). rx <= 0.0 => full-bleed Studio mode.
    mask_rect: vec4<f32>,
    // (scale_factor, mask_mode [0..4], sim_time, event_id)
    mask_meta: vec4<f32>,
    // (smoothed_bass, flow_phase, energy_tension, section_burst)
    mask_audio: vec4<f32>,
    // (prev_mask_mode, morph_t [0..1], alpha_export [0 or 1], 0.0)
    mask_morph: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: CompParams;
@group(0) @binding(1) var sim_tex: texture_2d<f32>;
@group(0) @binding(2) var sed_prev_tex: texture_2d<f32>;
@group(0) @binding(3) var sed_dst_tex: texture_storage_2d<rgba16float, write>;

fn hash_f2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn bayer4(p: vec2<u32>) -> f32 {
    let idx = (p.y & 3u) * 4u + (p.x & 3u);
    var m = array<f32, 16>(
         0.0,  8.0,  2.0, 10.0,
        12.0,  4.0, 14.0,  6.0,
         3.0, 11.0,  1.0,  9.0,
        15.0,  7.0, 13.0,  5.0
    );
    return (m[idx] + 0.5) / 16.0;
}

fn bayer8(p: vec2<u32>) -> f32 {
    let lo = bayer4(p) * 16.0 - 0.5;
    let hi = bayer4(p >> vec2<u32>(2u, 2u)) * 16.0 - 0.5;
    return (lo * 4.0 + hi + 0.5) / 64.0;
}

fn ign(p: vec2<u32>) -> f32 {
    let f = vec2<f32>(f32(p.x), f32(p.y));
    return fract(52.9829189 * fract(f.x * 0.06711056 + f.y * 0.00583715));
}

fn signal_threshold(p: vec2<u32>) -> f32 {
    let rank = f32(((p.x + p.y) & 1u) * 2u + (p.y & 1u)) * 0.25;
    let block = vec2<f32>(f32(p.x >> 1u), f32(p.y >> 1u));
    return fract(rank + hash_f2(block + vec2<f32>(37.0, 13.0)));
}

fn frame_hash(p: vec2<u32>, tick: f32) -> f32 {
    let f = vec2<f32>(f32(p.x) + tick * 0.37, f32(p.y) + tick * 0.19);
    return fract(sin(dot(f, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

@compute @workgroup_size(16, 16)
fn cs_composite(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.size.x || gid.y >= u.size.y) { return; }
    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let cur = textureLoad(sim_tex, p, 0);

    var out_rg = cur.rg;
    if (u.sediment_mode != 0u && u.sediment_reset == 0u && u.sediment > 0.001) {
        let prev = textureLoad(sed_prev_tex, p, 0).rg;
        let h = frame_hash(gid.xy, u.tick);
        let retain = 0.72 + u.sediment * 0.275;
        if (u.sediment_mode == 1u) {
            let keep = prev.x > (cur.x + 0.04) && h < retain;
            out_rg = select(cur.rg, prev, keep);
        } else if (u.sediment_mode == 2u) {
            out_rg = select(cur.rg, prev, h < retain);
        } else {
            let carve = abs(cur.x - prev.x) > (0.18 + u.sediment * 0.25);
            let keep = h < retain && !carve;
            out_rg = select(cur.rg, prev, keep);
        }
    }

    var out_px = vec4<f32>(out_rg.x, out_rg.y, cur.b, cur.a);
    // Crisp Beat-1 Ordered-Dither Brutalist Curtain Wipe when transitioning between studies!
    if (u.scene_wipe > 0.005) {
        let prev_full = textureLoad(sed_prev_tex, p, 0);
        let wipe_pos = 1.0 - clamp(u.scene_wipe, 0.0, 1.0);
        let px_x = f32(gid.x) / max(1.0, f32(u.size.x));
        let dither_edge = (bayer4(gid.xy) - 0.5) * 0.16;
        if (px_x + dither_edge > wipe_pos) {
            out_px = prev_full;
        }
    }
    textureStore(sed_dst_tex, p, out_px);
}

// -----------------------------------------------------------------------------
// Exact Dithr Crisp Pigment + Horizontal Carrier + Stationary Echo Dither Pass
// -----------------------------------------------------------------------------

@group(0) @binding(1) var final_tex: texture_2d<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    var out: VsOut;
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    out.pos = vec4<f32>(x, y, 0.0, 1.0);
    return out;
}

fn pick_pal(i: u32) -> vec3<f32> {
    let count = max(2u, min(5u, u.palette_count));
    let idx = (i + u.role_shift) % count;
    return u.palette[idx].rgb;
}

fn smin_poly(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / max(k, 0.0001), 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn spill_vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash_f2(i + vec2<f32>(0.0, 0.0));
    let b = hash_f2(i + vec2<f32>(1.0, 0.0));
    let c = hash_f2(i + vec2<f32>(0.0, 1.0));
    let d = hash_f2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn spill_fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var amp = 0.55;
    var q = p;
    for (var i = 0; i < 3; i = i + 1) {
        v = v + amp * (spill_vnoise(q) * 2.0 - 1.0);
        q = vec2<f32>(q.x * 1.92 - q.y * 0.65, q.x * 0.65 + q.y * 1.92) + vec2<f32>(13.7, 7.3);
        amp = amp * 0.48;
    }
    return v;
}

/// Tapered organic liquid tendril / teardrop capsule from `a` (radius `ra`) to `b` (radius `rb`).
fn sd_taper_drop(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0);
    return length(pa - ba * h) - mix(ra, rb, h);
}

/// Living audio-driven multi-scale liquid-spill SDF in logical points.
/// Features 6 asymmetric core pools that explode apart on song sections, 4-bar phrases, and
/// dynamic hits, 10 medium orbiting/pinching satellites (13–32pt), and 16 varied fine-to-medium
/// splash droplets & spray particles (4–13pt) that bloom outward on bursts and coalesce back in.
fn sd_liquid_spill(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);

    let bass = clamp(aud.x, 0.0, 1.8);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.45);
    // Smooth 2nd-order spring-damped splash displacement (starts at 0, blooms smoothly outward, coalesces!)
    let split = clamp(aud.w, 0.0, 1.35);
    let ev_ang = event_id;

    // Rhythmic pop-music groove: elastic kick squash-and-stretch + vocal lateral hip-sway!
    let sway_x = sin(flow * 0.85) * (7.5 + energy * 11.0);
    let bounce_y = -bass * 6.5 + cos(flow * 1.15) * (4.0 + energy * 5.5);
    let sq_x = 1.0 + bass * 0.055;
    let sq_y = 1.0 - bass * 0.035;
    let p_dance = vec2<f32>((p.x - sway_x) / sq_x, (p.y - bounce_y) / sq_y);

    // Expanding radial impact ripple wave (like a heavy droplet plunging into the main pool!)
    let rad_p = length(p_dance);
    let ripple_wave = sin(rad_p * 0.075 - split * 5.2 - t * 2.2) * (split * 6.0) * exp(-rad_p * 0.003);

    // 2D fluid domain warp driven by vocal/mid flow + bass swell
    let drift = vec2<f32>(flow * 0.28 + t * 0.13, -flow * 0.22 - t * 0.10);
    let wn_x = spill_fbm(p_dance * 0.0098 + drift);
    let wn_y = spill_fbm(p_dance * 0.0098 - drift * 0.82 + vec2<f32>(5.2, 9.1));
    let warp_amp = 9.5 + energy * 8.5 + bass * 5.5 + split * 5.5;
    let pw = p_dance + vec2<f32>(wn_x, wn_y) * warp_amp;

    // Fine liquid shoreline undulation + outward impact ripple
    let shore = spill_fbm(p_dance * 0.024 + vec2<f32>(t * 0.24, -t * 0.18)) * (3.0 + energy * 2.8) + ripple_wave;

    // 1. Six shifting asymmetric core pools that cleave apart dramatically on phrase/section bursts
    let core_swell = 1.0 + bass * 0.11 - split * 0.18;
    let sep = 1.0 + split * 0.68 + energy * 0.12;

    let a0 = ev_ang + flow * 0.22;
    let c0 = vec2<f32>(cos(a0) * rx * 0.10, sin(a0 * 1.2) * ry * 0.09) * sep;
    let d0 = length((pw - c0) * vec2<f32>(0.82, 1.04)) - (ry * 0.44 * core_swell) + shore;

    let a1 = ev_ang + 1.05 + flow * 0.28;
    let c1 = vec2<f32>(cos(a1) * rx * 0.34, sin(a1) * ry * 0.30) * sep;
    let d1 = length((pw - c1) * vec2<f32>(0.85, 1.02)) - (ry * 0.36 * core_swell) + shore * 0.7;

    let a2 = ev_ang + 2.25 - flow * 0.24;
    let c2 = vec2<f32>(cos(a2) * rx * 0.33, sin(a2) * ry * 0.31) * sep;
    let d2 = length((pw - c2) * vec2<f32>(0.80, 1.10)) - (ry * 0.34 * core_swell) + shore * 0.7;

    let a3 = ev_ang + 3.45 + flow * 0.31;
    let c3 = vec2<f32>(cos(a3) * rx * 0.37, sin(a3) * ry * 0.27) * sep;
    let d3 = length((pw - c3) * vec2<f32>(0.78, 1.08)) - (ry * 0.32 * core_swell) + shore * 0.6;

    let a4 = ev_ang + 4.60 - flow * 0.21;
    let c4 = vec2<f32>(cos(a4) * rx * 0.28, sin(a4) * ry * 0.35) * sep;
    let d4 = length((pw - c4) * vec2<f32>(0.88, 1.05)) - (ry * 0.30 * core_swell);

    let a5 = ev_ang + 5.55 + flow * 0.26;
    let c5 = vec2<f32>(cos(a5) * rx * 0.30, sin(a5) * ry * 0.28) * sep;
    let d5 = length((pw - c5) * vec2<f32>(0.84, 1.06)) - (ry * 0.27 * core_swell);

    // Surface tension loosens cleanly on bursts so core lobes shatter into separate floating pools
    let k_core = mix(34.0, 9.5, clamp(split, 0.0, 1.0));
    var d = smin_poly(d0, d1, k_core);
    d = smin_poly(d, d2, k_core);
    d = smin_poly(d, d3, k_core * 0.92);
    d = smin_poly(d, d4, k_core * 0.88);
    d = smin_poly(d, d5, k_core * 0.85);

    // 2. Ten varied medium orbiting/pinching/absorbing satellites (13pt–32pt radius)
    let k_drop = mix(23.0, 8.5, clamp(split * 0.85 + energy * 0.25, 0.0, 1.0));

    for (var i = 0; i < 10; i = i + 1) {
        let fi = f32(i);
        let h1 = fract(sin(fi * 12.9898 + 1.7) * 43758.5453);
        let h2 = fract(sin(fi * 78.233 + 3.1) * 43758.5453);
        let dir_sign = select(-1.0, 1.0, (i & 1) == 0);
        let orbit_ang = ev_ang * 0.72 + fi * 0.64 + (h2 - 0.5) * 0.32
            + (t * 0.15 + flow * 0.20) * (0.60 + 0.11 * fi) * dir_sign;

        // Absorb <-> Pinch-off cycle + strong burst outward fling
        let cycle = 0.5 + 0.5 * sin(t * (0.45 + fi * 0.065) + flow * 0.58 + fi * 1.73);
        let reach = mix(0.22, 0.65 + energy * 0.10, cycle) + split * (0.24 + 0.10 * h1) + bass * 0.06;
        let reach_clamped = clamp(reach, 0.18, 0.81);

        let dir = vec2<f32>(cos(orbit_ang), sin(orbit_ang));
        let dc = vec2<f32>(dir.x * rx * reach_clamped, dir.y * ry * reach_clamped);

        // Wide size variety: from 13pt teardrops up to 32pt bold islands
        let base_r = 13.0 + 18.5 * h1 + bass * 3.2;

        let rel = pw - dc;
        let along = dot(rel, dir);
        let perp = dot(rel, vec2<f32>(-dir.y, dir.x));
        let stretch = 1.0 + 0.24 * smoothstep(0.34, 0.80, reach_clamped);
        let drop_d = length(vec2<f32>(along / stretch, perp * (1.0 + 0.11 * (stretch - 1.0)))) - base_r;

        let neck_vis = smoothstep(0.36, 0.54, reach_clamped) * (1.0 - smoothstep(0.60, 0.73, reach_clamped));
        if (neck_vis > 0.02) {
            let tail_pt = dc - dir * (base_r * 1.45 * neck_vis);
            let bridge = sd_taper_drop(pw, dc, tail_pt, base_r * 0.62, base_r * 0.20);
            d = smin_poly(d, min(drop_d, bridge), k_drop);
        } else {
            d = smin_poly(d, drop_d, k_drop);
        }
    }

    // 3. Sixteen varied fine-to-medium splash droplets & spray particles (4pt–13pt)
    // Nestled near the perimeter at rest, scattering outward in a lively spray on bursts & phrases!
    for (var j = 0; j < 16; j = j + 1) {
        let fj = f32(j);
        let hj1 = fract(sin(fj * 39.346 + 2.3) * 43758.5453);
        let hj2 = fract(sin(fj * 91.113 + 5.7) * 43758.5453);
        let sgn = select(-1.0, 1.0, (j & 1) == 0);

        let oa = ev_ang * (0.9 + 0.4 * hj2) + fj * 0.398 + (hj1 - 0.5) * 0.25
            + (t * (0.16 + 0.14 * hj2) + flow * 0.24) * sgn;

        let pulse = 0.5 + 0.5 * sin(t * (0.55 + 0.35 * hj1) + fj * 2.1);
        let base_r_dist = mix(0.46, 0.74, pulse * 0.65 + hj2 * 0.35);
        let orad = clamp(base_r_dist + split * (0.16 + 0.12 * hj1) + bass * 0.04, 0.36, 0.87);

        let odir = vec2<f32>(cos(oa), sin(oa));
        let oc = vec2<f32>(odir.x * rx * orad, odir.y * ry * orad);

        // Varied sizes from crisp 4.2pt spray beads up to 13pt teardrop splashes
        let pr = 4.2 + 8.8 * (hj1 * hj1) + bass * 1.4;
        if (pr > 7.2) {
            let splash = sd_taper_drop(p, oc - odir * (pr * 0.72), oc + odir * (pr * 0.42), pr * 0.40, pr);
            d = smin_poly(d, splash, 6.5);
        } else {
            let bead = length(p - oc) - pr;
            d = smin_poly(d, bead, 3.5);
        }
    }

    return d;
}

fn sd_round_box2(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn rot2(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}

/// Mode 1: Shattered Prism — floating faceted crystal shards that fracture apart on phrase/section bursts
/// and magnetically snap back into a sleek architectural mosaic.
fn sd_shattered_prism(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.5);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.2);
    let burst = clamp(aud.w, 0.0, 1.25);
    let split = burst;
    let ev_ang = event_id * 0.65;

    var d = 1e6;
    // 14 floating crystal shards arranged in an asymmetric faceted cluster
    for (var i = 0; i < 14; i = i + 1) {
        let fi = f32(i);
        let h1 = fract(sin(fi * 17.31 + 1.2) * 43758.5453);
        let h2 = fract(sin(fi * 53.79 + 4.6) * 43758.5453);
        let h3 = fract(sin(fi * 89.17 + 2.9) * 43758.5453);

        // Ring/cluster placement: 4 large inner shards + 10 outer angular facets
        let is_core = i < 4;
        let base_ang = ev_ang + fi * select(0.63, 1.57, is_core) + (h2 - 0.5) * 0.35;
        let base_rad = select(0.46 + 0.22 * h1, 0.16 + 0.10 * h1, is_core);
        let explode = split * select(0.26 + 0.14 * h3, 0.16 + 0.08 * h3, is_core) + bass * 0.04;
        let rad = clamp(base_rad + explode, 0.08, 0.80);

        let hover_y = sin(t * (0.7 + 0.4 * h2) + fi * 1.9 + flow * 0.3) * (4.0 + energy * 4.5);
        let center = vec2<f32>(cos(base_ang) * rx * rad, sin(base_ang) * ry * rad + hover_y);

        let tilt = base_ang * 0.5 + (h3 - 0.5) * 0.9 + split * (h1 - 0.5) * 0.95 + sin(t * 0.4 + fi) * 0.08;
        let lp = rot2(p - center, tilt);

        let sw = select(18.0 + 22.0 * h1, 46.0 + 24.0 * h1, is_core) * (1.0 + bass * 0.08);
        let sh = select(12.0 + 18.0 * h2, 34.0 + 20.0 * h2, is_core) * (1.0 + bass * 0.08);
        // Chamfered crystal diamond/polygon via intersecting rotated rounded boxes
        let b1 = sd_round_box2(lp, vec2<f32>(sw, sh), 4.0);
        let b2 = sd_round_box2(rot2(lp, 0.52 + h3 * 0.4), vec2<f32>(sw * 0.95, sh * 1.12), 4.0);
        let shard = max(b1, b2);
        d = min(d, shard);
    }
    return d;
}

/// Mode 2: Cymatic Bloom — hypnotic acoustic lotus mandala with breathing petals, concentric
/// resonant rings, and an expanding burst halo of shader-filled orbs.
fn sd_cymatic_bloom(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let r_min = max(min(half_sz.x, half_sz.y), 90.0);
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.5);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.2);
    let burst = clamp(aud.w, 0.0, 1.25);
    let split = burst;

    // Gentle aspect scaling so the bloom fills wide or tall windows gracefully
    let q = vec2<f32>(p.x * (r_min / rx) * 1.18, p.y * (r_min / ry) * 1.02);
    let ang = atan2(q.y, q.x);
    let rad = length(q);

    // 7-petal primary harmonic wave + 14-petal subtle overtone
    let spin = flow * 0.22 + t * 0.14 + event_id * 0.6;
    let petals = 7.0;
    let wave1 = cos((ang + spin) * petals) * (20.0 + bass * 14.0 + energy * 10.0);
    let wave2 = sin((ang - spin * 1.35) * (petals * 2.0)) * (6.5 + split * 9.0);
    let core_r = r_min * (0.58 + bass * 0.07 - split * 0.08) + wave1 + wave2;
    var d = rad - core_r;

    // Breathing outer resonant shockwave ring that detaches on bursts
    let ring_r = r_min * (0.76 + split * 0.16 + bass * 0.04) + cos((ang - spin * 0.8) * petals) * 8.0;
    let ring_w = 5.5 + energy * 4.5 + split * 4.0;
    let ring = abs(rad - ring_r) - ring_w;
    // Carve rhythmic gaps in the outer ring so it becomes curved floating arcs!
    let arc_gap = cos((ang + spin * 0.6) * petals) + 0.15 - split * 0.45;
    let arcs = max(ring, arc_gap * 14.0);
    d = smin_poly(d, arcs, 8.0);

    // 10 orbiting harmonic petal-tip orbs that shoot outward on phrase bursts
    for (var i = 0; i < 10; i = i + 1) {
        let fi = f32(i);
        let oa = fi * 0.6283185 + spin * select(-0.9, 1.1, (i & 1) == 0);
        let dist = r_min * (0.72 + 0.10 * sin(t * 0.8 + fi * 1.7) + split * 0.18);
        let oc = vec2<f32>(cos(oa), sin(oa)) * dist;
        let orb_r = 9.0 + 7.5 * fract(sin(fi * 19.1) * 43758.5453) + bass * 2.8;
        d = smin_poly(d, length(q - oc) - orb_r, 6.0);
    }
    return d;
}

/// Mode 3: Kinetic Louvers — sculpted floating Op-Art liquid ribbons / horizontal wave slats
/// that ripple smoothly, swell on bass, and shear apart horizontally on musical bursts.
fn sd_kinetic_louvers(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.5);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.2);
    let burst = clamp(aud.w, 0.0, 1.25);
    let split = burst;

    var d = 1e6;
    let n_bars = 11;
    let span_y = ry * 1.66;
    let step_y = span_y / f32(n_bars);

    for (var i = 0; i < n_bars; i = i + 1) {
        let fi = f32(i);
        let norm_y = (fi + 0.5) / f32(n_bars) * 2.0 - 1.0; // -1..1
        let cy = norm_y * (ry * 0.83);

        // Organic elliptical envelope (wider in center, tapering at top & bottom)
        let env = sqrt(max(0.12, 1.0 - norm_y * norm_y * 0.78));
        let wave_w = 0.76 + 0.16 * sin(fi * 1.3 + flow * 0.7 + event_id * 1.1);
        let half_w = rx * env * wave_w * (0.86 + bass * 0.09);

        // Opposite-direction horizontal shear on phrase/section bursts + gentle travelling wave
        let dir_s = select(-1.0, 1.0, (i & 1) == 0);
        let drift_x = sin(t * 0.75 + fi * 0.65 + flow * 0.45) * (14.0 + energy * 14.0)
            + dir_s * split * rx * 0.24;

        // Subtle vertical wave bend along each slat
        let bend_y = sin(p.x * 0.014 + t * 0.9 + fi * 0.55) * (3.0 + energy * 3.5);
        let bar_h = step_y * (0.37 + 0.08 * bass - 0.07 * split);
        let lp = vec2<f32>(p.x - drift_x, (p.y - cy) - bend_y);
        let bar = sd_round_box2(lp, vec2<f32>(half_w, max(bar_h, 3.5)), max(bar_h, 3.5));
        d = min(d, bar);
    }
    return d;
}

/// Mode 4: Gravity Swarm — dispersed living galaxy of 22 varied floating orbs & stretched comet pills
/// swirling in a figure-8 orbital current that supernovas outward on phrase/section bursts.
fn sd_gravity_swarm(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.5);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.2);
    let burst = clamp(aud.w, 0.0, 1.25);
    let split = burst;
    let ev = event_id * 0.85;

    var d = 1e6;
    let k_merge = mix(18.0, 5.0, clamp(split, 0.0, 1.0));
    for (var i = 0; i < 22; i = i + 1) {
        let fi = f32(i);
        let h1 = fract(sin(fi * 14.73 + 0.9) * 43758.5453);
        let h2 = fract(sin(fi * 41.29 + 3.7) * 43758.5453);
        let h3 = fract(sin(fi * 73.11 + 6.1) * 43758.5453);

        // Lissajous / figure-8 galaxy stream + supernova radial push on bursts
        let ph = ev + fi * 0.58 + (t * (0.28 + 0.22 * h2) + flow * 0.32) * select(-1.0, 1.0, (i & 1) == 0);
        let stream_x = sin(ph) * rx * (0.58 + 0.16 * h1);
        let stream_y = sin(ph * 2.0 + h3 * 2.5) * ry * (0.52 + 0.18 * h2);
        let base_pos = vec2<f32>(stream_x, stream_y);
        let burst_dir = normalize(base_pos + vec2<f32>(0.001, 0.001));
        let pos = base_pos + burst_dir * (split * (38.0 + 48.0 * h3));

        // Clamp comfortably inside viewport
        let c = vec2<f32>(
            clamp(pos.x, -rx * 0.84, rx * 0.84),
            clamp(pos.y, -ry * 0.80, ry * 0.80)
        );
        // Wide size variety: 8pt micro-moons up to 38pt hero islands
        let r = 8.0 + 30.0 * (h1 * h1) + bass * 3.5;
        let vel_dir = normalize(vec2<f32>(cos(ph), 2.0 * cos(ph * 2.0 + h3 * 2.5)) + vec2<f32>(0.001, 0.001));
        let stretch_len = r * (0.25 + 0.45 * energy + 0.40 * split);
        let body = sd_taper_drop(p, c - vel_dir * stretch_len, c + vel_dir * stretch_len, r * 0.72, r);
        d = smin_poly(d, body, k_merge);
    }
    return d;
}

/// Mode 5: Vinyl / CD Disc — exact 1:1 coordinate match with `step_vinyl_platter` & `step_compact_disc`
/// (including the real punched-out transparent center spindle hole at `r = 0.145`).
fn sd_disc_mask(p: vec2<f32>, body_h_pt: f32, full_aspect: f32, t: f32, aud: vec4<f32>) -> f32 {
    let bass = clamp(aud.x, 0.0, 1.5);
    let split = clamp(aud.w, 0.0, 1.25);
    let r_outer = 0.44 * min(1.0, full_aspect) * body_h_pt;
    let r_hole = r_outer * 0.145;
    let rad = length(p);

    // Exact disc with punched transparent center spindle hole
    var d = max(rad - r_outer, r_hole - rad);

    // Subtle concentric acoustic halo ring on phrase/section bursts
    if (split > 0.05) {
        let halo_r = r_outer + 5.0 + split * 9.0 + bass * 1.5;
        let halo_w = 2.2 * clamp(split, 0.0, 1.0);
        let halo = abs(rad - halo_r) - halo_w;
        d = min(d, halo);
    }
    return d;
}

/// Mode 6: Cassette Shell — exact 1:1 coordinate match with `step_cassette_deck`
/// (outer housing + bottom trapezoid bulge + two real spinning 6-tooth sprocket hub cutouts!).
fn sd_cassette_mask(p: vec2<f32>, body_h_pt: f32, full_aspect: f32, t: f32, aud: vec4<f32>) -> f32 {
    let ch = 0.5 * min(0.84, (full_aspect * 0.88) / 1.58) * body_h_pt;
    let q = p / max(ch, 1.0); // exact normalized cassette coords matching sim_media.wgsl

    let shell_d = sd_round_box2(q, vec2<f32>(1.56, 0.98), 0.12);
    let trap_w = 1.08 - max(0.0, q.y - 0.58) * 0.36;
    let head_d = sd_round_box2(q - vec2<f32>(0.0, 0.78), vec2<f32>(trap_w, 0.24), 0.07);
    var body_d = min(shell_d, head_d);

    // Punch out the two spinning 6-tooth sprocket hub holes cleanly to the desktop!
    let l_hub = vec2<f32>(-0.66, -0.05);
    let r_hub = vec2<f32>( 0.66, -0.05);
    let dl = length(q - l_hub);
    let dr = length(q - r_hub);
    let al = atan2(q.y - l_hub.y, q.x - l_hub.x) + t * 2.25;
    let ar = atan2(q.y - r_hub.y, q.x - r_hub.x) + t * 2.95;

    let hole_l = (0.19 - select(0.0, 0.055, sin(al * 6.0) > 0.25)) - dl;
    let hole_r = (0.19 - select(0.0, 0.055, sin(ar * 6.0) > 0.25)) - dr;
    body_d = max(body_d, max(hole_l, hole_r));

    return body_d * ch;
}

/// Mode 7: Torn Strata — messy multi-scale shredded magnetic-tape & torn-paper collage.
/// Stacks unequal-height brutalist slabs, mid torn strips, razor-thin 3pt whiskers, deep jagged
/// dropouts, and flying sheared ribbon debris — zero uniform rows!
fn sd_torn_strata(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.8);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.45);
    let split = clamp(aud.w, 0.0, 1.35);

    // Non-uniform warped Y coordinate so every torn band has a completely different thickness!
    let ny = p.y / ry;
    let warp_y = p.y + spill_fbm(vec2<f32>(0.4, p.y * 0.022 + event_id * 0.3)) * 28.0;

    // Layer A: Coarse irregular torn slabs
    let bid_a = floor(warp_y / 19.0);
    let ha1 = hash_f2(vec2<f32>(bid_a, 1.7));
    let ha2 = hash_f2(vec2<f32>(bid_a, 7.3));
    let ha3 = hash_f2(vec2<f32>(bid_a, 19.1));

    // Layer B: Fine shredded tape whiskers (5pt strips with wild independent shear!)
    let bid_b = floor((p.y + sin(p.y * 0.05) * 6.0) / 5.5);
    let hb1 = hash_f2(vec2<f32>(bid_b, 31.4));
    let hb2 = hash_f2(vec2<f32>(bid_b, 53.9));

    // Wild opposing horizontal shear per band + chaotic burst rip
    let sgn_a = select(-1.0, 1.0, ha2 > 0.5);
    let shear_a = sgn_a * (split * rx * (0.14 + 0.34 * ha3) + bass * 18.0 * (ha1 - 0.35))
        + sin(flow * (0.5 + 0.8 * ha1) + bid_a * 2.3) * (10.0 + energy * 18.0);
    let sgn_b = select(-1.0, 1.0, hb2 > 0.5);
    let shear_b = sgn_b * (split * rx * (0.20 + 0.36 * hb1) + bass * 22.0 * (hb2 - 0.4))
        + cos(flow * (0.9 + 0.9 * hb2) + bid_b * 1.9) * (12.0 + energy * 20.0);

    // Asymmetric jagged left/right extents (ripped deeper on one side, long overhang on other!)
    let left_edge = -rx * (0.42 + 0.46 * ha1) + spill_fbm(vec2<f32>(p.y * 0.06, 2.1 + flow * 0.12)) * 34.0;
    let right_edge = rx * (0.38 + 0.50 * ha3) + spill_fbm(vec2<f32>(p.y * 0.06, 8.7 - flow * 0.14)) * 34.0;
    let env_y = 1.0 - smoothstep(0.58, 0.96, abs(ny));

    let px_a = p.x - shear_a;
    let in_a_x = max(left_edge * env_y - px_a, px_a - right_edge * env_y);
    // Random deep vertical tear dropouts between slabs
    let gap_a = select(-4.0, 6.0, ha2 > 0.80 && abs(ny) > 0.25);
    var d = max(in_a_x, max(abs(p.y) - ry * (0.86 + 0.08 * ha1), gap_a));

    // Carve chaotic torn internal holes & shredded rifts
    let hole_n = spill_fbm(vec2<f32>(px_a * 0.022, bid_a * 1.7 + flow * 0.08));
    let hole_cut = (0.36 - split * 0.12 - energy * 0.06) - hole_n;
    if (ha3 > 0.48 && hole_cut < 0.0) {
        d = max(d, -hole_cut * 24.0);
    }

    // Union in razor-thin shredded horizontal tape whiskers shooting far out past the torn edges!
    if (hb1 > 0.54 && abs(ny) < 0.88) {
        let px_b = p.x - shear_b;
        let w_b = rx * (0.45 + 0.44 * hb2) * env_y;
        let y_cell = (bid_b + 0.5) * 5.5;
        let whisker = sd_round_box2(vec2<f32>(px_b, p.y - y_cell), vec2<f32>(max(w_b, 18.0), 1.4 + hb1 * 1.8), 0.5);
        d = min(d, whisker);
    }

    // Keep safely inside viewport bounds
    let bounds = sd_round_box2(p, vec2<f32>(rx * 0.95, ry * 0.94), 2.0);
    return max(d, bounds);
}

/// Mode 8: Entropy Blocks — chaotic 3-tier recursive brutalist BSP + glitch slivers & void cutouts.
/// Mixes coarse concrete plates, mid irregular blocks, and fine 4–9pt detached pixel-sort chips
/// scattering along orthogonal glitch tracks — zero uniform grid!
fn sd_entropy_blocks(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.8);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.45);
    let split = clamp(aud.w, 0.0, 1.35);

    // Coarse irregular BSP domain warp (uneven horizontal & vertical fault lines)
    let row_id = floor(p.y / 22.0);
    let row_h = hash_f2(vec2<f32>(row_id, 4.1));
    let row_slip = (row_h - 0.5) * (split * 68.0 + bass * 16.0 + energy * 14.0);
    let ps = vec2<f32>(p.x - row_slip, p.y);

    // Evaluate 3 nested irregular block lattices (coarse 54pt, mid 24pt, fine 9pt glitch chips)
    var d = 1e6;

    // Tier 1: Coarse brutalist slabs (non-square 62x44pt irregular cells)
    let c1 = floor(ps / vec2<f32>(62.0, 44.0));
    let h1a = hash_f2(c1 + vec2<f32>(1.3, 2.7));
    let h1b = hash_f2(c1 + vec2<f32>(9.1, 5.4));
    let p1 = ps - (c1 + vec2<f32>(0.5)) * vec2<f32>(62.0, 44.0);
    let r1 = length(vec2<f32>(ps.x / (rx * 0.86), ps.y / (ry * 0.84)));
    let keep1 = r1 < (0.76 + (h1a - 0.5) * 0.46 + bass * 0.06) && h1b > (0.16 + split * 0.14);
    if (keep1) {
        let bw = 18.0 + 18.0 * h1a;
        let bh = 12.0 + 14.0 * h1b;
        d = min(d, sd_round_box2(p1, vec2<f32>(bw, bh), 1.0));
    }

    // Tier 2: Mid fractured plates (26x18pt cells with independent vertical slip!)
    let col_id = floor(p.x / 26.0);
    let col_h = hash_f2(vec2<f32>(col_id, 13.7));
    let col_slip = sin(flow * (0.6 + col_h * 0.7) + col_id * 1.4 + event_id * 0.3) * (10.0 + energy * 14.0)
        + (col_h - 0.5) * split * 52.0;
    let p2_all = vec2<f32>(p.x, p.y - col_slip);
    let c2 = floor(p2_all / vec2<f32>(26.0, 18.0));
    let h2a = hash_f2(c2 + vec2<f32>(17.2, 8.9));
    let h2b = hash_f2(c2 + vec2<f32>(31.5, 4.1));
    let p2 = p2_all - (c2 + vec2<f32>(0.5)) * vec2<f32>(26.0, 18.0);
    let r2 = length(vec2<f32>(p2_all.x / (rx * 0.90), p2_all.y / (ry * 0.88)));
    let keep2 = r2 < (0.82 + (h2a - 0.5) * 0.52 + split * 0.12) && h2b > (0.34 - energy * 0.08);
    if (keep2) {
        let bw = 6.0 + 9.5 * h2a;
        let bh = 4.0 + 6.5 * h2b;
        d = min(d, sd_round_box2(p2, vec2<f32>(bw, bh), 0.8));
    }

    // Tier 3: Fine 9x6pt detached glitch slivers & micro-blocks peppering the outer perimeter!
    let c3 = floor(ps / vec2<f32>(10.0, 6.0));
    let h3a = hash_f2(c3 + vec2<f32>(43.1, 22.8));
    let h3b = hash_f2(c3 + vec2<f32>(71.9, 11.3));
    let p3 = ps - (c3 + vec2<f32>(0.5)) * vec2<f32>(10.0, 6.0);
    let r3 = length(vec2<f32>(ps.x / (rx * 0.94), ps.y / (ry * 0.92)));
    if (r3 > 0.45 && r3 < (0.94 + split * 0.06) && h3a > (0.78 - split * 0.12 - energy * 0.06)) {
        d = min(d, sd_round_box2(p3, vec2<f32>(2.5 + 4.0 * h3b, 1.5 + 2.0 * h3a), 0.4));
    }

    // Clamp cleanly inside viewport with smooth positive outside fallback
    let bounds = sd_round_box2(p, vec2<f32>(rx * 0.95, ry * 0.94), 2.0);
    if (d > 1e5) {
        return max(bounds, (r1 - 0.65) * min(rx, ry) * 0.5 + 3.0);
    }
    return max(d, bounds);
}

/// Mode 9: Seismic Rift — raw jagged concrete/basalt fracture mass split by branching lightning
/// fault fissures that slide apart asymmetrically on beats, surrounded by messy angular rubble.
fn sd_seismic_rift(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.8);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.45);
    let split = clamp(aud.w, 0.0, 1.35);

    // High-frequency jagged lightning noise for authentic fractured stone/glass fault lines
    let jag_hi = spill_fbm(p * 0.048 + vec2<f32>(event_id * 0.35, -event_id * 0.22)) * 12.0;
    let jag_lo = spill_fbm(p * 0.014 + vec2<f32>(3.1, 7.4 + flow * 0.06)) * 28.0;
    let jag = jag_lo + jag_hi;

    // 4 intersecting jagged fault planes creating irregular asymmetric tectonic plates
    let f1 = (p.x * 0.58 + p.y * 0.81) + jag * 0.95 - sin(flow * 0.25) * 18.0;
    let f2 = (p.x * -0.79 + p.y * 0.61) + jag * 0.80 + 28.0;
    let f3 = (p.y * 0.96 - p.x * 0.28) - jag * 0.72 - 42.0;
    let f4 = (p.x * 0.92 - p.y * 0.39) + jag * 0.65 + 48.0;

    // Tectonic plate slip vectors (each plate slides in its own asymmetric direction on bursts!)
    let slip = split * 30.0 + bass * 8.0 + energy * 5.0;
    var q = p;
    q = q + select(vec2<f32>(-0.62, 0.44), vec2<f32>(0.58, -0.48), f1 > 0.0) * slip;
    q = q + select(vec2<f32>(-0.35, -0.55), vec2<f32>(0.42, 0.48), f2 > 0.0) * (slip * 0.72);
    q = q + select(vec2<f32>(0.25, -0.35), vec2<f32>(-0.28, 0.32), f3 > 0.0) * (slip * 0.55);

    // Raw asymmetric jagged outer rock/concrete silhouette (NOT a smooth box or ellipse!)
    let outer_jag = spill_fbm(q * 0.013 + vec2<f32>(flow * 0.08, 1.9)) * 38.0
        + spill_fbm(q * 0.045 - vec2<f32>(2.4, flow * 0.11)) * 12.0;
    let base = length(vec2<f32>(q.x / (rx * 0.82), q.y / (ry * 0.80))) * min(rx, ry) * 0.88 - min(rx, ry) * 0.66 + outer_jag;

    // Carve branching yawning rifts straight through to the macOS desktop!
    let w1 = 4.0 + split * 16.0 + bass * 4.0;
    let w2 = 3.0 + split * 12.0 + energy * 2.5;
    let w3 = 2.4 + split * 9.5;
    let w4 = 2.0 + split * 8.0;
    let rifts = max(max(w1 - abs(f1), w2 - abs(f2)), max(w3 - abs(f3), w4 - abs(f4)));
    var d = max(base, rifts);

    // 16 messy angular concrete splinters & micro-rubble flung outward around the fault mouths
    for (var i = 0; i < 16; i = i + 1) {
        let fi = f32(i);
        let h1 = hash_f2(vec2<f32>(fi, 3.7));
        let h2 = hash_f2(vec2<f32>(fi, 11.9));
        let h3 = hash_f2(vec2<f32>(fi, 29.3));
        let ang = fi * 0.395 + h1 * 0.45 + event_id * 0.18;
        let rad = clamp(0.62 + 0.22 * h2 + split * (0.10 + 0.12 * h3), 0.48, 0.90);
        let sc = vec2<f32>(cos(ang) * rx * rad, sin(ang) * ry * rad);
        let sp = rot2(p - sc, ang * 1.3 + h3 * 2.4 + split * 0.6);
        let sw = 3.5 + 17.0 * (h1 * h1);
        let sh = 2.0 + 8.5 * (h2 * h2);
        let shard = max(
            sd_round_box2(sp, vec2<f32>(sw, sh), 0.6),
            sd_round_box2(rot2(sp, 0.65 + h3 * 0.5), vec2<f32>(sw * 0.9, sh * 1.3), 0.6)
        );
        d = min(d, shard);
    }

    let bounds = sd_round_box2(p, vec2<f32>(rx * 0.95, ry * 0.94), 2.0);
    return max(d, bounds);
}

/// Mode 10: Pixel Erosion — messy 3-scale melting pixel-sort cascade (16pt + 8pt + 4pt blocks!)
/// with chaotic vertical icicle drips, eaten-out Swiss-cheese cavities, and fine pixel dust sparks.
fn sd_pixel_erosion(p: vec2<f32>, half_sz: vec2<f32>, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let rx = max(half_sz.x, 140.0);
    let ry = max(half_sz.y, 100.0);
    let bass = clamp(aud.x, 0.0, 1.8);
    let flow = aud.y;
    let energy = clamp(aud.z, 0.0, 1.45);
    let split = clamp(aud.w, 0.0, 1.35);

    // Chaotic per-column pixel-sort melt (combining coarse 16pt & fine 4pt column drips!)
    let col_fine = floor(p.x / 5.0);
    let cf_h = hash_f2(vec2<f32>(col_fine, 2.3));
    let col_mid = floor(p.x / 16.0);
    let cm_h = hash_f2(vec2<f32>(col_mid, 8.7));

    let drip = (cm_h - 0.35) * (44.0 + split * 62.0 + energy * 24.0)
        + sin(flow * (0.8 + cf_h * 1.1) + col_fine * 0.42 + event_id * 0.4) * (14.0 + energy * 18.0)
        + (cf_h - 0.4) * (22.0 + split * 38.0);

    // Asymmetric diagonal decay field (heavier on one side, raggedly melted on the other!)
    let pm = vec2<f32>(p.x, p.y - drip * 0.55);
    let base_rad = length(vec2<f32>(pm.x / (rx * 0.82), pm.y / (ry * 0.78)));

    // 3 nested macro-pixel scales: 16pt core blocks, 8pt eroding clusters, 4.5pt fine pixel-sort dust!
    let c16 = floor(p / 16.0);
    let n16 = spill_vnoise(c16 * 0.42 + vec2<f32>(flow * 0.18, -flow * 0.25));
    let h16 = hash_f2(c16 + vec2<f32>(3.1, 7.9));

    let c8 = floor(p / 8.0);
    let n8 = spill_vnoise(c8 * 0.38 + vec2<f32>(-flow * 0.28, flow * 0.35));
    let h8 = hash_f2(c8 + vec2<f32>(19.4, 5.2));

    let c4 = floor(p / 4.5);
    let h4 = hash_f2(c4 + vec2<f32>(41.7, 13.3 + floor(t * 2.0) * 0.0)); // stationary grain, zero strobe!

    let thresh16 = 0.76 + bass * 0.06 + (n16 - 0.5) * (0.58 + split * 0.35);
    let thresh8  = 0.84 + bass * 0.07 + (n8  - 0.5) * (0.64 + split * 0.45);
    let thresh4  = 0.94 + split * 0.10 + (n8 - 0.5) * 0.55;

    // Eaten-out interior cavities (Swiss-cheese pixel erosion pockets!)
    let cavity = n16 < (0.20 + split * 0.10) && h8 < 0.65 && base_rad > 0.22;

    let alive16 = base_rad < thresh16 && !cavity;
    let alive8  = base_rad < thresh8 && h8 > (0.34 - energy * 0.10) && !cavity;
    let alive4  = base_rad > 0.42 && base_rad < thresh4 && h4 > (0.74 - split * 0.14 - energy * 0.08);

    let bounds = sd_round_box2(p, vec2<f32>(rx * 0.95, ry * 0.94), 2.0);
    if (bounds < 0.0) {
        if (alive16) {
            let lp = p - (c16 + vec2<f32>(0.5)) * 16.0;
            return sd_round_box2(lp, vec2<f32>(8.2, 8.2), 0.5);
        }
        if (alive8) {
            let lp = p - (c8 + vec2<f32>(0.5)) * 8.0;
            return sd_round_box2(lp, vec2<f32>(3.6, 3.6), 0.4);
        }
        if (alive4) {
            let lp = p - (c4 + vec2<f32>(0.5)) * 4.5;
            return sd_round_box2(lp, vec2<f32>(1.9, 1.9), 0.2);
        }
    }
    return max(bounds, (base_rad - thresh8) * min(rx, ry) * 0.55 + 2.5);
}

fn eval_single_mask(p: vec2<f32>, half_sz: vec2<f32>, body_h_pt: f32, full_aspect: f32, mode: u32, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    if (mode == 1u) {
        return sd_shattered_prism(p, half_sz, t, event_id, aud);
    } else if (mode == 2u) {
        return sd_cymatic_bloom(p, half_sz, t, event_id, aud);
    } else if (mode == 3u) {
        return sd_kinetic_louvers(p, half_sz, t, event_id, aud);
    } else if (mode == 4u) {
        return sd_gravity_swarm(p, half_sz, t, event_id, aud);
    } else if (mode == 5u) {
        return sd_disc_mask(p, body_h_pt, full_aspect, t, aud);
    } else if (mode == 6u) {
        return sd_cassette_mask(p, body_h_pt, full_aspect, t, aud);
    } else if (mode == 7u) {
        return sd_torn_strata(p, half_sz, t, event_id, aud);
    } else if (mode == 8u) {
        return sd_entropy_blocks(p, half_sz, t, event_id, aud);
    } else if (mode == 9u) {
        return sd_seismic_rift(p, half_sz, t, event_id, aud);
    } else if (mode == 10u) {
        return sd_pixel_erosion(p, half_sz, t, event_id, aud);
    }
    return sd_liquid_spill(p, half_sz, t, event_id, aud);
}

fn eval_player_mask(p: vec2<f32>, half_sz: vec2<f32>, body_h_pt: f32, full_aspect: f32, mode: u32, t: f32, event_id: f32, aud: vec4<f32>) -> f32 {
    let mt = clamp(u.mask_morph.y, 0.0, 1.0);
    let prev_mode = u32(floor(u.mask_morph.x + 0.02));
    if (mt < 0.998 && prev_mode != mode) {
        let d0 = eval_single_mask(p, half_sz, body_h_pt, full_aspect, prev_mode, t, event_id, aud);
        let d1 = eval_single_mask(p, half_sz, body_h_pt, full_aspect, mode, t, event_id, aud);
        let k = smoothstep(0.0, 1.0, mt);
        // Organic liquid-shear transition wave during mid-morph
        let mid_arc = sin(k * 3.14159265);
        let wave = spill_fbm(p * 0.022 + vec2<f32>(t * 0.55, -t * 0.35)) * 11.0 * mid_arc;
        return mix(d0, d1, k) + wave;
    }
    return eval_single_mask(p, half_sz, body_h_pt, full_aspect, mode, t, event_id, aud);
}

/// Renders a genuine Apple macOS Tahoe Liquid Glass capsule SDF at `p_pt` with curved-lens
/// internal refraction tint (sampling the active shader's OKLCH palette), crisp top-left &
/// bottom-right crystal specular rims, and a soft diffused contact drop shadow.
/// Returns premultiplied `vec4(rgb, alpha)`.
fn render_liquid_glass_pill(p_pt: vec2<f32>, center: vec2<f32>, half_sz: vec2<f32>, scale: f32, pal_tint: vec3<f32>) -> vec4<f32> {
    let lp = p_pt - center;
    let r = min(half_sz.x, half_sz.y);
    let d = sd_round_box2(lp, half_sz, r);

    // Soft diffused macOS glass shadow beneath pill
    let d_sh = sd_round_box2(lp - vec2<f32>(0.0, 4.5), half_sz + vec2<f32>(0.5, 0.5), r);
    let sh_a = exp(-max(d_sh, 0.0) * 0.22) * 0.34 * smoothstep(18.0, 0.0, max(d_sh, 0.0));

    let aa = 0.75 / max(scale, 1.0);
    let inside = 1.0 - smoothstep(-aa, aa, d);
    if (inside <= 0.001 && sh_a <= 0.001) {
        return vec4<f32>(0.0);
    }

    // Normalized position inside the curved glass lens (-1..1)
    let ny = clamp(lp.y / max(half_sz.y, 1.0), -1.0, 1.0);
    let nx = clamp(lp.x / max(half_sz.x, 1.0), -1.0, 1.0);

    // 1. Frosted dark smoked-pearl glass base subtly infused with refracted active shader palette!
    let lens_curve = sqrt(max(0.0, 1.0 - ny * ny * 0.65));
    let base_dark = vec3<f32>(0.09, 0.10, 0.125);
    let glass_body = mix(base_dark, pal_tint * 0.32 + vec3<f32>(0.10, 0.11, 0.13), 0.36 * lens_curve);

    // 2. Overhead liquid-glass internal sheen gradient (brighter misty crystal crown at top)
    let top_sheen = pow(clamp(0.55 - ny * 0.65, 0.0, 1.0), 2.2) * 0.16;
    // Subtle bottom internal caustic bounce (signature curved-lens Liquid Glass look!)
    let bot_caustic = pow(clamp(ny * 0.75 - 0.15, 0.0, 1.0), 2.4) * 0.11;

    // 3. True 2D SDF gradient normal for razor-crisp directional crystal bevel rim
    let eps = 0.9;
    let gx = sd_round_box2(lp + vec2<f32>(eps, 0.0), half_sz, r) - d;
    let gy = sd_round_box2(lp + vec2<f32>(0.0, eps), half_sz, r) - d;
    let n2 = normalize(vec2<f32>(gx, gy) + vec2<f32>(0.0001, 0.0001));
    let rim_band = 1.0 - smoothstep(0.0, 1.65, abs(d + 1.1));
    let top_spec = pow(clamp(dot(-n2, normalize(vec2<f32>(-0.35, -0.94))), 0.0, 1.0), 1.4);
    let bot_spec = pow(clamp(dot(-n2, normalize(vec2<f32>( 0.30,  0.95))), 0.0, 1.0), 2.0);
    let rim_light = rim_band * (0.14 + 0.56 * top_spec + 0.24 * bot_spec);

    // Subtle chromatic crystal dispersion tint on the bevel edge
    let rim_col = mix(vec3<f32>(0.96, 0.98, 1.0), pal_tint * 0.5 + vec3<f32>(0.65), 0.25 * (0.5 + 0.5 * nx));

    var col = glass_body + vec3<f32>(top_sheen + bot_caustic);
    col = mix(col, rim_col, clamp(rim_light, 0.0, 0.85));

    // Hairline outer contrast edge so glass separates crisply on light or dark wallpapers
    let outer_edge = smoothstep(-0.9, -0.05, d);
    col = mix(col, vec3<f32>(0.03, 0.035, 0.045), outer_edge * 0.45);

    // Translucent Liquid Glass alpha (~0.76 body, higher at bright specular rim)
    let glass_a = clamp(0.74 + rim_light * 0.24, 0.0, 0.96) * inside;
    let out_rgb = col * glass_a;
    let out_a = glass_a + sh_a * (1.0 - glass_a);
    return vec4<f32>(out_rgb, out_a);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let ps = max(1u, u.pixel_scale);
    let scale = max(1.0, u.mask_meta.x);
    let full_sz_px = vec2<f32>(f32(u.size.x * ps), f32(u.size.y * ps));
    let full_aspect = full_sz_px.x / max(full_sz_px.y, 1.0);
    let body_h_px = u.mask_rect.y * 2.0 + 4.0 * scale;

    let mask_mode = u32(floor(u.mask_meta.y + 0.02));
    let mode_frac = fract(u.mask_meta.y);
    let is_video_export = mode_frac >= 0.45;
    let self_spinning_media = (mode_frac >= 0.15 && mode_frac < 0.45) || mode_frac >= 0.65;

    // In Player mode, uniformly center & scale shader sampling onto the sculpture's mask_rect so
    // Vinyl/CD spindle holes, Cassette sprockets, and all centered studies align 1:1 at every size!
    // When Vinyl / CD Disc mask (mode 5) is active on any non-media shader, rotate the canvas smoothly
    // like a spinning picture-disc LP!
    var sample_px = in.pos.xy;
    if (u.mask_rect.z > 0.5) {
        let fit_s = full_sz_px.y / max(body_h_px, 1.0);
        var rel_px = (in.pos.xy - u.mask_rect.xy) * fit_s;
        if (mask_mode == 5u && !self_spinning_media) {
            rel_px = rot2(rel_px, -u.mask_meta.z * 0.92);
        }
        sample_px = rel_px + full_sz_px * 0.5;
    }
    let clamped_px = clamp(sample_px, vec2<f32>(0.0), full_sz_px - vec2<f32>(1.0));
    let cell = vec2<u32>(u32(clamped_px.x) / ps, u32(clamped_px.y) / ps);
    let clamped = min(cell, u.size - vec2<u32>(1u, 1u));
    let state = textureLoad(final_tex, vec2<i32>(i32(clamped.x), i32(clamped.y)), 0);
    let sig = clamp(state.r, 0.0, 1.0);
    let echo = clamp(state.g, 0.0, 1.0);

    // Per-patch flat-grid texture grammar encoded in `state.b >= 2.0` for Patchwork quilts:
    //   2=Bayer 4x4, 3=1-bit Threshold, 4=2x2 Checker Halftone,
    //   5=Horizontal Print Hatch, 6=Vertical Curtain Hatch, 7=IGN Stipple
    // Non-quilt studies (`state.b < 2.0`) use the global `u.dither_mode` unchanged.
    let is_quilt_px = state.b >= 1.9;
    var thresh: f32 = 0.5;
    if (is_quilt_px) {
        let tex_mode = u32(floor(state.b + 0.1)) - 2u;
        if (tex_mode == 0u) {
            thresh = bayer4(cell);
        } else if (tex_mode == 1u) {
            thresh = 0.5; // Stark 1-bit editorial threshold
        } else if (tex_mode == 2u) {
            // Crisp 2x2 Swiss checker halftone
            let chk = ((cell.x & 1u) ^ (cell.y & 1u));
            thresh = select(0.28, 0.72, chk == 1u);
        } else if (tex_mode == 3u) {
            // Fine 4-px graduated horizontal print hatching
            let row4 = cell.y & 3u;
            var hm = array<f32, 4>(0.15, 0.65, 0.38, 0.85);
            thresh = hm[row4];
        } else if (tex_mode == 4u) {
            // Fine 4-px graduated vertical curtain hatching
            let col4 = cell.x & 3u;
            var vm = array<f32, 4>(0.15, 0.65, 0.38, 0.85);
            thresh = vm[col4];
        } else {
            thresh = ign(cell);
        }
    } else if (u.dither_mode == 0u) {
        thresh = signal_threshold(cell);
    } else if (u.dither_mode == 1u) {
        thresh = bayer4(cell);
    } else if (u.dither_mode == 2u) {
        thresh = bayer8(cell);
    } else if (u.dither_mode == 3u) {
        thresh = ign(cell);
    }

    // Pure flat discrete pixel grid: every cell quantizes cleanly via stationary per-patch
    // dithering across all palette stops (zero per-pixel motion flashing!).
    let shift_f = select(0.0, clamp(state.a, 0.0, 0.90) * 5.0, state.a < 0.95);
    let s0 = u32(floor(shift_f));
    let s1 = s0 + 1u;
    let sf = fract(shift_f);
    let count = max(2u, min(5u, u.palette_count));
    let max_idx = f32(count - 1u);
    let scaled = sig * max_idx;
    let lo = u32(floor(scaled));
    let frac = fract(scaled);
    let idx = min(count - 1u, lo + select(0u, 1u, frac > thresh));
    var out_col = mix(pick_pal(idx + s0), pick_pal(idx + s1), sf);

    if (!is_quilt_px && echo > 0.35) {
        let edge_mask = clamp(smoothstep(0.35, 0.85, echo), 0.0, 1.0);
        if (edge_mask > thresh) {
            out_col = mix(pick_pal(idx + s0 + 1u), pick_pal(idx + s1 + 1u), sf);
        }
    }

    // Studio & Export mode: full-bleed opaque output
    if (u.mask_rect.z <= 0.5) {
        return vec4<f32>(out_col, 1.0);
    }

    // Player mode: clip active shader cleanly to the selected dynamic audio-driven silhouette
    let spill_t = u.mask_meta.z;
    let ev_id = u.mask_meta.w;
    let aud = u.mask_audio;
    let p_pt = (in.pos.xy - u.mask_rect.xy) / scale;
    let half_pt = u.mask_rect.zw / scale;
    let body_h_pt = body_h_px / scale;
    let d = eval_player_mask(p_pt, half_pt, body_h_pt, full_aspect, mask_mode, spill_t, ev_id, aud);

    // Soft Retina contact drop shadow beneath the clipped silhouette
    let sd_sh = eval_player_mask(p_pt - vec2<f32>(0.0, 5.5), half_pt, body_h_pt, full_aspect, mask_mode, spill_t, ev_id, aud);
    let shadow_a = exp(-max(sd_sh, 0.0) * 0.16) * 0.36 * smoothstep(22.0, 0.0, max(sd_sh, 0.0));

    // Crisp subpixel Retina antialiasing along the perimeter
    let aa = 0.75 / scale;
    let inside = 1.0 - smoothstep(-aa, aa, d);

    // Subtle surface-tension sheen around the perimeter — 100% pure unobstructed shader inside!
    let edge_vig = 1.0 - 0.14 * smoothstep(-9.0, 0.0, d);
    var body_col = out_col * edge_vig;

    // True 2D SDF gradient normal so every shard, petal, louver, and droplet catches top-left light!
    let eps = 1.25;
    let gx = eval_player_mask(p_pt + vec2<f32>(eps, 0.0), half_pt, body_h_pt, full_aspect, mask_mode, spill_t, ev_id, aud) - d;
    let gy = eval_player_mask(p_pt + vec2<f32>(0.0, eps), half_pt, body_h_pt, full_aspect, mask_mode, spill_t, ev_id, aud) - d;
    let n2 = normalize(vec2<f32>(gx, gy) + vec2<f32>(0.0001, 0.0001));
    let spec_dir = clamp(dot(-n2, normalize(vec2<f32>(-0.45, -0.89))), 0.0, 1.0);
    let inner_rim = (1.0 - smoothstep(0.0, 1.6, abs(d + 1.5))) * (0.14 + 0.86 * pow(spec_dir, 1.6));
    body_col = mix(body_col, vec3<f32>(0.98, 0.99, 1.0), inner_rim * 0.44);

    // Crisp hairline dark outer contour for clean separation on both light and dark macOS wallpapers
    let outer_hairline = smoothstep(-1.1, -0.1, d);
    body_col = mix(body_col, vec3<f32>(0.04, 0.05, 0.07), outer_hairline * 0.56);

    // Clean Player-mode video export:
    // - `mask_morph.z > 0.5`: True transparent RGBA (ProRes 4444 alpha channel, un-premultiplied)
    // - otherwise: sleek dark obsidian backdrop with soft drop shadow and zero UI pills!
    if (is_video_export) {
        if (u.mask_morph.z > 0.5) {
            return vec4<f32>(body_col, inside);
        }
        let bg = vec3<f32>(0.045, 0.048, 0.058);
        let with_sh = bg * (1.0 - shadow_a);
        let final_rgb = body_col * inside + with_sh * (1.0 - inside);
        return vec4<f32>(final_rgb, 1.0);
    }

    // Premultiplied alpha compositing: clipped shader silhouette over soft drop shadow
    var out_rgb = body_col * inside;
    var out_a = inside + shadow_a * (1.0 - inside);

    // MacOS Liquid Glass blurred/refractive control pills cleanly underneath the sculpture!
    let p_scr = in.pos.xy / scale;
    let cx_pt = u.mask_rect.x / scale;
    let win_w_pt = cx_pt * 2.0;
    let dock_cy = body_h_pt + 28.0;

    // Only evaluate Liquid Glass pills in the lower dock band (zero cost over the main sculpture!)
    if (p_scr.y > body_h_pt - 6.0 && p_scr.y < body_h_pt + 66.0) {
        let pal_tint = mix(pick_pal(count - 1u), pick_pal(count / 2u), 0.35);
        var glass = vec4<f32>(0.0);
        if (win_w_pt >= 360.0) {
            let g_mid = render_liquid_glass_pill(p_scr, vec2<f32>(cx_pt, dock_cy), vec2<f32>(64.0, 20.0), scale, pal_tint);
            let g_left = render_liquid_glass_pill(p_scr, vec2<f32>(cx_pt - 126.0, dock_cy), vec2<f32>(52.0, 18.0), scale, pal_tint);
            let g_right = render_liquid_glass_pill(p_scr, vec2<f32>(cx_pt + 114.0, dock_cy), vec2<f32>(40.0, 18.0), scale, pal_tint);
            // Premultiplied Porter-Duff over
            glass = g_mid;
            glass = glass + g_left * (1.0 - glass.a);
            glass = glass + g_right * (1.0 - glass.a);
        } else {
            let hw = min(win_w_pt * 0.44, 102.0);
            glass = render_liquid_glass_pill(p_scr, vec2<f32>(cx_pt, dock_cy), vec2<f32>(hw, 18.0), scale, pal_tint);
        }
        // Composite Liquid Glass pills cleanly over the sculpture/shadow
        out_rgb = glass.rgb + out_rgb * (1.0 - glass.a);
        out_a = glass.a + out_a * (1.0 - glass.a);
    }

    return vec4<f32>(out_rgb, out_a);
}
