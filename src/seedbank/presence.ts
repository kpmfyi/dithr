import { abs, cos, exp, float, floor, fract, length, max, min, mix, pow, sign, sin, smoothstep, step, vec2 } from 'three/tsl';
import { choose, createKitStudy, equal, ramp, rotate, steps, tri, type DisplayContext, type KitGraph, type KitInputs, type Point, type Scalar, type StepContext } from './kit';
import type { PresenceFamily } from './presence-meta';
import { presenceControls, presenceSalt } from './presence-evolution';

const stochasticStep = (v: Point, rx: Scalar, ry: Scalar) =>
  floor(v).add(vec2(step(rx, fract(v.x)), step(ry, fract(v.y))));

/** Resolves live 96×72 optical flow + Sobel edges + foreground silhouette + auto-leveled luma
 * using pre-sampled `localMotion` and `localCamera` (zero extra GPU texture fetches),
 * or falls back to deterministic two-performer choreography when camera is off. */
function senseMotion(ctx: StepContext) {
  const { st, control, control2, localMotion, localCamera, motionMeta, motionGesture, motionSurge, u } = ctx;
  const on = step(0.5, motionMeta.w);
  // Autonomous synthetic performer silhouettes for deterministic camera-off preview.
  const cA = vec2(float(0.5).add(sin(control.x).mul(0.28)), float(0.5).add(cos(control.y.mul(1.3)).mul(0.18)));
  const cB = vec2(float(0.5).add(cos(control.y).mul(0.32)), float(0.5).add(sin(control.x.mul(1.2)).mul(0.22)));
  const dA = st.sub(cA).mul(vec2(u.aspect, 1)), dB = st.sub(cB).mul(vec2(u.aspect, 1));
  const rA = length(dA), rB = length(dB);
  const wA = exp(rA.mul(rA).mul(-18)), wB = exp(rB.mul(rB).mul(-22));
  const synMag = max(wA.mul(0.9), wB.mul(0.8));
  const synPres = max(exp(rA.mul(rA).mul(-9)), exp(rB.mul(rB).mul(-11)));
  const synEdge = max(exp(abs(rA.sub(0.16)).mul(-24)), exp(abs(rB.sub(0.14)).mul(-26)));
  const synLuma = float(0.15).add(synPres.mul(0.7)).add(synEdge.mul(0.2)).clamp(0, 1);
  const synVel = vec2(cos(control.x).mul(0.85), sin(control.y).mul(-0.65)).mul(wA)
    .add(vec2(sin(control.y).mul(-0.85), cos(control.x).mul(0.65)).mul(wB))
    .div(wA.add(wB).add(0.08));
  const synSurge = pow(sin(control2.z).mul(0.5).add(0.5), 10);
  return {
    mag: mix(synMag, localMotion.x, on).clamp(0, 1),
    vel: mix(synVel, vec2(localMotion.y, localMotion.z), on),
    pres: mix(synPres, localMotion.w, on).clamp(0, 1),
    luma: mix(synLuma, localCamera.x, on).clamp(0, 1),
    edge: mix(synEdge, localCamera.y, on).clamp(0, 1),
    fg: mix(synPres, localCamera.z, on).clamp(0, 1),
    contrast: mix(synEdge, localCamera.w, on).clamp(0, 1),
    sweep: vec2(motionGesture.x, motionGesture.y).mul(on),
    spread: motionGesture.z.mul(on),
    stillness: motionGesture.w.mul(on),
    center: mix(cA, vec2(motionMeta.y, motionMeta.z), on),
    energy: mix(float(0.45), motionMeta.x, on),
    surge: mix(synSurge, motionSurge, on).clamp(0, 1),
  };
}

/** Crisp stage-ready two-speed display (bold foreground + dithered afterimage wake). */
const stageDisplay = (wakeLow = 0.08, wakeHigh = 0.36): KitGraph['display'] =>
  ({ state, threshold, role, count, u }: DisplayContext) => {
    const base = steps(state.r.mul(u.intensity.mul(0.24).add(0.85)).clamp(0, 1), ramp(role, count), threshold, 0.56);
    const wake = step(fract(threshold.add(0.37)), smoothstep(wakeLow, wakeHigh, state.g).mul(u.intensity).clamp(0, 1));
    const withWake = mix(base, role(1), wake);
    const crest = step(fract(threshold.add(0.71)), smoothstep(0.62, 0.92, state.g).mul(u.intensity));
    return mix(withWake, role(4), crest);
  };

