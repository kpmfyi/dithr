import { Vector4 } from 'three';
import { abs, atan, cos, exp, float, floor, fract, length, max, min, mix, sign, sin, smoothstep, step, uniform, vec2 } from 'three/tsl';
import { cellHash, createKitStudy, noise, ramp, rotate, steps, tri, type DisplayContext, type KitGraph, type KitInputs, type Point, type Scalar } from './kit';
import type { TransientFamily } from './transient-meta';
import { transientControls, transientSalt } from './transient-evolution';

const TAU = Math.PI * 2;
const stochasticStep = (v: Point, rx: Scalar, ry: Scalar) =>
  floor(v).add(vec2(step(rx, fract(v.x)), step(ry, fract(v.y))));

/** High-contrast two-speed display in the lineage of the first ten:
 * bold foreground islands/fractures + lingering dithered accent afterimage wakes. */
const signalDisplay = (wakeFloor = 0.08, wakeCeiling = 0.36): KitGraph['display'] =>
  ({ state, threshold, role, count, u }: DisplayContext) => {
    const base = steps(state.r.mul(u.intensity.mul(0.22).add(0.86)).clamp(0, 1), ramp(role, count), threshold, 0.48);
    const wakeCov = smoothstep(wakeFloor, wakeCeiling, state.g).mul(u.intensity).clamp(0, 1);
    const withWake = mix(base, role(1), step(fract(threshold.add(0.37)), wakeCov));
    const sparkCov = smoothstep(0.62, 0.92, state.g).mul(u.intensity);
    return mix(withWake, role(4), step(fract(threshold.add(0.71)), sparkCov));
  };

/** 111 Shock sort. Calm regions stay crisp and frozen while expanding impact
 * rings (amplified by audio onsets) unlock directional pixel sorting and comb
 * silhouettes into electric dithered wakes. */
const shockSort = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'shock-coupled directional pixel sorting with frozen calm islands',
  step: ({ u, st, pixel, control, control2, field, other, local, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const cA = vec2(control.z.sub(0.5).mul(1.3), control.w.sub(0.5).mul(0.9));
    const cB = vec2(control2.x.sub(0.5).mul(1.3), control2.y.sub(0.5).mul(0.9));
    const rA = length(p.sub(cA)), rB = length(p.sub(cB));
    const ringW = mix(0.24, 0.09, u.detail).add(audio.w.mul(0.18));
    const ringA = exp(abs(rA.sub(control.x.mul(2.4))).div(ringW).negate());
    const ringB = exp(abs(rB.sub(control.y.mul(2.4))).div(ringW).negate());
    const shock = max(max(ringA, ringB), local.peak.mul(0.85)).add(audio.w.mul(0.45)).clamp(0, 1);
    // Bold torn graphic silhouettes as the replenishing substrate.
    const islands = smoothstep(0.34, 0.62, field.add(other.sub(0.5).mul(0.65)));
    const parity = pixel.x.add(control2.z).mod(2);
    const dir = float(1).sub(parity.mul(2));
    const reach = floor(float(1).add(shock.mul(mix(2, 6, u.detail))).add(audio.x.mul(3)));
    return {
      evolve: lane => {
        const here = lane(at(vec2(0)));
        const partner = lane(at(vec2(dir.mul(reach), 0)));
        const sorted = mix(min(here.x, partner.x), max(here.x, partner.x), parity);
        const active = step(0.28, shock);
        const moved = mix(here.x, sorted, active);
        const next = mix(moved, islands, float(0.055).add(local.peak.mul(0.16)).clamp(0, 0.5)).clamp(0, 1);
        const wake = max(here.y.mul(0.935), abs(next.sub(here.x)).mul(2.6).add(shock.mul(0.25))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(islands, 0),
    };
  },
  display: signalDisplay(0.09, 0.38),
});

/** 112 Dual rake. Two non-orthogonal carriers (oblique rake + horizontal raster)
 * phase-beat against each other, snagging bold silhouettes into torn ribbons. */
const dualRake = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'dual non-orthogonal carrier phase beating with torn ribbon transport',
  step: ({ u, st, pixel, control, control2, field, other, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const oblique = rotate(p, float(0.68).add(control2.z.mul(0.25)));
    const freq = mix(5, 14, u.detail);
    const c1 = step(0.46, tri(p.y.mul(freq).add(control.x).add(field.mul(2.2))));
    const c2 = step(0.52, tri(oblique.x.mul(freq.mul(1.17)).add(control.y).add(other.mul(2.5))));
    const beat = abs(c1.sub(c2));
    const rowId = floor(pixel.y.div(mix(3, 8, control.z)));
    const rowJitter = cellHash(vec2(rowId, floor(control.x.mul(12))), 101).sub(0.5);
    const shear = vec2(rowJitter.mul(float(5).add(audio.x.mul(6))), c2.sub(0.5).mul(float(3.5).add(audio.w.mul(5))));
    const offset = stochasticStep(shear.add(local.gust.mul(local.peak.mul(2.5))), coin(7), coin(13));
    const source = mix(smoothstep(0.32, 0.64, field), beat, float(0.45).add(audio.z.mul(0.25))).clamp(0, 1);
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, source, float(0.068).add(local.peak.mul(0.18)).clamp(0, 0.55));
        const wake = max(adv.y.mul(0.94), abs(next.sub(here.x)).mul(2.8)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(source, 0),
    };
  },
  display: signalDisplay(0.08, 0.34),
});

