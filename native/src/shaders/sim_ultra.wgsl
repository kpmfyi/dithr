// =============================================================================
// Series 5: ULTRA 4K (Studies 160–165) — Heavyweight GPU Compute Showcase
// Real-time 56–72 step 3D SDF Raymarching, Relativistic Geodesic Lensing,
// Volumetric Cloud Raymarching, 3D Mandelbulb Fractals & Underwater Caustics
// rendered through Dithr's crisp flat-grid Brutalist Optical Lens quilts!
//
// Designed to flex Apple M5 Ultra at 3840x2160 @ 60fps while maintaining
// zero strobe, smooth Beat-1 camera progression, and museum-grade print dither.
// =============================================================================

fn u_rot2(v: vec2<f32>, a: f32) -> vec2<f32> {
    let ca = cos(a);
    let sa = sin(a);
    return vec2<f32>(v.x * ca - v.y * sa, v.x * sa + v.y * ca);
}

fn u_hash3(p: vec3<f32>) -> f32 {
    let q = fract(p * 0.1031);
    let d = dot(q, q.yzx + vec3<f32>(33.33, 33.33, 33.33));
    return fract((q.x + q.y) * q.z + d);
}

fn u_noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let e = f * f * (vec3<f32>(3.0, 3.0, 3.0) - f * 2.0);
    let n000 = u_hash3(i + vec3<f32>(0.0, 0.0, 0.0));
    let n100 = u_hash3(i + vec3<f32>(1.0, 0.0, 0.0));
    let n010 = u_hash3(i + vec3<f32>(0.0, 1.0, 0.0));
    let n110 = u_hash3(i + vec3<f32>(1.0, 1.0, 0.0));
    let n001 = u_hash3(i + vec3<f32>(0.0, 0.0, 1.0));
    let n101 = u_hash3(i + vec3<f32>(1.0, 0.0, 1.0));
    let n011 = u_hash3(i + vec3<f32>(0.0, 1.0, 1.0));
    let n111 = u_hash3(i + vec3<f32>(1.0, 1.0, 1.0));
    let nx00 = mix(n000, n100, e.x);
    let nx10 = mix(n010, n110, e.x);
    let nx01 = mix(n001, n101, e.x);
    let nx11 = mix(n011, n111, e.x);
    return mix(mix(nx00, nx10, e.y), mix(nx01, nx11, e.y), e.z);
}

fn u_fbm3(p_in: vec3<f32>) -> f32 {
    var p = p_in;
    var acc = 0.0;
    var amp = 0.5;
    for (var i: i32 = 0; i < 4; i = i + 1) {
        acc += amp * u_noise3(p);
        p = p * 2.03 + vec3<f32>(17.1, 31.7, 11.3);
        amp *= 0.5;
    }
    return acc;
}

// -----------------------------------------------------------------------------
// 160: MENGER CATHEDRAL — Infinite 5-Level 3D Recursive Brutalist Menger Sponge
// -----------------------------------------------------------------------------

fn sd_menger_cathedral(pos: vec3<f32>) -> f32 {
    // Repeat infinite brutalist concrete vault cells
    var p = (fract((pos + vec3<f32>(1.5, 1.5, 1.5)) / 3.0) - vec3<f32>(0.5, 0.5, 0.5)) * 3.0;
    var d = max(max(abs(p.x), abs(p.y)), abs(p.z)) - 1.48;
    var s = 1.0;
    for (var m: i32 = 0; m < 5; m = m + 1) {
        let a = (fract((p * s + vec3<f32>(1.0, 1.0, 1.0)) * 0.5) * 2.0 - vec3<f32>(1.0, 1.0, 1.0));
        s = s * 3.0;
        let r = abs(vec3<f32>(1.0, 1.0, 1.0) - 3.0 * abs(a));
        let da = max(r.x, r.y);
        let db = max(r.y, r.z);
        let dc = max(r.z, r.x);
        let c_cut = (min(da, min(db, dc)) - 1.0) / s;
        d = max(d, c_cut);
    }
    // Carve central monumental flight nave along Z so camera glides cleanly
    let nave = 0.42 - max(abs(pos.x), abs(pos.y));
    return max(d, nave);
}

