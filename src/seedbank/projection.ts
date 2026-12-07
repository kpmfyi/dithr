import { Vector4 } from 'three';
import { abs, cos, exp, float, floor, fract, length, max, min, mix, pow, sign, sin, smoothstep, step, uniform, vec2 } from 'three/tsl';
import { cellHash, createKitStudy, ramp, rotate, steps, tri, type DisplayContext, type KitGraph, type KitInputs, type Point, type Scalar, type StepContext } from './kit';
import type { ProjectionFamily } from './projection-meta';
import { projectionControls, projectionSalt } from './projection-evolution';

const TAU = Math.PI * 2;
const stochasticStep = (v: Point, rx: Scalar, ry: Scalar) =>
  floor(v).add(vec2(step(rx, fract(v.x)), step(ry, fract(v.y))));

/** Resolves full-res GPU VideoTexture luma/edges + optical flow + gestures when a camera/video
 * is attached, or falls back to a crisp deterministic portrait/stage choreography when off. */
function senseVideo(ctx: StepContext) {
  const { st, control, control2, localMotion, localCamera, motionMeta, motionGesture, motionSurge, u } = ctx;
  const on = step(0.5, motionMeta.w);
  const cA = vec2(float(0.5).add(sin(control.x).mul(0.24)), float(0.5).add(cos(control.y.mul(1.2)).mul(0.16)));
  const cB = vec2(float(0.5).add(cos(control.y).mul(0.28)), float(0.5).add(sin(control.x.mul(1.1)).mul(0.2)));
  const dA = st.sub(cA).mul(vec2(u.aspect, 1)), dB = st.sub(cB).mul(vec2(u.aspect, 1));
  const rA = length(dA), rB = length(dB);
  const wA = exp(rA.mul(rA).mul(-16)), wB = exp(rB.mul(rB).mul(-20));
  const synMag = max(wA.mul(0.88), wB.mul(0.76));
  const synPres = max(exp(rA.mul(rA).mul(-8)), exp(rB.mul(rB).mul(-10)));
  const synEdge = max(exp(abs(rA.sub(0.18)).mul(-26)), exp(abs(rB.sub(0.15)).mul(-28)));
  const synLuma = float(0.12).add(synPres.mul(0.76)).add(synEdge.mul(0.22)).clamp(0, 1);
  const synVel = vec2(cos(control.x).mul(0.85), sin(control.y).mul(-0.65)).mul(wA)
    .add(vec2(sin(control.y).mul(-0.85), cos(control.x).mul(0.65)).mul(wB))
    .div(wA.add(wB).add(0.08));
  const synSurge = pow(sin(control2.z).mul(0.5).add(0.5), 12);
  return {
    mag: mix(synMag, localMotion.x, on).clamp(0, 1),
    vel: mix(synVel, vec2(localMotion.y, localMotion.z), on),
    pres: mix(synPres, localMotion.w, on).clamp(0, 1),
    luma: mix(synLuma, localCamera.x, on).clamp(0, 1),
    edge: mix(synEdge, localCamera.y, on).clamp(0, 1),
    fg: mix(synPres, localCamera.z, on).clamp(0, 1),
    sweep: vec2(motionGesture.x, motionGesture.y).mul(on),
    spread: motionGesture.z.mul(on),
    stillness: motionGesture.w.mul(on),
    center: mix(cA, vec2(motionMeta.y, motionMeta.z), on),
    surge: mix(synSurge, motionSurge, on).clamp(0, 1),
  };
}

const crispDisplay = (wakeLo = 0.1, wakeHi = 0.42): KitGraph['display'] =>
  ({ state, threshold, role, count, u }: DisplayContext) => {
    const base = steps(state.r.mul(u.intensity.mul(0.24).add(0.85)).clamp(0, 1), ramp(role, count), threshold, 0.54);
    const wake = step(fract(threshold.add(0.37)), smoothstep(wakeLo, wakeHi, state.g).mul(u.intensity).clamp(0, 1));
    const withWake = mix(base, role(1), wake);
    const crest = step(fract(threshold.add(0.71)), smoothstep(0.65, 0.94, state.g).mul(u.intensity));
    return mix(withWake, role(4), crest);
  };

/** 131 Signal mirror. Crisp full-res dithered camera portrait in stillness that
 * tears into pixel-sorted wakes wherever you move or when audio bass hits. */