/** 113 Whiplash. High-velocity elastic ribbons accelerate through changing bends
 * and shed slow-decaying dithered ghost trails behind crisp foreground ink. */
const whiplash = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'ballistic elastic ribbons with asymmetric foreground/afterimage decay',
  step: ({ u, st, control, control2, bend, fold, field, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const twist = sin(p.x.mul(1.9).add(control.x)).mul(0.75).add(cos(p.y.mul(2.3).sub(control.y)).mul(0.65));
    const ribbonA = exp(abs(p.y.sub(twist).sub(bend.sub(0.5).mul(1.6))).mul(mix(5, 13, u.detail)).negate());
    const ribbonB = exp(abs(p.x.add(twist.mul(0.8)).sub(fold.sub(0.5).mul(1.8))).mul(mix(4.5, 11, u.detail)).negate());
    const ribbons = max(ribbonA, ribbonB.mul(0.92)).clamp(0, 1);
    const speedBoost = float(1).add(audio.x.mul(1.2)).add(audio.w.mul(1.6));
    const tangent = vec2(cos(twist.mul(2.2).add(control2.z)), sin(twist.mul(2.2).add(control2.z))).mul(3.4).mul(speedBoost);
    const offset = stochasticStep(tangent.add(local.gust.mul(local.peak.mul(3))), coin(5), coin(11));
    const target = max(ribbons, smoothstep(0.62, 0.82, field).mul(0.45)).clamp(0, 1);
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x.mul(0.945), target, float(0.08).add(ribbons.mul(0.32)).clamp(0, 0.65)).clamp(0, 1);
        const wake = max(here.y.mul(0.948), abs(next.sub(here.x)).mul(3.1)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(target, 0),
    };
  },
  display: signalDisplay(0.07, 0.35),
});

/** 114 Snapback. Unequal horizontal bands accumulate shear tension and snap in
 * opposing directions on impulses, leaving ragged combed seams. */
const snapback = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'tension-release horizontal band shears with opposing snap impulses',
  step: ({ u, st, pixel, control, field, other, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const bandH = mix(18, 5, u.detail);
    const band = floor(pixel.y.div(bandH).add(noise(vec2(pixel.y.mul(0.03), u.seed)).mul(2.5)));
    const h = cellHash(vec2(band, floor(control.y.mul(64))), 307);
    const dir = sign(h.sub(0.5).add(0.001));
    // Sawtooth tension builds slowly then snaps sharply (or triggers on audio onset).
    const snap = max(step(0.82, control.x), step(0.42, audio.w));
    const velX = dir.mul(mix(float(1.4), float(7.5).add(audio.x.mul(6)), snap)).mul(h.mul(0.8).add(0.35));
    const offset = stochasticStep(vec2(velX, other.sub(0.5).mul(1.2)).add(local.gust.mul(local.peak.mul(2))), coin(3), coin(17));
    const blocks = step(0.48, field.add(sin(p.x.mul(2.4).add(h.mul(TAU))).mul(0.25)));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, blocks, float(0.062).add(snap.mul(0.12)).add(local.peak.mul(0.15)).clamp(0, 0.55));
        const wake = max(adv.y.mul(0.935), abs(next.sub(here.x)).mul(2.9)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(blocks, 0),
    };
  },
  display: signalDisplay(0.08, 0.36),
});

/** 115 Detonate. Multi-epicenter irregular shockfronts collide and shatter into
 * eccentric arc fragments with incandescent rim afterimages. */
