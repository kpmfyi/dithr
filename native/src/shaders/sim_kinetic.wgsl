// =============================================================================
// Series 3: KINETIC (Studies 32–41) — Parallel GPU Sorting & Tectonic Signal
// =============================================================================
fn step_kinetic(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_clamp(p, sz);
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.13;

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + u.study * 211u);
        let band = fract(uv.y * 8.0 + sin(uv.x * 11.0 + f32(u.seed % 61u)) * 0.3);
        return vec4<f32>(mix(h, band, 0.45), 0.15, h, band);
    }

    // 32: Parallel Bitonic Sorting Columns
    if (u.study == 32u) {
        let stage = u.frame % 7u;
        let gap = i32(1u << stage);
        let up = ((p.y / (gap * 2)) & 1) == 0;
        let is_hi = (p.y & gap) != 0;
        let partner = load_clamp(p + vec2<i32>(0, select(gap, -gap, is_hi)), sz);
        let take_max = (up && is_hi) || (!up && !is_hi);
        let sorted = select(min(c.r, partner.r), max(c.r, partner.r), take_max);
        let inj = select(sorted, hash2i(p, u.frame + u.seed), ptr_hit || (u.onset > 0.5 && abs(uv.y - fract(u.time * 0.6)) < 0.03));
        let sig = clamp(mix(inj, spec_x, 0.06 + u.bass * 0.14), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 33: Variable-Gap Comb-Sort Diagonal Shear
    if (u.study == 33u) {
        let gap = 1 + i32((u.frame * 3u) % 19u);
        let parity = ((p.x + p.y) / gap) & 1;
        let off = select(vec2<i32>(gap, gap), vec2<i32>(-gap, -gap), parity == 1);
        let partner = load_clamp(p + off, sz);
        let sorted = select(min(c.r, partner.r), max(c.r, partner.r), parity == 1);
        let sig = clamp(mix(sorted, select(spec_y, 1.0, ptr_hit), 0.05 + u.onset * 0.28), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 34: 64-Bin Spectral Rake (row speed & direction governed by audio spectrum)
    if (u.study == 34u) {
        let dir = select(-1, 1, ((p.x + i32(u.frame)) & 1) == 0);
        let step_px = 1 + i32(spec_y * 8.0 + u.bass * 6.0);
        let nb = load_wrap(p + vec2<i32>(dir * step_px, 0), sz);
        let sorted = select(min(c.r, nb.r), max(c.r, nb.r), dir > 0);
        let sig = clamp(mix(sorted, fract(spec_y * 2.5 + uv.x), 0.08 + u.onset * 0.32 + select(0.0, 0.7, ptr_hit)), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_y * 0.25, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 35: Recursive Dyadic Quadtree Subdivision Pulses
    if (u.study == 35u) {
        let depth = 3.0 + floor(u.detail * 4.0 + u.bass * 2.0);
        var cell_sz = 64.0;
        var val = 0.0;
        for (var i: i32 = 0; i < 4; i = i + 1) {
            let gp = vec2<i32>(i32(f32(p.x) / cell_sz), i32(f32(p.y) / cell_sz));
            let h = hash2i(gp, u.seed + (u.frame >> 3u) + u32(i) * 19u);
            if (h > (0.45 - u.onset * 0.25)) {
                val = h;
                cell_sz *= 0.5;
            }
        }
        let border = select(0.0, 1.0, (p.x % max(2, i32(cell_sz))) == 0 || (p.y % max(2, i32(cell_sz))) == 0);
        let sig = clamp(mix(c.r, max(val, border), 0.22 + u.onset * 0.5 + select(0.0, 0.6, ptr_hit)), 0.0, 1.0);
        let echo = clamp(mix(c.g, border * 0.8 + abs(sig - c.r) * 2.5, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, depth);
    }

    // 36: Domino Phase-Flipping Column Cascade
    if (u.study == 36u) {
        let left = load_wrap(p + vec2<i32>(-2, 0), sz);
        let flip = abs(left.r - c.r) > (0.35 - u.bass * 0.2) && ((p.x + i32(u.frame)) % 3) == 0;
        var sig = select(c.r * 0.985, 1.0 - c.r, flip);
        if (ptr_hit || (p.x < 3 && u.onset > 0.45)) { sig = 0.98; }
        let echo = clamp(mix(c.g, select(0.0, 0.9, flip) + spec_x * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 37: Counter-Drifting Vernier Scale Comb
    if (u.study == 37u) {
        let band = (p.y / 12) & 1;
        let speed_px = i32(1.0 + u.bass * 5.0 + u.onset * 6.0) * select(-1, 1, band == 0);
        let shifted = load_wrap(p + vec2<i32>(speed_px, 0), sz);
        let tick_a = select(0.0, 1.0, ((p.x + i32(u.time * 40.0)) % 11) == 0);
        let tick_b = select(0.0, 1.0, ((p.x - i32(u.time * 33.0)) % 13) == 0);
        let sig = clamp(mix(shifted.r, max(tick_a, tick_b * spec_y), 0.25 + u.onset * 0.45 + select(0.0, 0.7, ptr_hit)), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(tick_a - tick_b) * 0.75, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 38: Concentric Radial Glitch Iris on Onset
    if (u.study == 38u) {
        let dv = uv - vec2<f32>(0.5, 0.5);
        let r = length(dv);
        let ring = i32(r * (14.0 + u.detail * 20.0));
        let rh = hash_u32(u32(ring + 30) + (u.frame >> 2u) * 17u + u.seed);
        let ang = (rh - 0.5) * (0.08 + u.onset * 0.45 + u.bass * 0.2);
        let rdv = rot2(dv, ang) + vec2<f32>(0.5, 0.5);
        let sp = vec2<i32>(i32(rdv.x * f32(sz.x)), i32(rdv.y * f32(sz.y)));
        let sampled = load_wrap(sp, sz);
        let edge = select(0.0, 1.0, fract(r * 16.0 - u.time * 1.8) > (0.86 - u.onset * 0.25));
        let sig = clamp(mix(sampled.r, max(edge, spec_x), 0.18 + select(0.0, 0.75, ptr_hit)), 0.0, 1.0);
        let echo = clamp(mix(sampled.g, edge * 0.8 + abs(sig - c.r) * 2.0, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 39: Multi-Tap Horizontal Tape-Delay Echo Head
    if (u.study == 39u) {
        let tap1 = load_wrap(p + vec2<i32>(-3, 0), sz).r;
        let tap2 = load_wrap(p + vec2<i32>(-11 - i32(u.bass * 12.0), 0), sz).r;
        let tap3 = load_wrap(p + vec2<i32>(-29, 0), sz).r;
        let head = select(0.0, spec_y, p.x < 4);
        let sig = clamp(max(head, tap1 * 0.55 + tap2 * 0.35 + tap3 * 0.22) + select(0.0, 0.8, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(tap1 - tap2) * 2.5 + u.onset * 0.2, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 40: Bouncing Acoustic Shock-Tube Reflection Wavefronts
    if (u.study == 40u) {
        let l = load_clamp(p + vec2<i32>(-2, 0), sz).z;
        let r = load_clamp(p + vec2<i32>(2, 0), sz).w;
        var nl = l * 0.992;
        var nr = r * 0.992;
        if (p.x < 3) { nl = max(r, u.onset * spec_y); }
        if (p.x > sz.x - 4) { nr = max(l, u.bass * spec_y); }
        if (ptr_hit) { nl = 1.0; nr = 1.0; }
        let sig = clamp(nl + nr, 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(nl - nr) * 2.0, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, nl, nr);
    }

    // 41: Fractal Hilbert-Style Quadrant Scanline Comparator
    let qbit = ((p.x >> 3) ^ (p.y >> 3)) & 1;
    let axis = select(vec2<i32>(1, 0), vec2<i32>(0, 1), qbit == 1);
    let dir = select(-1, 1, ((p.x + p.y + i32(u.frame)) & 1) == 0);
    let nb = load_wrap(p + axis * dir, sz);
    let sorted = select(min(c.r, nb.r), max(c.r, nb.r), dir > 0);
    let sig = clamp(mix(sorted, fract(spec_x + spec_y), 0.07 + u.onset * 0.25 + select(0.0, 0.7, ptr_hit)), 0.0, 1.0);
    let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0, 0.08), 0.0, 1.0);
    return vec4<f32>(sig, echo, sig, 1.0);
}