const signalMirror = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'full-res dithered camera portrait with motion-triggered pixel sorting',
  step: ctx => {
    const { u, pixel, control, coin, at } = ctx;
    const audio = u.audio ?? uniform(new Vector4());
    const m = senseVideo(ctx);
    const tearEnergy = max(m.mag.mul(mix(0.8, 1.8, u.detail)), audio.w.mul(0.95)).mul(float(1).sub(m.stillness.mul(0.85))).clamp(0, 1);
    const parity = pixel.x.add(control.z).mod(2);
    const dir = float(1).sub(parity.mul(2));
    const reach = floor(float(1).add(tearEnergy.mul(7)).add(audio.x.mul(3)));
    const flowOff = stochasticStep(m.vel.mul(tearEnergy.mul(6)).add(m.sweep.mul(3)), coin(5), coin(11));
    const portrait = max(m.luma, m.edge.mul(0.45)).clamp(0, 1);
    return {
      evolve: lane => {
        const adv = lane(at(flowOff.negate()));
        const nbr = lane(at(vec2(dir.mul(reach), 0)));
        const sorted = mix(min(adv.x, nbr.x), max(adv.x, nbr.x), parity);
        const torn = mix(adv.x, sorted, step(0.18, tearEnergy));
        // High snap-back rate in stillness keeps the live portrait crisp; slower during motion tears.
        const snap = mix(float(0.35), float(0.12), tearEnergy);
        const next = mix(torn, portrait, snap).clamp(0, 1);
        const wake = max(adv.y.mul(0.92), abs(next.sub(portrait)).mul(2.8).add(m.edge.mul(tearEnergy.mul(0.9)))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(portrait, 0),
    };
  },
  display: crispDisplay(0.09, 0.38),
});

/** 132 Turing skin. Live full-res Sobel edges seed a 9-point Gray-Scott
 * reaction-diffusion PDE growing living labyrinths along faces and silhouettes. */
const turingSkin = (): KitGraph => ({
  maxEdge: 240, dither: 'cell',
  environment: 'camera-edge seeded 9-point Gray-Scott reaction-diffusion portrait',
  step: ctx => {
    const { u, control, at } = ctx;
    const m = senseVideo(ctx);
    const regime = m.luma.mul(0.5).add(u.detail.mul(0.5));
    const feed = mix(0.028, 0.056, regime);
    const kill = mix(0.056, 0.064, regime.mul(0.65).add(control.x.mul(0.35)));
    const inject = step(0.36, m.edge.add(m.mag.mul(0.6))).mul(0.38);
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const sN = lane(at(vec2(0, 1))), sS = lane(at(vec2(0, -1))), sE = lane(at(vec2(1, 0))), sW = lane(at(vec2(-1, 0)));
        const sNE = lane(at(vec2(1, 1))), sNW = lane(at(vec2(-1, 1))), sSE = lane(at(vec2(1, -1))), sSW = lane(at(vec2(-1, -1)));
        const lap = sN.add(sS).add(sE).add(sW).mul(0.2).add(sNE.add(sNW).add(sSE).add(sSW).mul(0.05)).sub(c);
        const A = c.x, B = c.y, abb = A.mul(B).mul(B);
        const dA = lap.x.mul(0.82).sub(abb).add(feed.mul(float(1).sub(A)));
        const dB = lap.y.mul(0.38).add(abb).sub(feed.add(kill).mul(B));
        const nextA = mix(A.add(dA), float(0.86), 0.018).sub(inject).clamp(0, 1);
        const nextB = mix(B.add(dB), float(0.08), 0.018).add(inject).clamp(0, 1);
        return vec2(nextA, nextB);
      },
      seed: vec2(float(1).sub(m.edge.mul(0.55)), m.edge.mul(0.45)),
    };
  },
  display: ({ state, threshold, role, count, u }) => {
    const ridge = smoothstep(0.08, 0.42, state.g).mul(u.intensity.mul(0.3).add(0.82)).clamp(0, 1);
    const base = steps(ridge, ramp(role, count), threshold, 0.68);
    const rim = step(fract(threshold.add(0.37)), smoothstep(0.2, 0.34, state.g).mul(float(1).sub(smoothstep(0.34, 0.46, state.g))).mul(2.4));
    return mix(base, role(4), rim);
  },
});