/** 121 Crowd wake. Crisp Sobel edge contours emit ink ribbons dragged along
 * 96×72 optical flow, preserving recognizable hands, faces and crowd waves. */
const crowdWake = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: '96×72 Sobel edge emission dragged by optical flow with dithered wakes',
  step: ctx => {
    const { u, local, coin, at } = ctx;
    const m = senseMotion(ctx);
    const flow = m.vel.mul(mix(3.2, 9.0, u.detail)).add(m.sweep.mul(3.5)).add(local.gust.mul(local.peak.mul(1.8)));
    const offset = stochasticStep(flow, coin(7), coin(13));
    const portrait = m.luma.mul(m.stillness.mul(0.75));
    const contour = max(max(m.edge.mul(1.25), m.mag.mul(1.1)), portrait).add(m.fg.mul(m.luma).mul(0.45)).clamp(0, 1);
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const decay = mix(0.91, 0.95, u.detail);
        const next = max(adv.x.mul(decay), contour).clamp(0, 1);
        const wake = max(adv.y.mul(0.935), abs(next.sub(here.x)).mul(2.6).add(m.edge.mul(0.55))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(contour, 0),
    };
  },
  display: stageDisplay(0.08, 0.36),
});

/** 122 Silhouette tear. Locks broken-LCD horizontal carrier tears onto your
 * live foreground silhouette and Sobel facial/body outlines. */
const silhouetteTear = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'foreground-silhouette horizontal carrier fracture and Sobel contour combing',
  step: ctx => {
    const { u, pixel, control, coin, at } = ctx;
    const m = senseMotion(ctx);
    const band = floor(pixel.y.div(mix(10, 3, u.detail)));
    const carrier = step(0.45, tri(pixel.y.mul(mix(0.2, 0.6, u.detail)).add(control.x)));
    const tearDir = sign(m.vel.x.add(m.sweep.x.mul(1.6)).add(sin(band.mul(1.7).add(control.y)).mul(0.25)));
    const shear = vec2(tearDir.mul(m.mag.mul(9.0).add(m.edge.mul(3.5)).add(0.35)).mul(float(1).sub(m.stillness.mul(0.75))), m.vel.y.mul(2.5));
    const offset = stochasticStep(shear, coin(5), coin(11));
    const body = max(m.fg.mul(mix(0.55, 1.0, carrier)).mul(m.luma.mul(0.6).add(0.45)), m.edge.mul(1.35)).clamp(0, 1);
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x.mul(0.925), body, float(0.14).add(m.edge.mul(0.35)).add(m.mag.mul(0.32)).clamp(0, 0.8));
        const wake = max(here.y.mul(0.935), abs(next.sub(here.x)).mul(3.0).add(m.edge.mul(0.65))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(body, 0),
    };
  },
  display: stageDisplay(0.07, 0.34),
});

/** 123 Aura shock. Surges launch expanding concentric shockrings from the
 * motion center while illuminating your live Sobel body outline as waves pass. */
const auraShock = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'center-of-motion shockfronts illuminating live body contours',
  step: ctx => {
    const { u, st, control, bend, fold, coin, at } = ctx;
    const m = senseMotion(ctx);
    const delta = st.sub(m.center).mul(vec2(u.aspect, 1)).add(vec2(bend, fold).sub(0.5).mul(0.1));
    const r = length(delta).max(0.01);
    const ringA = exp(abs(r.sub(control.x.mul(float(1.2).add(m.spread.mul(0.7))))).mul(mix(12, 28, u.detail)).negate());
    const ringB = exp(abs(r.sub(control.y.mul(float(1.2).add(m.spread.mul(0.7))))).mul(mix(10, 24, u.detail)).negate());
    const wave = max(ringA, ringB).mul(m.energy.mul(0.75).add(0.4).add(m.surge.mul(0.95)));
    const front = max(max(wave, m.edge.mul(1.15)), m.mag.mul(0.95)).clamp(0, 1);
    const blast = delta.div(r).mul(wave.mul(4.5).add(m.surge.mul(4))).add(m.vel.mul(4.0));
    const offset = stochasticStep(blast, coin(7), coin(19));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = max(adv.x.mul(0.925), front).clamp(0, 1);
        const wake = max(here.y.mul(0.94), abs(next.sub(here.x)).mul(2.8).add(m.edge.mul(wave.mul(0.9).add(0.25)))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(front, 0),
    };
  },
  display: stageDisplay(0.06, 0.34),
});

