import type { AudioFrame } from '../seedbank/audio.ts';

export type SongPhaseLabel = 'still' | 'verse' | 'build' | 'chorus' | 'drop';

export type SongFormSnapshot = {
  /** Slow cumulative musical tension/build over 4–16 bars in [0, 1]. */
  tension: number;
  /** Monotonic normalized age within the current section in [0, 1] (reaches 1 after ~24s). */
  sectionAge: number;
  /** Monotonic integer section counter (increments on verse→chorus / breakdown transitions). */
  sectionId: number;
  /** Decaying pulse in [0, 1] that peaks at 1 when a section transition fires. */
  transition: number;
  /** Spectral novelty distance between the current phrase (~2.5s) and rolling baseline (~14s). */
  novelty: number;
  /** Signed energy shift of current phrase relative to baseline in [-1, 1]. */
  energyDelta: number;
  /** Human-readable inferred musical phase. */
  phase: SongPhaseLabel;
  /** True on the exact tick a new section transition was triggered. */
  justChanged: boolean;
};

export type SongFormChoreography = {
  /** Automatically advance to the next populated slot in the 8-slot Cue Bank on section change. */
  autoAdvanceCue: boolean;
  /** Rotate palette roles on section change. */
  autoRoleShift: boolean;
  /** Cleanly cleave/reset the cumulative Sediment buffer on section change. */
  autoSedimentReset: boolean;
  /** Drive OKLCH palette morph from cumulative tension (0 → 1). */
  tensionToMorph: boolean;
  /** Drive subtle detail/density build from cumulative tension. */
  tensionToDetail: boolean;
  /** Sensitivity threshold for section change detection (0.5 = relaxed, 1.5 = sensitive). */
  sensitivity: number;
};

export const defaultSongFormChoreography: SongFormChoreography = {
  autoAdvanceCue: false,
  autoRoleShift: true,
  autoSedimentReset: true,
  tensionToMorph: true,
  tensionToDetail: true,
  sensitivity: 1.0,
};

type Fingerprint = { bass: number; mid: number; treble: number; centroid: number; level: number };

const zeroFp = (): Fingerprint => ({ bass: 0, mid: 0, treble: 0, centroid: 0, level: 0 });
const clamp01 = (n: number) => Math.max(0, Math.min(1, n));

const blendFp = (target: Fingerprint, src: Fingerprint, alpha: number) => {
  const inv = 1 - alpha;
  target.bass = target.bass * inv + src.bass * alpha;
  target.mid = target.mid * inv + src.mid * alpha;
  target.treble = target.treble * inv + src.treble * alpha;
  target.centroid = target.centroid * inv + src.centroid * alpha;
  target.level = target.level * inv + src.level * alpha;
};

const fpDistance = (a: Fingerprint, b: Fingerprint): number => {
  const db = a.bass - b.bass;
  const dm = a.mid - b.mid;
  const dt = a.treble - b.treble;
  const dc = (a.centroid - b.centroid) * 0.7;
  const dl = (a.level - b.level) * 1.35;
  return Math.sqrt(db * db + dm * dm + dt * dt + dc * dc + dl * dl);
};

export type SongFormTracker = {
  update(frame: AudioFrame, dtSec: number, sensitivity?: number): SongFormSnapshot;
  manualReset(): SongFormSnapshot;
  snapshot(): SongFormSnapshot;
  reset(): void;
};

/** Multi-timescale musical form tracker.
 * Compares a ~2.5s phrase fingerprint against a ~14s rolling baseline to detect
 * verse→chorus builds, drops, and breakdowns without twitching on single drum hits. */