/** 133 Strobe stamp. Audio onsets or movement surges stamp frozen crisp
 * silhouettes into a decaying chronophotograph while live contours stay active. */
const strobeStamp = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'beat-and-surge triggered frozen silhouette chronophotograph',
  step: ctx => {
    const { u, control, coin, at } = ctx;
    const audio = u.audio ?? uniform(new Vector4());
    const m = senseVideo(ctx);
    const hit = max(max(step(0.55, audio.w), step(0.42, m.surge)), step(30.5, control.x));
    const stamp = max(m.fg.mul(m.luma.mul(0.75).add(0.3)), m.edge.mul(1.2)).clamp(0, 1);
    const drift = stochasticStep(m.sweep.mul(1.6).add(vec2(0, 0.4)), coin(7), coin(13));
    const hold = mix(0.92, 0.958, u.detail);
    return {
      evolve: lane => {
        const prev = lane(at(drift.negate()));
        const next = max(prev.x.mul(hold), stamp.mul(hit)).clamp(0, 1);
        const liveRim = max(prev.y.mul(0.88), m.edge.mul(1.15).add(m.mag.mul(0.4))).clamp(0, 1);
        return vec2(next, liveRim);
      },
      seed: vec2(stamp, m.edge),
    };
  },
  display: crispDisplay(0.14, 0.5),
});

/** 134 Halftone stage. Rotating crisp-pixel print halftone driven by live camera
 * luminance whose ink registration shears apart under optical flow. */
const halftoneStage = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'live camera rotating halftone print screen with optical-flow misregistration',
  step: ctx => {
    const { u, st, control, coin, at, toDomain } = ctx;
    const m = senseVideo(ctx);
    const p = rotate(toDomain(st), float(0.32).add(control.x.mul(0.08)));
    const pitch = mix(6, 16, u.detail);
    const cellUv = fract(p.mul(pitch)).sub(0.5);
    const dotA = step(length(cellUv), m.luma.mul(0.58));
    const shifted = fract(p.add(m.vel.mul(0.35)).mul(pitch).add(vec2(0.35, 0.2))).sub(0.5);
    const dotB = step(length(shifted), max(m.edge, m.mag).mul(0.62));
    const screen = max(dotA.mul(0.82), dotB).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(3.0), coin(3), coin(11));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(adv.x, screen, 0.26).clamp(0, 1);
        const wake = max(here.y.mul(0.92), dotB.mul(0.85).add(abs(next.sub(here.x)).mul(2.0))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(screen, dotB),
    };
  },
  display: crispDisplay(0.12, 0.45),
});

/** 135 Flow prism. Optical flow splits live camera contours into offset dithered
 * ink plates like a misregistered risograph projection. */
const flowPrism = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'optical-flow separated risograph ink plates from live video',
  step: ctx => {
    const { u, st, cameraAt, coin, at } = ctx;
    const m = senseVideo(ctx);
    const split = m.vel.mul(mix(0.015, 0.06, u.detail)).add(m.sweep.mul(0.025));
    const plateA = cameraAt(st.add(split));
    const plateB = cameraAt(st.sub(split));
    const body = max(plateA.x.mul(0.75), m.luma.mul(0.65)).clamp(0, 1);
    const offsetEdge = max(plateA.y, plateB.y).add(abs(plateA.x.sub(plateB.x)).mul(1.8)).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(3.5), coin(5), coin(17));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const next = mix(adv.x, body, 0.22).clamp(0, 1);
        const prism = max(adv.y.mul(0.91), offsetEdge).clamp(0, 1);
        return vec2(next, prism);
      },
      seed: vec2(body, offsetEdge),
    };
  },
  display: crispDisplay(0.12, 0.46),
});

/** 136 BZ aura. Live Sobel edges continuously spark a 2D Greenberg-Hastings
 * Belousov-Zhabotinsky automaton, launching spiral waves off your fingertips. */
