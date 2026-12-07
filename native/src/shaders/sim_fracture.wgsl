// =============================================================================
// Series 4: FRACTURE & REBUILD (Studies 140–151)
// 12 Intentionally Curated Worlds combining Monumental Landscapes, Megastructures,
// Orbital Cartography, and Brutalist Pixel-Sorting Entropy — where scenes are
// warped, sheared, melted, eroded, and visibly REBUILT on Beat-1 musical cycles.
//
// 4-Act Tempo-Locked Cycle (`cycle_f` over 4–8 bars):
//   0.00..0.18 : Iconic Intact Hold (eye locks onto crisp scene)
//   0.18..0.68 : Damage / Warp / Shear / 10 Hz Pixel-Sort Entropy
//   0.68..0.80 : Suspended Brutalist Ruin (calm hold)
//   0.80..1.00 : Directional Self-Healing Reconstruction Sweep back to intact!
// Zero flicker, sealed patch walls, `out.g = 0.0`, per-patch dither grammar.
// =============================================================================

// Shared sealed 10 Hz horizontal odd-even pixel-sort step
fn frac_sort_h(p: vec2<i32>, sz: vec2<i32>, qp: QuiltPatch, c: vec4<f32>, ascend: bool) -> f32 {
    if ((u.frame % 6u) != 0u) { return c.r; }
    let tick = i32(u.frame / 6u);
    let parity = (p.x + tick) & 1;
    let off = vec2<i32>(1 - parity * 2, 0);
    if (!patch_neighbor_ok(qp, off, sz)) { return c.r; }
    let nb = load_wrap(p + off, sz).r;
    return select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
}

// Shared sealed 10 Hz vertical tear-melt / gravity crumble step
fn frac_melt_v(p: vec2<i32>, sz: vec2<i32>, qp: QuiltPatch, c: vec4<f32>, rseed: u32, down: bool) -> f32 {
    if ((u.frame % 6u) != 0u) { return c.r; }
    let col_h = hash2i(vec2<i32>(p.x / 3, 19), rseed);
    if (col_h < 0.35) { return c.r; }
    let dy = select(1, -1, down);
    let off = vec2<i32>(0, dy);
    if (!patch_neighbor_ok(qp, off, sz)) { return c.r; }
    return load_wrap(p + off, sz).r;
}

// Shared sealed 10 Hz diagonal 45-deg compare-exchange shard sort
fn frac_sort_diag(p: vec2<i32>, sz: vec2<i32>, qp: QuiltPatch, c: vec4<f32>, slope: i32, ascend: bool) -> f32 {
    if ((u.frame % 6u) != 0u) { return c.r; }
    let tick = i32(u.frame / 6u);
    let parity = (p.x + tick) & 1;
    let step_d = 1 - parity * 2;
    let off = vec2<i32>(step_d, step_d * slope);
    if (!patch_neighbor_ok(qp, off, sz)) { return c.r; }
    let nb = load_wrap(p + off, sz).r;
    return select(min(c.r, nb), max(c.r, nb), select(parity == 0, parity == 1, ascend));
}

// Shared sealed 8 Hz comb-gap (4-px) braided pixel sort
fn frac_comb_sort(p: vec2<i32>, sz: vec2<i32>, qp: QuiltPatch, c: vec4<f32>, ascend: bool) -> f32 {
    if ((u.frame % 8u) != 0u) { return c.r; }
    let gap = 4;
    let block = (p.x / gap) & 1;
    let phase = i32((u.frame / 8u) & 1u);
    let dir = select(-gap, gap, (block ^ phase) == 0);
    let off = vec2<i32>(dir, 0);
    if (!patch_neighbor_ok(qp, off, sz)) { return c.r; }
    let nb = load_wrap(p + off, sz).r;
    let want_max = select(dir < 0, dir > 0, ascend);
    return select(min(c.r, nb), max(c.r, nb), want_max);
}

