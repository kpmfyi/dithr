/** Per-frame controls for the projection studies (131–140).
 * Pure, bounded, float32-safe functions of seed and absolute frame. */
import type { Controls } from './kit-evolution.ts';
import type { ProjectionFamily } from './projection-meta.ts';

export const projectionSalt = 0xb401;
const TAU = Math.PI * 2;
const wrap = (value: number, period: number) => ((value % period) + period) % period;

export function projectionControls(family: ProjectionFamily): Controls {
  switch (family) {
    case 'signal-mirror':
      return (frame, { track }) => [
        [wrap(frame * 0.017, TAU), wrap(frame * -0.011, TAU), wrap(frame, 2), track(frame, 223, 1)],
        [track(frame, 181, 2), track(frame, 293, 3), wrap(frame * 0.008, TAU), track(frame, 389, 4)],
      ];
    case 'turing-skin':
      return (frame, { track }) => [
        [track(frame, 353, 1), track(frame, 461, 2), wrap(frame * 0.007, TAU), track(frame, 257, 3)],
        [track(frame, 409, 4), track(frame, 211, 5), wrap(frame * -0.005, TAU), track(frame, 523, 6)],
      ];
    case 'strobe-stamp':
      return (frame, { track }) => [
        [wrap(frame, 32), wrap(frame * 0.015, TAU), track(frame, 229, 1), track(frame, 311, 2)],
        [track(frame, 173, 3), track(frame, 367, 4), wrap(frame * -0.012, TAU), track(frame, 443, 5)],
      ];
    case 'halftone-stage':
      return (frame, { track }) => [
        [wrap(frame * 0.006, TAU), wrap(frame * -0.009, TAU), track(frame, 241, 1), track(frame, 331, 2)],
        [track(frame, 197, 3), track(frame, 389, 4), wrap(frame * 0.013, TAU), track(frame, 467, 5)],
      ];
    case 'flow-prism':
      return (frame, { track }) => [
        [wrap(frame * 0.014, TAU), wrap(frame * -0.01, TAU), track(frame, 211, 1), track(frame, 283, 2)],
        [track(frame, 163, 3), track(frame, 349, 4), wrap(frame * 0.019, TAU), track(frame, 433, 5)],
      ];
    case 'bz-aura':
      return (frame, { track }) => [
        [track(frame, 317, 1), track(frame, 431, 2), wrap(frame * 0.011, TAU), track(frame, 227, 3)],
        [track(frame, 379, 4), track(frame, 193, 5), wrap(frame, 64), track(frame, 491, 6)],
      ];
    case 'slit-scan':
      return (frame, { track }) => [
        [wrap(frame * 0.016, TAU), wrap(frame * -0.013, TAU), track(frame, 239, 1), track(frame, 317, 2)],
        [track(frame, 179, 3), track(frame, 353, 4), wrap(frame * 0.009, TAU), track(frame, 449, 5)],
      ];
    case 'voronoi-crowd':
      return (frame, { track }) => [
        [wrap(frame * 0.012, TAU), wrap(frame * -0.008, TAU), track(frame, 251, 1), track(frame, 337, 2)],
        [track(frame, 191, 3), track(frame, 373, 4), wrap(frame * 0.007, TAU), track(frame, 461, 5)],
      ];
    case 'gravity-rain':
      return (frame, { track }) => [
        [wrap(frame * 0.02, TAU), wrap(frame * -0.014, TAU), track(frame, 223, 1), track(frame, 293, 2)],
        [track(frame, 167, 3), track(frame, 359, 4), wrap(frame, 2), track(frame, 439, 5)],
      ];
    case 'laser-contour':
      return (frame, { track }) => [
        [wrap(frame * 0.013, TAU), wrap(frame * -0.011, TAU), track(frame, 233, 1), track(frame, 313, 2)],
        [track(frame, 181, 3), track(frame, 367, 4), wrap(frame * 0.017, TAU), track(frame, 457, 5)],
      ];
  }
}