/** 124 Mirror swarm. Crisp dithered pixel cloud swarms onto your foreground
 * silhouette & Sobel edges, exploding into swirling filaments when you move. */
const mirrorSwarm = (): KitGraph => ({
  maxEdge: 288, dither: 'cell',
  environment: 'silhouette-hugging flocking pixel cloud with motion scatter',
  step: ctx => {
    const { u, st, bend, fold, coin, at } = ctx;
    const m = senseMotion(ctx);
    const toCenter = m.center.sub(st).mul(vec2(u.aspect, 1));
    const dist = length(toCenter).max(0.03);
    const orbit = vec2(toCenter.y.negate(), toCenter.x).div(dist).mul(1.8);
    const scatter = m.vel.mul(mix(4.5, 9.5, u.detail)).add(vec2(bend, fold).sub(0.5).mul(2.2));
    const pull = toCenter.div(dist).mul(float(1.4).sub(m.mag.mul(2.4)));
    const offset = stochasticStep(pull.add(orbit).add(scatter), coin(3), coin(17));
    const targetMask = max(m.fg.mul(m.luma.mul(0.7).add(0.3)), m.edge.mul(1.2));
    const dust = step(mix(0.84, 0.56, u.detail), coin(29)).mul(targetMask.add(0.12));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = max(adv.x.mul(0.93), dust.add(m.edge.mul(0.65)).add(m.mag.mul(0.5))).clamp(0, 1);
        const wake = max(here.y.mul(0.935), abs(next.sub(here.x)).mul(2.5).add(m.edge.mul(0.45))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(dust, 0),
    };
  },
  display: stageDisplay(0.09, 0.38),
});

/** 125 Echo shadow. High-detail chronophotograph portrait: layers auto-leveled
 * tonal silhouette + crisp Sobel outlines with staggered trailing pose ghosts. */
const echoShadow = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'high-detail tonal portrait with staggered chronophotograph pose ghosts',
  step: ctx => {
    const { u, coin, at } = ctx;
    const m = senseMotion(ctx);
    const offset = stochasticStep(m.vel.mul(2.2), coin(11), coin(23));
    const bands = mix(3, 8, u.detail);
    const portrait = m.luma.mul(m.fg.mul(0.75).add(0.25).add(m.stillness.mul(0.35)));
    const pose = max(portrait, m.edge.mul(1.15)).clamp(0, 1);
    return {
      evolve: lane => {
        const prev = lane(at(offset.negate()));
        const next = max(prev.x.mul(0.93), pose).clamp(0, 1);
        const strata = max(prev.y.mul(0.94), m.edge.mul(0.95).add(tri(next.mul(bands)).mul(0.35))).clamp(0, 1);
        return vec2(next, strata);
      },
      seed: vec2(pose, 0),
    };
  },
  display: ({ state, threshold, role, count, u }) => {
    const base = steps(state.r.mul(u.intensity.mul(0.25).add(0.84)).clamp(0, 1), ramp(role, count), threshold, 0.52);
    const rim = step(fract(threshold.add(0.41)), smoothstep(0.45, 0.88, state.g).mul(u.intensity).clamp(0, 1));
    return mix(base, role(4), rim);
  },
});

/** 126 Thermal bloom. 2D Ising/Potts spin-glass stays sculptural in stillness,
 * outlines your live foreground silhouette, and melts moving areas into plasma. */