// Shared sealed 8 Hz rim erosion / dust scatter
fn frac_erode_dust(p: vec2<i32>, sz: vec2<i32>, qp: QuiltPatch, c: vec4<f32>, rseed: u32) -> f32 {
    if ((u.frame % 8u) != 0u) { return c.r; }
    let tick = u.frame / 8u;
    let off = vec2<i32>(-1, 0);
    if (!patch_neighbor_ok(qp, off, sz)) { return c.r; }
    let nb = load_wrap(p + off, sz).r;
    let roll = hash2i(p / 2, tick + rseed);
    if (abs(nb - c.r) > 0.20 && roll > 0.62) {
        return nb;
    }
    return c.r;
}

// Clean architectural Brutalist slab architecture for pure entropy studies (140–143)
fn brutalist_slab_source(uv: vec2<f32>, qp: QuiltPatch, rseed: u32) -> f32 {
    let rf = f32(rseed % 997u) * 0.137;
    let ruv = qp.ruv;
    let dark = (qp.rid & 1u) == 0u;
    var sig = select(0.94, 0.04, dark);
    // Asymmetric concrete lintel & cantilevered inset blocks
    let x0 = 0.12 + fract(rf * 1.3) * 0.18;
    let x1 = 0.72 + fract(rf * 2.1) * 0.18;
    let y0 = 0.14 + fract(rf * 1.7) * 0.16;
    let y1 = 0.70 + fract(rf * 2.9) * 0.18;
    if (ruv.x > x0 && ruv.x < x1 && ruv.y > y0 && ruv.y < y1) {
        sig = 0.50;
    }
    // Crisp high-contrast inner monolith bar
    if (ruv.x > x0 + 0.12 && ruv.x < x1 - 0.22 && ruv.y > y0 + 0.14 && ruv.y < y1 - 0.14) {
        sig = select(0.04, 0.96, dark);
    }
    // Stepped diagonal notch
    if (ruv.x > 0.62 && ruv.y < 0.34 && (ruv.x - 0.62) > (0.34 - ruv.y)) {
        sig = select(0.04, 0.96, !dark);
    }
    return sig;
}

// Evaluates the 4-act Damage -> Ruin -> Rebuild state for a bay given its clean `intact_sig`.
// `dmg_mode`: 0=H-Sort, 1=V-Melt, 2=Diag-Shard, 3=Comb-Sort, 4=Dust-Erode, 5=Gravity-Crumble
// `heal_dir`: 0=Left->Right scan, 1=Bottom->Top scan, 2=Radial outward heal
fn run_damage_rebuild_bay(
    p: vec2<i32>,
    sz: vec2<i32>,
    qp: QuiltPatch,
    c: vec4<f32>,
    intact_sig: f32,
    cycle_f: f32,
    dmg_mode: u32,
    heal_dir: u32,
    rseed: u32,
    is_anchor: bool,
) -> f32 {
    // Anchor bays stay mostly intact with minimal calm presence so the world is always legible!
    if (u.reset == 1u || is_anchor) {
        return intact_sig;
    }

    // Act 1 (0.00..0.18): Crisp intact hold
    if (cycle_f < 0.18) {
        return intact_sig;
    }

    // Act 2 (0.18..0.68): Progressive Damage / Pixel-Sorting / Melting / Erosion
    if (cycle_f < 0.68) {
        let ascend = (qp.rid & 1u) == 0u;
        if (dmg_mode == 0u) {
            return frac_sort_h(p, sz, qp, c, ascend);
        } else if (dmg_mode == 1u) {
            return frac_melt_v(p, sz, qp, c, rseed, true);
        } else if (dmg_mode == 2u) {
            let slope = select(-1, 1, (qp.rid & 2u) == 0u);
            return frac_sort_diag(p, sz, qp, c, slope, ascend);
        } else if (dmg_mode == 3u) {
            return frac_comb_sort(p, sz, qp, c, ascend);
        } else if (dmg_mode == 4u) {
            return frac_erode_dust(p, sz, qp, c, rseed);
        } else {
            // Gravity crumble: solid pixels drop downward into rubble piles
            if ((u.frame % 6u) != 0u) { return c.r; }
            let has_up = patch_neighbor_ok(qp, vec2<i32>(0, -1), sz);
            let has_dn = patch_neighbor_ok(qp, vec2<i32>(0,  1), sz);
            let up = select(0.03, load_wrap(p + vec2<i32>(0, -1), sz).r, has_up);
            let dn = select(0.96, load_wrap(p + vec2<i32>(0,  1), sz).r, has_dn);
            if (c.r < 0.30 && up > 0.35 && has_up) { return up; }
            if (c.r > 0.35 && dn < 0.30 && has_dn) { return dn; }
            return c.r;
        }
    }

    // Act 3 (0.68..0.80): Suspended Brutalist Ruin (holds still for dramatic breath!)
    if (cycle_f < 0.80) {
        return c.r;
    }

    // Act 4 (0.80..1.00): Crisp Directional Self-Healing Reconstruction Sweep!
    let heal_t = clamp((cycle_f - 0.80) / 0.20, 0.0, 1.0);
    var coord = qp.ruv.x;
    if (heal_dir == 1u) {
        coord = 1.0 - qp.ruv.y; // Bottom-to-top architectural rebuild
    } else if (heal_dir == 2u) {
        coord = length(qp.ruv - vec2<f32>(0.5, 0.5)) * 1.42; // Radial magnetic reassembly
    }
    // Subtle crisp stepped-block heal frontier (no blurry alpha fade!)
    let jitter = (hash2i(p / 4, rseed + 71u) - 0.5) * 0.08;
    if (coord + jitter <= heal_t) {
        return intact_sig;
    }
    return c.r;
}

