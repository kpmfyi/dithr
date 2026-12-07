import { abs, cos, exp, float, floor, fract, length, max, mix, pow, sign, sin, smoothstep, step, vec2 } from 'three/tsl';
import { bayer, choose, createKitStudy, equal, ramp, rotate, steps, type KitGraph, type KitInputs, type Point, type Scalar } from './kit';
import type { AleatoryFamily } from './aleatory-meta';
import { aleatoryControls, aleatorySalt } from './aleatory-evolution';

const TAU = Math.PI * 2;
const dither4 = (p: Point) => bayer(p, 4).add(1 / 32);
const wrapInt = (x: Scalar, n: number) => x.sub(floor(x.div(n)).mul(n));

/** Stochastic sub-pixel rounding: transports fractional velocities with crisp nearest pixels. */
const stochasticStep = (v: Point, rx: Scalar, ry: Scalar) =>
  floor(v).add(vec2(step(rx, fract(v.x)), step(ry, fract(v.y))));

/** Analytical divergence-free 2D curl from 5 incommensurate wavevectors (no sin-hash artifacts). */
function curlField(p: Point, phaseA: Scalar, phaseB: Scalar): { psi: Scalar; vel: Point } {
  const dirs: readonly [number, number, number, number][] = [
    [1.0, 0.37, 1.0, 0.62],
    [-0.58, 0.89, 1.31, -0.48],
    [0.74, -0.81, 1.73, 0.79],
    [-1.12, -0.44, 2.19, -0.91],
    [0.29, 1.38, 2.67, 0.53],
  ];
  let psi: Scalar = float(0), dx: Scalar = float(0), dy: Scalar = float(0);
  dirs.forEach(([kx, ky, w, a], i) => {
    const arg = p.x.mul(kx).add(p.y.mul(ky)).add(i % 2 === 0 ? phaseA.mul(w) : phaseB.mul(w));
    const amp = a / w;
    psi = psi.add(sin(arg).mul(amp));
    const d = cos(arg).mul(amp);
    dx = dx.add(d.mul(kx));
    dy = dy.add(d.mul(ky));
  });
  return { psi, vel: vec2(dy, dx.negate()) };
}

/** 101 Vellum. Analytical divergence-free curl streams fold pigment with
 * stochastic sub-pixel rounding and gentle perpendicular rank sharpening.
 * Produces gossamer silk-like ink filaments and eddies with zero scanline noise.
 * Forgets within 128 frames via >=5% continuous relaxation + event eddies. */
const vellum = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'divergence-free curl advection with stochastic rounding and filament sharpening',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(1.15);
    const { psi, vel } = curlField(p, control.x, control.y);
    const fine = curlField(p.mul(2.15).add(vec2(control.z.mul(2.3), control.w.mul(2.3))), control2.z, control.x.negate());
    const shear = mix(0.45, 1.45, u.detail);
    const flow = vel.mul(1.25).add(fine.vel.mul(shear)).add(local.gust.mul(local.peak.mul(2.4)));
    const offset = stochasticStep(flow, coin(11), coin(17));
    // Perpendicular unit direction for subtle filament sharpening.
    const perp = stochasticStep(vec2(flow.y.negate(), flow.x).div(length(flow).add(0.4)), coin(23), coin(29));
    // Smooth, non-periodic stream-isocontour source.
    const contour = sin(psi.mul(mix(3.2, 7.8, u.detail)).add(fine.psi.mul(2.6)).add(control2.x.mul(TAU))).mul(0.5).add(0.5);
    const target = smoothstep(0.14, 0.86, contour).mul(0.85).add(local.level.mul(local.peak).mul(0.25)).clamp(0, 1);
    const rate = float(0.052).add(local.peak.mul(0.14)).clamp(0, 0.45);
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const sideA = lane(at(perp)).x, sideB = lane(at(perp.negate())).x;
        // Mild rank-order contrast enhancement keeps gossamer strands crisp.
        const avgSide = sideA.add(sideB).mul(0.5);
        const sharpened = adv.x.add(adv.x.sub(avgSide).mul(0.18)).clamp(0, 1);
        const next = mix(sharpened, target, rate).clamp(0, 1);
        const wake = mix(adv.y, abs(next.sub(adv.x)).mul(3.4).clamp(0, 1), 0.08).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(target, 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const t = state.r.mul(u.intensity.mul(0.28).add(0.82)).clamp(0, 1);
    const base = steps(t, ramp(role, count), dither4(cell), 0.85);
    const sheen = step(dither4(cell.add(vec2(1, 2))), smoothstep(0.16, 0.55, state.g).mul(u.intensity).mul(0.65));
    return mix(base, role(4), sheen);
  },
});