export function createSongFormTracker(): SongFormTracker {
  let medium = zeroFp();
  let slow = zeroFp();
  let primed = false;
  let elapsed = 0;
  let sectionElapsed = 0;
  let cooldown = 0;
  let tension = 0;
  let transition = 0;
  let sectionId = 0;
  let novelty = 0;
  let energyDelta = 0;
  let phase: SongPhaseLabel = 'still';
  let holdAbove = 0;

  const currentSnapshot = (justChanged: boolean): SongFormSnapshot => ({
    tension: clamp01(tension),
    sectionAge: clamp01(sectionElapsed / 24),
    sectionId,
    transition: clamp01(transition),
    novelty: clamp01(novelty),
    energyDelta: Math.max(-1, Math.min(1, energyDelta)),
    phase,
    justChanged,
  });

  const fireSectionChange = () => {
    sectionId = (sectionId + 1) % 1024;
    sectionElapsed = 0;
    transition = 1;
    cooldown = 5.5;
    holdAbove = 0;
    // Re-anchor slow baseline halfway toward the new phrase so the new section stabilizes cleanly.
    blendFp(slow, medium, 0.58);
  };

  return {
    update(frame: AudioFrame, dtSec: number, sensitivity = 1.0): SongFormSnapshot {
      const dt = Number.isFinite(dtSec) ? Math.max(0.001, Math.min(0.25, dtSec)) : 1 / 60;
      const sens = Number.isFinite(sensitivity) ? Math.max(0.4, Math.min(2.0, sensitivity)) : 1.0;
      const cur: Fingerprint = {
        bass: clamp01(frame.bass),
        mid: clamp01(frame.mid),
        treble: clamp01(frame.treble),
        centroid: clamp01(frame.centroid),
        level: clamp01(frame.level),
      };

      if (!primed) {
        medium = { ...cur };
        slow = { ...cur };
        primed = true;
      }

      // Exponential time-constant alphas: ~2.4s phrase window vs ~14s section baseline.
      const aMed = 1 - Math.exp(-dt / 2.4);
      const aSlow = 1 - Math.exp(-dt / 14.0);
      blendFp(medium, cur, aMed);
      blendFp(slow, cur, aSlow);

      elapsed += dt;
      sectionElapsed += dt;
      cooldown = Math.max(0, cooldown - dt);
      transition = Math.max(0, transition - dt * 0.65);

      const dist = fpDistance(medium, slow);
      energyDelta = medium.level - slow.level;
      novelty = clamp01(dist * 2.2);

      // Cumulative musical tension: rises smoothly when phrase energy & brightness climb,
      // decays gently during sparse passages, never flickers on individual beats.
      const buildDrive = clamp01(
        medium.level * 0.55 +
        Math.max(0, energyDelta) * 1.4 +
        medium.centroid * 0.25 +
        (frame.onset > 0.35 ? 0.08 : 0),
      );
      const tensionTau = buildDrive > tension ? 4.5 : 7.5;
      tension = clamp01(tension + (buildDrive - tension) * (1 - Math.exp(-dt / tensionTau)));

      // Section transition detector: requires sustained spectral novelty (~0.35s) and cooldown elapsed.
      const threshold = 0.26 / sens;
      let justChanged = false;
      if (elapsed > 3.5 && cooldown <= 0 && (medium.level > 0.04 || slow.level > 0.06)) {
        if (dist > threshold) {
          holdAbove += dt;
          if (holdAbove >= 0.35) {
            fireSectionChange();
            justChanged = true;
          }
        } else {
          holdAbove = Math.max(0, holdAbove - dt * 1.5);
        }
      } else {
        holdAbove = 0;
      }

      if (medium.level < 0.035 && cur.level < 0.05) {
        phase = 'still';
      } else if (transition > 0.45 && energyDelta > 0.05) {
        phase = 'drop';
      } else if (medium.level > 0.52 || (tension > 0.62 && energyDelta >= -0.02)) {
        phase = 'chorus';
      } else if (energyDelta > 0.045 || (tension > 0.35 && cur.level > medium.level)) {
        phase = 'build';
      } else {
        phase = 'verse';
      }

      return currentSnapshot(justChanged);
    },
    manualReset(): SongFormSnapshot {
      fireSectionChange();
      tension = Math.min(tension, 0.2);
      return currentSnapshot(true);
    },
    snapshot(): SongFormSnapshot {
      return currentSnapshot(false);
    },
    reset() {
      medium = zeroFp();
      slow = zeroFp();
      primed = false;
      elapsed = 0;
      sectionElapsed = 0;
      cooldown = 0;
      tension = 0;
      transition = 0;
      sectionId = 0;
      novelty = 0;
      energyDelta = 0;
      phase = 'still';
      holdAbove = 0;
    },
  };
}
