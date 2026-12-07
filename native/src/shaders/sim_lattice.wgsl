// =============================================================================
// Series 1: LATTICE (Studies 12–21) — Multi-Substep PDE & Physics Compute
// =============================================================================
fn step_lattice(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let n = load_wrap(p + vec2<i32>(0, -1), sz);
    let s = load_wrap(p + vec2<i32>(0, 1), sz);
    let w = load_wrap(p + vec2<i32>(-1, 0), sz);
    let e = load_wrap(p + vec2<i32>(1, 0), sz);
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.11;

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + u.study * 131u);
        let h2 = hash2i(p / 6, u.seed + 97u);
        let seed_v = select(0.1, 0.9, h2 > 0.72 && h > 0.4);
        return vec4<f32>(seed_v, 0.14, seed_v, 0.5);
    }

    // 12: FitzHugh-Nagumo excitable cardiac waves (z = activator u, w = inhibitor v)
    if (u.study == 12u) {
        let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
        let a_val = c.z * 2.0 - 1.0;
        let b_val = c.w * 2.0 - 1.0;
        let du = a_val - (a_val * a_val * a_val) / 3.0 - b_val + 0.35 * lap + u.bass * 0.08 * spec_x;
        let dv = 0.08 * (a_val + 0.7 - 0.8 * b_val);
        var nu = clamp((a_val + du * 0.22) * 0.5 + 0.5, 0.0, 1.0);
        var nv = clamp((b_val + dv * 0.22) * 0.5 + 0.5, 0.0, 1.0);
        if (ptr_hit || (u.onset > 0.6 && hash2i(p / 4, u.frame) > 0.988)) { nu = 0.98; nv = 0.25; }
        let sig = smoothstep(0.32, 0.72, nu);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + u.onset * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, nu, nv);
    }

    // 13: Cahn-Hilliard Spinodal Alloy phase separation
    if (u.study == 13u) {
        let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
        let phi = c.z * 2.0 - 1.0;
        let chem = phi * phi * phi - phi - 0.9 * lap;
        var next_phi = clamp(phi - 0.18 * (chem - lap * 0.8) + (u.onset * (hash2i(p, u.frame) - 0.5) * 0.45), -1.0, 1.0);
        if (ptr_hit) { next_phi = select(-1.0, 1.0, ((p.x + p.y) & 4) == 0); }
        let nz = next_phi * 0.5 + 0.5;
        let sig = smoothstep(0.25, 0.75, nz);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 4.0 + spec_y * 0.15, 0.07), 0.0, 1.0);
        return vec4<f32>(sig, echo, nz, c.z);
    }

    // 14: 2D Damped Wave Membrane PDE (z = current height, w = previous height)
    if (u.study == 14u) {
        let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
        let vel = (c.z - c.w) * (0.982 - u.detail * 0.015);
        var next_h = clamp(c.z + vel + lap * (0.85 + u.bass * 0.45), 0.0, 1.0);
        let drop_pos = vec2<f32>(hash_u32(u.frame * 17u + u.seed), hash_u32(u.frame * 31u + u.seed));
        if (ptr_hit || (u.onset > 0.48 && length(uv - drop_pos) < 0.035)) { next_h = 0.98; }
        let sig = smoothstep(0.35, 0.65, next_h);
        let echo = clamp(mix(c.g, abs(next_h - 0.5) * 2.6 + u.onset * 0.18, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, next_h, c.z);
    }

    // 15: Kuramoto Coupled Phase Oscillators (z = phase [0..1])
    if (u.study == 15u) {
        let th = c.z * 6.28318;
        let couple = sin(n.z * 6.28318 - th) + sin(s.z * 6.28318 - th) + sin(w.z * 6.28318 - th) + sin(e.z * 6.28318 - th);
        let omega = 0.025 + hash2i(p / 3, u.seed) * 0.03 + u.bass * 0.05 * spec_x;
        let k = 0.12 + u.detail * 0.22 + u.tension * 0.15;
        var next_p = fract(c.z + omega + k * couple / 6.28318);
        if (ptr_hit) { next_p = fract(u.time * 0.7); }
        let sig = sin(next_p * 6.28318) * 0.5 + 0.5;
        let echo = clamp(mix(c.g, abs(couple) * 0.28 + u.onset * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, next_p, c.z);
    }

    // 16: Checkerboard Glauber Ising Ferromagnet (z = spin 0 or 1)
    if (u.study == 16u) {
        let parity = u32((p.x + p.y) & 1) == (u.frame & 1u);
        var spin = select(-1.0, 1.0, c.z > 0.5);
        if (parity) {
            let sum_nb = select(-1.0, 1.0, n.z > 0.5) + select(-1.0, 1.0, s.z > 0.5)
                       + select(-1.0, 1.0, w.z > 0.5) + select(-1.0, 1.0, e.z > 0.5);
            let temp = 1.6 + (1.0 - u.detail) * 1.4 + u.onset * 2.2 + u.bass * 1.1;
            let p_flip = 1.0 / (1.0 + exp(2.0 * spin * sum_nb / max(0.3, temp)));
            if (hash2i(p, u.frame + u.seed) < p_flip) { spin = -spin; }
        }
        if (ptr_hit) { spin = 1.0; }
        let nz = select(0.0, 1.0, spin > 0.0);
        let echo = clamp(mix(c.g, select(0.0, 0.9, abs(nz - c.z) > 0.5), 0.08), 0.0, 1.0);
        return vec4<f32>(nz, echo, nz, c.z);
    }

    // 17: Swift-Hohenberg Striped Labyrinth Buckling PDE
    if (u.study == 17u) {
        let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
        let n2 = load_wrap(p + vec2<i32>(0, -2), sz).z;
        let s2 = load_wrap(p + vec2<i32>(0, 2), sz).z;
        let w2 = load_wrap(p + vec2<i32>(-2, 0), sz).z;
        let e2 = load_wrap(p + vec2<i32>(2, 0), sz).z;
        let lap2 = (n2 + s2 + w2 + e2) * 0.25 - c.z;
        let uval = c.z * 2.0 - 1.0;
        let r_param = 0.25 + u.bass * 0.45 + u.tension * 0.25;
        let du = r_param * uval - uval * uval * uval - 1.4 * lap + 0.65 * lap2;
        var next_u = clamp((uval + du * 0.14) * 0.5 + 0.5, 0.0, 1.0);
        if (ptr_hit || (u.onset > 0.62 && hash2i(p, u.frame) > 0.992)) { next_u = 1.0 - next_u; }
        let sig = smoothstep(0.28, 0.72, next_u);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + spec_x * 0.12, 0.07), 0.0, 1.0);
        return vec4<f32>(sig, echo, next_u, c.z);
    }

    // 18: Advected Curl-Vorticity Wake Eddies
    if (u.study == 18u) {
        let gx = e.z - w.z;
        let gy = s.z - n.z;
        let vx = -gy * (6.0 + u.bass * 12.0);
        let vy = gx * (6.0 + u.bass * 12.0);
        let adv = load_wrap(p - vec2<i32>(i32(round(vx)), i32(round(vy))), sz);
        let curl_inj = sin(uv.x * 12.0 + u.time * 1.4) * cos(uv.y * 10.0 - u.time * 1.1) * 0.5 + 0.5;
        var nz = clamp(mix(adv.z, curl_inj, 0.06 + u.onset * 0.28) + (spec_y - 0.4) * 0.08, 0.0, 1.0);
        if (ptr_hit) { nz = 0.98; }
        let sig = smoothstep(0.22, 0.78, nz);
        let echo = clamp(mix(adv.g, (abs(gx) + abs(gy)) * 3.2 + u.onset * 0.2, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, nz, c.z);
    }

    // 19: Rayleigh-Benard Thermal Convection Plumes
    if (u.study == 19u) {
        let temp = c.z;
        let rise = i32(round((temp - 0.35) * (3.5 + u.bass * 7.0)));
        let drift_x = i32(round((e.z - w.z) * 5.0));
        let below = load_wrap(p + vec2<i32>(drift_x, rise), sz);
        let heat = select(0.0, 0.95, p.y > sz.y - 4 && hash2i(p, u.frame) < (0.35 + spec_x * 0.6));
        let cool = select(1.0, 0.15, p.y < 4);
        var nt = clamp(max(below.z * 0.985 * cool, heat), 0.0, 1.0);
        if (ptr_hit) { nt = 1.0; }
        let sig = smoothstep(0.18, 0.82, nt);
        let echo = clamp(mix(c.g, abs(nt - c.z) * 3.0 + u.onset * 0.16, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, nt, c.z);
    }

    // 20: Clamped Elastic Drum Eigenmodes
    if (u.study == 20u) {
        let m = 2.0 + floor(u.detail * 5.0 + u.bass * 3.0);
        let k = 2.0 + floor(u.tension * 5.0 + u.treble * 3.0);
        let mode = sin(uv.x * 3.14159 * m) * sin(uv.y * 3.14159 * k) * cos(u.time * (3.5 + u.bass * 4.0));
        let tgt = mode * 0.5 + 0.5;
        let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
        var nz = clamp(mix(c.z + lap * 0.5, tgt, 0.18 + u.onset * 0.45), 0.0, 1.0);
        if (ptr_hit) { nz = 1.0; }
        let sig = smoothstep(0.25, 0.75, nz);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + abs(mode) * 0.35, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, nz, c.z);
    }

    // 21: Hexagonal Phase-Field Crystal Nucleation
    let lap = (n.z + s.z + w.z + e.z) * 0.25 - c.z;
    let hex_f = cos(uv.x * 42.0) + cos(uv.x * 21.0 + uv.y * 36.37) + cos(uv.x * 21.0 - uv.y * 36.37);
    let crystal = clamp(hex_f * 0.22 + 0.5, 0.0, 1.0);
    var nz = clamp(c.z + lap * 0.4 + (crystal - c.z) * (0.06 + u.bass * 0.18 + u.onset * 0.3), 0.0, 1.0);
    if (ptr_hit) { nz = 1.0; }
    let sig = smoothstep(0.3, 0.72, nz);
    let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + spec_x * 0.15, 0.07), 0.0, 1.0);
    return vec4<f32>(sig, echo, nz, c.z);
}