/** 102 Cleave. Recursive anisotropic half-space cleavages slip along wandering
 * stress eigenvectors, concentrating luminous dithered mineral veins along
 * active faults while displaced strata accumulate fine stepped fringes.
 * Forgets within 128 frames via >=5.5% relaxation toward the tectonic field. */
const cleave = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'recursive half-space tectonic cleavage with stress-aligned slip and luminous veins',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(0.95);
    const cuts = mix(3.0, 6.0, u.detail);
    // Four recursive half-space folds oriented by incommensurate stress angles.
    let q: Point = p;
    let vein: Scalar = float(0);
    let stratum: Scalar = float(0);
    const angles = [control.x, control.x.add(1.13), control2.x.add(2.41), control.x.mul(-0.7).add(control2.x)];
    angles.forEach((ang, i) => {
      const r = rotate(q, ang);
      const wave = sin(r.x.mul(1.1 + i * 0.45).add(control.y.mul(3.0 + i))).mul(0.28);
      const dist = r.y.add(wave);
      const sgn = sign(dist.add(0.0001));
      const slipAmt = (0.32 / (1 + i * 0.45)) * (i % 2 === 0 ? 1 : -1);
      // Slip coordinates along the fault plane.
      q = rotate(vec2(r.x.add(sgn.mul(slipAmt).mul(control.z.add(0.4))), abs(dist).sub(0.38)), ang.negate());
      const edge = exp(abs(dist).mul(mix(12, 26, u.detail)).negate());
      vein = max(vein, edge.mul(step(float(i), cuts)));
      stratum = stratum.add(sgn.mul(0.18 / (1 + i * 0.35)));
    });
    const field = fract(stratum.add(0.5).add(q.x.mul(0.35)).add(control2.y)).clamp(0, 1);
    const target = mix(field, float(1), vein.mul(0.85)).clamp(0, 1);
    // Transport slips along the primary stress eigenvector near active faults.
    const eigen = vec2(cos(control.x), sin(control.x));
    const slipDir = eigen.mul(vein.mul(2.6).add(0.35)).mul(sign(stratum.add(0.001)));
    const offset = stochasticStep(slipDir.add(local.gust.mul(local.peak.mul(1.8))), coin(5), coin(13));
    return {
      evolve: lane => {
        const prev = lane(at(offset.negate()));
        const next = mix(prev.x, target, float(0.06).add(vein.mul(0.18)).add(local.peak.mul(0.12)).clamp(0, 0.55));
        const scar = max(prev.y.mul(0.945), vein.mul(0.92)).clamp(0, 1);
        return vec2(next, scar);
      },
      seed: vec2(target, vein),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const base = steps(state.r.mul(0.92), ramp(role, count), dither4(cell), 0.78);
    const mineral = step(dither4(cell.add(vec2(2, 1))), smoothstep(0.28, 0.85, state.g).mul(u.intensity).mul(0.9));
    return mix(base, role(1), mineral);
  },
});

/** 103 Lichen. Genuine stochastic cellular growth automaton: empty cells
 * colonize preferentially when they have 1 or 2 active neighbors (creating
 * organic coral/lichen branching forks instead of solid blobs), modulated by a
 * drifting nutrient field; older colonies age (G) and dissolve into spore dust.
 * Forgets within 128 frames via bounded age decay + stochastic dissolution. */
