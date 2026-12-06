/** Per-frame controls for the presence studies (121–130).
 * Provides deterministic autonomous performer choreography when camera is off. */
import type { Controls } from './kit-evolution.ts';
import type { PresenceFamily } from './presence-meta.ts';

export const presenceSalt = 0x912e;
const TAU = Math.PI * 2;
const wrap = (value: number, period: number) => ((value % period) + period) % period;

export function presenceControls(family: PresenceFamily): Controls {
  switch (family) {
    case 'crowd-wake':
      return (frame, { track }) => [
        [wrap(frame * 0.013, TAU), wrap(frame * -0.009, TAU), track(frame, 211, 1), track(frame, 277, 2)],
        [track(frame, 173, 3), track(frame, 313, 4), wrap(frame * 0.017, TAU), track(frame, 389, 5)],
      ];
    case 'silhouette-tear':
      return (frame, { track }) => [
        [wrap(frame * 0.019, TAU), wrap(frame * 0.011, TAU), track(frame, 191, 1), track(frame, 251, 2)],
        [track(frame, 163, 3), track(frame, 293, 4), wrap(frame, 2), track(frame, 367, 5)],
      ];
    case 'aura-shock':
      return (frame, { track }) => [
        [wrap(frame * 0.018, 1), wrap(frame * 0.012 + 0.45, 1), track(frame, 197, 1), track(frame, 263, 2)],
        [track(frame, 179, 3), track(frame, 317, 4), wrap(frame * 0.009, TAU), track(frame, 401, 5)],
      ];
    case 'mirror-swarm':
      return (frame, { track }) => [
        [wrap(frame * 0.015, TAU), wrap(frame * -0.011, TAU), track(frame, 223, 1), track(frame, 281, 2)],
        [track(frame, 167, 3), track(frame, 331, 4), wrap(frame * 0.007, TAU), track(frame, 419, 5)],
      ];
    case 'echo-shadow':
      return (frame, { track }) => [
        [wrap(frame * 0.014, TAU), wrap(frame * 0.01, TAU), track(frame, 229, 1), track(frame, 307, 2)],
        [track(frame, 181, 3), track(frame, 353, 4), wrap(frame * 0.008, TAU), track(frame, 431, 5)],
      ];
    case 'thermal-bloom':
      return (frame, { track }) => [
        [wrap(frame, 2), track(frame, 233, 1), track(frame, 293, 2), wrap(frame * 0.011, TAU)],
        [track(frame, 199, 3), track(frame, 349, 4), wrap(frame * -0.008, TAU), track(frame, 443, 5)],
      ];
    case 'curtain-part':
      return (frame, { track }) => [
        [wrap(frame * 0.016, TAU), wrap(frame * -0.012, TAU), track(frame, 211, 1), track(frame, 271, 2)],
        [track(frame, 157, 3), track(frame, 311, 4), wrap(frame * 0.01, TAU), track(frame, 397, 5)],
      ];
    case 'kinetic-caustic':
      return (frame, { track }) => [
        [wrap(frame * 0.009, TAU), wrap(frame * -0.007, TAU), wrap(frame * 0.013, TAU), wrap(frame * -0.011, TAU)],
        [track(frame, 241, 1), track(frame, 313, 2), track(frame, 193, 3), track(frame, 409, 4)],
      ];
    case 'ripple-stage':
      return (frame, { track }) => [
        [wrap(frame * 0.017, TAU), wrap(frame * -0.013, TAU), track(frame, 227, 1), track(frame, 283, 2)],
        [track(frame, 173, 3), track(frame, 337, 4), wrap(frame, 64), track(frame, 421, 5)],
      ];
    case 'crowd-sort':
      return (frame, { track }) => [
        [wrap(frame * 0.015, TAU), wrap(frame * -0.01, TAU), track(frame, 193, 1), track(frame, 257, 2)],
        [track(frame, 163, 3), track(frame, 311, 4), wrap(frame, 2), track(frame, 389, 5)],
      ];
  }
}