const thermalBloom = (): KitGraph => ({
  maxEdge: 240, dither: 'cell',
  environment: 'silhouette-aware checkerboard Ising-Potts spin-glass projection',
  step: ctx => {
    const { u, pixel, control, coin, at } = ctx;
    const m = senseMotion(ctx);
    const parity = pixel.x.add(pixel.y).mod(2);
    const active = equal(parity, control.x);
    const temp = float(0.2).add(m.fg.mul(mix(0.6, 1.5, u.detail))).add(m.mag.mul(2.6));
    const ext = floor(m.luma.mul(0.75).add(m.edge.mul(0.35)).clamp(0, 0.999).mul(4));
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const mySpin = floor(c.x.mul(3.999));
        const proposed = mix(floor(coin(7).mul(4)), ext, step(coin(11), float(0.2).add(m.fg.mul(0.35))));
        const n0 = floor(lane(at(vec2(1, 0))).x.mul(3.999));
        const n1 = floor(lane(at(vec2(-1, 0))).x.mul(3.999));
        const n2 = floor(lane(at(vec2(0, 1))).x.mul(3.999));
        const n3 = floor(lane(at(vec2(0, -1))).x.mul(3.999));
        const eNow = equal(mySpin, n0).add(equal(mySpin, n1)).add(equal(mySpin, n2)).add(equal(mySpin, n3)).negate();
        const eNew = equal(proposed, n0).add(equal(proposed, n1)).add(equal(proposed, n2)).add(equal(proposed, n3)).negate();
        const accept = exp(eNew.sub(eNow).max(0).negate().div(temp));
        const flip = active.mul(step(coin(19), accept));
        const nextSpin = mix(mySpin, proposed, flip);
        const heat = max(c.y.mul(0.925), m.edge.mul(0.85).add(m.mag.mul(0.75))).clamp(0, 1);
        return vec2(nextSpin.div(3).clamp(0, 1), heat);
      },
      seed: vec2(ext.div(3), 0),
    };
  },
  display: ({ state, threshold, role, count, u }) => {
    const colors = ramp(role, count);
    const idx = floor(state.r.mul(colors.length - 0.001));
    const base = choose(idx, colors);
    const plasma = step(threshold, smoothstep(0.22, 0.72, state.g).mul(u.intensity).clamp(0, 1));
    return mix(base, role(4), plasma);
  },
});

/** 127 Curtain part. Dense oblique graphic curtains physically bend around your
 * exact foreground silhouette and ignite along your Sobel contour rim. */
const curtainPart = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'oblique graphic veil parting around foreground silhouettes and Sobel rims',
  step: ctx => {
    const { u, st, control, coin, at, toDomain } = ctx;
    const m = senseMotion(ctx);
    const p = rotate(toDomain(st), float(0.22));
    const push = m.vel.mul(m.pres.mul(1.5).add(m.mag.mul(2.0))).add(vec2(m.luma.sub(0.5).mul(m.fg.mul(0.9)), 0));
    const q = p.sub(push);
    const freq = mix(5, 16, u.detail);
    const veil = step(0.42, tri(q.x.mul(freq).add(sin(q.y.mul(2.1).add(control.x)).mul(0.55))));
    const parted = veil.mul(float(1).sub(m.fg.mul(0.65))).add(m.edge.mul(0.95)).add(m.mag.mul(0.6)).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(5.5), coin(5), coin(13));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, parted, float(0.14).add(m.edge.mul(0.28)).add(m.mag.mul(0.24)).clamp(0, 0.7));
        const wake = max(here.y.mul(0.935), abs(next.sub(here.x)).mul(2.6).add(m.edge.mul(0.6))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(parted, 0),
    };
  },
  display: stageDisplay(0.08, 0.36),
});

/** 128 Kinetic caustic. Live luminance, Sobel edges and optical flow warp a 2D
 * diffeomorphism, draping sharp fold-and-cusp optical caustics across your body. */
const kineticCaustic = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'camera-warped Jacobian determinant catastrophe caustics',
  step: ctx => {
    const { u, st, control, coin, at, toDomain } = ctx;
    const m = senseMotion(ctx);
    const p = toDomain(st).mul(1.15).add(m.vel.mul(m.pres.mul(0.95))).add(vec2(m.luma.sub(0.5), m.edge).mul(0.45));
    const gain = mix(0.42, 0.85, u.detail).add(m.mag.mul(0.45)).add(m.edge.mul(0.3));
    const a1 = p.y.mul(1.4).add(control.x), a2 = p.x.mul(1.5).sub(control.y);
    const b1 = p.x.mul(0.9).add(p.y.mul(1.7)).add(control.z);
    const b2 = p.x.mul(-1.6).add(p.y.mul(1.1)).add(control.w);
    const jxx = float(1).add(gain.mul(cos(b1).mul(0.5).add(cos(b2).mul(-0.65))));
    const jxy = gain.mul(cos(a1).mul(0.95).add(cos(b1).mul(0.9)));
    const jyx = gain.mul(cos(a2).mul(1.05).add(cos(b2).mul(-0.7)));
    const jyy = float(1).add(gain.mul(cos(b2).mul(0.6).sub(cos(b1).mul(0.45))));
    const det = jxx.mul(jyy).sub(jxy.mul(jyx));
    const caustic = float(1).div(abs(det).mul(mix(3.2, 6.2, u.detail)).add(0.16)).mul(0.24)
      .add(m.edge.mul(0.52)).add(m.mag.mul(0.35)).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(4.0), coin(7), coin(11));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, caustic, 0.16).clamp(0, 1);
        const wake = max(here.y.mul(0.935), m.edge.mul(0.75).add(m.mag.mul(0.6)).add(abs(next.sub(here.x)).mul(2.0))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(caustic, 0),
    };
  },
  display: stageDisplay(0.12, 0.44),
});

