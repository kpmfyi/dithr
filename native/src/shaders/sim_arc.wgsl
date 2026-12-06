// =============================================================================
// Series 0 & 1: PATCHWORK (100–109) + ARC (110–113)
// 10 Distinct Flat-Grid Patchwork Quilts powered by 24 Named Submodules (M01–M24):
//   - M01–M09 (0..8):  Classic Calm-to-Kinetic Patchwork Submodules
//   - M10–M24 (9..23): Brutalist & Architectural Submodules
// Supports live GPU Solo Isolation (`u.solo_algo = 1..24`) and live 24-bit
// Culling Bitmask (`u.algo_mask`) so culled submodules vanish immediately.
// =============================================================================

fn tri_wave(x: f32) -> f32 {
    return abs(fract(x) * 2.0 - 1.0);
}

struct QuiltPatch {
    rid: u32,
    ruv: vec2<f32>,
    size: vec2<f32>,
};

// =============================================================================
// ARCHITECTURAL PARTITIONERS (Distinct grid geometries across the 10 quilts)
// =============================================================================

// 1. Asymmetric Binary Space Partitioning (BSP) — Classic / Shear / Brutalist / Archive
fn bsp_quilt(uv: vec2<f32>, sec_seed: u32, splits: i32, horiz_bias: f32) -> QuiltPatch {
    var bmin = vec2<f32>(0.0, 0.0);
    var bmax = vec2<f32>(1.0, 1.0);
    var rid: u32 = 1u;

    for (var i: i32 = 0; i < 6; i = i + 1) {
        if (i >= splits) { break; }
        let ext = bmax - bmin;
        let h_dir = hash_u32(rid * 2654435761u + sec_seed + u32(i) * 97u);
        let h_pos = hash_u32(rid * 2246822519u + sec_seed + u32(i) * 313u);
        if (ext.x < 0.14 && ext.y < 0.14) { break; }
        let prefer_y = (ext.y > ext.x * (1.15 - horiz_bias)) || (i == 0 && horiz_bias > 0.4);
        let split_y = select(h_dir < 0.5, true, prefer_y && ext.y >= 0.16) && ext.y >= 0.14;
        let frac = clamp(0.24 + h_pos * 0.52, 0.18, 0.82);

        if (split_y) {
            let cut = mix(bmin.y, bmax.y, frac);
            if (uv.y < cut) {
                bmax.y = cut;
                rid = rid * 2u;
            } else {
                bmin.y = cut;
                rid = rid * 2u + 1u;
            }
        } else {
            let cut = mix(bmin.x, bmax.x, frac);
            if (uv.x < cut) {
                bmax.x = cut;
                rid = rid * 2u;
            } else {
                bmin.x = cut;
                rid = rid * 2u + 1u;
            }
        }
    }

    let sz_r = max(bmax - bmin, vec2<f32>(0.001, 0.001));
    let ruv = clamp((uv - bmin) / sz_r, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    return QuiltPatch(rid, ruv, sz_r);
}

// 2. Swiss Monolith Column-and-Lintel Grid (Study 104: Monolith Grid)
fn monolith_grid(uv: vec2<f32>, base_seed: u32, detail: f32) -> QuiltPatch {
    let c1 = 0.18 + hash_u32(base_seed + 11u) * 0.14;
    let c2 = 0.44 + hash_u32(base_seed + 23u) * 0.14;
    let c3 = 0.72 + hash_u32(base_seed + 37u) * 0.14;
    var x0 = 0.0;
    var x1 = c1;
    var col_id: u32 = 1u;
    if (uv.x >= c3) {
        x0 = c3; x1 = 1.0; col_id = 4u;
    } else if (uv.x >= c2) {
        x0 = c2; x1 = c3; col_id = 3u;
    } else if (uv.x >= c1) {
        x0 = c1; x1 = c2; col_id = 2u;
    }

    // Each vertical bay splits independently into 2–4 brutalist horizontal lintels
    let rows = 2u + u32(hash_u32(base_seed + col_id * 911u) * (1.6 + detail * 1.4));
    let r1 = 0.24 + hash_u32(base_seed + col_id * 151u) * 0.24;
    let r2 = clamp(r1 + 0.22 + hash_u32(base_seed + col_id * 283u) * 0.24, r1 + 0.16, 0.84);
    let r3 = clamp(r2 + 0.16 + hash_u32(base_seed + col_id * 419u) * 0.14, r2 + 0.12, 0.92);

    var y0 = 0.0;
    var y1 = 1.0;
    var row_id: u32 = 0u;
    if (rows <= 2u) {
        if (uv.y < r1 + 0.16) { y0 = 0.0; y1 = r1 + 0.16; row_id = 0u; }
        else { y0 = r1 + 0.16; y1 = 1.0; row_id = 1u; }
    } else if (rows == 3u) {
        if (uv.y < r1) { y0 = 0.0; y1 = r1; row_id = 0u; }
        else if (uv.y < r2) { y0 = r1; y1 = r2; row_id = 1u; }
        else { y0 = r2; y1 = 1.0; row_id = 2u; }
    } else {
        if (uv.y < r1) { y0 = 0.0; y1 = r1; row_id = 0u; }
        else if (uv.y < r2) { y0 = r1; y1 = r2; row_id = 1u; }
        else if (uv.y < r3) { y0 = r2; y1 = r3; row_id = 2u; }
        else { y0 = r3; y1 = 1.0; row_id = 3u; }
    }

    let rid = col_id * 8u + row_id + 1u;
    let sz_r = max(vec2<f32>(x1 - x0, y1 - y0), vec2<f32>(0.001, 0.001));
    let ruv = clamp((uv - vec2<f32>(x0, y0)) / sz_r, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    return QuiltPatch(rid, ruv, sz_r);
}

// 3. Swiss Editorial Dossier / Ledger Grid (Study 105: Redacted Ledger)
fn ledger_grid(uv: vec2<f32>, base_seed: u32, detail: f32) -> QuiltPatch {
    let top_h = 0.12 + hash_u32(base_seed + 53u) * 0.08;
    let bot_y = 0.84 - hash_u32(base_seed + 71u) * 0.07;

    // Header ribbon (split in 2)
    if (uv.y < top_h) {
        let hx = 0.28 + hash_u32(base_seed + 97u) * 0.44;
        let left_h = uv.x < hx;
        let x0 = select(hx, 0.0, left_h);
        let x1 = select(1.0, hx, left_h);
        let sz_r = vec2<f32>(max(x1 - x0, 0.001), top_h);
        return QuiltPatch(select(2u, 1u, left_h), (uv - vec2<f32>(x0, 0.0)) / sz_r, sz_r);
    }
    // Footer ticker ribbon (split in 3)
    if (uv.y >= bot_y) {
        let fx1 = 0.30 + hash_u32(base_seed + 113u) * 0.15;
        let fx2 = 0.68 + hash_u32(base_seed + 131u) * 0.14;
        var x0 = 0.0; var x1 = fx1; var rid: u32 = 3u;
        if (uv.x >= fx2) { x0 = fx2; x1 = 1.0; rid = 5u; }
        else if (uv.x >= fx1) { x0 = fx1; x1 = fx2; rid = 4u; }
        let sz_r = vec2<f32>(max(x1 - x0, 0.001), max(1.0 - bot_y, 0.001));
        return QuiltPatch(rid, (uv - vec2<f32>(x0, bot_y)) / sz_r, sz_r);
    }
    // Body area: BSP inside the editorial frame
    let body_uv = vec2<f32>(uv.x, (uv.y - top_h) / max(bot_y - top_h, 0.001));
    let qp = bsp_quilt(body_uv, base_seed + 401u, 3 + i32(floor(detail * 1.5)), 0.18);
    return QuiltPatch(qp.rid + 10u, qp.ruv, vec2<f32>(qp.size.x, qp.size.y * (bot_y - top_h)));
}

// 4. Nested Coffered Vault Grid (Study 106: Coffered Vault)
fn coffered_vault_grid(uv: vec2<f32>, base_seed: u32, detail: f32) -> QuiltPatch {
    let m_l = 0.14 + hash_u32(base_seed + 17u) * 0.10;
    let m_r = 0.86 - hash_u32(base_seed + 29u) * 0.10;
    let m_t = 0.15 + hash_u32(base_seed + 43u) * 0.09;
    let m_b = 0.85 - hash_u32(base_seed + 61u) * 0.09;

    // 4 outer architectural perimeter bays
    if (uv.y < m_t) {
        let cut = 0.35 + hash_u32(base_seed + 101u) * 0.35;
        let is_l = uv.x < cut;
        let x0 = select(cut, 0.0, is_l);
        let x1 = select(1.0, cut, is_l);
        let sz_r = vec2<f32>(max(x1 - x0, 0.001), m_t);
        return QuiltPatch(select(2u, 1u, is_l), (uv - vec2<f32>(x0, 0.0)) / sz_r, sz_r);
    }
    if (uv.y >= m_b) {
        let cut = 0.30 + hash_u32(base_seed + 107u) * 0.40;
        let is_l = uv.x < cut;
        let x0 = select(cut, 0.0, is_l);
        let x1 = select(1.0, cut, is_l);
        let sz_r = vec2<f32>(max(x1 - x0, 0.001), max(1.0 - m_b, 0.001));
        return QuiltPatch(select(4u, 3u, is_l), (uv - vec2<f32>(x0, m_b)) / sz_r, sz_r);
    }
    if (uv.x < m_l) {
        let cut = mix(m_t, m_b, 0.42 + hash_u32(base_seed + 127u) * 0.24);
        let is_t = uv.y < cut;
        let y0 = select(cut, m_t, is_t);
        let y1 = select(m_b, cut, is_t);
        let sz_r = vec2<f32>(m_l, max(y1 - y0, 0.001));
        return QuiltPatch(select(6u, 5u, is_t), (uv - vec2<f32>(0.0, y0)) / sz_r, sz_r);
    }
    if (uv.x >= m_r) {
        let cut = mix(m_t, m_b, 0.34 + hash_u32(base_seed + 139u) * 0.30);
        let is_t = uv.y < cut;
        let y0 = select(cut, m_t, is_t);
        let y1 = select(m_b, cut, is_t);
        let sz_r = vec2<f32>(max(1.0 - m_r, 0.001), max(y1 - y0, 0.001));
        return QuiltPatch(select(8u, 7u, is_t), (uv - vec2<f32>(m_r, y0)) / sz_r, sz_r);
    }
    // Inner recessed vault: nested asymmetric coffers
    let inner_sz = vec2<f32>(max(m_r - m_l, 0.001), max(m_b - m_t, 0.001));
    let inner_uv = (uv - vec2<f32>(m_l, m_t)) / inner_sz;
    let qp = bsp_quilt(inner_uv, base_seed + 773u, 3 + i32(floor(detail * 1.5)), 0.25);
    return QuiltPatch(qp.rid + 20u, qp.ruv, qp.size * inner_sz);
}

// 5. Mainframe Rack & Bus Corridor Grid (Study 107: Mainframe Bus)
fn rack_bus_grid(uv: vec2<f32>, base_seed: u32, detail: f32) -> QuiltPatch {
    let bus_y0 = 0.40 + hash_u32(base_seed + 19u) * 0.10;
    let bus_y1 = bus_y0 + 0.14 + hash_u32(base_seed + 31u) * 0.07;

    // Central horizontal backplane bus split into 2–3 long ribbons
    if (uv.y >= bus_y0 && uv.y < bus_y1) {
        let bx1 = 0.32 + hash_u32(base_seed + 59u) * 0.16;
        let bx2 = 0.66 + hash_u32(base_seed + 79u) * 0.16;
        var x0 = 0.0; var x1 = bx1; var rid: u32 = 1u;
        if (uv.x >= bx2) { x0 = bx2; x1 = 1.0; rid = 3u; }
        else if (uv.x >= bx1) { x0 = bx1; x1 = bx2; rid = 2u; }
        let sz_r = vec2<f32>(max(x1 - x0, 0.001), max(bus_y1 - bus_y0, 0.001));
        return QuiltPatch(rid, (uv - vec2<f32>(x0, bus_y0)) / sz_r, sz_r);
    }

    // Upper & lower tall vertical blade-rack slots (5–7 unequal columns)
    let is_top = uv.y < bus_y0;
    let y0 = select(bus_y1, 0.0, is_top);
    let y1 = select(1.0, bus_y0, is_top);
    let n_slots = 5.0 + floor(detail * 2.0);
    let slot = floor(uv.x * n_slots);
    let sx0 = slot / n_slots;
    let sx1 = (slot + 1.0) / n_slots;
    let rid = select(40u, 20u, is_top) + u32(slot);
    let sz_r = vec2<f32>(max(sx1 - sx0, 0.001), max(y1 - y0, 0.001));
    return QuiltPatch(rid, (uv - vec2<f32>(sx0, y0)) / sz_r, sz_r);
}

// 6. Cantilever Stepped L-Bay Grid (Study 108: Cantilever Loom)
fn cantilever_grid(uv: vec2<f32>, base_seed: u32, detail: f32) -> QuiltPatch {
    // 4-quadrant offset asymmetric cross where each quadrant subdivides differently
    let cx = 0.36 + hash_u32(base_seed + 83u) * 0.28;
    let cy = 0.36 + hash_u32(base_seed + 97u) * 0.28;
    let qx = select(1u, 0u, uv.x < cx);
    let qy = select(1u, 0u, uv.y < cy);
    let qid = qy * 2u + qx;
    let x0 = select(cx, 0.0, qx == 0u);
    let x1 = select(1.0, cx, qx == 0u);
    let y0 = select(cy, 0.0, qy == 0u);
    let y1 = select(1.0, cy, qy == 0u);
    let qsz = vec2<f32>(max(x1 - x0, 0.001), max(y1 - y0, 0.001));
    let quv = (uv - vec2<f32>(x0, y0)) / qsz;
    let bias = select(0.15, 0.78, (qid == 0u) || (qid == 3u));
    let sub = bsp_quilt(quv, base_seed + qid * 613u + 17u, 2 + i32(floor(detail * 1.5)), bias);
    return QuiltPatch(qid * 32u + sub.rid + 1u, sub.ruv, sub.size * qsz);
}

// =============================================================================
// SELECTIVE PER-PATCH EVOLUTION & LIVE CULLING BITMASK
// =============================================================================

// At each Beat-1 section change, ONLY ~34% of patches mutate their submodule & palette shift;
// ~66% keep running & accumulating seamlessly across multiple song sections!
fn patch_evolution(rid: u32, base_seed: u32, sec: u32) -> vec2<u32> {
    var epoch: u32 = 0u;
    var changed_now: u32 = 0u;
    let max_s = min(sec, 64u);
    for (var s: u32 = 1u; s <= max_s; s = s + 1u) {
        let roll = hash_u32(rid * 2654435761u + base_seed + s * 7919u);
        if (roll < 0.34) {
            epoch = epoch + 1u;
            if (s == max_s) {
                changed_now = 1u;
            }
        }
    }
    return vec2<u32>(epoch, changed_now);
}

// Enforces the user's live 24-bit Culling Bitmask (`u.algo_mask`):
// If `desired` (0..23) is enabled, returns it; otherwise deterministically picks
// the next enabled submodule so culled patterns vanish immediately with zero glitches.
fn resolve_allowed_algo(desired: u32, rid: u32, base_seed: u32, epoch: u32) -> u32 {
    let mask = select(0x00FFFFFFu, u.algo_mask, u.algo_mask != 0u);
    if ((mask & (1u << desired)) != 0u) {
        return desired;
    }
    let start = (desired + (rid + epoch + (base_seed & 15u)) % 23u + 1u) % 24u;
    for (var k: u32 = 0u; k < 24u; k = k + 1u) {
        let cand = (start + k) % 24u;
        if ((mask & (1u << cand)) != 0u) {
            return cand;
        }
    }
    return 0u;
}

// Classic 9-submodule picker (M01–M09) used by Studies 100, 101, 103
fn pick_classic_algo(qp: QuiltPatch, base_seed: u32, epoch: u32, tens: f32, dense_mode: bool) -> u32 {
    let area = qp.size.x * qp.size.y;
    let tall = qp.size.y > qp.size.x * 1.15;
    let wide = qp.size.x > qp.size.y * 1.65;
    let h = hash_u32(qp.rid * 1597u + base_seed + epoch * 3571u);

    var desired: u32 = 0u;
    if (area > 0.18 && !dense_mode) {
        if (h < 0.36) { desired = 0u; }
        else if (h < 0.68) { desired = 1u; }
        else if (h < 0.88) { desired = 3u; }
        else { desired = 2u; }
    } else if (tall) {
        if (h < 0.42) { desired = 6u; }
        else if (h < 0.72) { desired = 3u; }
        else { desired = 8u; }
    } else if (wide) {
        if (h < 0.30) { desired = 2u; }
        else if (h < 0.56) { desired = 1u; }
        else if (h < 0.80) { desired = 4u; }
        else { desired = 5u; }
    } else {
        // Medium/small patches: steady mix (no `tens > 0.60` threshold flipping!)
        if (h < 0.20) { desired = 0u; }
        else if (h < 0.38) { desired = 4u; }
        else if (h < 0.56) { desired = 5u; }
        else if (h < 0.76) { desired = 7u; }
        else if (h < 0.90) { desired = 6u; }
        else { desired = 8u; }
    }
    return resolve_allowed_algo(desired, qp.rid, base_seed, epoch);
}

// Picks from a curated 6-module pool (no recycling across the 6 new Brutalist quilts!)
fn pick_pool6(qp: QuiltPatch, base_seed: u32, epoch: u32, p0: u32, p1: u32, p2: u32, p3: u32, p4: u32, p5: u32) -> u32 {
    let h = hash_u32(qp.rid * 1597u + base_seed + epoch * 3571u);
    let area = qp.size.x * qp.size.y;
    var desired: u32 = p0;
    // Large bays lean toward the calmest two modules (p0, p1) for crisp breathing space
    if (area > 0.16) {
        if (h < 0.38) { desired = p0; }
        else if (h < 0.72) { desired = p1; }
        else if (h < 0.88) { desired = p2; }
        else { desired = p3; }
    } else {
        let idx = u32(floor(h * 6.0));
        if (idx == 0u) { desired = p0; }
        else if (idx == 1u) { desired = p1; }
        else if (idx == 2u) { desired = p2; }
        else if (idx == 3u) { desired = p3; }
        else if (idx == 4u) { desired = p4; }
        else { desired = p5; }
    }
    return resolve_allowed_algo(desired, qp.rid, base_seed, epoch);
}

// =============================================================================
// 24 DISTINCT FLAT-GRID SUBMODULES (M01–M24)
// Zero strobing, zero `t * tens` phase jitter, pure crisp pixel-grid craft!
// =============================================================================

fn run_quilt_algo(
    algo: u32,
    p: vec2<i32>,
    sz: vec2<i32>,
    qp: QuiltPatch,
    c: vec4<f32>,
    sec_seed: u32,
    t: f32,
    age: f32,
    tens: f32,
    trans: f32,
) -> vec4<f32> {
    let ruv = qp.ruv;
    let rseed = sec_seed + qp.rid * 4999u;
    let rf = f32(rseed % 997u) * 0.137;
    let bp = u.beat_pos;
    let half_bar_u = u32(floor(bp * 0.5));
    let bar_f = floor(bp * 0.25);
    let two_bar_f = floor(bp * 0.125);
    let two_bar_u = u32(two_bar_f);

    // -------------------------------------------------------------------------
    // M01 (0): Ink Void Sparks — Solid ink/paper void with tempo-locked 2-px sparks
    // -------------------------------------------------------------------------
    if (algo == 0u) {
        let dark = (qp.rid & 1u) == 0u;
        let bg = select(0.96, 0.02, dark);
        let fg = select(0.02, 0.96, dark);
        let slow_x = i32(floor(bp * 2.0)) * select(-1, 1, (qp.rid & 2u) == 0u);
        let cell_p = vec2<i32>((p.x + slow_x) / 3, p.y);
        let is_spark = hash2i(cell_p, rseed + 17u) > 0.993;
        let sig = select(bg, fg, is_spark);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M02 (1): Halftone Plate — Rock-still quantized flat tone plate
    // -------------------------------------------------------------------------
    if (algo == 1u) {
        let step_t = floor(age * 2.0);
        let pick = fract(rf + step_t * 0.25);
        var tone = 0.50;
        if (pick < 0.22) { tone = 0.03; }
        else if (pick < 0.52) { tone = 0.50; }
        else if (pick < 0.82) { tone = 0.75; }
        else { tone = 0.96; }
        let sig = select(tone, mix(c.r, tone, 0.25), trans > 0.2);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M03 (2): Eroded Horizon — Organic ridge silhouette; rim ticks on half-bars
    // -------------------------------------------------------------------------
    if (algo == 2u) {
        let ridge = 0.44 + 0.20 * noise2(vec2<f32>(ruv.x * 3.0 + rf, rf * 0.7))
                  + 0.08 * sin(ruv.x * 5.2 + rf + age * 0.8);
        let dist_rim = abs(ruv.y - ridge);
        let speck = hash2i(p, rseed + half_bar_u);
        let erode = noise2(ruv * vec2<f32>(18.0, 9.0) + vec2<f32>(rf, 0.0));
        let sky = select(0.03, 0.97, erode > 0.22);
        var sig = select(0.03, sky, ruv.y < ridge);
        if (dist_rim < 0.035 && speck > 0.86) { sig = 1.0 - sig; }
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M04 (3): Dither Curtain — Quiet slab swept by one slow-gliding dither band
    // -------------------------------------------------------------------------
    if (algo == 3u) {
        let dark = (qp.rid & 2u) == 0u;
        let bg = select(0.75, 0.03, dark);
        let curtain_pos = fract(rf + age * 0.65 * select(-1.0, 1.0, (qp.rid & 1u) == 0u));
        let horiz_curtain = (qp.rid & 4u) != 0u;
        let coord = select(ruv.x, ruv.y, horiz_curtain);
        let d = abs(coord - curtain_pos);
        let w = 0.07 + tens * 0.06;
        let ramp = clamp(1.0 - d / w, 0.0, 1.0);
        let sig = clamp(mix(bg, select(0.03, 0.52, dark), ramp), 0.0, 1.0);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M05 (4): Crawling Clusters — 3-6 tiny crisp pixel blocks with 1-px trails
    // -------------------------------------------------------------------------
    if (algo == 4u) {
        let dark = (qp.rid & 1u) == 0u;
        let bg = select(0.95, 0.03, dark);
        let fg = select(0.03, 0.95, dark);
        var hit = false;
        let n_clusters = 3 + i32(floor(tens * 4.0));
        for (var k: i32 = 0; k < 7; k = k + 1) {
            if (k >= n_clusters) { break; }
            let kh = hash_u32(rseed + u32(k) * 733u);
            let kv = hash_u32(rseed + u32(k) * 1999u);
            let cx = fract(kh + bp * (0.014 + kv * 0.018) * select(-1.0, 1.0, (k & 1) == 0));
            let cy = fract(kv + bar_f * 0.13);
            let dx = abs(ruv.x - cx) * qp.size.x;
            let dy = abs(ruv.y - cy) * qp.size.y;
            if (dx < 0.016 && dy < 0.008) { hit = true; }
        }
        let sig = select(mix(c.r, bg, 0.12), fg, hit);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M06 (5): Glitch Notch — Holds 2 full bars, steps strictly on 2-bar downbeats
    // -------------------------------------------------------------------------
    if (algo == 5u) {
        let step_row = floor(ruv.y * (12.0 + u.detail * 12.0));
        let sh = hash_f2(vec2<f32>(step_row, rf + two_bar_f * 0.19));
        let block = fract(ruv.x * (2.0 + floor(sh * 4.0)) + sh * 2.0);
        let sig = select(0.03, 0.96, block > 0.50);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M07 (6): Sawtooth Chute — Tempo-locked vertical zigzag / sawtooth moire ribbon
    // -------------------------------------------------------------------------
    if (algo == 6u) {
        let teeth = 2.0 + f32(qp.rid % 3u) + floor(u.detail * 2.0);
        let saw = tri_wave(ruv.x * teeth + bp * 0.035 * select(-1.0, 1.0, (qp.rid & 1u) == 0u));
        let wave = fract(ruv.y * 2.6 + saw * 0.52 - bp * 0.03);
        let sig = smoothstep(0.22, 0.78, wave);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M08 (7): LCD Pixel Sort — Deliberate 10 Hz odd-even compare-exchange (sealed walls)
    // -------------------------------------------------------------------------
    if (algo == 7u) {
        if (trans > 0.88) {
            let m = seed_pixel_matter(p, ruv, rseed, qp.rid);
            return vec4<f32>(m, 0.0, m, 1.0);
        }
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let horiz = (qp.rid & 1u) == 0u;
        let axis = select(vec2<i32>(0, 1), vec2<i32>(1, 0), horiz);
        let coord = select(p.y, p.x, horiz);
        let tick = i32(u.frame / 6u);
        let parity = (coord + tick) & 1;
        let dir = 1 - parity * 2;
        let off = axis * dir;
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        let ascend = (qp.rid & 2u) == 0u;
        let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M09 (8): Rule 110 Loom — Slow-clocked 1D cellular automaton (10 rows/s)
    // -------------------------------------------------------------------------
    if (algo == 8u) {
        if ((u.frame % 6u) != 0u && trans < 0.3) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let ul = select(0u, 1u, load_wrap(p + vec2<i32>(-1, -1), sz).r > 0.5);
        let uc = select(0u, 1u, load_wrap(p + vec2<i32>( 0, -1), sz).r > 0.5);
        let ur = select(0u, 1u, load_wrap(p + vec2<i32>( 1, -1), sz).r > 0.5);
        let rule_bits = select(110u, 90u, (qp.rid & 1u) == 0u);
        let pat = (ul << 2u) | (uc << 1u) | ur;
        var sig = f32((rule_bits >> pat) & 1u);
        if (ruv.y < 0.035) {
            sig = select(0.0, 1.0, hash2i(p, (u.frame / 6u) + rseed) > 0.72);
        }
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // =========================================================================
    // STATEFUL PIXEL-SORTING & PIXEL-TRANSPORT SUBMODULES (M10–M24, algo 9..23)
    // Sealed patch walls (`patch_neighbor_ok`) + calm 8–10 Hz transport clocks
    // + solid multi-pixel block seeding = zero 15–30 Hz pixel-crossing strobe!
    // =========================================================================

    if (trans > 0.88) {
        let m = seed_pixel_matter(p, ruv, rseed, qp.rid);
        return vec4<f32>(m, 0.0, m, 1.0);
    }

    // Continuous 4-Bar Tempo-Locked Pixel Accumulation:
    // Prevents stateful sorters from sorting to equilibrium and freezing dead after 12s!
    // On Beat 1 of every 4th bar, stamps fresh broken-LCD pixel matter into ONE rotating
    // ~22% sub-region of the patch while preserving the other ~78% of accumulated strata.
    let bar_i = u32(floor(bp * 0.25));
    if ((bar_i % 4u) == 0u && fract(bp * 0.25) < 0.025 && bp > 3.5) {
        let phrase = bar_i / 4u;
        let bx = hash_u32(rseed + phrase * 313u) * 0.65;
        let by = hash_u32(rseed + phrase * 733u) * 0.65;
        if (ruv.x >= bx && ruv.x <= bx + 0.35 && ruv.y >= by && ruv.y <= by + 0.35) {
            let m = seed_pixel_matter(p, ruv, rseed + phrase * 1999u, qp.rid + phrase);
            return vec4<f32>(m, 0.0, m, 1.0);
        }
    }

    // -------------------------------------------------------------------------
    // M10 (9): Span-Gated H-Sort — Horizontal odd-even pixel sort bounded by bright dams
    // -------------------------------------------------------------------------
    if (algo == 9u) {
        if ((u.frame % 6u) != 0u || c.r > 0.84) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let tick = i32(u.frame / 6u);
        let parity = (p.x + tick) & 1;
        let off = vec2<i32>(1 - parity * 2, 0);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        if (nb > 0.84) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let ascend = (qp.rid & 1u) == 0u;
        let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M11 (10): Gravity Pixel Drip — Sparse pixels detach & fall 1 px/tick into piles
    // -------------------------------------------------------------------------
    if (algo == 10u) {
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let has_up = patch_neighbor_ok(qp, vec2<i32>(0, -1), sz);
        let has_dn = patch_neighbor_ok(qp, vec2<i32>(0,  1), sz);
        let up = select(0.03, load_wrap(p + vec2<i32>(0, -1), sz).r, has_up);
        let dn = select(0.96, load_wrap(p + vec2<i32>(0,  1), sz).r, has_dn);
        let is_solid = c.r > 0.35;
        let up_solid = up > 0.35;
        let dn_solid = dn > 0.35;
        var sig = c.r;
        if (!is_solid && up_solid && has_up) {
            sig = up;
        } else if (is_solid && !dn_solid && has_dn) {
            sig = dn;
        }
        if (ruv.y < 0.015 && hash2i(p / 2, (u.frame / 6u) + rseed) > 0.988) {
            sig = select(0.55, 0.96, hash2i(p / 2, rseed + 7u) > 0.45);
        }
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M12 (11): Row-Slip Shear — Calm hold, then slides 4-px horizontal pixel strips
    // -------------------------------------------------------------------------
    if (algo == 11u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let strip = p.y / 4;
        let sh = hash2i(vec2<i32>(strip, 0), rseed + two_bar_u);
        if (sh > 0.80) {
            let dir = select(-1, 1, hash2i(vec2<i32>(strip, 1), rseed) > 0.5);
            let off = vec2<i32>(dir, 0);
            if (!patch_neighbor_ok(qp, off, sz)) {
                return vec4<f32>(c.r, 0.0, c.r, 1.0);
            }
            let nb = load_wrap(p + off, sz).r;
            return vec4<f32>(nb, 0.0, nb, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M13 (12): Column-Drop Sort — Vertical odd-even sort down unequal columns
    // -------------------------------------------------------------------------
    if (algo == 12u) {
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let col_band = p.x / 8;
        let col_h = hash2i(vec2<i32>(col_band, 3), rseed);
        if (col_h < 0.40) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let tick = i32(u.frame / 6u);
        let parity = (p.y + tick) & 1;
        let off = vec2<i32>(0, 1 - parity * 2);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        let ascend = col_h > 0.70;
        let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M14 (13): Diagonal Fault Sort — 45-deg compare-exchange pushing sheared wedges
    // -------------------------------------------------------------------------
    if (algo == 13u) {
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let slope = select(-1, 1, (qp.rid & 1u) == 0u);
        let tick = i32(u.frame / 6u);
        let parity = (p.x + tick) & 1;
        let step_d = 1 - parity * 2;
        let off = vec2<i32>(step_d, step_d * slope);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        let ascend = (qp.rid & 2u) == 0u;
        let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M15 (14): Pixel Smear Extrude — Sparse rows pull crisp 1-px broken-LCD streaks
    // -------------------------------------------------------------------------
    if (algo == 14u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let row_h = hash2i(vec2<i32>(0, p.y / 2), rseed + two_bar_u);
        if (row_h > 0.82) {
            let dir = select(-1, 1, ((p.y / 2) & 1) == 0);
            let off = vec2<i32>(dir, 0);
            if (!patch_neighbor_ok(qp, off, sz)) {
                return vec4<f32>(c.r, 0.0, c.r, 1.0);
            }
            let nb = load_wrap(p + off, sz).r;
            let sig = select(c.r, nb, abs(nb - c.r) > 0.15);
            return vec4<f32>(sig, 0.0, sig, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M16 (15): Block-Chunk Drift — Moves intact 8-px tall pixel lanes across the grid
    // -------------------------------------------------------------------------
    if (algo == 15u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let lane = p.y / 8;
        let lh = hash2i(vec2<i32>(lane, 11), rseed + two_bar_u);
        if (lh > 0.65) {
            let dir = select(-1, 1, (lane & 1) == 0);
            let off = vec2<i32>(dir, 0);
            if (!patch_neighbor_ok(qp, off, sz)) {
                return vec4<f32>(c.r, 0.0, c.r, 1.0);
            }
            let nb = load_wrap(p + off, sz).r;
            return vec4<f32>(nb, 0.0, nb, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M17 (16): Rim Pixel Erosion — Rock-still masses; ONLY 1-px boundary pixels erode
    // -------------------------------------------------------------------------
    if (algo == 16u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let l = select(c.r, load_wrap(p + vec2<i32>(-1,  0), sz).r, patch_neighbor_ok(qp, vec2<i32>(-1, 0), sz));
        let r = select(c.r, load_wrap(p + vec2<i32>( 1,  0), sz).r, patch_neighbor_ok(qp, vec2<i32>( 1, 0), sz));
        let u_nb = select(c.r, load_wrap(p + vec2<i32>(0, -1), sz).r, patch_neighbor_ok(qp, vec2<i32>(0, -1), sz));
        let d_nb = select(c.r, load_wrap(p + vec2<i32>(0,  1), sz).r, patch_neighbor_ok(qp, vec2<i32>(0,  1), sz));
        let diff = abs(c.r - l) + abs(c.r - r) + abs(c.r - u_nb) + abs(c.r - d_nb);
        if (diff > 0.35 && hash2i(p, (u.frame / 8u) + rseed) > 0.88) {
            let pick = u32(hash2i(p, rseed + u.frame) * 4.0);
            var nb = l;
            if (pick == 1u) { nb = r; }
            else if (pick == 2u) { nb = u_nb; }
            else if (pick == 3u) { nb = d_nb; }
            return vec4<f32>(nb, 0.0, nb, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M18 (17): Band-Split Sort — 25% of horizontal LCD bands sort while 75% hold
    // -------------------------------------------------------------------------
    if (algo == 17u) {
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let band = p.y / 8;
        let bh = hash2i(vec2<i32>(band, 5), rseed + two_bar_u);
        if (bh > 0.72) {
            let tick = i32(u.frame / 6u);
            let parity = (p.x + tick) & 1;
            let off = vec2<i32>(1 - parity * 2, 0);
            if (!patch_neighbor_ok(qp, off, sz)) {
                return vec4<f32>(c.r, 0.0, c.r, 1.0);
            }
            let nb = load_wrap(p + off, sz).r;
            let ascend = (band & 1) == 0;
            let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
            return vec4<f32>(sig, 0.0, sig, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M19 (18): Comb-Gap Sort — 4-px comb-gap compare-exchange (calm 7.5 Hz)
    // -------------------------------------------------------------------------
    if (algo == 18u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let gap = 4;
        let block = (p.x / gap) & 1;
        let phase = i32((u.frame / 8u) & 1u);
        let dir = select(-gap, gap, (block ^ phase) == 0);
        let off = vec2<i32>(dir, 0);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        let ascend = (qp.rid & 1u) == 0u;
        let want_max = select(dir < 0, dir > 0, ascend);
        let sig = select(min(c.r, nb), max(c.r, nb), want_max);
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M20 (19): Pixel Wind Scatter — Sparse edge pixels break off & drift gently
    // -------------------------------------------------------------------------
    if (algo == 19u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let wind = select(-1, 1, (qp.rid & 1u) == 0u);
        let has_up = patch_neighbor_ok(qp, vec2<i32>(-wind, 0), sz);
        let has_dn = patch_neighbor_ok(qp, vec2<i32>( wind, 0), sz);
        let upwind = select(0.03, load_wrap(p - vec2<i32>(wind, 0), sz).r, has_up);
        let downwind = select(0.96, load_wrap(p + vec2<i32>(wind, 0), sz).r, has_dn);
        let up_is_px = upwind > 0.40;
        let me_is_px = c.r > 0.40;
        let dn_is_px = downwind > 0.40;
        let tick = u.frame / 8u;
        var sig = c.r;
        if (me_is_px && !dn_is_px && has_dn && hash2i(p, tick + rseed) > 0.80) {
            sig = downwind;
        } else if (!me_is_px && up_is_px && has_up && hash2i(p - vec2<i32>(wind, 0), tick + rseed) > 0.80) {
            sig = upwind;
        }
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M21 (20): Vertical Tear-Melt — Select pixel columns slowly stretch downward
    // -------------------------------------------------------------------------
    if (algo == 20u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let col_h = hash2i(vec2<i32>(p.x / 3, 19), rseed + two_bar_u);
        if (col_h > 0.78 && patch_neighbor_ok(qp, vec2<i32>(0, -1), sz)) {
            let above = load_wrap(p + vec2<i32>(0, -1), sz).r;
            return vec4<f32>(above, 0.0, above, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M22 (21): Bi-Axis Cross-Sort — Alternates H-sort & V-sort smoothly (10 Hz)
    // -------------------------------------------------------------------------
    if (algo == 21u) {
        if ((u.frame % 6u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let tick = i32(u.frame / 6u);
        let horiz = (two_bar_u & 1u) == 0u;
        let axis = select(vec2<i32>(0, 1), vec2<i32>(1, 0), horiz);
        let coord = select(p.y, p.x, horiz);
        let parity = (coord + tick) & 1;
        let off = axis * (1 - parity * 2);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let nb = load_wrap(p + off, sz).r;
        let ascend = (qp.rid & 1u) == 0u;
        let sig = select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
        return vec4<f32>(sig, 0.0, sig, 1.0);
    }

    // -------------------------------------------------------------------------
    // M23 (22): Cluster Diffusion — Calm 7.5 Hz mass-conserving adjacent swaps
    // -------------------------------------------------------------------------
    if (algo == 22u) {
        if ((u.frame % 8u) != 0u) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let tick = u.frame / 8u;
        let horiz = (tick & 1u) == 0u;
        let axis = select(vec2<i32>(0, 1), vec2<i32>(1, 0), horiz);
        let coord = select(p.y, p.x, horiz);
        let parity = (coord + i32(tick >> 1u)) & 1;
        let off = axis * (1 - parity * 2);
        if (!patch_neighbor_ok(qp, off, sz)) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        let pair_id = select(p + off, p, parity == 0);
        if (hash2i(pair_id, tick + rseed) > 0.88) {
            let nb = load_wrap(p + off, sz).r;
            return vec4<f32>(nb, 0.0, nb, 1.0);
        }
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    // -------------------------------------------------------------------------
    // M24 (23): Threshold Dam Sort — Locks ink/paper extremes; sorts only midtones
    // -------------------------------------------------------------------------
    if ((u.frame % 6u) != 0u || c.r < 0.14 || c.r > 0.86) {
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }
    let tick = i32(u.frame / 6u);
    let parity = (p.x + tick) & 1;
    let off = vec2<i32>(1 - parity * 2, 0);
    if (!patch_neighbor_ok(qp, off, sz)) {
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }
    let nb = load_wrap(p + off, sz).r;
    if (nb < 0.14 || nb > 0.86) {
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }
    let sig = select(min(c.r, nb), max(c.r, nb), parity == 1);
    return vec4<f32>(sig, 0.0, sig, 1.0);
}

// Checks whether a neighbor offset stays strictly inside the current patch's walls.
// Prevents opposing pixel-sorters in neighboring grid sections from fighting & strobing!
fn patch_neighbor_ok(qp: QuiltPatch, offset: vec2<i32>, sz: vec2<i32>) -> bool {
    let step_uv = vec2<f32>(f32(offset.x) / max(1.0, f32(sz.x)), f32(offset.y) / max(1.0, f32(sz.y)));
    let nb_ruv = qp.ruv + step_uv / max(qp.size, vec2<f32>(0.001, 0.001));
    return nb_ruv.x > 0.002 && nb_ruv.x < 0.998 && nb_ruv.y > 0.002 && nb_ruv.y < 0.998;
}

// Generates solid, non-repeating broken-LCD pixel clusters & fractured slabs with
// alternating adjacent-bay tonal polarity (`rid & 1u`) so seams read like crisp Swiss collage cuts.
fn seed_pixel_matter(p: vec2<i32>, uv: vec2<f32>, seed_in: u32, rid: u32) -> f32 {
    let rf = f32(seed_in % 997u) * 0.137;
    let row_blk = floor(uv.y * 22.0);
    let span = 1.2 + hash_f2(vec2<f32>(row_blk, rf)) * 4.4;
    let off = hash_f2(vec2<f32>(row_blk + 31.0, rf));
    let bar_h = hash_f2(vec2<f32>(floor(uv.x * span + off), row_blk + rf));
    let cont = noise2(uv * vec2<f32>(3.0, 2.4) + vec2<f32>(rf, rf * 0.7));
    // Solid 4x4 pixel clusters (no alternating 1-px noise that strobes during motion!)
    let cluster = hash2i(p / 4, seed_in + 17u);
    let light_ground = (rid & 1u) == 1u;
    var v = select(0.03, 0.72, light_ground);
    if (cont > 0.56) {
        if (bar_h > 0.64) { v = select(0.96, 0.04, light_ground); }
        else if (bar_h > 0.34) { v = 0.50; }
        else { v = select(0.26, 0.94, light_ground); }
    } else if (cont > 0.44 && cluster > 0.58) {
        v = select(select(0.50, 0.94, cluster > 0.80), select(0.24, 0.04, cluster > 0.80), light_ground);
    } else if (cluster > 0.965) {
        v = select(0.94, 0.04, light_ground);
    }
    return v;
}

// Instrument-Specific Pixel Physics (`0=Kick, 1=Snare, 2=Vocal, 3=Hi-Hat, 4=Bass`):
// Beyond simple on/off gating — each instrument leaves its own distinct physical signature
// on the pixels while holding rock-still on rests (zero strobe/flicker!).
fn run_stem_gated_algo(
    stem_id: u32,
    algo: u32,
    p: vec2<i32>,
    sz: vec2<i32>,
    qp: QuiltPatch,
    c: vec4<f32>,
    sec_seed: u32,
    t: f32,
    age: f32,
    tens: f32,
    trans: f32,
) -> vec4<f32> {
    if (trans > 0.88) {
        let m = seed_pixel_matter(p, qp.ruv, sec_seed + qp.rid * 4999u, qp.rid);
        return vec4<f32>(m, 0.0, m, 1.0);
    }
    var env = u.stems.x;
    var thresh = 0.24;
    if (stem_id == 1u) { env = u.stems.y; thresh = 0.22; }
    else if (stem_id == 2u) { env = u.stems.z; thresh = 0.20; }
    else if (stem_id == 3u) { env = u.stems.w; thresh = 0.20; }
    else if (stem_id == 4u) { env = u.bass;    thresh = 0.28; }

    // Hold rock-still when this bay's assigned instrument is quiet!
    if (env < thresh) {
        return vec4<f32>(c.r, 0.0, c.r, 1.0);
    }

    let beat_f = fract(u.beat_pos);
    let beat_u = u32(floor(u.beat_pos));

    // KICK (0): Horizontal slab-push shear wave sweeping cleanly across the bay over 1 beat!
    if (stem_id == 0u) {
        let in_wave = abs(qp.ruv.x - beat_f) < 0.16;
        if (in_wave && (u.frame % 6u) == 0u) {
            let dir = select(-1, 1, (qp.rid & 1u) == 0u);
            let off = vec2<i32>(dir, 0);
            if (patch_neighbor_ok(qp, off, sz)) {
                let nb = load_wrap(p + off, sz).r;
                return vec4<f32>(nb, 0.0, nb, 1.0);
            }
        }
        // Strong kick on Beat 1 feeds a crisp 4x4 ink/highlight slab on the leading edge
        if (env > 0.65 && beat_f < 0.08 && qp.ruv.x < 0.05) {
            let ch = hash2i(p / 4, beat_u + sec_seed + qp.rid * 97u);
            if (ch > 0.68) {
                let v = select(0.50, 0.96, ch > 0.84);
                return vec4<f32>(v, 0.0, v, 1.0);
            }
        }
        return run_quilt_algo(algo, p, sz, qp, c, sec_seed, t, age, tens, trans);
    }

    // SNARE (1): Carves ONE crisp 3-px horizontal fracture line of fresh pixels on snare hits
    // for the Diagonal/Band-Split sorter to chew through over the next 2 beats!
    if (stem_id == 1u) {
        if (env > 0.48 && fract(u.beat_pos * 2.0) < 0.10) {
            let cut_y = fract(hash_u32(beat_u * 733u + sec_seed + qp.rid * 31u));
            if (abs(qp.ruv.y - cut_y) < 0.025) {
                let ch = hash2i(p / 4, beat_u + sec_seed);
                let v = select(0.04, 0.96, ch > 0.45);
                return vec4<f32>(v, 0.0, v, 1.0);
            }
        }
        return run_quilt_algo(algo, p, sz, qp, c, sec_seed, t, age, tens, trans);
    }

    // VOCAL / LEAD (2): Spectral centroid (`u.centroid`) steers WHICH vertical band sculpts/sorts
    // (high vocal notes sculpt upper strata; low vocal notes sculpt lower strata!).
    if (stem_id == 2u) {
        let focus_y = clamp(1.0 - u.centroid * 0.85, 0.12, 0.88);
        if (abs(qp.ruv.y - focus_y) > 0.28) {
            return vec4<f32>(c.r, 0.0, c.r, 1.0);
        }
        return run_quilt_algo(algo, p, sz, qp, c, sec_seed, t, age, tens, trans);
    }

    // HI-HAT (3): Detaches sparse 2x2 sparks along the top edge on hat hits to drip/drift!
    if (stem_id == 3u && env > 0.52 && fract(u.beat_pos * 2.0) < 0.10 && qp.ruv.y < 0.06) {
        let ch = hash2i(p / 2, u32(floor(u.beat_pos * 2.0)) + sec_seed + qp.rid * 53u);
        if (ch > 0.84) {
            return vec4<f32>(0.96, 0.0, 0.96, 1.0);
        }
    }

    return run_quilt_algo(algo, p, sz, qp, c, sec_seed, t, age, tens, trans);
}

// Selects a distinct printmaking dither/texture grammar (`2.0..=7.0`) per patch based on
// its geometry and epoch so neighboring bays contrast like Risograph/Swiss print plates!
fn pick_patch_dither_grammar(qp: QuiltPatch, epoch: u32) -> f32 {
    let tall = qp.size.y > qp.size.x * 1.25;
    let wide = qp.size.x > qp.size.y * 1.75;
    let area = qp.size.x * qp.size.y;
    let k = (qp.rid + epoch) % 4u;
    if (tall) {
        // Vertical Curtain Hatch (6) or Bayer 4x4 (2)
        return select(2.0, 6.0, (k & 1u) == 0u);
    }
    if (wide) {
        // 2x2 Checker Halftone (4) or Horizontal Print Hatch (5)
        return select(5.0, 4.0, (k & 1u) == 0u);
    }
    if (area > 0.18) {
        // Stark 1-Bit Threshold (3) or Bayer 4x4 (2) for calm negative-space anchors
        return select(2.0, 3.0, (k & 1u) == 0u);
    }
    if (k == 0u) { return 2.0; } // Bayer 4x4
    if (k == 1u) { return 3.0; } // 1-Bit Threshold
    if (k == 2u) { return 4.0; } // 2x2 Checker Halftone
    return 7.0;                  // IGN Print Stipple
}

// Macro Hero Bridge: unites the quilt with ONE iconic, calm silhouette spanning across
// neighboring bays (eroded top horizon, stepped brutalist cantilever notch, or vertical curtain).
fn apply_hero_bridge(sig_in: f32, uv: vec2<f32>, p: vec2<i32>, base_seed: u32, sec: u32) -> vec2<f32> {
    let mode = (base_seed + (sec / 2u)) % 3u;
    let rf = f32((base_seed + (sec / 2u) * 97u) % 997u) * 0.137;
    if (mode == 0u) {
        // Rock-steady Top Eroded Horizon Ridge spanning across upper 16% of canvas (zero rim flicker!)
        let ridge = 0.08 + 0.07 * noise2(vec2<f32>(uv.x * 3.2 + rf, rf * 0.5));
        if (uv.y < ridge) {
            let rim = abs(uv.y - ridge) < 0.012;
            let speck = hash2i(p / 2, base_seed + 19u);
            let sky = select(0.96, 0.03, rim && speck > 0.68);
            return vec2<f32>(sky, 3.0); // 1-bit crisp threshold sky
        }
    } else if (mode == 1u) {
        // Stepped Brutalist Cantilever Notch biting horizontally across center-right seam
        if (uv.y > 0.34 && uv.y < 0.44 && uv.x > 0.56) {
            let stair = floor((uv.y - 0.34) * 90.0);
            let cut_x = 0.56 + fract(sin(stair * 12.989 + rf) * 43758.5) * 0.14;
            if (uv.x > cut_x) {
                return vec2<f32>(0.03, 3.0); // Stark black cutout notch
            }
        }
    } else {
        // Calm vertical graduated dither curtain along left or right architectural margin
        let cur_x = 0.14 + 0.06 * sin(u.beat_pos * 0.04 + rf);
        let d = abs(uv.x - cur_x);
        if (d < 0.035 && uv.y > 0.45) {
            let ramp = clamp(1.0 - d / 0.035, 0.0, 1.0);
            return vec2<f32>(mix(sig_in, 0.52, ramp * 0.75), 6.0); // Vertical hatch curtain
        }
    }
    return vec2<f32>(sig_in, 0.0);
}

// Finalizes any Patchwork Quilt pixel with:
//   - R: discrete signal
//   - G: smooth pixel-motion freshness trail (ignites Surgical Accent in compositor!)
//   - B: per-patch flat-grid dither grammar (`2.0..=7.0`)
//   - A: smooth ping-pong adjacent palette shift (zero wrap-around flashes!)
fn finish_quilt_pixel(
    out_in: vec4<f32>,
    c: vec4<f32>,
    qp: QuiltPatch,
    uv: vec2<f32>,
    p: vec2<i32>,
    base_seed: u32,
    sec: u32,
    epoch: u32,
    rid_salt: u32,
    ptr_hit: bool,
    with_hero: bool,
) -> vec4<f32> {
    var out = out_in;
    var tex_grammar = pick_patch_dither_grammar(qp, epoch);
    if (with_hero) {
        let hero = apply_hero_bridge(out.r, uv, p, base_seed, sec);
        if (hero.y > 1.5) {
            out.r = hero.x;
            tex_grammar = hero.y;
        }
    }
    if (ptr_hit) { out.r = 1.0 - out.r; }
    out.g = 0.0;
    out.b = tex_grammar;
    let pp = (epoch + rid_salt) % 4u;
    let col_shift = select(4u - pp, pp, pp <= 2u);
    let tgt_a = f32(col_shift) * 0.2;
    out.a = select(tgt_a, mix(c.a, tgt_a, 0.022), c.a < 0.95);
    return out;
}

// =============================================================================
// MAIN DISPATCHER: Solo Isolation + 10 Patchwork Studies (100–109) + 4 Arc (110–113)
// =============================================================================

fn step_arc(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let t = u.time;
    let sec = u.section_id;
    let sec_seed = u.seed + sec * 7919u;
    let age = clamp(u.section_age, 0.0, 1.0);
    let tens = clamp(u.tension, 0.0, 1.0);
    let trans = clamp(u.transition, 0.0, 1.0);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.09;

    if (u.reset == 1u) {
        if (u.solo_algo == 0u && u.study == 110u) {
            let cell = p / 14;
            let ch = hash2i(cell, sec_seed + 19u);
            let h = hash2i(p, sec_seed + 41u);
            let v_init = select(0.0, 1.0, ch > 0.84 && h > 0.35);
            return vec4<f32>(v_init, 0.0, 1.0 - v_init * 0.6, v_init);
        } else if (u.solo_algo == 0u && u.study == 111u) {
            let cell = p / 24;
            let ch = hash2i(cell, sec_seed + 37u);
            let g = select(1.0, 7.0, ch > 0.88);
            return vec4<f32>(clamp(g / 4.0, 0.0, 1.0), 0.0, g, 0.0);
        } else if (u.solo_algo == 0u && u.study == 112u) {
            let h = select(0.0, 1.0, hash2i(p, sec_seed + 41u) > 0.5);
            return vec4<f32>(h, 0.0, h, h);
        }
        let init_v = seed_pixel_matter(p, uv, sec_seed + 11u, 0u);
        return vec4<f32>(init_v, 0.0, 2.0, 0.0);
    }

    // -------------------------------------------------------------------------
    // SOLO SUBMODULE ISOLATION MODE (`u.solo_algo = 1..=24` -> algo `0..=23`)
    // Renders the chosen submodule fullscreen across the flat pixel grid!
    // -------------------------------------------------------------------------
    if (u.solo_algo > 0u) {
        let solo_id = min(u.solo_algo - 1u, 23u);
        let full_qp = QuiltPatch(1u, uv, vec2<f32>(1.0, 1.0));
        var out = run_quilt_algo(solo_id, p, sz, full_qp, c, u.seed, t, age, tens, trans);
        if (ptr_hit) { out.r = 1.0 - out.r; }
        out.g = 0.0;
        out.b = 2.0; // Bayer 4x4 in solo inspection
        out.a = 0.0;
        return out;
    }

    // -------------------------------------------------------------------------
    // 100: PATCHWORK QUILT — Classic Asymmetric BSP (M01–M09)
    // -------------------------------------------------------------------------
    if (u.study == 100u) {
        let splits = 3 + i32(floor(u.detail * 2.0));
        let qp = bsp_quilt(uv, u.seed, splits, 0.30);
        let evo = patch_evolution(qp.rid, u.seed, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_classic_algo(qp, u.seed, evo.x, tens, false);
        let out = run_quilt_algo(algo, p, sz, qp, c, u.seed + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, u.seed, sec, evo.x, qp.rid & 1u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 101: SHEAR HORIZON — Editorial Horizontal-First BSP (M01–M09)
    // -------------------------------------------------------------------------
    if (u.study == 101u) {
        let splits = 3 + i32(floor(u.detail * 1.5));
        let base_s = u.seed + 521u;
        let qp = bsp_quilt(uv, base_s, splits, 0.72);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_classic_algo(qp, base_s, evo.x, tens, false);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, 0u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 102: BRUTALIST QUILT — High-Density Swiss BSP (8–14 Patches)
    // -------------------------------------------------------------------------
    if (u.study == 102u) {
        let splits = 4 + i32(floor(u.detail * 1.5));
        let base_s = u.seed + 1301u;
        let qp = bsp_quilt(uv, base_s, splits, 0.08);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 9u, 10u, 17u, 5u, 13u, 7u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid % 2u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 103: TECTONIC QUILT — Fault-Sheared Horizontal Strata
    // -------------------------------------------------------------------------
    if (u.study == 103u) {
        let band = floor(uv.y * 4.0);
        let step_t = floor(u.beat_pos * 0.25) * 0.06;
        let slip = (hash_f2(vec2<f32>(band, f32(u.seed % 997u))) - 0.5) * step_t;
        let q_uv = vec2<f32>(fract(uv.x + slip), uv.y);
        let splits = 3 + i32(floor(u.detail * 1.5));
        let base_s = u.seed + 2719u;
        let qp = bsp_quilt(q_uv, base_s, splits, 0.45);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_classic_algo(qp, base_s, evo.x, tens, false);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, u32(band), ptr_hit, false);
    }

    // -------------------------------------------------------------------------
    // 104: MONOLITH GRID — Brutalist Column-and-Lintel Bays
    // -------------------------------------------------------------------------
    if (u.study == 104u) {
        let base_s = u.seed + 3571u;
        let qp = monolith_grid(uv, base_s, u.detail);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 9u, 10u, 11u, 17u, 13u, 23u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid & 1u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 105: REDACTED LEDGER — Swiss Dossier Columns & Header/Footer Strips
    // -------------------------------------------------------------------------
    if (u.study == 105u) {
        let base_s = u.seed + 4409u;
        let qp = ledger_grid(uv, base_s, u.detail);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 10u, 11u, 15u, 12u, 18u, 19u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid & 1u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 106: COFFERED VAULT — Nested Brutalist Architectural Inset Frames
    // -------------------------------------------------------------------------
    if (u.study == 106u) {
        let base_s = u.seed + 5381u;
        let qp = coffered_vault_grid(uv, base_s, u.detail);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 17u, 9u, 16u, 20u, 22u, 13u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid & 1u, ptr_hit, false);
    }

    // -------------------------------------------------------------------------
    // 107: MAINFRAME BUS — Hardware Blade-Rack Slots & Central Bus Corridor
    // -------------------------------------------------------------------------
    if (u.study == 107u) {
        let base_s = u.seed + 6217u;
        let qp = rack_bus_grid(uv, base_s, u.detail);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 14u, 12u, 18u, 19u, 22u, 23u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid % 2u, ptr_hit, false);
    }

    // -------------------------------------------------------------------------
    // 108: CANTILEVER LOOM — Stepped Asymmetric Cross-Bay Textile Architecture
    // -------------------------------------------------------------------------
    if (u.study == 108u) {
        let base_s = u.seed + 7103u;
        let qp = cantilever_grid(uv, base_s, u.detail);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = pick_pool6(qp, base_s, evo.x, 16u, 10u, 21u, 20u, 14u, 15u);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid & 1u, ptr_hit, true);
    }

    // -------------------------------------------------------------------------
    // 109: BRUTALIST ARCHIVE — 12–16 Bay Master Quilt (All 15 New Modules M10–M24)
    // -------------------------------------------------------------------------
    if (u.study == 109u) {
        let splits = 4 + i32(floor(u.detail * 2.0));
        let base_s = u.seed + 8191u;
        let qp = bsp_quilt(uv, base_s, splits, 0.14);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let h = hash_u32(qp.rid * 1597u + base_s + evo.x * 3571u);
        let raw_idx = 9u + u32(floor(h * 15.0)); // Strictly M10..M24 (9..23)
        let algo = resolve_allowed_algo(min(raw_idx, 23u), qp.rid, base_s, evo.x);
        let out = run_quilt_algo(algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, qp.rid & 1u, ptr_hit, true);
    }

    // =========================================================================
    // INSTRUMENT-ROUTED PATCHWORK QUILTS (114–116)
    // Each grid section locks to a specific stem (Kick, Snare, Vocal, Hi-Hat, Bass):
    // holds rock-still when its instrument is silent, and runs sealed 8-10 Hz
    // pixel-sorting / pixel-transport ONLY when its instrument plays! Zero strobe!
    // =========================================================================

    // -------------------------------------------------------------------------
    // 114: STEM CONSOLE — 5-Zone Brutalist Mixer (Kick / Bass / Vocal / Snare / Hat)
    // -------------------------------------------------------------------------
    if (u.study == 114u) {
        // Explicit 5-zone architectural layout so each instrument owns a clear region:
        //   Top-left (Bass)   | Top-mid (Vocal)       | Right tall chute (Hi-Hat)
        //   Bot-left (Kick)   | Bot-mid (Snare)       |
        let right_x = 0.78;
        let split_x = 0.38;
        let split_y = 0.48;
        var qp = QuiltPatch(1u, uv, vec2<f32>(1.0, 1.0));
        var stem_id: u32 = 0u;
        var base_algo: u32 = 9u;
        if (uv.x >= right_x) {
            // Tall right chute -> HI-HAT (Gravity Pixel Drip / Pixel Wind)
            let sz_r = vec2<f32>(1.0 - right_x, 1.0);
            qp = QuiltPatch(5u, (uv - vec2<f32>(right_x, 0.0)) / sz_r, sz_r);
            stem_id = 3u;
            base_algo = select(10u, 19u, (sec & 1u) != 0u);
        } else if (uv.y < split_y && uv.x < split_x) {
            // Top-left -> BASS (Rim Pixel Erosion / Cluster Diffusion)
            let sz_r = vec2<f32>(split_x, split_y);
            qp = QuiltPatch(1u, uv / sz_r, sz_r);
            stem_id = 4u;
            base_algo = select(16u, 22u, (sec & 1u) != 0u);
        } else if (uv.y < split_y) {
            // Top-mid -> VOCAL / LEAD (Span-Gated H-Sort / Pixel Smear Extrude)
            let sz_r = vec2<f32>(right_x - split_x, split_y);
            qp = QuiltPatch(2u, (uv - vec2<f32>(split_x, 0.0)) / sz_r, sz_r);
            stem_id = 2u;
            base_algo = select(9u, 14u, (sec & 1u) != 0u);
        } else if (uv.x < split_x) {
            // Bottom-left -> KICK (Row-Slip Shear / Block-Chunk Drift)
            let sz_r = vec2<f32>(split_x, 1.0 - split_y);
            qp = QuiltPatch(3u, (uv - vec2<f32>(0.0, split_y)) / sz_r, sz_r);
            stem_id = 0u;
            base_algo = select(11u, 15u, (sec & 1u) != 0u);
        } else {
            // Bottom-mid -> SNARE (Diagonal Fault Sort / Band-Split Sort)
            let sz_r = vec2<f32>(right_x - split_x, 1.0 - split_y);
            qp = QuiltPatch(4u, (uv - vec2<f32>(split_x, split_y)) / sz_r, sz_r);
            stem_id = 1u;
            base_algo = select(13u, 17u, (sec & 1u) != 0u);
        }
        let base_s = u.seed + 9001u;
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let algo = resolve_allowed_algo(base_algo, qp.rid, base_s, evo.x);
        let out = run_stem_gated_algo(stem_id, algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, stem_id & 1u, ptr_hit, false);
    }

    // -------------------------------------------------------------------------
    // 115: DRUM & LEAD QUILT — Swiss BSP Where Every Bay Locks to Kick/Snare/Vocal/Hat
    // -------------------------------------------------------------------------
    if (u.study == 115u) {
        let splits = 3 + i32(floor(u.detail * 2.0));
        let base_s = u.seed + 9413u;
        let qp = bsp_quilt(uv, base_s, splits, 0.22);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        let stem_id = (qp.rid + (base_s & 3u)) % 4u; // 0=Kick, 1=Snare, 2=Vocal, 3=Hat
        var desired = 9u;
        if (stem_id == 0u) { desired = select(11u, 15u, (evo.x & 1u) != 0u); }
        else if (stem_id == 1u) { desired = select(13u, 17u, (evo.x & 1u) != 0u); }
        else if (stem_id == 2u) { desired = select(9u, 23u, (evo.x & 1u) != 0u); }
        else { desired = select(10u, 19u, (evo.x & 1u) != 0u); }
        let algo = resolve_allowed_algo(desired, qp.rid, base_s, evo.x);
        let out = run_stem_gated_algo(stem_id, algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, stem_id & 1u, ptr_hit, false);
    }

    // -------------------------------------------------------------------------
    // 116: PERCUSSION STRATA — 5 Frequency-Stacked Horizontal Bands (Hat -> Kick)
    // -------------------------------------------------------------------------
    if (u.study == 116u) {
        let band_f = floor(uv.y * 5.0);
        let band_i = u32(clamp(band_f, 0.0, 4.0));
        let y0 = band_f / 5.0;
        let ruv = vec2<f32>(uv.x, (uv.y - y0) * 5.0);
        let qp = QuiltPatch(band_i + 1u, ruv, vec2<f32>(1.0, 0.2));
        let base_s = u.seed + 9887u;
        let evo = patch_evolution(qp.rid, base_s, sec);
        let local_trans = select(0.0, trans, evo.y == 1u);
        var stem_id = 0u;
        var desired = 11u;
        if (band_i == 0u) { stem_id = 3u; desired = 19u; }      // Hat -> Pixel Wind Scatter
        else if (band_i == 1u) { stem_id = 1u; desired = 17u; } // Snare -> Band-Split Sort
        else if (band_i == 2u) { stem_id = 2u; desired = 9u; }  // Vocal -> Span-Gated H-Sort
        else if (band_i == 3u) { stem_id = 4u; desired = 16u; } // Bass -> Rim Pixel Erosion
        else { stem_id = 0u; desired = 15u; }                   // Kick -> Block-Chunk Drift
        let algo = resolve_allowed_algo(desired, qp.rid, base_s, evo.x);
        let out = run_stem_gated_algo(stem_id, algo, p, sz, qp, c, base_s + evo.x * 7919u, t, age, tens, local_trans);
        return finish_quilt_pixel(out, c, qp, uv, p, base_s, sec, evo.x, band_i & 1u, ptr_hit, false);
    }

    // =========================================================================
    // CONTINUOUS ARC STUDIES (110–113)
    // =========================================================================

    // 110: HARMONIC BLOOM — Full-Canvas Gray-Scott Coral Sculpted by Chladni Modes
    if (u.study == 110u) {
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

        let mode_m = 2.0 + f32(sec % 4u);
        let mode_k = 3.0 + f32((sec + 2u) % 4u);
        let chladni = cos(mode_m * 3.14159 * uv.x) * cos(mode_k * 3.14159 * uv.y)
                    - cos(mode_k * 3.14159 * uv.x) * cos(mode_m * 3.14159 * uv.y);
        let nodal = 1.0 - smoothstep(0.05, 0.42, abs(chladni));

        let feed = 0.030 + nodal * (0.014 + tens * 0.014);
        let kill = 0.060 - tens * 0.0035;
        let ab2 = c.z * c.w * c.w;
        var a = clamp(c.z + (lap_a - ab2 + feed * (1.0 - c.z)), 0.0, 1.0);
        var b = clamp(c.w + (0.5 * lap_b + ab2 - (kill + feed) * c.w), 0.0, 1.0);
        if (ptr_hit) { a = 0.2; b = 0.92; }
        let sig = smoothstep(0.08, 0.36, b);
        return vec4<f32>(sig, 0.0, a, b);
    }

    // 111: CRITICAL CASCADE — Full-Canvas Distributed Abelian Sandpile Avalanches
    if (u.study == 111u) {
        var grains = c.z;
        let toppled = grains >= 4.0;
        if (toppled) { grains -= 4.0; }
        if (load_wrap(p + vec2<i32>(1, 0), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(-1, 0), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(0, 1), sz).z >= 4.0) { grains += 1.0; }
        if (load_wrap(p + vec2<i32>(0, -1), sz).z >= 4.0) { grains += 1.0; }
        let cell = p / 24;
        let is_spire = (p.x % 24 == 12 && p.y % 24 == 12) && hash2i(cell, sec_seed + 37u) > 0.85;
        if (ptr_hit || is_spire) {
            grains += 1.8 + tens * 3.0;
        }
        let sig = clamp(grains / 4.0, 0.0, 1.0);
        return vec4<f32>(sig, 0.0, grains, 0.0);
    }

    // 112: ISING ANNEALING — Full-Canvas Thermal Quench Into Giant Monochrome Continents
    if (u.study == 112u) {
        let parity = u32((p.x + p.y) & 1) == (u.frame & 1u);
        var spin = select(-1.0, 1.0, c.z > 0.5);
        if (parity) {
            let sum_nb = select(-1.0, 1.0, load_wrap(p + vec2<i32>(0, -1), sz).z > 0.5)
                       + select(-1.0, 1.0, load_wrap(p + vec2<i32>(0,  1), sz).z > 0.5)
                       + select(-1.0, 1.0, load_wrap(p + vec2<i32>(-1, 0), sz).z > 0.5)
                       + select(-1.0, 1.0, load_wrap(p + vec2<i32>( 1, 0), sz).z > 0.5);
            let temp = clamp(0.45 + (1.0 - age) * (1.0 - age) * 3.0 + trans * 2.2, 0.35, 4.5);
            let p_flip = 1.0 / (1.0 + exp(2.0 * spin * sum_nb / temp));
            if (hash2i(p, u.frame + sec_seed) < p_flip) { spin = -spin; }
        }
        if (ptr_hit) { spin = 1.0; }
        let nz = select(0.0, 1.0, spin > 0.0);
        return vec4<f32>(nz, 0.0, nz, c.z);
    }

    // 113: STRATA SCROLL — Calm Continuous Scrolling Musical Seismograph
    let scroll = load_clamp(p + vec2<i32>(1, 0), sz);
    var sig = scroll.r;
    if (p.x >= sz.x - 2) {
        let spec_v = sample_spec(1.0 - uv.y);
        let bar_h = clamp(spec_v * (0.65 + tens * 0.55), 0.0, 1.0);
        sig = smoothstep(0.20, 0.72, bar_h);
    }
    if (ptr_hit) { sig = 1.0 - sig; }
    return vec4<f32>(sig, 0.0, sig, 1.0);
}