// =============================================================================
// MAIN DISPATCHER: 12 Curated Fracture & Rebuild Studies (140–151)
// =============================================================================

fn step_fracture(p: vec2<i32>, sz: vec2<i32>, uv: vec2<f32>) -> vec4<f32> {
    let c = load_wrap(p, sz);
    let sec = u.section_id;
    let bp = u.beat_pos;
    let age = clamp(u.section_age, 0.0, 1.0);
    let ptr_hit = u.ptr_active > 0.5 && length(uv - vec2<f32>(u.ptr_x, u.ptr_y)) < 0.09;

    // -------------------------------------------------------------------------
    // WING 1: PURE PIXEL-SORTING ENTROPY & RECONSTRUCTION QUILTS (140–143)
    // -------------------------------------------------------------------------

    // 140: ENTROPY MELT — Brutalist slabs fracture, melt downward & re-crystallize
    if (u.study == 140u) {
        let base_s = u.seed + 24001u;
        let qp = monolith_grid(uv, base_s, u.detail * 0.6);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let phase_off = hash_u32(qp.rid * 313u + base_s) * 0.35;
        let cyc = fract(bp / 24.0 + phase_off); // 6-bar staggered melt & rebuild
        let intact = brutalist_slab_source(uv, qp, rseed);
        let is_anc = (qp.rid % 4u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 1u, 1u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 141: TORN TAPE — Opposing horizontal magnetic-tape shear & beat-locked snap-back
    if (u.study == 141u) {
        let base_s = u.seed + 24103u;
        let bands = 6.0;
        let bi = floor(uv.y * bands);
        let qp = QuiltPatch(u32(bi) + 1u, vec2<f32>(uv.x, fract(uv.y * bands)), vec2<f32>(1.0, 1.0 / bands));
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let cyc = fract(bp / 16.0 + f32(qp.rid & 1u) * 0.25); // 4-bar tape tear & snap
        let shear = select(0.0, sin(cyc * 3.14159) * 0.22 * select(-1.0, 1.0, (qp.rid & 1u) == 0u), cyc > 0.18 && cyc < 0.80);
        let s_uv = vec2<f32>(fract(uv.x + shear), uv.y);
        let intact = brutalist_slab_source(s_uv, qp, rseed);
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 0u, 0u, rseed, false);
        let tex = select(5.0, 2.0, (qp.rid & 1u) == 0u);
        return finish_landscape_pixel(vec2<f32>(sig, tex), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 142: SHARD LOOM — Diagonal 45-deg pixel shards cross-shearing & re-weaving
    if (u.study == 142u) {
        let base_s = u.seed + 24203u;
        let qp = cantilever_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let cyc = fract(bp / 24.0 + hash_u32(qp.rid * 97u + base_s) * 0.4);
        let intact = brutalist_slab_source(uv, qp, rseed);
        let is_anc = (qp.rid % 3u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 2u, 2u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 143: DECAY & MEND — Creeping pixel dust erosion healed by horizontal sweep
    if (u.study == 143u) {
        let base_s = u.seed + 24317u;
        let qp = bsp_quilt(uv, base_s, 3 + i32(floor(u.detail * 1.5)), 0.25);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 151u + base_s) * 0.35);
        let intact = brutalist_slab_source(uv, qp, rseed);
        let is_anc = (qp.rid % 4u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 4u, 0u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // -------------------------------------------------------------------------
    // WING 2: DAMAGED, WARPED & REBUILDING NATURAL LANDSCAPES (144–147)
    // -------------------------------------------------------------------------

    // 144: SHATTERED ALPINE — Seismic fault-sheared Alpine Panorama sorting & rebuilding
    if (u.study == 144u) {
        let base_s = u.seed + 24407u;
        let qp = ledger_grid(uv, base_s, u.detail * 0.6);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 73u + base_s) * 0.25);
        // Seismic shear displacement peaks during damage phase and snaps back on rebuild!
        let dmg_amt = smoothstep(0.18, 0.45, cyc) * (1.0 - smoothstep(0.78, 0.94, cyc));
        let fault = (hash_u32(qp.rid * 199u + base_s) - 0.5) * 0.26 * dmg_amt;
        let w_uv = vec2<f32>(fract(uv.x + fault), clamp(uv.y + fault * 0.25, 0.0, 1.0));
        let intact = eval_panorama(0u, w_uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 3u) == 0u;
        let dmg_mode = select(0u, 2u, (qp.rid & 1u) == 0u);
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, dmg_mode, 0u, rseed, is_anc);
        let tex = select(pick_patch_dither_grammar(qp, evo.x), 2.0, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, tex), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 145: WARPED ECLIPSE — Gravitational ripple warp + melting corona healing back to ring
    if (u.study == 145u) {
        let base_s = u.seed + 24509u;
        let qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 32.0 + select(0.0, 0.22, qp.rid <= 8u));
        let dmg_amt = smoothstep(0.18, 0.50, cyc) * (1.0 - smoothstep(0.78, 0.96, cyc));
        // Gravitational lens ripple warping the eclipse & horizon
        let ripple = vec2<f32>(
            sin(uv.y * 18.0 + bp * 0.15) * 0.045 * dmg_amt,
            cos(uv.x * 14.0 - bp * 0.12) * 0.035 * dmg_amt
        );
        let w_uv = clamp(uv + ripple, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
        let intact = eval_panorama(1u, w_uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 4u) == 1u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 1u, 2u, rseed, is_anc);
        let tex = select(pick_patch_dither_grammar(qp, evo.x), 2.0, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, tex), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 146: SHEARED STORM — Wind-sheared Storm Sea ribbons drifting apart & locking on bars
    if (u.study == 146u) {
        let base_s = u.seed + 24611u;
        let qp = bsp_quilt(uv, base_s, 3 + i32(floor(u.detail * 1.2)), 0.65);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 24.0 + hash_u32(qp.rid * 131u + base_s) * 0.30);
        let dmg_amt = smoothstep(0.18, 0.52, cyc) * (1.0 - smoothstep(0.78, 0.96, cyc));
        let gust = sin(uv.y * 22.0 + rf) * 0.14 * dmg_amt;
        let w_uv = vec2<f32>(fract(uv.x + gust), uv.y);
        let intact = eval_panorama(2u, w_uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 3u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 0u, 0u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 147: ERODED CANYON — Sandblasted Desert Mesas dissolving into wind streaks & re-condensing
    if (u.study == 147u) {
        let base_s = u.seed + 24709u;
        let qp = monolith_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 211u + base_s) * 0.30);
        let intact = eval_panorama(3u, uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 3u) == 0u;
        let dmg_mode = select(4u, 3u, (qp.rid & 1u) == 0u);
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, dmg_mode, 0u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // -------------------------------------------------------------------------
    // WING 3: DAMAGED & REBUILDING MEGASTRUCTURES & ORBITAL WORLDS (148–151)
    // -------------------------------------------------------------------------

    // 148: BROKEN AQUEDUCT — Crumbling concrete arches rebuilt by upward scan sweep
    if (u.study == 148u) {
        let base_s = u.seed + 24809u;
        let qp = monolith_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 61u + base_s) * 0.28);
        let intact = eval_panorama(5u, uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 3u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 5u, 1u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 149: GLITCHED CITADEL — Slip-faulted Brutalist Citadel skyline sorting & snapping back
    if (u.study == 149u) {
        let base_s = u.seed + 24907u;
        let qp = rack_bus_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 24.0 + hash_u32(qp.rid * 89u + base_s) * 0.25);
        let dmg_amt = smoothstep(0.18, 0.48, cyc) * (1.0 - smoothstep(0.78, 0.94, cyc));
        let slip = (hash_u32(qp.rid * 307u + base_s) - 0.5) * 0.24 * dmg_amt;
        let raw = eval_panorama(6u, vec2<f32>(fract(uv.x + slip), uv.y), sz, bp, age, rf);
        // Polarity-invert select damaged bays for stark brutalist print contrast
        let intact = select(raw, 1.0 - raw, (qp.rid % 4u) == 2u);
        let is_anc = (qp.rid % 3u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 0u, 1u, rseed, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 150: FRACTURED SATURN — Comb-sorted planetary rings tearing across space & re-aligning
    if (u.study == 150u) {
        let base_s = u.seed + 25013u;
        let qp = cantilever_grid(uv, base_s, u.detail * 0.5);
        let evo = patch_evolution(qp.rid, base_s, sec);
        let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
        let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
        let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 173u + base_s) * 0.28);
        let intact = eval_panorama(10u, uv, sz, bp, age, rf);
        let is_anc = (qp.rid % 3u) == 0u;
        let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, 3u, 2u, rseed, is_anc);
        let tex = select(pick_patch_dither_grammar(qp, evo.x), 2.0, is_anc);
        return finish_landscape_pixel(vec2<f32>(sig, tex), c, evo.x, qp.rid & 1u, ptr_hit);
    }

    // 151: REBUILDING STATION — Orbital habitat scattering into clusters & re-assembling
    let base_s = u.seed + 25111u;
    let qp = coffered_vault_grid(uv, base_s, u.detail * 0.5);
    let evo = patch_evolution(qp.rid, base_s, sec);
    let rseed = base_s + qp.rid * 4999u + evo.x * 7919u;
    let rf = f32((base_s + (sec / 2u) * 313u) % 997u) * 0.137;
    let cyc = fract(bp / 32.0 + hash_u32(qp.rid * 227u + base_s) * 0.25);
    let intact = eval_panorama(14u, uv, sz, bp, age, rf);
    let is_anc = (qp.rid % 4u) == 0u;
    let dmg_mode = select(2u, 4u, (qp.rid & 1u) == 0u);
    let sig = run_damage_rebuild_bay(p, sz, qp, c, intact, cyc, dmg_mode, 2u, rseed, is_anc);
    return finish_landscape_pixel(vec2<f32>(sig, pick_patch_dither_grammar(qp, evo.x)), c, evo.x, qp.rid & 1u, ptr_hit);
}
