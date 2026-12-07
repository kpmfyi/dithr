// =============================================================================
// Series 2: AUTOMATA (Studies 22–31) — Exact Discrete Cellular Automata
// =============================================================================
fn step_automata(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.09;

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + u.study * 173u);
        if (u.study == 22u) {
            let grains = select(2.0, 7.0, length(uv - vec2<f32>(0.5, 0.5)) < 0.12);
            return vec4<f32>(grains / 4.0, 0.1, grains, 0.0);
        }
        let st = floor(h * 4.0) / 3.0;
        return vec4<f32>(st, 0.12, st, 0.0);
    }

    // 22: Abelian Sandpile (self-organized critical avalanches; z = grain count)
    if (u.study == 22u) {
        var grains = c.z;
        let toppled = grains >= 4.0;
        if (toppled) { grains -= 4.0; }
        if (load_wrap(p + vec2<i32>(1, 0), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(-1, 0), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(0, 1), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(0, -1), sz).z >= 4.0) { grains += 1.0; }
        if (ptr_hit || (p.x == sz.x / 2 && p.y == sz.y / 2) || (u.onset > 0.5 && hash2i(p, u.frame) > 0.997)) {
            grains += 2.0 + u.bass * 3.0;
        }
        let sig = clamp(grains / 4.0, 0.0, 1.0);
        let echo = clamp(mix(c.g, select(0.0, 0.95, toppled), 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, grains, 0.0);
    }

    // 23: Brian's Brain (0=dead, 1=dying, 2=firing; z = state)
    if (u.study == 23u) {
        let st = i32(round(c.z * 2.0));
        var firing_nbs = 0;
        for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
            for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
                if (dx == 0 && dy == 0) { continue; }
                if (i32(round(load_wrap(p + vec2<i32>(dx, dy), sz).z * 2.0)) == 2) { firing_nbs += 1; }
            }
        }
        var next_st = 0;
        if (st == 2) { next_st = 1; }
        else if (st == 1) { next_st = 0; }
        else if (firing_nbs == 2 || (u.onset > 0.6 && firing_nbs == 3 && hash2i(p, u.frame) > 0.7)) { next_st = 2; }
        if (ptr_hit && hash2i(p, u.frame) > 0.65) { next_st = 2; }
        let nz = f32(next_st) * 0.5;
        let echo = clamp(mix(c.g, select(0.0, 0.9, next_st == 2), 0.09), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 24: Cyclic 8-State Demon Spirals
    if (u.study == 24u) {
        let cur = i32(round(c.z * 7.0));
        let nxt = (cur + 1) % 8;
        var hits = 0;
        if (i32(round(load_wrap(p + vec2<i32>(1, 0), sz).z * 7.0)) == nxt) { hits += 1; }
        if (i32(round(load_wrap(p + vec2<i32>(-1, 0), sz).z * 7.0)) == nxt) { hits += 1; }
        if (i32(round(load_wrap(p + vec2<i32>(0, 1), sz).z * 7.0)) == nxt) { hits += 1; }
        if (i32(round(load_wrap(p + vec2<i32>(0, -1), sz).z * 7.0)) == nxt) { hits += 1; }
        var out_s = select(cur, nxt, hits >= 1);
        if (ptr_hit) { out_s = i32((u.frame + u32(p.x)) % 8u); }
        let nz = f32(out_s) / 7.0;
        let echo = clamp(mix(c.g, select(0.0, 0.75, out_s != cur) + u.bass * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 25: Margolus 2x2 Reversible Block-Partition Critters Gas
    if (u.study == 25u) {
        let phase = i32(u.frame & 1u);
        let bp = (p + vec2<i32>(phase, phase)) & vec2<i32>(1, 1);
        let origin = p - bp;
        let b00 = select(0, 1, load_wrap(origin, sz).z > 0.5);
        let b10 = select(0, 1, load_wrap(origin + vec2<i32>(1, 0), sz).z > 0.5);
        let b01 = select(0, 1, load_wrap(origin + vec2<i32>(0, 1), sz).z > 0.5);
        let b11 = select(0, 1, load_wrap(origin + vec2<i32>(1, 1), sz).z > 0.5);
        let sum = b00 + b10 + b01 + b11;
        let my_val = select(0, 1, c.z > 0.5);
        let opp = select(0, 1, load_wrap(origin + vec2<i32>(1 - bp.x, 1 - bp.y), sz).z > 0.5);
        var next_v = my_val;
        if (sum == 2) { next_v = my_val; }
        else if (sum == 3) { next_v = 1 - opp; }
        else { next_v = 1 - my_val; }
        if (ptr_hit || (u.onset > 0.65 && hash2i(p, u.frame) > 0.97)) { next_v = 1; }
        let nz = f32(next_v);
        let echo = clamp(mix(c.g, select(0.0, 0.7, next_v != my_val), 0.08), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 26: Wireworld Bus (0=empty, 1=wire, 2=tail, 3=head)
    if (u.study == 26u) {
        let grid_wire = ((p.x % 7) == 0) || ((p.y % 7) == 0) || (abs((p.x % 14) - (p.y % 14)) == 0);
        let st = i32(round(c.z * 3.0));
        var head_nbs = 0;
        for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
            for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
                if (dx == 0 && dy == 0) { continue; }
                if (i32(round(load_wrap(p + vec2<i32>(dx, dy), sz).z * 3.0)) == 3) { head_nbs += 1; }
            }
        }
        var next_st = 0;
        if (grid_wire) {
            if (st == 3) { next_st = 2; }
            else if (st == 2) { next_st = 1; }
            else if (head_nbs == 1 || head_nbs == 2) { next_st = 3; }
            else { next_st = 1; }
            if (ptr_hit || (u.onset > 0.5 && hash2i(p, u.frame) > 0.992)) { next_st = 3; }
        }
        let nz = f32(next_st) / 3.0;
        let echo = clamp(mix(c.g, select(0.0, 0.95, next_st == 3), 0.1), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 27: Scrolling Rule-110 / Rule-30 Turing-Complete Spacetime Loom
    if (u.study == 27u) {
        if (p.y == 0) {
            let l = select(0u, 1u, load_wrap(vec2<i32>(p.x - 1, 0), sz).z > 0.5);
            let m = select(0u, 1u, c.z > 0.5);
            let r = select(0u, 1u, load_wrap(vec2<i32>(p.x + 1, 0), sz).z > 0.5);
            let pat = (l << 2u) | (m << 1u) | r;
            let rule = select(110u, 30u, u.bass > 0.55);
            var bit = (rule >> pat) & 1u;
            if (u.onset > 0.55 && hash2i(p, u.frame) < spec_x * 0.25) { bit = 1u - bit; }
            let nz = f32(bit);
            return vec4<f32>(nz, nz * 0.7, nz, 0.0);
        }
        let above = load_wrap(p + vec2<i32>(0, -1), sz);
        let sig = select(above.z, 1.0 - above.z, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 2.5 + spec_y * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 0.0);
    }

    // 28: Forest Ember Percolation (0=empty, 1=tree, 2=burning)
    if (u.study == 28u) {
        let st = i32(round(c.z * 2.0));
        var burn_nb = false;
        if (i32(round(load_wrap(p + vec2<i32>(1, 0), sz).z * 2.0)) == 2) { burn_nb = true; }
        if (i32(round(load_wrap(p + vec2<i32>(-1, 0), sz).z * 2.0)) == 2) { burn_nb = true; }
        if (i32(round(load_wrap(p + vec2<i32>(0, 1), sz).z * 2.0)) == 2) { burn_nb = true; }
        if (i32(round(load_wrap(p + vec2<i32>(0, -1), sz).z * 2.0)) == 2) { burn_nb = true; }
        let h = hash2i(p, u.frame + u.seed);
        var nxt = st;
        if (st == 2) { nxt = 0; }
        else if (st == 1 && (burn_nb || h < (0.0005 + u.onset * 0.015) || ptr_hit)) { nxt = 2; }
        else if (st == 0 && h < (0.018 + u.bass * 0.03)) { nxt = 1; }
        let nz = f32(nxt) * 0.5;
        let echo = clamp(mix(c.g, select(0.0, 0.95, nxt == 2), 0.08), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 29: Twisted Majority-Rule Anneal (surface tension coarsening)
    if (u.study == 29u) {
        var ones = 0;
        for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
            for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
                if (load_wrap(p + vec2<i32>(dx, dy), sz).z > 0.5) { ones += 1; }
            }
        }
        var nz = select(0.0, 1.0, ones == 4 || ones >= 6);
        if (ptr_hit || (u.onset > 0.58 && hash2i(p, u.frame) > 0.97)) { nz = 1.0 - nz; }
        let echo = clamp(mix(c.g, abs(nz - c.z), 0.09), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 30: Granular Falling-Sand Sedimentary Strata
    if (u.study == 30u) {
        let up = load_wrap(p + vec2<i32>(0, -1), sz);
        let down = load_wrap(p + vec2<i32>(0, 1), sz);
        let ul = load_wrap(p + vec2<i32>(-1, -1), sz);
        let ur = load_wrap(p + vec2<i32>(1, -1), sz);
        var nz = c.z;
        if (c.z < 0.2 && up.z > 0.3) { nz = up.z; }
        else if (c.z > 0.3 && down.z < 0.2 && p.y < sz.y - 2) { nz = 0.0; }
        else if (c.z < 0.2 && (ul.z > 0.3 || ur.z > 0.3) && hash2i(p, u.frame) > 0.5) { nz = max(ul.z, ur.z); }
        if (p.y < 3 && hash2i(p, u.frame) < (0.18 + spec_x * 0.65)) { nz = 0.4 + fract(u.time * 0.15) * 0.6; }
        if (ptr_hit) { nz = 0.95; }
        if (u.onset > 0.72 && p.y > sz.y - 12) { nz = 0.0; }
        let echo = clamp(mix(c.g, abs(nz - c.z) * 2.5, 0.08), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, 0.0);
    }

    // 31: Hodgepodge Infectious Wave-Front Automaton
    var sum_v = c.z;
    var ill = 0.0;
    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            if (dx == 0 && dy == 0) { continue; }
            let v = load_wrap(p + vec2<i32>(dx, dy), sz).z;
            sum_v += v;
            if (v > 0.05) { ill += 1.0; }
        }
    }
    var nz = 0.0;
    if (c.z >= 0.98) { nz = 0.0; }
    else if (c.z <= 0.02) { nz = clamp(ill / 8.0 * 0.35 + select(0.0, 0.9, ptr_hit), 0.0, 1.0); }
    else { nz = clamp(sum_v / max(1.0, ill + 1.0) + 0.08 + u.bass * 0.09, 0.0, 1.0); }
    let echo = clamp(mix(c.g, abs(nz - c.z) * 3.0 + u.onset * 0.15, 0.08), 0.0, 1.0);
    return vec4<f32>(nz, echo, nz, 0.0);
}
