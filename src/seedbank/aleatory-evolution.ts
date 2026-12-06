/** Per-frame controls for the aleatory studies (101–110).
 * Every output is a pure, bounded, float32-safe function of seed and absolute frame. */
import type { Controls } from './kit-evolution.ts';
import type { AleatoryFamily } from './aleatory-meta.ts';

export const aleatorySalt = 0xa1ea;
const TAU = Math.PI * 2;
const wrap = (value: number, period: number) => ((value % period) + period) % period;

export function aleatoryControls(family: AleatoryFamily): Controls {
  switch (family) {
    case 'vellum':
      // Wrapped stream phases + slow eddy rotation + anisotropy balance.
      return (frame, { track }) => [
        [wrap(frame * .0051, TAU), wrap(frame * -.0037, TAU), track(frame, 389, 1), track(frame, 523, 2)],
        [track(frame, 293, 3), track(frame, 449, 4), wrap(frame * .0023, TAU), track(frame, 617, 5)],
      ];
    case 'cleave':
      // Stress-tensor orientation, cleavage phase, slip intensity, vein sharpness.
      return (frame, { track }) => [
        [wrap(frame * .0043 + track(frame, 419, 1) * 1.8, TAU), track(frame, 317, 2), track(frame, 509, 3), track(frame, 241, 4)],
        [wrap(frame * -.0031, TAU), track(frame, 613, 5), track(frame, 373, 6), track(frame, 467, 7)],
      ];
    case 'lichen':
      // Nutrient drift phases, branching bias, dissolution rhythm, spore pulse.
      return (frame, { track }) => [
        [wrap(frame * .0047, TAU), wrap(frame * .0033, TAU), track(frame, 431, 1), track(frame, 283, 2)],
        [track(frame, 547, 3), track(frame, 353, 4), wrap(frame, 128), track(frame, 641, 5)],
      ];
    case 'caustic-loom':
      // Four incommensurate diffeomorphism phases + Jacobian fold weights.
      return (frame, { track }) => [
        [wrap(frame * .0067, TAU), wrap(frame * -.0053, TAU), wrap(frame * .0041, TAU), wrap(frame * -.0029, TAU)],
        [track(frame, 379, 1), track(frame, 521, 2), track(frame, 269, 3), track(frame, 653, 4)],
      ];
    case 'spiral-bz':
      // Pacemaker drift, excitability modulation, spiral chirality bias, frame parity.
      return (frame, { track }) => [
        [track(frame, 401, 1), track(frame, 557, 2), wrap(frame * .0059, TAU), track(frame, 311, 3)],
        [track(frame, 463, 4), track(frame, 229, 5), wrap(frame, 64), track(frame, 607, 6)],
      ];
    case 'anneal':
      // Checkerboard parity (0 or 1), wandering thermal plume center & temperature modulation.
      return (frame, { track }) => [
        [wrap(frame, 2), track(frame, 367, 1), track(frame, 491, 2), track(frame, 277, 3)],
        [track(frame, 593, 4), track(frame, 337, 5), wrap(frame * .0049, TAU), track(frame, 443, 6)],
      ];
    case 'mycelium':
      // Five-fold and seven-fold quasicrystal phase walks + transport angle.
      return (frame, { track }) => [
        [wrap(frame * .0061, TAU), wrap(frame * -.0049, TAU), wrap(frame * .0037, TAU), wrap(frame * -.0027, TAU)],
        [wrap(frame * .0019, TAU), track(frame, 457, 1), track(frame, 313, 2), track(frame, 571, 3)],
      ];
    case 'aurora-drift':
      // Zero-crossing ribbon phases, Lévy jump angle bias, buoyancy drift.
      return (frame, { track }) => [
        [wrap(frame * .0055, TAU), wrap(frame * -.0041, TAU), track(frame, 349, 1), track(frame, 487, 2)],
        [track(frame, 263, 3), track(frame, 599, 4), wrap(frame * .0031, TAU), track(frame, 421, 5)],
      ];
    case 'turing-foam':
      // Feed/kill regime modulation, anisotropy angle, mitosis drift.
      return (frame, { track }) => [
        [track(frame, 439, 1), track(frame, 569, 2), wrap(frame * .0035, TAU), track(frame, 307, 3)],
        [track(frame, 503, 4), track(frame, 257, 5), wrap(frame * -.0029, TAU), track(frame, 631, 6)],
      ];
    case 'rps-vortex':
      // Curl-bias phase, stochastic neighbor offset phase, mutation pulse, frame mod 5.
      return (frame, { track }) => [
        [wrap(frame * .0053, TAU), wrap(frame * -.0039, TAU), track(frame, 397, 1), track(frame, 541, 2)],
        [wrap(frame, 5), track(frame, 281, 3), track(frame, 479, 4), track(frame, 619, 5)],
      ];
  }
}
