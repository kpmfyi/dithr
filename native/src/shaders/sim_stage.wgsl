// =============================================================================
// Series 5: STAGE (Studies 52–61) — Audio / Spectrum / Camera Live Instruments
// =============================================================================
fn step_stage(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_clamp(p, sz);
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    let cp = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
    let spec_x = sample_spec(uv.x);
    let spec_y = sample_spec(1.0 - uv.y);
    let ptr_dist = length((uv - vec2<f32>(u.ptr_x, u.ptr_y)) * vec2<f32>(aspect, 1.0));
    let ptr_hit = u.ptr_active > 0.5 && ptr_dist < 0.14;
    let t = u.time;

    if (u.reset == 1u) {
        let h = hash2i(p, u.seed + u.study * 293u);
        return vec4<f32>(h * 0.35, 0.12, h, 0.0);
    }

    // 52: Scrolling 64-Bin Crisp Spectrogram Waterfall
    if (u.study == 52u) {
        let scroll = i32(1.0 + u.bass * 3.0 + u.onset * 4.0);
        if (p.y < scroll + 2) {
            let sig = smoothstep(0.08, 0.82, spec_x * (0.95 + u.intensity * 0.45));
            return vec4<f32>(sig, select(0.15, 0.95, sig > 0.65), sig, 1.0);
        }
        let above = load_clamp(p + vec2<i32>(0, -scroll), sz);
        let sig = select(above.r * 0.996, 1.0, ptr_hit);
        let echo = clamp(mix(above.g, abs(sig - c.r) * 2.5, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 53: Harmonic Phase-Locked Lissajous Scope Phosphor Trails
    if (u.study == 53u) {
        let fx = 2.0 + floor(u.detail * 4.0 + u.bass * 2.0);
        let fy = 3.0 + floor(u.tension * 4.0 + u.treble * 2.0);
        let tgt = vec2<f32>(
            sin(t * fx * 1.4 + u.bass * 2.5) * 0.44 * aspect,
            cos(t * fy * 1.4 + u.mid * 2.5) * 0.42
        );
        let beam = 1.0 - smoothstep(0.015, 0.075 + u.onset * 0.08, length(cp - tgt));
        let sig = clamp(max(c.r * 0.955, beam) + select(0.0, 0.9, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, beam * 0.95 + abs(sig - c.r) * 2.0, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 54: Sub-Bass Expanding Topographic Seismic Rings
    if (u.study == 54u) {
        let r = length(cp);
        let wave = sin(r * (22.0 + u.detail * 24.0) - t * (4.5 + u.bass * 6.0) + spec_x * 3.0);
        let ring = smoothstep(0.45, 0.85, wave * 0.5 + 0.5) * (0.4 + u.bass * 0.85 + u.onset * 0.6);
        let sig = clamp(mix(c.r * 0.92, ring, 0.35 + u.onset * 0.45) + select(0.0, 0.9, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + u.onset * 0.25, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 55: Architectural Brutalist Beat Monoliths
    if (u.study == 55u) {
        let cols = 8.0 + floor(u.detail * 24.0);
        let col_idx = floor(uv.x * cols);
        let col_spec = sample_spec(col_idx / cols);
        let bar_h = clamp(col_spec * (0.75 + u.intensity * 0.5) + u.onset * 0.25, 0.05, 0.98);
        let inside = select(0.0, 1.0, (1.0 - uv.y) < bar_h);
        let edge = select(0.0, 1.0, abs((1.0 - uv.y) - bar_h) < 0.025);
        let sig = clamp(mix(c.r * 0.91, max(inside * 0.72, edge), 0.45 + u.onset * 0.4) + select(0.0, 0.95, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, edge * 0.95 + abs(sig - c.r) * 2.5, 0.1), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 56: Vocal-Band Formant Resonance Matrix (built for live vocal pad triggers!)
    if (u.study == 56u) {
        let gx = floor(uv.x * 16.0);
        let gy = floor(uv.y * 12.0);
        let cell_h = hash_f2(vec2<f32>(gx, gy) + vec2<f32>(f32(u.seed % 97u), 0.0));
        let vox_band = sample_spec(0.18 + cell_h * 0.48); // 300Hz–4kHz vocal range!
        let cell_on = smoothstep(0.28, 0.78, vox_band * (1.0 + u.mid * 0.9 + u.onset * 0.7));
        let border = select(0.0, 1.0, fract(uv.x * 16.0) < 0.08 || fract(uv.y * 12.0) < 0.08);
        let val = select(cell_on, 0.0, border > 0.5);
        let sig = clamp(mix(c.r * 0.88, val, 0.42 + u.onset * 0.45) + select(0.0, 0.95, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + vox_band * 0.25, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 57: 8-Fold Symmetric Feedback Kaleidoscope Stage
    if (u.study == 57u) {
        let ang = atan2(cp.y, cp.x);
        let r = length(cp);
        let sector = 3.14159265 / 4.0;
        let folded = abs(fract((ang + t * 0.25) / sector) - 0.5) * sector;
        let kpt = vec2<f32>(cos(folded), sin(folded)) * r;
        let pat = smoothstep(0.25, 0.78, fract(noise2(kpt * (5.0 + u.detail * 7.0) + vec2<f32>(t * 0.6, u.bass * 2.0)) * 4.0));
        let sig = select(mix(c.r, pat, 0.35 + u.onset * 0.45), 1.0 - pat, ptr_hit);
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + spec_x * 0.2, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 58: 4-Corner Shockwave Interference Arena (responds directly to the 4 camera corners!)
    if (u.study == 58u) {
        let d0 = length(uv - vec2<f32>(0.12, 0.12));
        let d1 = length(uv - vec2<f32>(0.88, 0.12));
        let d2 = length(uv - vec2<f32>(0.12, 0.88));
        let d3 = length(uv - vec2<f32>(0.88, 0.88));
        let w = (sin(d0 * 28.0 - t * 6.0) + sin(d1 * 28.0 - t * 6.2)
               + sin(d2 * 28.0 - t * 5.8) + sin(d3 * 28.0 - t * 6.4)) * 0.25;
        let burst = (1.0 - smoothstep(0.02, 0.32, ptr_dist)) * u.ptr_active;
        let val = smoothstep(0.25, 0.78, w * (0.65 + u.bass * 0.75) + 0.5 + burst * 0.9);
        let sig = clamp(mix(c.r * 0.9, val, 0.4 + u.onset * 0.45), 0.0, 1.0);
        let echo = clamp(mix(c.g, burst * 0.95 + abs(sig - c.r) * 3.0, 0.09), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 59: Cumulative Geological Phrase Sedimentation
    if (u.study == 59u) {
        let band_y = clamp(1.0 - (u.tension * 0.85 + spec_x * 0.15), 0.05, 0.95);
        let deposit = 1.0 - smoothstep(0.005, 0.04 + u.onset * 0.05, abs(uv.y - band_y));
        let sig = clamp(max(c.r * 0.992, deposit * (0.6 + spec_x * 0.6)) + select(0.0, 0.9, ptr_hit), 0.0, 1.0);
        let echo = clamp(mix(c.g, deposit * 0.9 + abs(sig - c.r) * 2.5, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 60: Stillness-Crystallizing Frost Ferns
    if (u.study == 60u) {
        let n = load_wrap(p + vec2<i32>(0, -1), sz).r;
        let s = load_wrap(p + vec2<i32>(0, 1), sz).r;
        let e = load_wrap(p + vec2<i32>(1, 0), sz).r;
        let w = load_wrap(p + vec2<i32>(-1, 0), sz).r;
        let diag = load_wrap(p + vec2<i32>(1, 1), sz).r + load_wrap(p + vec2<i32>(-1, -1), sz).r;
        let nb_sum = n + s + e + w + diag * 0.5;
        let freeze = nb_sum > 0.7 && nb_sum < 2.4 && hash2i(p, u.frame + u.seed) < (0.22 + (1.0 - u.onset) * 0.25);
        var sig = select(c.r * (0.995 - u.onset * 0.08), clamp(c.r + 0.5, 0.0, 1.0), freeze);
        if (ptr_hit || (u.onset > 0.65 && hash2i(p / 6, u.frame) > 0.98)) { sig = 1.0; }
        let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + spec_y * 0.15, 0.08), 0.0, 1.0);
        return vec4<f32>(sig, echo, sig, 1.0);
    }

    // 61: Tempo-Reactive Isometric Strobe Tessera
    let ts = 16.0 + (1.0 - u.detail) * 32.0;
    let fx = f32(p.x) / ts;
    let fy = f32(p.y) / ts;
    let row_i = floor(fy);
    let col_i = floor(fx + (row_i % 2.0) * 0.5);
    let tile_h = hash_f2(vec2<f32>(col_i, row_i) + vec2<f32>(f32((u.frame >> 2u) % 64u), f32(u.seed % 97u)));
    let lit = smoothstep(0.35 - u.bass * 0.25, 0.75, tile_h * (0.8 + u.onset * 0.8 + spec_x * 0.5));
    let seam = select(0.0, 1.0, fract(fx + (row_i % 2.0) * 0.5) < 0.08 || fract(fy) < 0.08);
    let val = select(lit, 0.0, seam > 0.5);
    let sig = clamp(mix(c.r * 0.86, val, 0.45 + u.onset * 0.45) + select(0.0, 0.95, ptr_hit), 0.0, 1.0);
    let echo = clamp(mix(c.g, abs(sig - c.r) * 3.5 + seam * 0.25, 0.09), 0.0, 1.0);
    return vec4<f32>(sig, echo, sig, 1.0);
}
