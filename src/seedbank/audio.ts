export const SPECTRUM_BINS = 64;
export const MOTION_WIDTH = 96;
export const MOTION_HEIGHT = 72;

/** Explicit, bounded camera/crowd motion & detail field passed into the renderer per frame.
 * Zero DOM or MediaStream dependencies; purely local RGBA motion/camera grids + summary scalars. */
export type MotionFrame = {
  /** Overall motion energy across the frame in [0, 1]. */
  energy: number;
  /** Sudden movement surge / jump / clap impulse in [0, 1]. */
  surge: number;
  /** Weighted center-of-motion X in [0, 1]. */
  cx: number;
  /** Weighted center-of-motion Y in [0, 1] (UV space: 0 bottom, 1 top). */
  cy: number;
  /** Whether a motion source is active (0 or 1). */
  active: number;
  /** Mean horizontal sweep direction in [-1, 1] (left = -1, right = +1). */
  sweepX?: number;
  /** Mean vertical sweep direction in [-1, 1] (down = -1, up = +1). */
  sweepY?: number;
  /** Spatial spread of motion across the frame in [0, 1] (0 = focused solo, 1 = wide crowd). */
  spread?: number;
  /** Sustained stillness factor in [0, 1] (ramps up when room freezes, shatters on movement). */
  stillness?: number;
  /** Monotonic camera frame counter so the GPU skips redundant texture uploads. */
  frameId?: number;
  /** 96×72×4 RGBA Uint8Array: R=magnitude, G=0.5+vx*0.5, B=0.5+vy*0.5, A=presence. */
  field?: Uint8Array;
  /** 96×72×4 RGBA Uint8Array: R=auto-leveled luma, G=Sobel edge, B=foreground delta, A=contrast. */
  camera?: Uint8Array;
};

export const IDLE_MOTION: Readonly<MotionFrame> = Object.freeze({
  energy: 0, surge: 0, cx: 0.5, cy: 0.5, active: 0, sweepX: 0, sweepY: 0, spread: 0, stillness: 0,
});

/** Explicit, bounded audio features passed into the renderer per frame.
 * Kept strictly separate from validated recipes so saved studies remain
 * deterministic and portable when no audio source is attached. */
export type AudioFrame = {
  /** Low-frequency energy (~20–180 Hz), normalized to [0, 1]. */
  bass: number;
  /** Mid-frequency energy (~180–2000 Hz), normalized to [0, 1]. */
  mid: number;
  /** High-frequency energy (~2–12 kHz), normalized to [0, 1]. */
  treble: number;
  /** Transient onset/beat impulse envelope, normalized to [0, 1]. */
  onset: number;
  /** Overall loudness level, normalized to [0, 1]. */
  level: number;
  /** Normalized spectral brightness/centroid in [0, 1]. */
  centroid: number;
  /** Optional 64-bin normalized [0, 1] spectrum for GPU frequency-row reactivity. */
  spectrum?: readonly number[] | Float32Array;
  /** Slow cumulative musical build / tension over 4–16 bars in [0, 1]. */
  tension?: number;
  /** Monotonic age within the current song section in [0, 1]. */
  sectionAge?: number;
  /** Monotonic integer section counter (increments on verse/chorus transitions). */
  sectionId?: number;
  /** Decaying transition pulse in [0, 1] when a major song section change occurs. */
  transition?: number;
};

/** Optional normalized canvas pointer interaction (zero when idle). */
export type PointerState = {
  /** Normalized X in [0, 1] (0 = left, 1 = right). */
  x: number;
  /** Normalized Y in [0, 1] (0 = bottom, 1 = top, matching UV). */
  y: number;
  /** Clamped velocity X in [-1, 1]. */
  vx: number;
  /** Clamped velocity Y in [-1, 1]. */
  vy: number;
  /** Interaction strength in [0, 1] (0 = idle, 1 = active drag). */
  active: number;
};

export const IDLE_POINTER: Readonly<PointerState> = Object.freeze({ x: 0.5, y: 0.5, vx: 0, vy: 0, active: 0 });

export type DeckBlendMode = 'bayer' | 'stipple' | 'luma' | 'xor';
export const deckBlendModes: readonly { id: DeckBlendMode; label: string; index: number }[] = [
  { id: 'bayer', label: 'Bayer mask', index: 0 },
  { id: 'stipple', label: 'Stipple mask', index: 1 },
  { id: 'luma', label: 'Luma key', index: 2 },
  { id: 'xor', label: 'Hard split', index: 3 },
];
export const deckBlendIndex = (mode?: DeckBlendMode): number =>
  deckBlendModes.find(m => m.id === mode)?.index ?? 0;