const lichen = (): KitGraph => ({
  maxEdge: 256, dither: 'cell',
  environment: 'stochastic 8-neighbor branching growth automaton with nutrient drift and senescence',
  step: ({ u, st, control, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(1.1);
    const { psi } = curlField(p, control.x, control.y);
    const nutrient = smoothstep(-0.65, 0.75, psi.add(control.z.sub(0.5).mul(0.8)));
    // Sparse spontaneous spore nucleation where nutrients peak or events arrive.
    const sporeRate = mix(0.0006, 0.0035, u.detail).mul(nutrient.add(0.15)).add(local.peak.pow(3).mul(0.04));
    const nucleate = step(coin(3), sporeRate);
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        // Count active (R > 0.45) neighbors in the 8-neighborhood.
        const alive = (dx: number, dy: number) => step(0.45, lane(at(vec2(dx, dy))).x);
        const n4 = alive(1, 0).add(alive(-1, 0)).add(alive(0, 1)).add(alive(0, -1));
        const nd = alive(1, 1).add(alive(-1, 1)).add(alive(1, -1)).add(alive(-1, -1));
        const total = n4.add(nd);
        // Branching rule: grow into cells with 1..2 neighbors (or 3 when detail is high).
        const maxNbr = mix(2.1, 3.1, u.detail);
        const canBranch = step(0.5, total).mul(step(total, maxNbr));
        const growProb = canBranch.mul(nutrient.mul(0.52).add(0.08)).mul(u.intensity.mul(0.35).add(0.65));
        const born = max(step(coin(7), growProb), nucleate);
        // Senescence: living cells increment age G; old or starved cells dissolve.
        const isAlive = step(0.45, c.x);
        const age = mix(c.y.mul(0.91), c.y.add(0.022).clamp(0, 1), isAlive);
        const dissolveProb = smoothstep(0.62, 0.98, age).mul(0.18).add(float(1).sub(nutrient).mul(0.035)).add(0.015);
        const survives = isAlive.mul(step(dissolveProb, coin(19)));
        const nextAlive = max(survives, born.mul(float(1).sub(isAlive)));
        // Encode vitality in R: fresh tips = 1.0, mature body decays gently toward 0.55.
        const vitality = mix(c.x.mul(0.88), mix(float(1), float(0.95).sub(age.mul(0.42)), isAlive), nextAlive);
        return vec2(vitality.clamp(0, 1), age.clamp(0, 1));
      },
      seed: vec2(step(0.94, coin(31)).mul(nutrient), 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const vitality = state.r, age = state.g;
    // Fresh growing tips glow in trace/accent; mature thallus uses ink/body; dissolved haze falls to ground.
    const tone = vitality.mul(0.75).add(age.mul(0.25)).mul(u.intensity.mul(0.22).add(0.85)).clamp(0, 1);
    const body = steps(tone, ramp(role, count), dither4(cell), 0.72);
    const tip = step(dither4(cell.add(vec2(2, 3))), smoothstep(0.84, 0.99, vitality).mul(u.intensity));
    return mix(body, role(4), tip);
  },
});

/** 104 Caustic loom. Evaluates the analytical Jacobian determinant det(J) of a
 * drifting non-periodic 2D diffeomorphism. Where |det(J)| -> 0, light focuses
 * into razor-sharp mathematical fold and cusp catastrophe caustics.
 * Forgets within 128 frames via 7% exponential tracking of the exact caustic field. */
const causticLoom = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'analytical Jacobian determinant catastrophe caustics with hysteresis',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(1.25);
    const gain = mix(0.38, 0.82, u.detail).mul(control2.x.mul(0.35).add(0.82));
    // Smooth diffeomorphism F(x, y) = p + gain * D(p); compute exact Jacobian J = I + gain * grad(D).
    const a1 = p.y.mul(1.37).add(control.x), a2 = p.x.mul(1.53).sub(control.y);
    const b1 = p.x.mul(0.91).add(p.y.mul(1.79)).add(control.z);
    const b2 = p.x.mul(-1.63).add(p.y.mul(1.11)).add(control.w);
    const jxx = float(1).add(gain.mul(cos(b1).mul(0.91 * 0.55).add(cos(b2).mul(-1.63 * 0.45))));
    const jxy = gain.mul(cos(a1).mul(1.37 * 0.72).add(cos(b1).mul(1.79 * 0.55)));
    const jyx = gain.mul(cos(a2).mul(1.53 * 0.72).add(cos(b2).mul(-1.63 * 0.45)));
    const jyy = float(1).add(gain.mul(cos(b2).mul(1.11 * 0.55).sub(cos(b1).mul(0.91 * 0.45))));
    const det = jxx.mul(jyy).sub(jxy.mul(jyx));
    // Inverse Jacobian magnitude gives true optical caustic intensity; soft-clamped cleanly.
    const caustic = float(1).div(abs(det).mul(mix(3.5, 6.5, u.detail)).add(0.18)).mul(0.22).clamp(0, 1);
    const foldSign = step(0, det);
    // Gentle drift along the null-direction of the map.
    const offset = stochasticStep(vec2(jxy.sub(jyx), jxx.sub(jyy)).mul(0.85).add(local.gust.mul(local.peak.mul(1.5))), coin(7), coin(11));
    const target = max(caustic, local.peak.mul(0.35)).clamp(0, 1);
    return {
      evolve: lane => {
        const prev = lane(at(offset.negate()));
        const next = mix(prev.x, target, 0.085);
        const phase = mix(prev.y, foldSign, 0.075);
        return vec2(next.clamp(0, 1), phase.clamp(0, 1));
      },
      seed: vec2(target, foldSign),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const intensity = pow(state.r.mul(u.intensity.mul(0.45).add(0.72)).clamp(0, 1), 0.78);
    const base = steps(intensity, ramp(role, count), dither4(cell), 0.82);
    // Folded sheet parity tints one side of the catastrophe web with the trace role.
    const cusp = step(dither4(cell.add(vec2(1, 3))), smoothstep(0.58, 0.92, state.r).mul(state.g).mul(u.intensity));
    return mix(base, role(4), cusp);
  },
});