const detonate = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'colliding irregular radial shockfronts with onset-triggered craters',
  step: ({ u, st, control, control2, bend, fold, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const warpP = p.add(vec2(bend, fold).sub(0.5).mul(0.75));
    const e1 = vec2(control.z.sub(0.5).mul(1.6), control.w.sub(0.5).mul(1.1));
    const e2 = vec2(control2.x.sub(0.5).mul(1.6), control2.y.sub(0.5).mul(1.1));
    const d1 = warpP.sub(e1), d2 = warpP.sub(e2);
    const r1 = length(d1), r2 = length(d2);
    const f1 = exp(abs(r1.sub(control.x.mul(2.2))).mul(mix(8, 22, u.detail)).negate());
    const f2 = exp(abs(r2.sub(control.y.mul(2.2))).mul(mix(8, 22, u.detail)).negate());
    const arcs = step(0.32, sin(atan(d1.y, d1.x).mul(5).add(control2.z)).mul(0.5).add(0.5));
    const front = max(f1.mul(arcs), f2).add(audio.w.mul(f1.add(f2))).clamp(0, 1);
    const blast = d1.div(r1.add(0.12)).mul(f1.mul(4.5)).add(d2.div(r2.add(0.12)).mul(f2.mul(4.5)));
    const offset = stochasticStep(blast.mul(float(1).add(audio.x.mul(1.4))).add(local.gust.mul(local.peak.mul(2.5))), coin(7), coin(19));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = max(adv.x.mul(0.935), front).clamp(0, 1);
        const wake = max(here.y.mul(0.945), abs(next.sub(here.x)).mul(3.2)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(front, 0),
    };
  },
  display: signalDisplay(0.06, 0.34),
});

/** 116 Arc weld. Tangled high-contrast voltage filaments race along warped curl
 * ridges, burning persistent dithered afterimage scars into the ground. */
const arcWeld = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'high-contrast warped voltage filaments with burned afterimage traces',
  step: ({ u, st, control, field, other, bend, fold, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const ridgeA = abs(sin(p.x.mul(2.7).add(bend.mul(4.5)).add(control.x)).add(cos(p.y.mul(2.4).sub(fold.mul(4.1)).add(control.y))));
    const ridgeB = abs(field.sub(0.5).mul(2).add(other.sub(0.5).mul(1.3)));
    const sharp = mix(10, 26, u.detail).add(audio.z.mul(8));
    const arc = max(exp(ridgeA.mul(sharp).negate()), exp(ridgeB.mul(sharp.mul(0.8)).negate()).mul(0.85)).clamp(0, 1);
    const vel = vec2(fold.sub(0.5), bend.sub(0.5).negate()).mul(float(4.5).add(audio.x.mul(5))).add(local.gust.mul(local.peak.mul(3)));
    const offset = stochasticStep(vel, coin(11), coin(23));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = max(adv.x.mul(0.93), arc.mul(float(0.92).add(audio.w.mul(0.35)))).clamp(0, 1);
        const wake = max(here.y.mul(0.95), abs(next.sub(here.x)).mul(3.0)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(arc, 0),
    };
  },
  display: signalDisplay(0.07, 0.36),
});

/** 117 Split cell. Bold unequal cells stretch, cleave and trade territory along
 * razor-sharp eroding boundaries with bright stippled rupture wakes. */
const splitCell = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'shearing cellular membranes with stippled rupture wakes',
  step: ({ u, st, control, bend, fold, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const q = toDomain(st).mul(1.15).add(vec2(bend, fold).sub(0.5).mul(0.85));
    const base = floor(q);
    let f1: Scalar = float(9), f2: Scalar = float(9);
    let cellId: Scalar = float(0), pull: Point = vec2(0);
    for (const dy of [-1, 0, 1]) for (const dx of [-1, 0, 1]) {
      const id = base.add(vec2(dx, dy));
      const h1 = cellHash(id, 409), h2 = cellHash(id, 821);
      const jitter = vec2(cos(control.x.add(h1.mul(TAU))), sin(control.y.add(h2.mul(TAU)))).mul(0.32);
      const delta = id.add(0.5).add(jitter).sub(q);
      const d = length(delta);
      const closer = step(d, f1);
      f2 = min(f2, max(f1, d));
      f1 = min(f1, d);
      cellId = mix(cellId, h1, closer);
      pull = mix(pull, delta, closer);
    }
    const edge = f2.sub(f1);
    const membrane = float(1).sub(smoothstep(0.03, mix(0.2, 0.08, u.detail), edge));
    const source = max(membrane, step(0.62, cellId).mul(0.78)).clamp(0, 1);
    const vel = pull.mul(float(-3.5).sub(audio.x.mul(4.5)).sub(audio.w.mul(4))).add(local.gust.mul(local.peak.mul(2.5)));
    const offset = stochasticStep(vel, coin(7), coin(13));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, source, float(0.075).add(membrane.mul(0.2)).clamp(0, 0.6));
        const wake = max(here.y.mul(0.94), abs(next.sub(here.x)).mul(3.1)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(source, 0),
    };
  },
  display: signalDisplay(0.08, 0.36),
});

/** 118 Slip comb. Opposing pixel currents tear contoured islands into long
 * horizontal combs and hooked curl afterimages. */