export type VideoMixMode = 'off' | 'fg-key' | 'luma-key' | 'edge-inlay' | 'channel-weave' | 'video-deck' | 'deck-matte';
export const videoMixModes: readonly { id: VideoMixMode; label: string; index: number }[] = [
  { id: 'off', label: 'Off', index: 0 },
  { id: 'fg-key', label: 'Foreground key', index: 1 },
  { id: 'luma-key', label: 'Luma split', index: 2 },
  { id: 'edge-inlay', label: 'Edge inlay', index: 3 },
  { id: 'channel-weave', label: 'Channel weave', index: 4 },
  { id: 'video-deck', label: 'Video deck', index: 5 },
  { id: 'deck-matte', label: 'Deck matte', index: 6 },
];
export const videoMixIndex = (mode?: VideoMixMode): number =>
  videoMixModes.find(m => m.id === mode)?.index ?? 0;

export type SedimentMode = 'off' | 'crystallize' | 'layer' | 'erode';
export const sedimentModes: readonly { id: SedimentMode; label: string; index: number }[] = [
  { id: 'off', label: 'Off', index: 0 },
  { id: 'crystallize', label: 'Crystallize', index: 1 },
  { id: 'layer', label: 'Layer strata', index: 2 },
  { id: 'erode', label: 'Erode carve', index: 3 },
];
export const sedimentModeIndex = (mode?: SedimentMode): number =>
  sedimentModes.find(m => m.id === mode)?.index ?? 0;

export type DitherMode = 'default' | 'bayer4' | 'bayer8' | 'stipple' | 'diagonal' | 'threshold';

export const ditherModes: readonly { id: DitherMode; label: string; index: number }[] = [
  { id: 'default', label: 'Study default', index: 0 },
  { id: 'bayer4', label: 'Bayer 4×4', index: 1 },
  { id: 'bayer8', label: 'Bayer 8×8', index: 2 },
  { id: 'stipple', label: 'Stipple (IGN)', index: 3 },
  { id: 'diagonal', label: 'Diagonal screen', index: 4 },
  { id: 'threshold', label: 'Hard threshold', index: 5 },
];

export const ditherModeIndex = (mode?: DitherMode): number =>
  ditherModes.find(m => m.id === mode)?.index ?? 0;

/** Optional live modulation offsets applied to GPU uniforms without resetting simulation state. */
export type LiveAudioPatch = {
  /** Additive offset to intensity uniform (clamped safely to [0.1, 2.4]). */
  intensityDelta?: number;
  /** Additive offset to detail uniform (clamped safely to [0, 1]). */
  detailDelta?: number;
  /** Integer palette role rotation offset (0..palette.length - 1). */
  roleShift?: number;
  /** Live output dither screen override (separate from saved recipe). */
  ditherMode?: DitherMode;
  /** Optional live hex color override (e.g. OKLCH morph), never mutates saved recipe. */
  overridePalette?: readonly string[];
  /** Optional interactive canvas pointer state (zero when idle). */
  pointer?: Partial<PointerState> | null;
  /** Optional Deck A / Deck B dithered crossfade mix in [0, 1]. */
  deckMix?: number;
  /** Optional Deck A / Deck B crisp composite mode. */
  deckBlend?: DeckBlendMode;
  /** Optional local webcam / crowd motion field (zero when camera is off). */
  motion?: Partial<MotionFrame> | null;
  /** Optional universal video × shader channel mix strength in [0, 1]. */
  videoMix?: number;
  /** Optional universal video × shader channel mix mode. */
  videoMixMode?: VideoMixMode;
  /** Optional cumulative long-memory sediment persistence in [0, 1]. */
  sediment?: number;
  /** Optional cumulative sediment mode. */
  sedimentMode?: SedimentMode;
  /** Monotonic counter; incrementing cleanly resets/cleaves the sediment buffer. */
  sedimentReset?: number;
};

export const SILENT_AUDIO: Readonly<AudioFrame> = Object.freeze({
  bass: 0,
  mid: 0,
  treble: 0,
  onset: 0,
  level: 0,
  centroid: 0,
  tension: 0,
  sectionAge: 0,
  sectionId: 0,
  transition: 0,
});

const unit = (value: unknown) =>
  typeof value === 'number' && Number.isFinite(value) ? Math.max(0, Math.min(1, value)) : 0;

const signed = (value: unknown) =>
  typeof value === 'number' && Number.isFinite(value) ? Math.max(-1, Math.min(1, value)) : 0;

/** Validates and clamps an external motion frame to GPU-safe ranges. */
export function sanitizeMotion(input?: Partial<MotionFrame> | null): MotionFrame {
  if (!input || typeof input !== 'object') return { ...IDLE_MOTION };
  const expected = MOTION_WIDTH * MOTION_HEIGHT * 4;
  return {
    energy: unit(input.energy),
    surge: unit(input.surge),
    cx: unit(input.cx),
    cy: unit(input.cy),
    active: unit(input.active),
    sweepX: signed(input.sweepX),
    sweepY: signed(input.sweepY),
    spread: unit(input.spread),
    stillness: unit(input.stillness),
    frameId: typeof input.frameId === 'number' && Number.isFinite(input.frameId) ? Math.trunc(input.frameId) : undefined,
    field: input.field instanceof Uint8Array && input.field.length === expected ? input.field : undefined,
    camera: input.camera instanceof Uint8Array && input.camera.length === expected ? input.camera : undefined,
  };
}