/** 105 Spiral BZ. Genuine 2D Belousov-Zhabotinsky / Greenberg-Hastings excitable
 * cellular automaton. R = phase (0 resting, 1 excited, decaying through refractory
 * tail); G = local wave-memory envelope. Resting cells fire when enough of their
 * 8 neighbors are excited, generating authentic colliding spirals and target rings.
 * Forgets within 128 frames via refractory decay + stochastic pacemaker turnover. */
const spiralBz = (): KitGraph => ({
  maxEdge: 240, dither: 'cell',
  environment: '2D Greenberg-Hastings excitable medium with spiral waves and refractory recovery',
  step: ({ u, st, control, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(0.85);
    const { psi } = curlField(p, control.z, control.z.mul(-0.73));
    const threshold = mix(2.6, 1.35, u.detail).add(psi.mul(0.45)).clamp(1.0, 3.6);
    const spark = step(coin(5), float(0.00055).add(local.peak.pow(4).mul(0.06)));
    // Occasional localized refractory quench breaks target rings into free spirals.
    const quench = step(coin(13), local.peak.pow(3).mul(0.09).add(0.014));
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const excited = (dx: number, dy: number) => step(0.72, lane(at(vec2(dx, dy))).x);
        const count8 = excited(1, 0).add(excited(-1, 0)).add(excited(0, 1)).add(excited(0, -1))
          .add(excited(1, 1)).add(excited(-1, 1)).add(excited(1, -1)).add(excited(-1, -1));
        const resting = step(c.x, 0.08);
        const triggers = resting.mul(max(step(threshold, count8), spark));
        // Refractory decay steps down by 0.072 per frame (~14 frames full cycle).
        const cooled = c.x.sub(0.072).max(0);
        const nextPhase = mix(cooled, float(1), triggers).mul(float(1).sub(quench));
        const waveMem = mix(c.y, step(0.72, nextPhase), 0.065).clamp(0, 1);
        return vec2(nextPhase.clamp(0, 1), waveMem);
      },
      seed: vec2(step(0.92, coin(29)), 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const phase = state.r, mem = state.g;
    const t = phase.mul(0.82).add(mem.mul(0.28)).mul(u.intensity.mul(0.25).add(0.8)).clamp(0, 1);
    const base = steps(t, ramp(role, count), dither4(cell), 0.75);
    const crest = step(dither4(cell.add(vec2(2, 2))), smoothstep(0.82, 0.98, phase));
    return mix(base, role(4), crest);
  },
});

/** 106 Anneal. 2D Checkerboard Metropolis Ising/Potts spin-glass annealing with
 * wandering spatial temperature plumes. Cool zones condense into sculptural
 * marble-like discrete domains; warm zones melt into critical-point percolation
 * dust right at the phase transition.
 * Forgets within 128 frames via thermal agitation + gentle external field bias. */
const anneal = (): KitGraph => ({
  maxEdge: 256, dither: 'cell',
  environment: 'checkerboard Metropolis Ising-Potts annealing with spatial temperature plumes',
  step: ({ u, st, pixel, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(0.9);
    const { psi } = curlField(p, control2.z, control2.z.mul(-0.61));
    // Spatial temperature field T(x,y,t): cools below critical Tc (~0.55) in valleys, heats above Tc on ridges/events.
    const temp = smoothstep(-0.7, 0.85, psi.add(control.w.sub(0.5).mul(0.5))).mul(mix(0.6, 1.8, u.detail))
      .add(local.peak.mul(0.95)).add(0.14);
    // Checkerboard red-black parity ensures adjacent spins never update simultaneously.
    const parity = pixel.x.add(pixel.y).mod(2);
    const active = equal(parity, control.x);
    // Gentle external field bias breaks symmetry slowly so both lanes converge inside 128 frames.
    const extField = smoothstep(-0.5, 0.5, sin(p.x.mul(0.8).add(control.y.mul(TAU))).add(cos(p.y.mul(0.8).sub(control.z.mul(TAU)))));
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const mySpin = floor(c.x.mul(3.999));
        // Propose a candidate spin (either random or biased toward extField).
        const proposed = mix(floor(coin(7).mul(4)), floor(extField.mul(3.999)), step(coin(11), 0.22));
        // Count Potts neighbor agreement for current vs proposed spin.
        const n0 = floor(lane(at(vec2(1, 0))).x.mul(3.999));
        const n1 = floor(lane(at(vec2(-1, 0))).x.mul(3.999));
        const n2 = floor(lane(at(vec2(0, 1))).x.mul(3.999));
        const n3 = floor(lane(at(vec2(0, -1))).x.mul(3.999));
        const eNow = equal(mySpin, n0).add(equal(mySpin, n1)).add(equal(mySpin, n2)).add(equal(mySpin, n3)).negate();
        const eNew = equal(proposed, n0).add(equal(proposed, n1)).add(equal(proposed, n2)).add(equal(proposed, n3)).negate();
        const dE = eNew.sub(eNow);
        const acceptProb = exp(dE.max(0).negate().div(temp));
        const doFlip = active.mul(step(coin(19), acceptProb));
        const nextSpin = mix(mySpin, proposed, doFlip);
        // G tracks local thermal flip activity (critical-point shimmer).
        const flipEnergy = mix(c.y, doFlip.mul(float(1).sub(equal(mySpin, proposed))), 0.08).clamp(0, 1);
        return vec2(nextSpin.div(3).clamp(0, 1), flipEnergy);
      },
      seed: vec2(floor(extField.mul(3.999)).div(3), 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const colors = ramp(role, count);
    const idx = floor(state.r.mul(colors.length - 0.001));
    const domain = choose(idx, colors);
    const shimmer = step(dither4(cell), smoothstep(0.18, 0.58, state.g).mul(u.intensity).mul(0.8));
    return mix(domain, role(4), shimmer);
  },
});

/** 107 Mycelium. Non-periodic 5-fold and 7-fold quasicrystalline interference
 * whose wavevector phases undergo bounded random walks, dissolving and
 * re-crystallizing via stochastic nearest-neighbor transport.
 * Forgets within 128 frames via >=6% stochastic re-crystallization. */
const mycelium = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: '5-fold and 7-fold aperiodic quasicrystal interference with stochastic transport',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(mix(1.3, 2.6, u.detail));
    // 5-fold Penrose wavevectors (72 degrees apart).
    let q5: Scalar = float(0);
    for (let k = 0; k < 5; k++) {
      const a = k * TAU / 5;
      const ph = k === 0 ? control.x : k === 1 ? control.y : k === 2 ? control.z : k === 3 ? control.w : control2.x;
      q5 = q5.add(cos(p.x.mul(Math.cos(a)).add(p.y.mul(Math.sin(a))).mul(3.2).add(ph)));
    }
    // 7-fold secondary quasicrystal lattice.
    let q7: Scalar = float(0);
    for (let k = 0; k < 7; k++) {
      const a = k * TAU / 7 + 0.31;
      const ph = k % 2 === 0 ? control.x.add(k * 0.9) : control.y.sub(k * 0.7);
      q7 = q7.add(cos(p.x.mul(Math.cos(a)).add(p.y.mul(Math.sin(a))).mul(4.1).add(ph)));
    }
    const crystal = mix(q5.div(5), q7.div(7), u.detail.mul(0.55).add(control2.y.mul(0.35))).mul(0.5).add(0.5);
    const target = smoothstep(0.18, 0.82, crystal).clamp(0, 1);
    const dir = vec2(cos(control2.x.add(crystal.mul(TAU))), sin(control2.x.add(crystal.mul(TAU)))).mul(1.1);
    const offset = stochasticStep(dir.add(local.gust.mul(local.peak.mul(2.0))), coin(13), coin(17));
    const reseed = float(0.065).add(local.peak.mul(0.18)).clamp(0, 0.5);
    return {
      evolve: lane => {
        const moved = lane(at(offset.negate()));
        const next = mix(moved.x, target, step(coin(23), reseed).mul(0.65).add(0.055));
        const halo = mix(moved.y, abs(next.sub(moved.x)).mul(3.2).clamp(0, 1), 0.075).clamp(0, 1);
        return vec2(next.clamp(0, 1), halo);
      },
      seed: vec2(target, 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const base = steps(state.r.mul(u.intensity.mul(0.24).add(0.84)).clamp(0, 1), ramp(role, count), dither4(cell), 0.8);
    const glint = step(dither4(cell.add(vec2(3, 1))), smoothstep(0.2, 0.62, state.g).mul(u.intensity).mul(0.75));
    return mix(base, role(4), glint);
  },
});

/** 108 Aurora drift. Weightless luminous wisps nucleate along wandering
 * zero-crossings anywhere in the 2D plane and ride heavy-tailed Lévy jumps
 * combined with gentle curl drift into floating dithered curtains.
 * Forgets within 128 frames via <=0.948 multiplicative cooling (0.948^128 < 0.0011). */
const auroraDrift = (): KitGraph => ({
  maxEdge: 288, dither: 'cell',
  environment: 'wandering zero-crossing wisps with heavy-tailed Levy-jump stochastic transport',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(1.05);
    const { psi, vel } = curlField(p, control.x, control.y);
    // Wandering zero-crossings of the streamfunction act as weightless emission ribbons.
    const ribbon = exp(abs(psi).mul(mix(7, 16, u.detail)).negate());
    const spark = ribbon.mul(smoothstep(0.25, 0.9, coin(5))).add(local.peak.pow(3).mul(0.55));
    // Heavy-tailed Lévy jump: most pixels drift ~1 px, rare pixels leap 3–7 px along the ribbon tangent.
    const uRand = coin(11).max(0.015);
    const levy = float(0.18).div(pow(uRand, 0.62)).min(mix(3.0, 7.5, u.detail));
    const driftVec = vel.mul(0.75).add(vec2(cos(control2.z), sin(control2.z)).mul(0.45));
    const jump = driftVec.div(length(driftVec).add(0.25)).mul(levy).add(local.gust.mul(local.peak.mul(1.5)));
    const offset = stochasticStep(jump, coin(17), coin(23));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const cooled = adv.x.mul(0.942);
        const next = max(cooled, spark.mul(u.intensity.mul(0.35).add(0.65))).clamp(0, 1);
        const veil = mix(adv.y.mul(0.945), next, 0.14).clamp(0, 1);
        return vec2(next, veil);
      },
      seed: vec2(ribbon.mul(0.8), ribbon.mul(0.4)),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const glow = state.r.mul(0.65).add(state.g.mul(0.42)).mul(u.intensity.mul(0.3).add(0.78)).clamp(0, 1);
    const base = steps(glow, ramp(role, count), dither4(cell), 0.9);
    const ember = step(dither4(cell.add(vec2(1, 2))), smoothstep(0.72, 0.96, state.r));
    return mix(base, role(4), ember);
  },
});