fn render_menger_cathedral(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let fly = bp * 0.14;
    let ro = vec3<f32>(sin(fly * 0.25 + rf) * 0.14, cos(fly * 0.21) * 0.12, fly);
    var rd = normalize(vec3<f32>(ndc.x, ndc.y, 1.45));
    let r_xy = u_rot2(rd.xy, sin(fly * 0.12) * 0.18);
    rd = vec3<f32>(r_xy.x, r_xy.y, rd.z);

    var t_dist = 0.02;
    var hit = false;
    var steps_used = 0.0;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let pos = ro + rd * t_dist;
        let d = sd_menger_cathedral(pos);
        steps_used = f32(i);
        if (d < 0.0025) {
            hit = true;
            break;
        }
        t_dist += d * 0.85;
        if (t_dist > 14.0) { break; }
    }
    if (!hit) { return 0.94; }

    let hp = ro + rd * t_dist;
    let e = 0.004;
    let n = normalize(vec3<f32>(
        sd_menger_cathedral(hp + vec3<f32>(e, 0.0, 0.0)) - sd_menger_cathedral(hp - vec3<f32>(e, 0.0, 0.0)),
        sd_menger_cathedral(hp + vec3<f32>(0.0, e, 0.0)) - sd_menger_cathedral(hp - vec3<f32>(0.0, e, 0.0)),
        sd_menger_cathedral(hp + vec3<f32>(0.0, 0.0, e)) - sd_menger_cathedral(hp - vec3<f32>(0.0, 0.0, e))
    ));
    let ldir = normalize(vec3<f32>(0.55, 0.80, -0.35));
    let diff = max(dot(n, ldir), 0.0);
    // 12-step raymarched soft shadow inside the fractal colonnade!
    var sh = 1.0;
    var st = 0.03;
    for (var k: i32 = 0; k < 12; k = k + 1) {
        let sd = sd_menger_cathedral(hp + ldir * st);
        sh = min(sh, clamp(6.0 * sd / st, 0.0, 1.0));
        st += clamp(sd, 0.02, 0.25);
        if (sh < 0.05) { break; }
    }
    let ao = clamp(1.0 - steps_used / 64.0, 0.0, 1.0);
    let fog = exp(-t_dist * 0.14);
    let lit = (0.12 + diff * sh * 0.88) * (0.35 + ao * 0.65);
    return clamp(mix(0.92, lit, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 161: GARGANTUA LENS — 64-Step Relativistic Gravitational-Lensing Black Hole
// -----------------------------------------------------------------------------

fn render_gargantua(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let cam_ang = bp * 0.035 + rf;
    let cam_r = 6.2;
    let ro = vec3<f32>(sin(cam_ang) * cam_r, 1.15 + sin(bp * 0.02) * 0.45, cos(cam_ang) * cam_r);
    let fwd = normalize(-ro);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
    let up = cross(fwd, right);
    var rd = normalize(fwd * 1.65 + right * ndc.x + up * ndc.y);

    var pos = ro;
    var accum = 0.0;
    var swallowed = false;
    let rs = 1.0; // Schwarzschild event horizon radius

    // 64-step curved geodesic integrator bending light around the black hole!
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let r2 = dot(pos, pos);
        let r = sqrt(r2);
        if (r < rs * 1.02) {
            swallowed = true;
            break;
        }
        // Relativistic gravitational deflection: F ~ -1.5 * rs / r^3 * pos
        let grav = -pos * (1.45 * rs / max(r2 * r, 0.05));
        let dt_step = clamp(r * 0.10, 0.04, 0.35);
        rd = normalize(rd + grav * dt_step);
        let next_pos = pos + rd * dt_step;

        // Equatorial accretion disk crossing (y = 0 plane) with Doppler beaming & spiral turbulence!
        if (pos.y * next_pos.y <= 0.0) {
            let frac = abs(pos.y) / max(abs(pos.y - next_pos.y), 1e-4);
            let hit_p = mix(pos, next_pos, frac);
            let dr = length(hit_p.xz);
            if (dr > rs * 1.55 && dr < rs * 4.8) {
                let ang = atan2(hit_p.z, hit_p.x);
                let spin = ang + bp * 0.18 + 4.5 / dr;
                let turb = u_fbm3(vec3<f32>(cos(spin) * dr * 1.4, sin(spin) * dr * 1.4, bp * 0.04 + rf));
                let radial_fade = smoothstep(rs * 1.55, rs * 2.1, dr) * (1.0 - smoothstep(rs * 3.2, rs * 4.8, dr));
                // Relativistic Doppler beaming (approaching side brighter)
                let doppler = 0.72 + 0.48 * clamp(dot(normalize(vec3<f32>(-hit_p.z, 0.0, hit_p.x)), -rd), -1.0, 1.0);
                accum += radial_fade * (0.35 + turb * 0.85) * doppler;
            }
        }
        // Photon ring glow grazing 1.5 * rs
        if (abs(r - rs * 1.52) < 0.09) {
            accum += 0.085;
        }
        pos = next_pos;
        if (r > 18.0) { break; }
    }

    if (swallowed && accum < 0.05) {
        return 0.02;
    }
    // Gravitationally lensed background starfield!
    var bg = 0.03;
    if (!swallowed) {
        let star_dir = floor(rd * 110.0);
        if (u_hash3(star_dir) > 0.994) { bg = 0.88; }
    }
    return clamp(bg + accum, 0.02, 0.98);
}

// -----------------------------------------------------------------------------
// 162: VOLUMETRIC ALPS — 64-Step 3D Terrain Raymarch + Shadows + Cloud Sea
// -----------------------------------------------------------------------------

fn alps_height(xz: vec2<f32>, rf: f32) -> f32 {
    var p = xz * 0.35 + vec2<f32>(rf, rf * 0.7);
    var h = 0.0;
    var amp = 1.45;
    for (var i: i32 = 0; i < 5; i = i + 1) {
        let n = 1.0 - abs(noise2(p) * 2.0 - 1.0);
        h += n * n * amp;
        p = u_rot2(p, 0.62) * 2.08 + vec2<f32>(11.3, 7.1);
        amp *= 0.48;
    }
    return h - 1.25;
}

fn render_volumetric_alps(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let fly = bp * 0.16;
    let ro = vec3<f32>(sin(fly * 0.12) * 1.4, 2.35, fly);
    let rd = normalize(vec3<f32>(ndc.x, ndc.y - 0.22, 1.55));
    let sun_dir = normalize(vec3<f32>(0.65, 0.32, 0.68));

    // 1. 64-step 3D terrain heightfield raymarch
    var t_d = 0.2;
    var hit_t = -1.0;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let h = alps_height(p.xz, rf);
        let diff_y = p.y - h;
        if (diff_y < 0.015 * t_d) {
            hit_t = t_d;
            break;
        }
        t_d += max(diff_y * 0.42, 0.06);
        if (t_d > 24.0) { break; }
    }

    var col = clamp(0.20 + smoothstep(-0.1, 0.6, 1.0 - uv.y) * 0.72, 0.12, 0.96);
    if (dot(rd, sun_dir) > 0.985) { col = 0.98; }

    if (hit_t > 0.0) {
        let hp = ro + rd * hit_t;
        let e = 0.05;
        let n = normalize(vec3<f32>(
            alps_height(hp.xz - vec2<f32>(e, 0.0), rf) - alps_height(hp.xz + vec2<f32>(e, 0.0), rf),
            2.0 * e,
            alps_height(hp.xz - vec2<f32>(0.0, e), rf) - alps_height(hp.xz + vec2<f32>(0.0, e), rf)
        ));
        // Real 3D cast terrain shadow toward sun!
        var sh = 1.0;
        var st = 0.25;
        for (var k: i32 = 0; k < 14; k = k + 1) {
            let sp = hp + sun_dir * st;
            let sh_h = alps_height(sp.xz, rf);
            if (sp.y < sh_h) { sh = 0.15; break; }
            st += 0.45;
        }
        let snow = smoothstep(0.45, 0.82, n.y) * smoothstep(0.25, 1.15, hp.y);
        let diff = max(dot(n, sun_dir), 0.0);
        let surf = mix(0.18 + diff * sh * 0.56, 0.78 + diff * sh * 0.20, snow);
        let fog = exp(-hit_t * 0.065);
        col = mix(0.84, surf, fog);
    }

    // 2. 16-step Volumetric Cloud Sea drifting through the alpine valleys (y in 0.1..0.95)!
    let max_c = select(18.0, hit_t, hit_t > 0.0);
    var cloud_acc = 0.0;
    for (var j: i32 = 0; j < 16; j = j + 1) {
        let ct = 1.5 + f32(j) * 0.85;
        if (ct >= max_c) { break; }
        let cp = ro + rd * ct;
        if (cp.y > 0.05 && cp.y < 1.05) {
            let dens = u_fbm3(cp * vec3<f32>(0.55, 1.4, 0.55) + vec3<f32>(bp * 0.03, 0.0, 0.0));
            let band = (1.0 - abs(cp.y - 0.55) * 2.0);
            cloud_acc += max(dens - 0.46, 0.0) * band * 0.34;
        }
    }
    return clamp(mix(col, 0.96, clamp(cloud_acc, 0.0, 0.85)), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 163: MANDELBULB SPIRE — Real-Time 56-Step 3D Power-8 Mandelbulb Fractal
// -----------------------------------------------------------------------------

fn sd_mandelbulb(pos: vec3<f32>, power: f32) -> vec2<f32> {
    var z = pos;
    var dr = 1.0;
    var r = 0.0;
    var trap = 10.0;
    for (var i: i32 = 0; i < 8; i = i + 1) {
        r = length(z);
        if (r > 2.2) { break; }
        let theta = acos(clamp(z.z / max(r, 1e-5), -1.0, 1.0));
        let phi = atan2(z.y, z.x);
        dr = pow(r, power - 1.0) * power * dr + 1.0;
        let zr = pow(r, power);
        let nt = theta * power;
        let np = phi * power;
        z = zr * vec3<f32>(sin(nt) * cos(np), sin(np) * sin(nt), cos(nt)) + pos;
        trap = min(trap, r);
    }
    return vec2<f32>(0.5 * log(max(r, 1e-5)) * r / max(dr, 1e-5), trap);
}

fn render_mandelbulb(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let ang = bp * 0.05 + rf;
    let cam_r = 2.45;
    let ro = vec3<f32>(sin(ang) * cam_r, sin(bp * 0.03) * 0.65, cos(ang) * cam_r);
    let fwd = normalize(-ro);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.75 + right * ndc.x + up * ndc.y);

    let power = 7.0 + sin(bp * 0.04) * 1.6;
    var t_d = 0.2;
    var hit = false;
    var trap_val = 0.0;
    var steps_used = 0.0;
    for (var i: i32 = 0; i < 56; i = i + 1) {
        let p = ro + rd * t_d;
        let res = sd_mandelbulb(p, power);
        steps_used = f32(i);
        if (res.x < 0.002) {
            hit = true;
            trap_val = res.y;
            break;
        }
        t_d += res.x * 0.85;
        if (t_d > 5.0) { break; }
    }
    if (!hit) { return 0.03; }

    let hp = ro + rd * t_d;
    let e = 0.003;
    let n = normalize(vec3<f32>(
        sd_mandelbulb(hp + vec3<f32>(e, 0.0, 0.0), power).x - sd_mandelbulb(hp - vec3<f32>(e, 0.0, 0.0), power).x,
        sd_mandelbulb(hp + vec3<f32>(0.0, e, 0.0), power).x - sd_mandelbulb(hp - vec3<f32>(0.0, e, 0.0), power).x,
        sd_mandelbulb(hp + vec3<f32>(0.0, 0.0, e), power).x - sd_mandelbulb(hp - vec3<f32>(0.0, 0.0, e), power).x
    ));
    let l1 = normalize(vec3<f32>(0.7, 0.65, 0.35));
    let diff = max(dot(n, l1), 0.0);
    let rim = pow(1.0 - max(dot(n, -rd), 0.0), 2.5);
    let ao = clamp(1.0 - steps_used / 56.0, 0.0, 1.0);
    return clamp((0.10 + diff * 0.78 + rim * 0.38) * (0.35 + ao * 0.65) + trap_val * 0.08, 0.04, 0.98);
}

// -----------------------------------------------------------------------------
// 164: CANYON FLYTHROUGH — 64-Step 3D Sandstone Canyon, Arches & Sun Shafts
// -----------------------------------------------------------------------------

fn sd_canyon3d(p: vec3<f32>, rf: f32) -> f32 {
    let river_x = sin(p.z * 0.28 + rf) * 1.65;
    let dx = abs(p.x - river_x);
    // Terraced stepped canyon walls rising sharply from riverbed
    let strata = floor(p.y * 3.5) * 0.14 + noise2(vec2<f32>(p.z * 0.45 + rf, floor(p.y * 3.0))) * 0.55;
    let wall = 1.15 + p.y * 0.42 + strata - dx;
    let floor_d = p.y + 0.95;
    var d = min(floor_d, wall);
    // Monumental natural stone arches spanning the canyon every 9 units along Z!
    let az = (fract((p.z + 4.5) / 9.0) - 0.5) * 9.0;
    let arch_r = length(vec2<f32>(p.x - river_x, p.y - 0.95));
    let arch = max(abs(arch_r - 1.85) - 0.26, abs(az) - 0.45);
    if (p.y > -0.2) { d = min(d, arch); }
    return d;
}

fn render_canyon_3d(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let z_pos = bp * 0.24;
    let cx = sin(z_pos * 0.28 + rf) * 1.65;
    let ro = vec3<f32>(cx, 0.15, z_pos);
    let look_x = sin((z_pos + 3.0) * 0.28 + rf) * 1.65;
    let fwd = normalize(vec3<f32>(look_x - cx, 0.05, 3.0));
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.45 + right * ndc.x + up * ndc.y);
    let sun_dir = normalize(vec3<f32>(0.45, 0.78, 0.42));

    var t_d = 0.1;
    var hit = false;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_canyon3d(p, rf);
        if (d < 0.01) { hit = true; break; }
        t_d += d * 0.72;
        if (t_d > 24.0) { break; }
    }
    if (!hit) { return clamp(0.42 + (1.0 - uv.y) * 0.54, 0.25, 0.97); }

    let hp = ro + rd * t_d;
    let e = 0.015;
    let n = normalize(vec3<f32>(
        sd_canyon3d(hp + vec3<f32>(e, 0.0, 0.0), rf) - sd_canyon3d(hp - vec3<f32>(e, 0.0, 0.0), rf),
        sd_canyon3d(hp + vec3<f32>(0.0, e, 0.0), rf) - sd_canyon3d(hp - vec3<f32>(0.0, e, 0.0), rf),
        sd_canyon3d(hp + vec3<f32>(0.0, 0.0, e), rf) - sd_canyon3d(hp - vec3<f32>(0.0, 0.0, e), rf)
    ));
    let diff = max(dot(n, sun_dir), 0.0);
    let band = select(0.75, 1.0, (u32(floor(hp.y * 8.0)) & 1u) == 0u);
    let fog = exp(-t_d * 0.065);
    return clamp(mix(0.88, (0.14 + diff * 0.80) * band, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 165: ABYSSAL CAUSTICS — 3D Submerged Brutalist Pillars + Refractive Caustics
// -----------------------------------------------------------------------------

fn sd_abyss(p: vec3<f32>) -> f32 {
    let qx = (fract((p.x + 2.0) / 4.0) - 0.5) * 4.0;
    let qz = (fract((p.z + 2.0) / 4.0) - 0.5) * 4.0;
    let pillar = max(abs(qx), abs(qz)) - 0.42;
    let beam = max(abs(p.y - 1.65) - 0.22, min(abs(qx), abs(qz)) - 0.35);
    let floor_d = p.y + 1.35 + sin(p.x * 0.7) * cos(p.z * 0.7) * 0.14;
    let center_corridor = 0.95 - abs(p.x);
    return min(floor_d, max(min(pillar, beam), center_corridor));
}

fn caustic_pattern(xz: vec2<f32>, bp: f32) -> f32 {
    let t_c = bp * 0.09;
    let p1 = xz * 1.4 + vec2<f32>(sin(xz.y * 1.6 + t_c), cos(xz.x * 1.5 - t_c)) * 0.55;
    let p2 = xz * 2.1 - vec2<f32>(cos(xz.y * 2.2 - t_c * 1.2), sin(xz.x * 2.0 + t_c)) * 0.45;
    let v1 = abs(sin(p1.x) * cos(p1.y));
    let v2 = abs(sin(p2.x) * cos(p2.y));
    return pow(clamp(1.0 - min(v1, v2) * 1.5, 0.0, 1.0), 3.0);
}

fn render_abyssal_caustics(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let fly = bp * 0.14;
    let ro = vec3<f32>(sin(fly * 0.2 + rf) * 0.35, -0.15, fly);
    let rd = normalize(vec3<f32>(ndc.x, ndc.y, 1.45));

    var t_d = 0.1;
    var hit = false;
    for (var i: i32 = 0; i < 56; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_abyss(p);
        if (d < 0.008) { hit = true; break; }
        t_d += d * 0.80;
        if (t_d > 20.0) { break; }
    }
    if (!hit) { return 0.04; }

    let hp = ro + rd * t_d;
    let e = 0.012;
    let n = normalize(vec3<f32>(
        sd_abyss(hp + vec3<f32>(e, 0.0, 0.0)) - sd_abyss(hp - vec3<f32>(e, 0.0, 0.0)),
        sd_abyss(hp + vec3<f32>(0.0, e, 0.0)) - sd_abyss(hp - vec3<f32>(0.0, e, 0.0)),
        sd_abyss(hp + vec3<f32>(0.0, 0.0, e)) - sd_abyss(hp - vec3<f32>(0.0, 0.0, e))
    ));
    let caust = caustic_pattern(hp.xz + n.xz * 0.4, bp);
    let top_lit = max(n.y, 0.15);
    let fog = exp(-t_d * 0.11);
    let surf = (0.12 + top_lit * 0.35 + caust * 0.78);
    return clamp(mix(0.03, surf, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 166: ICE CAVERN RUN — First-Person 3D Flight Through Glacial Caves & Crevasses
// -----------------------------------------------------------------------------

fn sd_ice_cavern(p: vec3<f32>, rf: f32) -> f32 {
    let cx = sin(p.z * 0.22 + rf) * 1.85;
    let cy = cos(p.z * 0.17 + rf * 0.7) * 0.65;
    let q = vec2<f32>(p.x - cx, p.y - cy);
    // Sculpted angular glacial ice tunnel + hanging icicle ribs
    let facet = noise2(vec2<f32>(p.z * 0.6 + rf, atan2(q.y, q.x) * 2.5)) * 0.58;
    let stalactite = max(0.0, sin(p.x * 3.8 + rf) * cos(p.z * 2.4)) * select(0.0, 0.45, q.y > 0.35);
    let tunnel = 1.85 + facet - stalactite - length(q * vec2<f32>(0.85, 1.12));
    // Periodic overhead glacial crevasse slits letting blazing sky light pour down!
    let cz = abs((fract((p.z + 3.5) / 7.0) - 0.5) * 7.0);
    let crevasse = max(abs(q.x) - 0.42, cz - 0.55);
    if (q.y > 0.65) {
        return max(tunnel, -crevasse);
    }
    return tunnel;
}

fn render_ice_cavern(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let z_pos = bp * 0.26;
    let cx = sin(z_pos * 0.22 + rf) * 1.85;
    let cy = cos(z_pos * 0.17 + rf * 0.7) * 0.65;
    let ro = vec3<f32>(cx, cy, z_pos);
    let lx = sin((z_pos + 3.2) * 0.22 + rf) * 1.85;
    let ly = cos((z_pos + 3.2) * 0.17 + rf * 0.7) * 0.65;
    let fwd = normalize(vec3<f32>(lx - cx, ly - cy, 3.2));
    let bank = clamp((lx - cx) * 0.14, -0.28, 0.28);
    let right = normalize(cross(vec3<f32>(sin(bank), cos(bank), 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.42 + right * ndc.x + up * ndc.y);

    var t_d = 0.08;
    var hit = false;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_ice_cavern(p, rf);
        if (d < 0.01) { hit = true; break; }
        t_d += d * 0.72;
        if (t_d > 22.0) { break; }
    }
    if (!hit) { return 0.96; }

    let hp = ro + rd * t_d;
    let e = 0.014;
    let n = normalize(vec3<f32>(
        sd_ice_cavern(hp + vec3<f32>(e, 0.0, 0.0), rf) - sd_ice_cavern(hp - vec3<f32>(e, 0.0, 0.0), rf),
        sd_ice_cavern(hp + vec3<f32>(0.0, e, 0.0), rf) - sd_ice_cavern(hp - vec3<f32>(0.0, e, 0.0), rf),
        sd_ice_cavern(hp + vec3<f32>(0.0, 0.0, e), rf) - sd_ice_cavern(hp - vec3<f32>(0.0, 0.0, e), rf)
    ));
    let ldir = normalize(vec3<f32>(0.15, 0.92, 0.35));
    let diff = max(dot(n, ldir), 0.0);
    let rim = pow(1.0 - max(dot(n, -rd), 0.0), 2.4);
    let crev_glow = smoothstep(0.6, 0.0, abs((fract((hp.z + 3.5) / 7.0) - 0.5) * 7.0));
    let fog = exp(-t_d * 0.075);
    let surf = 0.14 + diff * 0.62 + rim * 0.34 + crev_glow * 0.24;
    return clamp(mix(0.86, surf, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 167: MEGACITY TRENCH — Low-Altitude 3D Flight Down Brutalist Skyscrapers
// -----------------------------------------------------------------------------

fn sd_megacity(p: vec3<f32>, rf: f32) -> f32 {
    let trench_x = sin(p.z * 0.14 + rf) * 1.4;
    let dx = abs(p.x - trench_x);
    let cell_z = floor(p.z / 3.2);
    let side = select(0.0, 1.0, p.x > trench_x);
    let bh = hash_f2(vec2<f32>(cell_z, side * 13.7 + rf));
    let setback = 1.25 + floor(bh * 3.0) * 0.45;
    let tower_h = 2.8 + bh * 5.2;
    let lz = abs((fract(p.z / 3.2) - 0.5) * 3.2);
    // Stepped brutalist concrete skyscraper walls lining both sides of the trench
    let wall = max(setback - dx, max(p.y - tower_h, lz - 1.42));
    // Overhead brutalist skybridges crossing the trench every 12.8 units!
    let bz = abs((fract((p.z + 6.4) / 12.8) - 0.5) * 12.8);
    let bridge = max(abs(p.y - 1.85) - 0.22, bz - 0.55);
    let floor_d = p.y + 1.65;
    return min(floor_d, min(wall, bridge));
}

fn render_megacity(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let z_pos = bp * 0.32;
    let cx = sin(z_pos * 0.14 + rf) * 1.4;
    let ro = vec3<f32>(cx, -0.25 + sin(bp * 0.04) * 0.25, z_pos);
    let lx = sin((z_pos + 4.0) * 0.14 + rf) * 1.4;
    let fwd = normalize(vec3<f32>(lx - cx, 0.18, 4.0));
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.38 + right * ndc.x + up * ndc.y);

    var t_d = 0.1;
    var hit = false;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_megacity(p, rf);
        if (d < 0.01) { hit = true; break; }
        t_d += d * 0.80;
        if (t_d > 28.0) { break; }
    }
    if (!hit) { return clamp(0.32 + (1.0 - uv.y) * 0.62, 0.18, 0.96); }

    let hp = ro + rd * t_d;
    let e = 0.015;
    let n = normalize(vec3<f32>(
        sd_megacity(hp + vec3<f32>(e, 0.0, 0.0), rf) - sd_megacity(hp - vec3<f32>(e, 0.0, 0.0), rf),
        sd_megacity(hp + vec3<f32>(0.0, e, 0.0), rf) - sd_megacity(hp - vec3<f32>(0.0, e, 0.0), rf),
        sd_megacity(hp + vec3<f32>(0.0, 0.0, e), rf) - sd_megacity(hp - vec3<f32>(0.0, 0.0, e), rf)
    ));
    let sun = normalize(vec3<f32>(0.35, 0.88, 0.30));
    let diff = max(dot(n, sun), 0.0);
    // Crisp horizontal architectural concrete floor-slabs & lit window slits
    let win_y = fract(hp.y * 3.5);
    let win_z = fract(hp.z * 2.2);
    let is_win = abs(n.x) > 0.5 && win_y > 0.35 && win_y < 0.62 && win_z > 0.18 && win_z < 0.82
              && hash_f2(vec2<f32>(floor(hp.z * 2.2), floor(hp.y * 3.5) + rf)) > 0.68;
    let surf = select(0.10 + diff * 0.68, 0.96, is_win);
    let fog = exp(-t_d * 0.058);
    return clamp(mix(0.84, surf, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 168: REDWOOD GORGE — First-Person 3D Glide Through Giant Sequoia Trunks
// -----------------------------------------------------------------------------

fn sd_redwood(p: vec3<f32>, rf: f32) -> f32 {
    let path_x = sin(p.z * 0.18 + rf) * 1.9;
    let floor_y = -1.25 + noise2(p.xz * 0.22 + vec2<f32>(rf, rf)) * 0.55;
    let floor_d = p.y - floor_y;

    // Grid of monumental giant-sequoia trunks (keeping the flight trail clear!)
    let cell = floor(p.xz / 3.4);
    let lc = (fract(p.xz / 3.4) - vec2<f32>(0.5, 0.5)) * 3.4;
    let jx = (hash_f2(cell + vec2<f32>(rf, 1.3)) - 0.5) * 1.2;
    let jz = (hash_f2(cell + vec2<f32>(3.7, rf)) - 0.5) * 1.2;
    let trunk_world_x = (cell.x + 0.5) * 3.4 + jx;
    let trunk_world_z = (cell.y + 0.5) * 3.4 + jz;
    let trail_dist = abs(trunk_world_x - sin(trunk_world_z * 0.18 + rf) * 1.9);

    var d = floor_d;
    if (trail_dist > 1.35) {
        let q = lc - vec2<f32>(jx, jz);
        let bark = sin(atan2(q.y, q.x) * 10.0) * 0.03;
        let rad = 0.42 + hash_f2(cell + vec2<f32>(7.1, rf)) * 0.24 - clamp(p.y * 0.02, 0.0, 0.15);
        let trunk = length(q) - (rad + bark);
        d = min(d, trunk);
    }
    return d;
}

fn render_redwood_gorge(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let z_pos = bp * 0.22;
    let cx = sin(z_pos * 0.18 + rf) * 1.9;
    let ro = vec3<f32>(cx, 0.05, z_pos);
    let lx = sin((z_pos + 3.5) * 0.18 + rf) * 1.9;
    let fwd = normalize(vec3<f32>(lx - cx, 0.10, 3.5));
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.45 + right * ndc.x + up * ndc.y);
    let sun = normalize(vec3<f32>(0.55, 0.72, 0.42));

    var t_d = 0.1;
    var hit = false;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_redwood(p, rf);
        if (d < 0.012) { hit = true; break; }
        t_d += d * 0.75;
        if (t_d > 26.0) { break; }
    }
    if (!hit) { return clamp(0.45 + (1.0 - uv.y) * 0.50, 0.25, 0.97); }

    let hp = ro + rd * t_d;
    let e = 0.018;
    let n = normalize(vec3<f32>(
        sd_redwood(hp + vec3<f32>(e, 0.0, 0.0), rf) - sd_redwood(hp - vec3<f32>(e, 0.0, 0.0), rf),
        sd_redwood(hp + vec3<f32>(0.0, e, 0.0), rf) - sd_redwood(hp - vec3<f32>(0.0, e, 0.0), rf),
        sd_redwood(hp + vec3<f32>(0.0, 0.0, e), rf) - sd_redwood(hp - vec3<f32>(0.0, 0.0, e), rf)
    ));
    let diff = max(dot(n, sun), 0.0);
    // Volumetric sunbeam bands slicing diagonally through the forest mist!
    let shaft = pow(0.5 + 0.5 * sin(hp.x * 1.4 - hp.y * 0.9 + hp.z * 0.5), 4.0);
    let fog = exp(-t_d * 0.072);
    let surf = 0.08 + diff * 0.64 + shaft * 0.24;
    return clamp(mix(0.88, surf, fog), 0.03, 0.97);
}

// -----------------------------------------------------------------------------
// 169: ASTEROID CORRIDOR — First-Person 3D Spaceflight Through Cratered Rocks
// -----------------------------------------------------------------------------

fn sd_asteroids(p: vec3<f32>, bp: f32, rf: f32) -> f32 {
    let cell_sz = 4.2;
    let id = floor(p / cell_sz);
    let lc = (fract(p / cell_sz) - vec3<f32>(0.5, 0.5, 0.5)) * cell_sz;

    // Keep central spaceflight corridor clear around the camera's S-curve!
    let cx = sin(p.z * 0.16 + rf) * 1.6;
    let cy = cos(p.z * 0.13 + rf) * 0.9;
    let center_pos = (id + vec3<f32>(0.5, 0.5, 0.5)) * cell_sz;
    if (length(center_pos.xy - vec2<f32>(cx, cy)) < 1.95) {
        return 1.2;
    }

    let h1 = u_hash3(id + vec3<f32>(rf, 1.0, 2.0));
    if (h1 < 0.35) { return 1.4; }
    let jitter = vec3<f32>(
        u_hash3(id + vec3<f32>(3.1, rf, 0.0)) - 0.5,
        u_hash3(id + vec3<f32>(0.0, 7.3, rf)) - 0.5,
        u_hash3(id + vec3<f32>(rf, 0.0, 5.9)) - 0.5
    ) * 1.6;
    var q = lc - jitter;
    let r_xy = u_rot2(q.xy, bp * 0.04 * (h1 - 0.5) * 4.0 + h1 * 6.28);
    q = vec3<f32>(r_xy.x, r_xy.y, q.z);
    let rad = 0.52 + h1 * 0.58;
    // Angular cratered asteroid surface displacement
    let crag = (u_noise3(q * 2.6 + id) - 0.5) * 0.34;
    return length(q) - (rad + crag);
}

fn render_asteroid_corridor(uv: vec2<f32>, aspect: f32, bp: f32, rf: f32) -> f32 {
    let ndc = vec2<f32>((uv.x - 0.5) * 2.0 * aspect, (0.5 - uv.y) * 2.0);
    let z_pos = bp * 0.30;
    let cx = sin(z_pos * 0.16 + rf) * 1.6;
    let cy = cos(z_pos * 0.13 + rf) * 0.9;
    let ro = vec3<f32>(cx, cy, z_pos);
    let lx = sin((z_pos + 3.5) * 0.16 + rf) * 1.6;
    let ly = cos((z_pos + 3.5) * 0.13 + rf) * 0.9;
    let fwd = normalize(vec3<f32>(lx - cx, ly - cy, 3.5));
    let bank = clamp((lx - cx) * 0.15, -0.3, 0.3);
    let right = normalize(cross(vec3<f32>(sin(bank), cos(bank), 0.0), fwd));
    let up = cross(fwd, right);
    let rd = normalize(fwd * 1.45 + right * ndc.x + up * ndc.y);
    let sun = normalize(vec3<f32>(0.78, 0.42, -0.45));

    var t_d = 0.15;
    var hit = false;
    for (var i: i32 = 0; i < 64; i = i + 1) {
        let p = ro + rd * t_d;
        let d = sd_asteroids(p, bp, rf);
        if (d < 0.012) { hit = true; break; }
        t_d += clamp(d * 0.72, 0.04, 0.95);
        if (t_d > 30.0) { break; }
    }
    if (!hit) {
        let star_cell = floor(rd * 120.0);
        return select(0.03, 0.94, u_hash3(star_cell) > 0.993);
    }

    let hp = ro + rd * t_d;
    let e = 0.018;
    let n = normalize(vec3<f32>(
        sd_asteroids(hp + vec3<f32>(e, 0.0, 0.0), bp, rf) - sd_asteroids(hp - vec3<f32>(e, 0.0, 0.0), bp, rf),
        sd_asteroids(hp + vec3<f32>(0.0, e, 0.0), bp, rf) - sd_asteroids(hp - vec3<f32>(0.0, e, 0.0), bp, rf),
        sd_asteroids(hp + vec3<f32>(0.0, 0.0, e), bp, rf) - sd_asteroids(hp - vec3<f32>(0.0, 0.0, e), bp, rf)
    ));
    let diff = max(dot(n, sun), 0.0);
    let rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
    let fog = exp(-t_d * 0.042);
    return clamp((0.05 + diff * 0.88 + rim * 0.25) * fog, 0.03, 0.97);
}

// =============================================================================
// MAIN DISPATCHER: 6 Heavyweight 4K GPU Showcase Studies (160–165)
// Sliced through crisp Brutalist Optical Lens quilts (Negative Ink, Topo, Bayer)!
// =============================================================================

fn step_ultra(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let sec = u.section_id;
    let bp = u.beat_pos;
    let aspect = f32(sz.x) / max(1.0, f32(sz.y));
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.09;

    // Frame the 3D raymarched world inside a crisp, restrained Brutalist lens quilt
    let base_s = u.seed + u.study * 1009u;
    let qp = ledger_grid(uv, base_s, u.detail * 0.45);
    let evo = patch_evolution(qp.rid, base_s, sec);
    let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;

    // 70% clean full-res 3D render; 18% Negative Ink Cut; 12% Swiss Topo Contour Plate!
    let lh = hash_u32(qp.rid * 1597u + base_s + evo.x * 3571u);
    let is_neg = lh > 0.70 && lh <= 0.88 && (qp.size.x * qp.size.y) < 0.30;
    let is_topo = lh > 0.88 && (qp.size.x * qp.size.y) < 0.30;

    var sig = 0.03;
    if (u.study == 160u) {
        sig = render_menger_cathedral(uv, aspect, bp, rf);
    } else if (u.study == 161u) {
        sig = render_gargantua(uv, aspect, bp, rf);
    } else if (u.study == 162u) {
        sig = render_volumetric_alps(uv, aspect, bp, rf);
    } else if (u.study == 163u) {
        sig = render_mandelbulb(uv, aspect, bp, rf);
    } else if (u.study == 164u) {
        sig = render_canyon_3d(uv, aspect, bp, rf);
    } else if (u.study == 165u) {
        sig = render_abyssal_caustics(uv, aspect, bp, rf);
    } else if (u.study == 166u) {
        sig = render_ice_cavern(uv, aspect, bp, rf);
    } else if (u.study == 167u) {
        sig = render_megacity(uv, aspect, bp, rf);
    } else if (u.study == 168u) {
        sig = render_redwood_gorge(uv, aspect, bp, rf);
    } else {
        sig = render_asteroid_corridor(uv, aspect, bp, rf);
    }

    var tex = 2.0; // Bayer 4x4 crisp 4K halftone print
    if (is_neg) {
        sig = 1.0 - sig;
        tex = 3.0; // Stark 1-Bit Negative Cut
    } else if (is_topo) {
        if (fract(sig * 6.0) < 0.09) { sig = select(0.96, 0.03, sig > 0.5); }
        tex = 7.0; // IGN Print Stipple
    }

    return finish_landscape_pixel(vec2<f32>(sig, tex), c, evo.x, qp.rid & 1u, ptr_hit);
}