/** Validates and clamps an external pointer state to GPU-safe ranges. */
export function sanitizePointer(input?: Partial<PointerState> | null): PointerState {
  if (!input || typeof input !== 'object') return { ...IDLE_POINTER };
  return {
    x: unit(input.x),
    y: unit(input.y),
    vx: signed(input.vx),
    vy: signed(input.vy),
    active: unit(input.active),
  };
}

/** Validates and clamps an external audio frame to finite [0, 1] GPU-safe scalars. */
export function sanitizeAudio(input?: Partial<AudioFrame> | null): AudioFrame {
  if (!input || typeof input !== 'object') return { ...SILENT_AUDIO };
  const out: AudioFrame = {
    bass: unit(input.bass),
    mid: unit(input.mid),
    treble: unit(input.treble),
    onset: unit(input.onset),
    level: unit(input.level),
    centroid: unit(input.centroid),
    tension: unit(input.tension),
    sectionAge: unit(input.sectionAge),
    sectionId: typeof input.sectionId === 'number' && Number.isFinite(input.sectionId) ? ((Math.trunc(input.sectionId) % 1024) + 1024) % 1024 : 0,
    transition: unit(input.transition),
  };
  if (input.spectrum && input.spectrum.length > 0) {
    const bins = new Float32Array(SPECTRUM_BINS);
    const len = Math.min(SPECTRUM_BINS, input.spectrum.length);
    for (let i = 0; i < len; i++) bins[i] = unit(input.spectrum[i]);
    out.spectrum = bins;
  }
  return out;
}

const HEX = /^#[0-9a-f]{6}$/i;

/** Clamps optional live modulation patch values before they touch GPU uniforms. */
export function sanitizeLivePatch(input?: LiveAudioPatch | null): {
  intensityDelta: number; detailDelta: number; roleShift: number; ditherMode: DitherMode;
  overridePalette?: string[]; pointer: PointerState; deckMix: number; deckBlend: DeckBlendMode;
  motion: MotionFrame; videoMix: number; videoMixMode: VideoMixMode;
  sediment: number; sedimentMode: SedimentMode; sedimentReset: number;
} {
  if (!input || typeof input !== 'object') {
    return {
      intensityDelta: 0, detailDelta: 0, roleShift: 0, ditherMode: 'default',
      pointer: { ...IDLE_POINTER }, deckMix: 0, deckBlend: 'bayer', motion: { ...IDLE_MOTION },
      videoMix: 0, videoMixMode: 'off', sediment: 0, sedimentMode: 'off', sedimentReset: 0,
    };
  }
  const intensityDelta = typeof input.intensityDelta === 'number' && Number.isFinite(input.intensityDelta)
    ? Math.max(-1.5, Math.min(1.5, input.intensityDelta))
    : 0;
  const detailDelta = typeof input.detailDelta === 'number' && Number.isFinite(input.detailDelta)
    ? Math.max(-1, Math.min(1, input.detailDelta))
    : 0;
  const roleShift = typeof input.roleShift === 'number' && Number.isFinite(input.roleShift)
    ? Math.trunc(input.roleShift)
    : 0;
  const ditherMode: DitherMode = ditherModes.some(m => m.id === input.ditherMode) ? input.ditherMode! : 'default';
  const overridePalette = Array.isArray(input.overridePalette) && input.overridePalette.length >= 2 && input.overridePalette.length <= 5 && input.overridePalette.every(c => typeof c === 'string' && HEX.test(c))
    ? [...input.overridePalette]
    : undefined;
  const pointer = sanitizePointer(input.pointer);
  const deckMix = unit(input.deckMix);
  const deckBlend: DeckBlendMode = deckBlendModes.some(m => m.id === input.deckBlend) ? input.deckBlend! : 'bayer';
  const motion = sanitizeMotion(input.motion);
  const videoMix = unit(input.videoMix);
  const videoMixMode: VideoMixMode = videoMixModes.some(m => m.id === input.videoMixMode) ? input.videoMixMode! : 'off';
  const sediment = unit(input.sediment);
  const sedimentMode: SedimentMode = sedimentModes.some(m => m.id === input.sedimentMode) ? input.sedimentMode! : 'off';
  const sedimentReset = typeof input.sedimentReset === 'number' && Number.isFinite(input.sedimentReset) ? Math.trunc(input.sedimentReset) : 0;
  return {
    intensityDelta, detailDelta, roleShift, ditherMode, overridePalette, pointer, deckMix, deckBlend, motion,
    videoMix, videoMixMode, sediment, sedimentMode, sedimentReset,
  };
}