/** 109 Turing foam. Genuine 9-point isotropic Gray-Scott activator-inhibitor
 * reaction-diffusion PDE with spatially modulated feed/kill rates (f, k),
 * organically self-organizing into living coral labyrinths and dividing rosettes.
 * Forgets within 128 frames via gentle relaxation toward evolving nucleation sites. */
const turingFoam = (): KitGraph => ({
  maxEdge: 224, dither: 'cell',
  environment: '9-point isotropic Gray-Scott reaction-diffusion with evolving feed/kill morphology',
  step: ({ u, st, control, control2, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(0.9);
    const { psi } = curlField(p, control.z, control2.z);
    // Morph along the classic Gray-Scott phase diagram: spots -> mitosis -> coral -> labyrinth.
    const regime = smoothstep(-0.85, 0.85, psi).mul(0.5).add(u.detail.mul(0.5));
    const feed = mix(0.028, 0.056, regime);
    const kill = mix(0.056, 0.064, regime.mul(0.7).add(control.x.mul(0.3)));
    // Subtle stochastic seeding keeps fresh growth alive and guarantees 128-frame convergence.
    const seedSpot = step(coin(7), float(0.0045).add(local.peak.pow(3).mul(0.08)));
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        // 9-point isotropic Laplacian (weights: 0.2 cardinal, 0.05 diagonal, -1 center).
        const sN = lane(at(vec2(0, 1))), sS = lane(at(vec2(0, -1))), sE = lane(at(vec2(1, 0))), sW = lane(at(vec2(-1, 0)));
        const sNE = lane(at(vec2(1, 1))), sNW = lane(at(vec2(-1, 1))), sSE = lane(at(vec2(1, -1))), sSW = lane(at(vec2(-1, -1)));
        const lap = sN.add(sS).add(sE).add(sW).mul(0.2).add(sNE.add(sNW).add(sSE).add(sSW).mul(0.05)).sub(c);
        const A = c.x, B = c.y;
        const abb = A.mul(B).mul(B);
        // Two sub-step equivalent scaling (dt = 1.0, Da = 0.82, Db = 0.38).
        const dA = lap.x.mul(0.82).sub(abb).add(feed.mul(float(1).sub(A)));
        const dB = lap.y.mul(0.38).add(abb).sub(feed.add(kill).mul(B));
        // Gentle background relaxation (0.018) + event/seed perturbation ensures priming handoff converges.
        const nextA = mix(A.add(dA), float(0.85), 0.014).sub(seedSpot.mul(0.38)).clamp(0, 1);
        const nextB = mix(B.add(dB), float(0.08), 0.014).add(seedSpot.mul(0.45)).clamp(0, 1);
        return vec2(nextA, nextB);
      },
      seed: vec2(float(1).sub(step(0.86, coin(19)).mul(0.55)), step(0.86, coin(19)).mul(0.45)),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    // Inhibitor B carves crisp labyrinth walls; A forms the luminous substrate.
    const ridge = smoothstep(0.08, 0.42, state.g).mul(u.intensity.mul(0.3).add(0.8)).clamp(0, 1);
    const base = steps(ridge, ramp(role, count), dither4(cell), 0.72);
    const rim = step(dither4(cell.add(vec2(2, 1))), smoothstep(0.18, 0.32, state.g).mul(float(1).sub(smoothstep(0.32, 0.44, state.g))).mul(2.2));
    return mix(base, role(4), rim);
  },
});

