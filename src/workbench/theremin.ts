import type { MotionFrame } from '../seedbank/audio.ts';
import type { Recipe } from '../seedbank/recipes.ts';
import type { SongFormSnapshot } from './song-form.ts';
import { morphPalettesOklch } from './palette-forge.ts';

export type ThereminDriver = 'off' | 'camera' | 'song-form' | 'pad';

export type ThereminConfig = {
  driver: ThereminDriver;
  /** Low-pass glide factor in [0.1, 0.96] (higher = silkier, slower conducting). */
  smoothing: number;
  /** Minimum movement delta in [0, 0.2] required before the smoothed position moves. */
  deadzone: number;
  /** When true, holding still crystallizes order (calms speed/jitter & boosts sediment). */
  stillnessCrystallize: boolean;
  /** Manual 2D XY pad coordinates in [0, 1]. */
  padX: number;
  padY: number;
};

export const defaultThereminConfig: ThereminConfig = {
  driver: 'off',
  smoothing: 0.78,
  deadzone: 0.04,
  stillnessCrystallize: true,
  padX: 0.5,
  padY: 0.5,
};

export type ThereminState = {
  /** Smoothed conductive X in [0, 1] (0 = left / Verse, 1 = right / Chorus). */
  x: number;
  /** Smoothed conductive Y in [0, 1] (0 = bottom / Calm, 1 = top / Peak). */
  y: number;
  /** Smoothed spatial spread in [0, 1]. */
  spread: number;
  /** Crystallization factor in [0, 1] driven by sustained stillness. */
  crystallize: number;
  /** Active flag (true when driver !== 'off'). */
  active: boolean;
};

export type QuadMorphResult = {
  intensityDelta: number;
  detailDelta: number;
  overridePalette?: string[];
  deckMix?: number;
  speedScale: number;
  sedimentBoost: number;
};

const clamp01 = (n: number) => Math.max(0, Math.min(1, Number.isFinite(n) ? n : 0));

export type ThereminSmoother = {
  step(
    config: ThereminConfig,
    motion: MotionFrame,
    songForm: SongFormSnapshot,
    dtSec: number,
  ): ThereminState;
  reset(): void;
};

/** Smoothly damped conductive-field tracker with deadzone + stillness crystallization. */
export function createThereminSmoother(): ThereminSmoother {
  let x = 0.5;
  let y = 0.5;
  let spread = 0.25;
  let crystallize = 0;

  return {
    step(config, motion, songForm, dtSec): ThereminState {
      if (config.driver === 'off') {
        crystallize = Math.max(0, crystallize - Math.max(0.001, dtSec) * 1.5);
        return { x, y, spread, crystallize, active: false };
      }
      const dt = Number.isFinite(dtSec) ? Math.max(0.001, Math.min(0.25, dtSec)) : 1 / 60;
      const smooth = Math.max(0.05, Math.min(0.97, config.smoothing));
      // Convert smoothing [0.05..0.97] into a frame-rate independent time constant [0.06s..1.8s].
      const tau = 0.06 + smooth * smooth * 1.75;
      const alpha = 1 - Math.exp(-dt / tau);
      const dz = Math.max(0, Math.min(0.25, config.deadzone));

      let targetX = clamp01(config.padX);
      let targetY = clamp01(config.padY);
      let targetSpread = spread;
      let targetStill = 0;

      if (config.driver === 'camera') {
        if (motion.active > 0.5) {
          targetX = clamp01(motion.cx);
          targetY = clamp01(motion.cy);
          targetSpread = clamp01(motion.spread ?? 0.25);
          targetStill = config.stillnessCrystallize ? clamp01(motion.stillness ?? 0) : 0;
        }
      } else if (config.driver === 'song-form') {
        targetX = clamp01(songForm.sectionAge);
        targetY = clamp01(songForm.tension);
        targetSpread = clamp01(0.2 + songForm.tension * 0.7);
        targetStill = config.stillnessCrystallize ? clamp01(1 - songForm.tension * 1.15) : 0;
      }

      if (Math.abs(targetX - x) > dz) x = clamp01(x + (targetX - x) * alpha);
      if (Math.abs(targetY - y) > dz) y = clamp01(y + (targetY - y) * alpha);
      spread = clamp01(spread + (targetSpread - spread) * alpha);
      crystallize = clamp01(crystallize + (targetStill - crystallize) * (1 - Math.exp(-dt / 0.85)));

      return { x, y, spread, crystallize, active: true };
    },
    reset() {
      x = 0.5;
      y = 0.5;
      spread = 0.25;
      crystallize = 0;
    },
  };
}

/** Deterministic 4-corner bilinear morph across Cue Bank slots 1–4 (TL, TR, BL, BR).
 * Falls back cleanly to deterministic conductive mapping when fewer than 2 corners are populated. */
export function evaluateQuadMorph(
  state: ThereminState,
  baseRecipe: Recipe,
  corners: readonly (Recipe | null)[],
): QuadMorphResult {
  if (!state.active) {
    return { intensityDelta: 0, detailDelta: 0, speedScale: 1, sedimentBoost: 0 };
  }

  const tl = corners[0] ?? null;
  const tr = corners[1] ?? null;
  const bl = corners[2] ?? null;
  const br = corners[3] ?? null;
  const populated = [tl, tr, bl, br].filter((c): c is Recipe => !!c);

  const speedScale = 1 - state.crystallize * 0.52;
  const sedimentBoost = state.crystallize * 0.24;

  // If fewer than 2 cue corners are saved, conduct directly on deterministic math parameters.
  if (populated.length < 2) {
    const intensityDelta = (state.y - 0.5) * 0.9 - state.crystallize * 0.15;
    const detailDelta = (state.x - 0.5) * 0.7 + (state.spread - 0.3) * 0.25;
    return {
      intensityDelta,
      detailDelta,
      deckMix: clamp01(state.x),
      speedScale,
      sedimentBoost,
    };
  }

  const cTL = tl ?? populated[0];
  const cTR = tr ?? populated[Math.min(1, populated.length - 1)];
  const cBL = bl ?? populated[Math.min(2, populated.length - 1)];
  const cBR = br ?? populated[populated.length - 1];

  const tx = clamp01(state.x);
  const ty = clamp01(state.y); // 0 = bottom, 1 = top

  const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
  const bilerp = (vTL: number, vTR: number, vBL: number, vBR: number) =>
    lerp(lerp(vBL, vBR, tx), lerp(vTL, vTR, tx), ty);

  const targetIntensity = bilerp(cTL.parameters.intensity, cTR.parameters.intensity, cBL.parameters.intensity, cBR.parameters.intensity);
  const targetDetail = bilerp(cTL.parameters.detail, cTR.parameters.detail, cBL.parameters.detail, cBR.parameters.detail);

  // Bilinear OKLCH palette morph across the 4 corners, matching baseRecipe palette length.
  const n = baseRecipe.palette.length;
  const fitPal = (p: readonly string[]) => Array.from({ length: n }, (_, i) => p[Math.min(i, p.length - 1)]);
  const botPal = morphPalettesOklch(fitPal(cBL.palette), fitPal(cBR.palette), tx);
  const topPal = morphPalettesOklch(fitPal(cTL.palette), fitPal(cTR.palette), tx);
  const overridePalette = morphPalettesOklch(botPal, topPal, ty);

  return {
    intensityDelta: targetIntensity - baseRecipe.parameters.intensity,
    detailDelta: targetDetail - baseRecipe.parameters.detail,
    overridePalette,
    deckMix: clamp01(tx * 0.7 + ty * 0.3),
    speedScale,
    sedimentBoost,
  };
}