const bzAura = (): KitGraph => ({
  maxEdge: 240, dither: 'cell',
  environment: 'camera-edge sparked 2D Belousov-Zhabotinsky spiral wave medium',
  step: ctx => {
    const { u, coin, at } = ctx;
    const m = senseVideo(ctx);
    const threshold = mix(2.5, 1.4, u.detail);
    const spark = step(0.48, m.edge.add(m.mag.mul(0.7))).mul(step(coin(5), 0.35));
    const quench = step(coin(13), 0.014);
    return {
      evolve: lane => {
        const c = lane(at(vec2(0)));
        const excited = (dx: number, dy: number) => step(0.72, lane(at(vec2(dx, dy))).x);
        const n8 = excited(1, 0).add(excited(-1, 0)).add(excited(0, 1)).add(excited(0, -1))
          .add(excited(1, 1)).add(excited(-1, 1)).add(excited(1, -1)).add(excited(-1, -1));
        const resting = step(c.x, 0.08);
        const fire = resting.mul(max(step(threshold, n8), spark));
        const cooled = c.x.sub(0.072).max(0);
        const nextPhase = mix(cooled, float(1), fire).mul(float(1).sub(quench));
        const mem = max(c.y.mul(0.93), step(0.72, nextPhase).mul(0.65).add(m.edge.mul(0.5))).clamp(0, 1);
        return vec2(nextPhase.clamp(0, 1), mem);
      },
      seed: vec2(step(0.5, m.edge), 0),
    };
  },
  display: crispDisplay(0.1, 0.45),
});

/** 137 Slit scan. Time-displaced slit-scan feedback smears live camera silhouettes
 * into fluid temporal ribbons whose lag responds to sweep gestures. */
const slitScan = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'sweep-steered slit-scan temporal displacement of live video',
  step: ctx => {
    const { u, st, coin, at } = ctx;
    const m = senseVideo(ctx);
    const lag = mix(1.0, 4.5, u.detail);
    const sweepDir = vec2(sign(m.sweep.x.add(0.05)).mul(lag), m.sweep.y.mul(lag));
    const offset = stochasticStep(sweepDir.add(m.vel.mul(2.5)), coin(7), coin(19));
    // Fresh live slit near center (widens when still, narrows into a sharp temporal ribbon on motion).
    const slitW = mix(0.06, 0.48, m.stillness);
    const inSlit = float(1).sub(smoothstep(slitW, slitW.add(0.08), abs(st.x.sub(m.center.x))));
    const live = max(m.luma, m.edge.mul(0.6)).clamp(0, 1);
    return {
      evolve: lane => {
        const delayed = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = mix(delayed.x, live, max(inSlit.mul(0.85), float(0.06))).clamp(0, 1);
        const wake = max(delayed.y.mul(0.94), m.edge.mul(inSlit).add(abs(next.sub(here.x)).mul(2.2))).clamp(0, 1);
        return vec2(next, wake);
      },
      seed: vec2(live, m.edge),
    };
  },
  display: crispDisplay(0.1, 0.4),
});

/** 138 Voronoi crowd. Faceted Voronoi cells sample live camera luminance and
 * shear apart along optical-flow vectors as performers cross the stage. */
const voronoiCrowd = (): KitGraph => ({
  maxEdge: 288, dither: 'cell',
  environment: 'live-camera faceted Voronoi tessellation with optical-flow shear',
  step: ctx => {
    const { u, st, control, cameraAt, coin, at, toDomain } = ctx;
    const m = senseVideo(ctx);
    const scaleF = mix(1.6, 4.2, u.detail);
    const q = toDomain(st).mul(scaleF);
    const base = floor(q);
    let f1: Scalar = float(9), f2: Scalar = float(9);
    let bestSite: Point = vec2(0);
    for (const dy of [-1, 0, 1]) for (const dx of [-1, 0, 1]) {
      const id = base.add(vec2(dx, dy));
      const h1 = cellHash(id, 521), h2 = cellHash(id, 919);
      const jit = vec2(cos(control.x.add(h1.mul(TAU))), sin(control.y.add(h2.mul(TAU)))).mul(0.32);
      const site = id.add(0.5).add(jit);
      const d = length(site.sub(q));
      const closer = step(d, f1);
      f2 = min(f2, max(f1, d));
      f1 = min(f1, d);
      bestSite = mix(bestSite, site, closer);
    }
    const seam = float(1).sub(smoothstep(0.02, 0.12, f2.sub(f1)));
    const siteUv = bestSite.div(scaleF).div(u.scale).div(vec2(u.aspect, 1)).add(0.5);
    const facetTone = cameraAt(siteUv).x;
    const tone = max(facetTone, seam.mul(m.edge.mul(0.8).add(0.25))).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(4.0), coin(3), coin(13));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const next = mix(adv.x, tone, 0.24).clamp(0, 1);
        const edgeGlow = max(adv.y.mul(0.92), seam.mul(m.mag.add(m.edge)).mul(1.2)).clamp(0, 1);
        return vec2(next, edgeGlow);
      },
      seed: vec2(tone, seam),
    };
  },
  display: crispDisplay(0.1, 0.42),
});