/** 110 RPS vortex. 5-state cyclic dominance spatial ecology (Rock-Paper-Scissors-
 * Lizard-Spock). Every palette role predates two others in a 5-cycle across a
 * curl-biased lattice, producing mesmerizing interlocking razor-sharp spiral
 * territories with zero gradients and pure emergent entropy.
 * Forgets within 128 frames via stochastic spatial colonization & mutation. */
const rpsVortex = (): KitGraph => ({
  maxEdge: 256, dither: 'cell',
  environment: '5-species cyclic dominance spatial ecology with curl-biased predation spirals',
  step: ({ u, st, control, local, coin, at, toDomain }) => {
    const p = toDomain(st).mul(0.85);
    const { psi, vel } = curlField(p, control.x, control.y);
    // Pick one of 8 neighbors stochastically, subtly biased by the curl field.
    const rAngle = coin(7).mul(TAU);
    const probe = vec2(cos(rAngle), sin(rAngle)).add(vel.mul(0.45)).add(local.gust.mul(local.peak));
    const offset = vec2(sign(probe.x).mul(step(0.28, abs(probe.x))), sign(probe.y).mul(step(0.28, abs(probe.y))));
    // Background regional species field + mutation keeps spirals churning and guarantees 128-frame forgetting.
    const targetSpecies = floor(fract(psi.mul(0.45).add(0.5).add(control.z)).mul(5));
    const mutateRate = mix(0.032, 0.075, u.detail).add(local.peak.pow(2).mul(0.16));
    return {
      evolve: lane => {
        const here = lane(at(vec2(0)));
        const nbr = lane(at(offset));
        const sMe = floor(here.x.mul(4.999));
        const sNbr = floor(nbr.x.mul(4.999));
        // Cyclic dominance mod 5: neighbor beats me if (sNbr - sMe) mod 5 is 1 or 2.
        const diff = wrapInt(sNbr.sub(sMe).add(5), 5);
        const beaten = step(0.5, diff).mul(step(diff, 2.5));
        const invaded = mix(sMe, sNbr, beaten.mul(step(coin(13), 0.72)));
        const nextSpecies = mix(invaded, targetSpecies, step(coin(19), mutateRate));
        const front = mix(here.y, float(1).sub(equal(sMe, nextSpecies)), 0.1).clamp(0, 1);
        return vec2(nextSpecies.div(4).clamp(0, 1), front);
      },
      seed: vec2(targetSpecies.div(4), 0),
    };
  },
  display: ({ state, cell, role, count, u }) => {
    const species = floor(state.r.mul(4).add(0.5));
    // Map 5 discrete ecological species cleanly onto the active 2..5 color palette.
    const colors = count >= 5 ? [role(0), role(1), role(2), role(3), role(4)]
      : count === 4 ? [role(0), role(1), role(2), role(3), role(1)]
      : count === 3 ? [role(0), role(1), role(2), role(1), role(2)]
      : [role(0), role(1), role(0), role(1), role(1)];
    const territory = choose(species, colors);
    // Active predation fronts sparkle with crisp dithered boundary pixels.
    const border = step(dither4(cell), smoothstep(0.32, 0.72, state.g).mul(u.intensity).mul(0.55));
    return mix(territory, role(4), border);
  },
});

const builders: Record<AleatoryFamily, () => KitGraph> = {
  vellum,
  cleave,
  lichen,
  'caustic-loom': causticLoom,
  'spiral-bz': spiralBz,
  anneal,
  mycelium,
  'aurora-drift': auroraDrift,
  'turing-foam': turingFoam,
  'rps-vortex': rpsVortex,
};

/** Aleatory studies (101–110): emergent fields, phase transitions, morphogenesis and pure entropy. */
export function createAleatory(u: KitInputs, family: AleatoryFamily) {
  return createKitStudy(u, family, builders[family](), aleatoryControls(family), aleatorySalt);
}