/** 129 Ripple stage. Damped 2D leapfrog wave equation excited directly by your
 * moving Sobel edges and gestures, turning your body into a shimmering wave relief. */
const rippleStage = (): KitGraph => ({
  maxEdge: 256, dither: 'cell',
  environment: 'edge-and-motion driven 2D damped wave tank projection',
  step: ctx => {
    const { u, at } = ctx;
    const m = senseMotion(ctx);
    const drop = m.mag.mul(mix(0.45, 0.95, u.detail)).add(m.edge.mul(m.fg).mul(0.35)).add(m.surge.mul(m.pres).mul(0.5));
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const n = lane(at(vec2(0, 1))), s = lane(at(vec2(0, -1))), e = lane(at(vec2(1, 0))), w = lane(at(vec2(-1, 0)));
        const hC = c.x.mul(2).sub(1), hP = c.y.mul(2).sub(1);
        const sumN = n.x.add(s.x).add(e.x).add(w.x).mul(2).sub(4);
        const nextH = sumN.mul(0.5).sub(hP).mul(0.952).add(drop.mul(0.85)).clamp(-1, 1);
        return vec2(nextH.mul(0.5).add(0.5), hC.mul(0.5).add(0.5));
      },
      seed: vec2(0.5, 0.5),
    };
  },
  display: ({ state, threshold, role, count, u }) => {
    const wave = abs(state.r.sub(0.5)).mul(2.4).mul(u.intensity.mul(0.28).add(0.82)).clamp(0, 1);
    const base = steps(wave, ramp(role, count), threshold, 0.72);
    const crest = step(fract(threshold.add(0.37)), smoothstep(0.68, 0.96, state.r).mul(u.intensity));
    return mix(base, role(4), crest);
  },
});

/** 130 Crowd sort. Still background holds stark graphic form while your live
 * silhouette and moving edges unlock directional pixel sorting along optical flow. */
const crowdSort = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'silhouette and optical-flow gated directional pixel sorting',
  step: ctx => {
    const { u, pixel, control2, at } = ctx;
    const m = senseMotion(ctx);
    const horiz = step(abs(m.vel.y.add(m.sweep.y)), abs(m.vel.x.add(m.sweep.x)));
    const coord = mix(pixel.y, pixel.x, horiz);
    const parity = coord.add(control2.z).mod(2);
    const dir = float(1).sub(parity.mul(2));
    const reach = floor(float(1).add(m.mag.mul(mix(2, 7, u.detail))).add(m.spread.mul(3)).add(m.edge.mul(2)));
    const pairOff = mix(vec2(0, dir.mul(reach)), vec2(dir.mul(reach), 0), horiz);
    const substrate = max(m.luma.mul(m.fg.mul(0.7).add(0.22)), m.edge.mul(0.95)).clamp(0, 1);
    return {
      evolve: lane => {
        const here = lane(at(vec2(0)));
        const partner = lane(at(pairOff));
        const sorted = mix(min(here.x, partner.x), max(here.x, partner.x), parity);
        const active = step(0.14, m.mag.add(m.fg.mul(0.45)));
        const moved = mix(here.x, sorted, active);
        const next = mix(moved, substrate, float(0.085).add(m.edge.mul(0.22)).add(m.mag.mul(0.14)).clamp(0, 0.65)).clamp(0, 1);
        const wake = max(here.y.mul(0.935), abs(next.sub(here.x)).mul(2.8).add(m.edge.mul(0.55))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(substrate, 0),
    };
  },
  display: stageDisplay(0.08, 0.36),
});

const builders: Record<PresenceFamily, () => KitGraph> = {
  'crowd-wake': crowdWake,
  'silhouette-tear': silhouetteTear,
  'aura-shock': auraShock,
  'mirror-swarm': mirrorSwarm,
  'echo-shadow': echoShadow,
  'thermal-bloom': thermalBloom,
  'curtain-part': curtainPart,
  'kinetic-caustic': kineticCaustic,
  'ripple-stage': rippleStage,
  'crowd-sort': crowdSort,
};

/** Presence studies (121–130): webcam and crowd optical-flow reactive projections. */
export function createPresence(u: KitInputs, family: PresenceFamily) {
  return createKitStudy(u, family, builders[family](), presenceControls(family), presenceSalt);
}
