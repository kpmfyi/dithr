// =============================================================================
// Series 4: ATTRACTOR (Studies 42–51) — Curl, Strange Attractors & Quasicrystals
// =============================================================================
fn step_attractor(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    let cp = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.12;
    let t = u.time;

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + u.study * 251u);
        return vec4<f32>(h, 0.14, h, 0.5);
    }

    // 42: Divergence-Free Curl-Noise Ink Filaments
    if (u.study == 42u) {
        let sc = 3.5 + u.detail * 5.0;
        let eps = 0.015;
        let n_y1 = noise2(cp * sc + vec2<f32>(0.0, eps) + vec2<f32>(t * 0.25, t * 0.17));
        let n_y0 = noise2(cp * sc - vec2<f32>(0.0, eps) + vec2<f32>(t * 0.25, t * 0.17));
        let n_x1 = noise2(cp * sc + vec2<f32>(eps, 0.0) + vec2<f32>(t * 0.25, t * 0.17));
        let n_x0 = noise2(cp * sc - vec2<f32>(eps, 0.0) + vec2<f32>(t * 0.25, t * 0.17));
        let curl = vec2<f32>(n_y1 - n_y0, -(n_x1 - n_x0)) * (45.0 + u.bass * 70.0 + u.onset * 65.0);
        let adv = load_wrap(p - vec2<i32>(i32(round(curl.x)), i32(round(curl.y))), sz);
        let ridge = smoothstep(0.42, 0.58, fract(noise2(cp * sc * 1.4 + vec2<f32>(t * 0.2, 0.0)) * 5.0));
        let sig = clamp(mix(adv.r, ridge, 0.12 + u.onset * 0.35 + select(0.0, 0.75, ptr_hit)), 0.0, 1.0);
        let echo = clamp(mix(adv.g, abs(sig - c.r) * 3.0 + length(curl) * 0.05, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 43: Iterated Clifford Strange Attractor Folds
    if (u.study == 43u) {
        let a = -1.7 + sin(t * 0.23) * 0.35 + u.bass * 0.35;
        let b = 1.8 + cos(t * 0.19) * 0.3;
        let cc = -0.9 + u.tension * 0.4;
        let d = -0.4 + u.mid * 0.5;
        var q = cp * 2.2;
        var acc = 0.0;
        for (var i: i32 = 0; i < 4; i = i + 1) {
            let nx = sin(a * q.y) + cc * cos(a * q.x);
            let ny = sin(b * q.x) + d * cos(b * q.y);
            q = vec2<f32>(nx, ny);
            acc += length(q) * 0.16;
        }
        let val = smoothstep(0.25, 0.78, fract(acc * (1.2 + u.detail)));
        let sig = select(mix(c.r, val, 0.32 + u.onset * 0.45), 1.0 - val, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_x * 0.2, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 44: Peter de Jong Crystalline Density Filaments
    if (u.study == 44u) {
        let a = 1.64 + sin(t * 0.17) * 0.4 + u.bass * 0.4;
        let b = -1.9 + cos(t * 0.21) * 0.35;
        let cc = 1.4 + u.treble * 0.4;
        let d = -1.8 + u.tension * 0.35;
        var q = cp * 2.4;
        for (var i: i32 = 0; i < 3; i = i + 1) {
            q = vec2<f32>(sin(a * q.y) - cos(b * q.x), sin(cc * q.x) - cos(d * q.y));
        }
        let val = smoothstep(0.18, 0.82, fract(length(q) * 1.4));
        let sig = select(mix(c.r, val, 0.28 + u.onset * 0.45), 1.0, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 45: Ikeda Laser-Ring Optical Cavity Chaos
    if (u.study == 45u) {
        let mu = 0.85 + u.bass * 0.12;
        var q = cp * 2.5;
        for (var i: i32 = 0; i < 4; i = i + 1) {
            let tn = 0.4 - 6.0 / (1.0 + dot(q, q));
            let ct = cos(tn + t * 0.3);
            let st = sin(tn + t * 0.3);
            q = vec2<f32>(1.0 + mu * (q.x * ct - q.y * st), mu * (q.x * st + q.y * ct));
        }
        let val = smoothstep(0.2, 0.8, fract(atan2(q.y, q.x) / 6.28318 + length(q) * 0.35));
        let sig = select(mix(c.r, val, 0.3 + u.onset * 0.45), 1.0 - val, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_y * 0.2, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 46: Superfluid Quantized Topological Vortex-Antivortex Pairs
    if (u.study == 46u) {
        var phase = 0.0;
        for (var i: i32 = 0; i < 6; i = i + 1) {
            let fi = f32(i);
            let center = vec2<f32>(
                sin(t * (0.4 + fi * 0.11) + fi * 2.1) * 0.45,
                cos(t * (0.35 + fi * 0.13) + fi * 1.7) * 0.35
            );
            let sign_v = select(-1.0, 1.0, (i & 1) == 0);
            phase += sign_v * atan2(cp.y - center.y, cp.x - center.x);
        }
        let val = smoothstep(0.2, 0.8, sin(phase * (2.0 + floor(u.detail * 3.0)) + u.bass * 3.0) * 0.5 + 0.5);
        let sig = select(mix(c.r, val, 0.35 + u.onset * 0.45), 1.0, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 47: Counter-Rotating Crisp Moire Interference Loom
    if (u.study == 47u) {
        let freq = 22.0 + u.detail * 36.0 + u.bass * 12.0;
        let a1 = rot2(cp, t * 0.22 + u.onset * 0.3);
        let a2 = rot2(cp, -t * 0.19 - u.tension * 0.6);
        let g1 = step(0.5, fract(a1.x * freq));
        let g2 = step(0.5, fract(a2.x * freq * 1.06));
        let g3 = step(0.5, fract(a1.y * freq * 0.5));
        let val = clamp((g1 + g2 + g3) / 3.0, 0.0, 1.0);
        let sig = select(mix(c.r, val, 0.45), 1.0 - val, ptr_hit);
        let echo = clamp(mix(c.g, abs(g1 - g2) * 0.85, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 48: 5-Fold Penrose Aperiodic Quasicrystal Wave Ridges
    if (u.study == 48u) {
        let freq = 18.0 + u.detail * 28.0 + u.tension * 10.0;
        var sum_w = 0.0;
        for (var k: i32 = 0; k < 5; k = k + 1) {
            let ang = f32(k) * 1.256637 + t * 0.12;
            sum_w += cos(dot(cp, vec2<f32>(cos(ang), sin(ang))) * freq + t * 1.4 + u.bass * 2.5);
        }
        let val = smoothstep(0.28, 0.72, sum_w * 0.14 + 0.5);
        let sig = select(mix(c.r, val, 0.38 + u.onset * 0.4), 1.0 - val, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + spec_x * 0.18, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 49: Bass-Driven Chladni Harmonic Nodal Sand Plate
    if (u.study == 49u) {
        let n_m = 2.0 + floor(u.detail * 5.0 + u.bass * 4.0);
        let m_m = 3.0 + floor(u.tension * 5.0 + u.treble * 4.0);
        let pi = 3.14159265;
        let ch = cos(n_m * pi * uv.x) * cos(m_m * pi * uv.y) - cos(m_m * pi * uv.x) * cos(n_m * pi * uv.y);
        let nodal = 1.0 - smoothstep(0.02, 0.22 + u.onset * 0.18, abs(ch));
        let sig = select(mix(c.r, nodal, 0.35 + u.onset * 0.45), 1.0, ptr_hit);
        let echo = clamp(mix(c.g, nodal * 0.85 + abs(sig - c.r) * 2.5, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 50: Recursive Kaleidoscopic Domain Space-Folding
    if (u.study == 50u) {
        var q = cp * (1.8 + u.bass * 0.8);
        for (var i: i32 = 0; i < 4; i = i + 1) {
            q = abs(q) - vec2<f32>(0.42 + u.tension * 0.18, 0.38 + u.onset * 0.22);
            q = rot2(q, 0.55 + t * 0.18 + f32(i) * 0.3);
        }
        let val = smoothstep(0.18, 0.82, fract(length(q) * (4.0 + u.detail * 6.0)));
        let sig = select(mix(c.r, val, 0.35 + u.onset * 0.45), 1.0 - val, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.0 + spec_y * 0.2, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 51: Period-Doubling Logistic Bifurcation Ribbon
    let r_val = 2.85 + uv.x * 1.13;
    var x = fract(c.z + 0.004 + u.bass * 0.02);
    for (var i: i32 = 0; i < 8; i = i + 1) {
        x = r_val * x * (1.0 - x);
    }
    let hit = 1.0 - smoothstep(0.01, 0.06 + u.onset * 0.06, abs(uv.y - x));
    let sig = clamp(max(c.r * 0.94, hit) + select(0.0, 0.85, ptr_hit), 0.0, 1.0);
    let echo = clamp(mix(c.g, hit * 0.9 + spec_x * 0.15, 0.09), 0.0, 1.0);
    return vec4<f32>(sig, echo, x, 1.0);
}
