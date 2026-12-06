/** Per-frame controls for the transient studies (111–120).
 * Pure, bounded, float32-safe functions of seed and absolute frame. */
import type { Controls } from './kit-evolution.ts';
import type { TransientFamily } from './transient-meta.ts';

export const transientSalt = 0x7a1e;
const TAU = Math.PI * 2;
const wrap = (value: number, period: number) => ((value % period) + period) % period;

export function transientControls(family: TransientFamily): Controls {
  switch (family) {
    case 'shock-sort':
      return (frame, { track }) => [
        [wrap(frame * 0.017, 1), wrap(frame * 0.011 + 0.37, 1), track(frame, 181, 1), track(frame, 239, 2)],
        [track(frame, 149, 3), track(frame, 277, 4), wrap(frame, 2), track(frame, 331, 5)],
      ];
    case 'dual-rake':
      return (frame, { track }) => [
        [wrap(frame * 0.021, TAU), wrap(frame * -0.013, TAU), track(frame, 193, 1), track(frame, 257, 2)],
        [track(frame, 163, 3), track(frame, 311, 4), wrap(frame * 0.008, TAU), track(frame, 409, 5)],
      ];
    case 'whiplash':
      return (frame, { track }) => [
        [wrap(frame * 0.014, TAU), wrap(frame * -0.019, TAU), track(frame, 211, 1), track(frame, 283, 2)],
        [track(frame, 157, 3), track(frame, 349, 4), wrap(frame * 0.009, TAU), track(frame, 433, 5)],
      ];
    case 'snapback':
      return (frame, { track, random }) => [
        [wrap(frame * 0.025, 1), random(Math.floor(frame / 29), 7), track(frame, 173, 1), track(frame, 229, 2)],
        [track(frame, 139, 3), track(frame, 293, 4), wrap(frame, 2), track(frame, 367, 5)],
      ];
    case 'detonate':
      return (frame, { track }) => [
        [wrap(frame * 0.019, 1), wrap(frame * 0.013 + 0.51, 1), track(frame, 167, 1), track(frame, 223, 2)],
        [track(frame, 199, 3), track(frame, 269, 4), wrap(frame * 0.011, TAU), track(frame, 353, 5)],
      ];
    case 'arc-weld':
      return (frame, { track }) => [
        [wrap(frame * 0.016, TAU), wrap(frame * -0.012, TAU), track(frame, 179, 1), track(frame, 241, 2)],
        [track(frame, 151, 3), track(frame, 307, 4), wrap(frame * 0.023, TAU), track(frame, 389, 5)],
      ];
    case 'split-cell':
      return (frame, { track }) => [
        [wrap(frame * 0.011, TAU), wrap(frame * -0.009, TAU), track(frame, 227, 1), track(frame, 313, 2)],
        [track(frame, 181, 3), track(frame, 271, 4), wrap(frame * 0.007, TAU), track(frame, 419, 5)],
      ];
    case 'slip-comb':
      return (frame, { track }) => [
        [wrap(frame * 0.018, TAU), wrap(frame * -0.015, TAU), track(frame, 191, 1), track(frame, 263, 2)],
        [track(frame, 149, 3), track(frame, 317, 4), wrap(frame, 2), track(frame, 401, 5)],
      ];
    case 'glitch-iris':
      return (frame, { track }) => [
        [wrap(frame * 0.015, TAU), track(frame, 233, 1), track(frame, 281, 2), track(frame, 173, 3)],
        [track(frame, 197, 4), track(frame, 337, 5), wrap(frame * -0.011, TAU), track(frame, 443, 6)],
      ];
    case 'drop-fault':
      return (frame, { track }) => [
        [wrap(frame * 0.022, TAU), wrap(frame * -0.014, TAU), track(frame, 163, 1), track(frame, 251, 2)],
        [track(frame, 137, 3), track(frame, 293, 4), wrap(frame, 2), track(frame, 379, 5)],
      ];
  }
}