/** 139 Gravity rain. Falling dithered pixel rain pools on live Sobel edges
 * (hands, arms, shoulders) and cascades when you drop or sweep your arms. */
const gravityRain = (): KitGraph => ({
  maxEdge: 288, dither: 'cell',
  environment: 'falling pixel rain pooling on live camera Sobel ledges',
  step: ctx => {
    const { u, st, coin, at } = ctx;
    const m = senseVideo(ctx);
    const ledge = step(mix(0.38, 0.18, u.detail), m.edge);
    const topFeed = step(0.965, st.y).mul(step(mix(0.88, 0.62, u.detail), coin(7)));
    const driftX = m.vel.x.mul(3.5).add(m.sweep.x.mul(2.5));
    const fallOff = stochasticStep(vec2(driftX, float(-2.2).add(m.vel.y.mul(2.5))), coin(11), coin(17));
    return {
      evolve: lane => {
        const above = lane(at(fallOff.negate()));
        const here = lane(at(vec2(0)));
        // Rain stops and pools where a Sobel edge catches it; spills when the edge moves away.
        const pooled = max(here.x.mul(0.955), above.x.mul(0.92)).add(m.edge.mul(0.28));
        const falling = above.x.mul(0.945).add(topFeed);
        const next = mix(falling, pooled, ledge).clamp(0, 1);
        const splash = max(here.y.mul(0.92), ledge.mul(above.x).mul(1.4).add(m.mag.mul(0.45))).clamp(0, 1);
        return vec2(next, splash);
      },
      seed: vec2(topFeed, 0),
    };
  },
  display: crispDisplay(0.12, 0.45),
});

/** 140 Laser contour. High-contrast topographic isolines and glowing Sobel laser
 * beams tracing live movement on a deep venue ground for projectors & LED walls. */
const laserContour = (): KitGraph => ({
  maxEdge: 320, dither: 'cell',
  environment: 'venue-ready topographic isolines and Sobel laser contours on dark ground',
  step: ctx => {
    const { u, control, coin, at } = ctx;
    const m = senseVideo(ctx);
    const levels = mix(4, 14, u.detail);
    const iso = exp(abs(tri(m.luma.mul(levels).add(control.x.mul(0.1))).sub(0.5)).mul(-18));
    const laser = max(m.edge.mul(1.35), iso.mul(m.fg.mul(0.85).add(0.25))).clamp(0, 1);
    const offset = stochasticStep(m.vel.mul(4.5), coin(5), coin(23));
    return {
      evolve: lane => {
        const adv = lane(at(offset.negate()));
        const here = lane(at(vec2(0)));
        const next = max(adv.x.mul(0.91), laser).clamp(0, 1);
        const beam = max(here.y.mul(0.93), m.edge.mul(1.1).add(m.mag.mul(0.55))).clamp(0, 1);
        return vec2(next, beam);
      },
      seed: vec2(laser, m.edge),
    };
  },
  display: crispDisplay(0.12, 0.48),
});

const builders: Record<ProjectionFamily, () => KitGraph> = {
  'signal-mirror': signalMirror,
  'turing-skin': turingSkin,
  'strobe-stamp': strobeStamp,
  'halftone-stage': halftoneStage,
  'flow-prism': flowPrism,
  'bz-aura': bzAura,
  'slit-scan': slitScan,
  'voronoi-crowd': voronoiCrowd,
  'gravity-rain': gravityRain,
  'laser-contour': laserContour,
};

/** Projection studies (131–140): full-res GPU VideoTexture-native stage & portrait shaders. */
export function createProjection(u: KitInputs, family: ProjectionFamily) {
  return createKitStudy(u, family, builders[family](), projectionControls(family), projectionSalt);
}