const slipComb = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'counter-flowing horizontal and hooked curl pixel currents',
  step: ({ u, st, pixel, control, control2, field, other, bend, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const stripe = sin(p.y.mul(mix(2.5, 6.5, u.detail)).add(control.x).add(bend.mul(2.4)));
    const curlVel = vec2(stripe.mul(float(4.8).add(audio.x.mul(5.5))), cos(p.x.mul(2.1).add(control.y)).mul(1.8));
    const offset = stochasticStep(curlVel.add(local.gust.mul(local.peak.mul(2.5))), coin(5), coin(17));
    const parity = pixel.x.add(control2.z).mod(2);
    const dir = float(1).sub(parity.mul(2));
    const contours = step(0.45, fract(field.mul(mix(3, 7, u.detail)).add(other.mul(1.4))));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const nbr = lane(at(vec2(dir, 0)));
        const sorted = mix(min(adv.x, nbr.x), max(adv.x, nbr.x), parity);
        const mixed = mix(adv.x, sorted, 0.55);
        const next = mix(mixed, contours, float(0.06).add(local.peak.mul(0.16)).clamp(0, 0.5)).clamp(0, 1);
        const wake = max(adv.y.mul(0.94), abs(next.sub(adv.x)).mul(2.8)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(contours, 0),
    };
  },
  display: signalDisplay(0.08, 0.35),
});

/** 119 Glitch iris. Eccentric spiral torque cuts through coarse graphic blocks,
 * leaving stippled arc fragments and radial afterimage streaks. */
const glitchIris = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'eccentric spiral torque cuts with radial arc afterimages',
  step: ({ u, st, control, control2, field, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const center = vec2(control.y.sub(0.5).mul(1.1), control.z.sub(0.5).mul(0.8));
    const d = p.sub(center);
    const r = length(d).max(0.02);
    const ang = atan(d.y, d.x);
    const spiral = sin(ang.mul(mix(3, 9, u.detail)).add(r.mul(5.5)).sub(control.x));
    const blocks = step(0.42, field.add(spiral.mul(0.32)));
    const torque = vec2(d.y.negate(), d.x).div(r).mul(float(3.2).add(audio.x.mul(5.0)).add(audio.w.mul(4.0)));
    const radial = d.div(r).mul(sin(r.mul(6).sub(control2.z)).mul(1.8));
    const offset = stochasticStep(torque.add(radial).add(local.gust.mul(local.peak.mul(2))), coin(7), coin(19));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, blocks, float(0.065).add(local.peak.mul(0.16)).clamp(0, 0.55));
        const wake = max(here.y.mul(0.942), abs(next.sub(here.x)).mul(2.9)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(blocks, 0),
    };
  },
  display: signalDisplay(0.08, 0.35),
});

/** 120 Drop fault. Unequal falling vertical rakes collide with diagonal shear
 * faults, dragging fractured pigment shards across a restless carrier. */
const dropFault = (): KitGraph => ({
  maxEdge: 360, dither: 'cell',
  environment: 'falling vertical rakes colliding with diagonal slip faults',
  step: ({ u, st, pixel, control, field, other, local, coin, at, toDomain }) => {
    const audio = u.audio ?? uniform(new Vector4());
    const p = toDomain(st);
    const colW = mix(14, 4, u.detail);
    const col = floor(pixel.x.div(colW));
    const colSpeed = cellHash(vec2(col, floor(control.x.mul(8))), 613).mul(4.5).add(1.2);
    const faultLine = step(0.5, fract(p.x.add(p.y.mul(0.75)).mul(1.8).add(control.y.mul(0.25))));
    const fallVel = vec2(0, colSpeed.negate().mul(float(1).add(audio.x.mul(1.1))));
    const diagVel = vec2(float(3.6).add(audio.w.mul(5)), float(-2.8));
    const vel = mix(fallVel, diagVel, faultLine).add(local.gust.mul(local.peak.mul(2.5)));
    const offset = stochasticStep(vel, coin(11), coin(29));
    const source = step(0.46, field.mul(0.65).add(other.mul(0.55)).sub(0.12));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, source, float(0.065).add(local.peak.mul(0.16)).clamp(0, 0.55));
        const wake = max(here.y.mul(0.94), abs(next.sub(here.x)).mul(2.9)).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(source, 0),
    };
  },
  display: signalDisplay(0.08, 0.35),
});

const builders: Record<TransientFamily, () => KitGraph> = {
  'shock-sort': shockSort,
  'dual-rake': dualRake,
  whiplash,
  snapback,
  detonate,
  'arc-weld': arcWeld,
  'split-cell': splitCell,
  'slip-comb': slipComb,
  'glitch-iris': glitchIris,
  'drop-fault': dropFault,
};

/** Transient studies (111–120): kinetic afterimages, torn carriers and audio-coupled impulses. */
export function createTransient(u: KitInputs, family: TransientFamily) {
  return createKitStudy(u, family, builders[family](), transientControls(family), transientSalt);
}
