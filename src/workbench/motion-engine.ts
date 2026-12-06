import { IDLE_MOTION, MOTION_HEIGHT, MOTION_WIDTH, sanitizeMotion, type MotionFrame } from '../seedbank/audio.ts';
import { maxChroma, oklchToHex } from './oklab.ts';

export type MotionSourceKind = 'off' | 'webcam' | 'video' | 'screen' | 'demo';

export type MotionSettings = {
  /** Motion sensitivity multiplier (0.3–3.0). */
  sensitivity: number;
  /** Mirror camera horizontally (natural for front-facing POC; off for crowd/stage). */
  mirror: boolean;
  /** Route overall motion energy to shader playback speed surge. */
  motionToSpeed: boolean;
  /** Route motion surge (jumps/claps/waves) to live intensity bloom. */
  motionToIntensity: boolean;
  /** Morph palette live toward the dominant room/stage lighting hue in OKLCH. */
  roomColorSync: boolean;
};

export const defaultMotionSettings: MotionSettings = {
  sensitivity: 1.4,
  mirror: true,
  motionToSpeed: true,
  motionToIntensity: true,
  roomColorSync: false,
};

export type MotionTracker = {
  avgEnergy: number;
  surgeEnv: number;
  cx: number;
  cy: number;
  sweepX: number;
  sweepY: number;
  spread: number;
  stillness: number;
  frameId: number;
  lumaLo: number;
  lumaHi: number;
};

export const createMotionTracker = (): MotionTracker => ({
  avgEnergy: 0, surgeEnv: 0, cx: 0.5, cy: 0.5, sweepX: 0, sweepY: 0, spread: 0, stillness: 0, frameId: 0, lumaLo: 0.08, lumaHi: 0.92,
});

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
const clamp11 = (v: number) => Math.max(-1, Math.min(1, v));

/** Pure optical-flow + Sobel edge + foreground background-subtraction solver on a 96×72 grid.
 * Encodes RGBA bytes in UV orientation (y=0 bottom, y=height-1 top):
 * - outRgba:   R = motion mag, G = 0.5 + vx*0.5, B = 0.5 + vy*0.5, A = persistent presence
 * - outCamera: R = auto-leveled luma, G = Sobel edge, B = foreground delta, A = local contrast */
export function computeMotionField(
  prevLuma: Float32Array,
  currLuma: Float32Array,
  presence: Float32Array,
  outRgba: Uint8Array,
  width: number,
  height: number,
  sensitivity: number,
  tracker: MotionTracker,
  bgLuma?: Float32Array,
  outCamera?: Uint8Array,
  bgLocked = false,
): MotionFrame {
  const sens = Math.max(0.2, Math.min(4, sensitivity));
  let sumMag = 0, weightX = 0, weightY = 0, sumVx = 0, sumVy = 0, sumSqX = 0, sumSqY = 0;
  const total = width * height;
  const noiseFloor = 0.018;

  // Fast min/max luminance scan (stride 4) for smooth auto-contrast leveling.
  let minL = 1, maxL = 0;
  for (let i = 0; i < total; i += 4) {
    const l = currLuma[i];
    if (l < minL) minL = l;
    if (l > maxL) maxL = l;
  }
  tracker.lumaLo = tracker.lumaLo * 0.9 + minL * 0.1;
  tracker.lumaHi = tracker.lumaHi * 0.9 + Math.max(minL + 0.12, maxL) * 0.1;
  const invRange = 1 / Math.max(0.12, tracker.lumaHi - tracker.lumaLo);

  for (let y = 0; y < height; y++) {
    const yUp = y > 0 ? y - 1 : 0;
    const yDn = y < height - 1 ? y + 1 : height - 1;
    const row = y * width;
    const rowUp = yUp * width;
    const rowDn = yDn * width;
    const uvRow = height - 1 - y;
    for (let x = 0; x < width; x++) {
      const i = row + x;
      const xL = x > 0 ? x - 1 : 0;
      const xR = x < width - 1 ? x + 1 : width - 1;
      const l = currLuma[i];
      const dt = l - prevLuma[i];
      const rawMag = Math.max(0, Math.abs(dt) - noiseFloor) * sens * 4.5;
      const mag = clamp01(rawMag);

      // Single-pass gradient optical flow.
      const dx = (currLuma[row + xR] - currLuma[row + xL]) * 0.5;
      const dy = (currLuma[rowDn + x] - currLuma[rowUp + x]) * 0.5;
      const denom = dx * dx + dy * dy + 0.014;
      const vx = mag > 0.02 ? clamp11((-dt * dx / denom) * sens * 0.7) : 0;
      const vy = mag > 0.02 ? clamp11((dt * dy / denom) * sens * 0.7) : 0;

      // Adaptive background model: learns slowly when still, freezes on motion or when stage background is locked.
      let fg = mag;
      if (bgLuma) {
        if (!bgLocked) {
          const bgRate = mag < 0.06 ? 0.015 : 0.0015;
          bgLuma[i] += (l - bgLuma[i]) * bgRate;
        }
        fg = clamp01(Math.max(0, Math.abs(l - bgLuma[i]) - 0.045) * 4.2);
      }

      // Persistent presence combines motion + subtle foreground silhouette.
      const nextPres = Math.max(presence[i] * 0.915, mag, fg * 0.65);
      presence[i] = nextPres;

      const outIdx = (uvRow * width + x) * 4;
      outRgba[outIdx] = Math.round(mag * 255);
      outRgba[outIdx + 1] = Math.round((vx * 0.5 + 0.5) * 255);
      outRgba[outIdx + 2] = Math.round((vy * 0.5 + 0.5) * 255);
      outRgba[outIdx + 3] = Math.round(nextPres * 255);

      if (outCamera) {
        // 3×3 Sobel edge magnitude for crisp facial/hand/body contours.
        const gx =
          -currLuma[rowUp + xL] + currLuma[rowUp + xR]
          - 2 * currLuma[row + xL] + 2 * currLuma[row + xR]
          - currLuma[rowDn + xL] + currLuma[rowDn + xR];
        const gy =
          -currLuma[rowUp + xL] - 2 * currLuma[rowUp + x] - currLuma[rowUp + xR]
          + currLuma[rowDn + xL] + 2 * currLuma[rowDn + x] + currLuma[rowDn + xR];
        const edge = clamp01(Math.hypot(gx, gy) * 1.35);
        const leveled = clamp01((l - tracker.lumaLo) * invRange);
        const contrast = clamp01(Math.abs(leveled - 0.5) * 2);
        outCamera[outIdx] = Math.round(leveled * 255);
        outCamera[outIdx + 1] = Math.round(edge * 255);
        outCamera[outIdx + 2] = Math.round(fg * 255);
        outCamera[outIdx + 3] = Math.round(contrast * 255);
      }

      sumMag += mag;
      if (mag > 0.05) {
        const nu = (x + 0.5) / width;
        const nv = (uvRow + 0.5) / height;
        weightX += nu * mag;
        weightY += nv * mag;
        sumVx += vx * mag;
        sumVy += vy * mag;
        sumSqX += nu * nu * mag;
        sumSqY += nv * nv * mag;
      }
    }
  }

  tracker.frameId += 1;
  const energy = clamp01((sumMag / Math.max(1, total)) * 4.4);
  const flux = Math.max(0, energy - tracker.avgEnergy * 1.18);
  tracker.avgEnergy = tracker.avgEnergy * 0.9 + energy * 0.1;
  tracker.surgeEnv = Math.max(tracker.surgeEnv * 0.84, clamp01(flux * 5.2));
  if (sumMag > 0.4) {
    const targetCx = weightX / sumMag;
    const targetCy = weightY / sumMag;
    tracker.cx = tracker.cx * 0.72 + targetCx * 0.28;
    tracker.cy = tracker.cy * 0.72 + targetCy * 0.28;
    tracker.sweepX = tracker.sweepX * 0.72 + clamp11((sumVx / sumMag) * 1.8) * 0.28;
    tracker.sweepY = tracker.sweepY * 0.72 + clamp11((sumVy / sumMag) * 1.8) * 0.28;
    const varX = Math.max(0, sumSqX / sumMag - targetCx * targetCx);
    const varY = Math.max(0, sumSqY / sumMag - targetCy * targetCy);
    const rawSpread = clamp01(Math.hypot(Math.sqrt(varX), Math.sqrt(varY)) * 2.7);
    tracker.spread = tracker.spread * 0.8 + rawSpread * 0.2;
  } else {
    tracker.sweepX *= 0.85;
    tracker.sweepY *= 0.85;
    tracker.spread *= 0.9;
  }
  if (energy < 0.06) {
    tracker.stillness = Math.min(1, tracker.stillness + 0.025);
  } else {
    tracker.stillness = Math.max(0, tracker.stillness * Math.max(0, 1 - energy * 1.8));
  }

  return sanitizeMotion({
    energy,
    surge: tracker.surgeEnv,
    cx: tracker.cx,
    cy: tracker.cy,
    active: 1,
    sweepX: tracker.sweepX,
    sweepY: tracker.sweepY,
    spread: tracker.spread,
    stillness: tracker.stillness,
    frameId: tracker.frameId,
    field: outRgba,
    camera: outCamera,
  });
}

/** Extracts a high-contrast 5-color OKLCH palette harmonized to the dominant room/stage lighting. */
export function buildRoomPalette(rgba: Uint8ClampedArray): string[] {
  let sumR = 0, sumG = 0, sumB = 0, weight = 0;
  for (let i = 0; i < rgba.length; i += 24) {
    const r = rgba[i] / 255, g = rgba[i + 1] / 255, b = rgba[i + 2] / 255;
    const sat = Math.max(r, g, b) - Math.min(r, g, b);
    const w = 0.15 + sat * 3.5;
    sumR += r * w; sumG += g * w; sumB += b * w; weight += w;
  }
  const r = weight > 0 ? sumR / weight : 0.4;
  const g = weight > 0 ? sumG / weight : 0.45;
  const b = weight > 0 ? sumB / weight : 0.55;
  const hue = (Math.atan2(Math.sqrt(3) * (g - b), 2 * r - g - b) * 180 / Math.PI + 360) % 360;
  const at = (L: number, relC: number, h: number) => {
    const hh = ((h % 360) + 360) % 360;
    return oklchToHex(L, maxChroma(L, hh) * relC, hh);
  };
  return [
    at(0.14, 0.34, hue + 180),
    at(0.66, 0.94, hue),
    at(0.94, 0.14, hue + 30),
    at(0.42, 0.52, hue + 20),
    at(0.84, 0.92, hue + 145),
  ];
}

/** Deterministic simulated performer + crowd choreography for POC testing without a camera. */
export function sampleDemoMotion(timeSec: number, outRgba: Uint8Array, sensitivity: number, outCamera?: Uint8Array, frameId = 0): MotionFrame {
  const sens = Math.max(0.2, Math.min(4, sensitivity));
  const ax = 0.5 + Math.sin(timeSec * 0.85) * 0.28;
  const ay = 0.48 + Math.cos(timeSec * 1.25) * 0.16;
  const avx = Math.cos(timeSec * 0.85) * 0.75;
  const avy = -Math.sin(timeSec * 1.25) * 0.55;
  const bx = 0.5 + Math.cos(timeSec * 1.35 + 1.2) * 0.34;
  const by = 0.52 + Math.sin(timeSec * 0.95 + 0.6) * 0.22;
  const bvx = -Math.sin(timeSec * 1.35 + 1.2) * 0.85;
  const bvy = Math.cos(timeSec * 0.95 + 0.6) * 0.65;
  const surge = Math.pow(Math.max(0, Math.sin(timeSec * 2.1)), 12);

  let sumMag = 0;
  for (let y = 0; y < MOTION_HEIGHT; y++) {
    const v = (y + 0.5) / MOTION_HEIGHT;
    for (let x = 0; x < MOTION_WIDTH; x++) {
      const u = (x + 0.5) / MOTION_WIDTH;
      const dA = Math.hypot((u - ax) * 1.3, v - ay);
      const dB = Math.hypot((u - bx) * 1.3, v - by);
      const wA = Math.exp(-dA * dA * 24);
      const wB = Math.exp(-dB * dB * 30);
      const mag = clamp01((wA * 0.85 + wB * 0.7 + surge * 0.35 * Math.max(wA, wB)) * sens * 0.85);
      const pres = clamp01(Math.max(Math.exp(-dA * dA * 12), Math.exp(-dB * dB * 15)));
      const vx = clamp11((avx * wA + bvx * wB) / (wA + wB + 0.05));
      const vy = clamp11((avy * wA + bvy * wB) / (wA + wB + 0.05));
      const idx = (y * MOTION_WIDTH + x) * 4;
      outRgba[idx] = Math.round(mag * 255);
      outRgba[idx + 1] = Math.round((vx * 0.5 + 0.5) * 255);
      outRgba[idx + 2] = Math.round((vy * 0.5 + 0.5) * 255);
      outRgba[idx + 3] = Math.round(pres * 255);
      if (outCamera) {
        const edge = clamp01(Math.exp(-Math.pow((dA - 0.16) * 16, 2)) + Math.exp(-Math.pow((dB - 0.14) * 18, 2)));
        const luma = clamp01(0.18 + pres * 0.72 + edge * 0.2);
        outCamera[idx] = Math.round(luma * 255);
        outCamera[idx + 1] = Math.round(edge * 255);
        outCamera[idx + 2] = Math.round(pres * 255);
        outCamera[idx + 3] = Math.round(Math.abs(luma - 0.5) * 2 * 255);
      }
      sumMag += mag;
    }
  }
  const energy = clamp01((sumMag / (MOTION_WIDTH * MOTION_HEIGHT)) * 3.8);
  const sweepX = clamp11((avx + bvx) * 0.55);
  const sweepY = clamp11((avy + bvy) * 0.55);
  const spread = clamp01(Math.hypot(ax - bx, ay - by) * 1.4);
  return sanitizeMotion({ energy, surge, cx: ax, cy: ay, active: 1, sweepX, sweepY, spread, stillness: 0, frameId, field: outRgba, camera: outCamera });
}

export type CameraDevice = { deviceId: string; label: string };

export type MotionEngine = {
  readonly source: MotionSourceKind;
  readonly active: boolean;
  readonly resolution: string;
  readonly devices: CameraDevice[];
  readonly selectedDeviceId: string;
  readonly fileName: string;
  readonly bgLocked: boolean;
  readonly previewLuma: Float32Array;
  readonly stream: MediaStream | null;
  readonly videoElement: HTMLVideoElement | null;
  readonly roomPalette: string[];
  startWebcam(mirror: boolean, deviceId?: string): Promise<CameraDevice[]>;
  startVideoFile(file: File, mirror: boolean): Promise<void>;
  startScreen(mirror: boolean): Promise<void>;
  startDemo(): void;
  lockBackground(): void;
  unlockBackground(): void;
  setMirror(mirror: boolean): void;
  stop(): void;
  sample(sensitivity: number, nowSec: number): MotionFrame;
  dispose(): void;
};

/** Local browser webcam, video clip & demo optical-flow engine. Raw video stays strictly in memory. */
export function createMotionEngine(): MotionEngine {
  let source: MotionSourceKind = 'off';
  let mirror = true;
  let stream: MediaStream | null = null;
  let video: HTMLVideoElement | null = null;
  let videoUrl: string | null = null;
  let fileName = '';
  let canvas: HTMLCanvasElement | null = null;
  let ctx: CanvasRenderingContext2D | null = null;
  let devices: CameraDevice[] = [];
  let selectedDeviceId = '';
  let bgLocked = false;
  let roomPalette: string[] = ['#0e131e', '#4ee6d4', '#f6f5ea', '#243c66', '#ff6e54'];
  const total = MOTION_WIDTH * MOTION_HEIGHT;
  let prevLuma = new Float32Array(total);
  let currLuma = new Float32Array(total);
  const bgLuma = new Float32Array(total);
  const presence = new Float32Array(total);
  const outRgba = new Uint8Array(total * 4);
  const outCamera = new Uint8Array(total * 4);
  let demoFrameId = 0;
  let hasPrev = false;
  let lastSampleSec = -1;
  let blackFrames = 0;
  let lastFrame: MotionFrame = { ...IDLE_MOTION };
  const tracker = createMotionTracker();

  const stopCamera = () => {
    if (stream) { stream.getTracks().forEach(t => t.stop()); stream = null; }
    if (video) {
      video.pause();
      video.srcObject = null;
      video.src = '';
      video.remove();
      video = null;
    }
    if (videoUrl) { URL.revokeObjectURL(videoUrl); videoUrl = null; }
    fileName = '';
    hasPrev = false;
    bgLocked = false;
    lastSampleSec = -1;
    blackFrames = 0;
    lastFrame = { ...IDLE_MOTION };
    currLuma.fill(0);
    prevLuma.fill(0);
    presence.fill(0);
    source = 'off';
  };

  const ensureCanvas = () => {
    if (!canvas) {
      canvas = document.createElement('canvas');
      canvas.width = MOTION_WIDTH;
      canvas.height = MOTION_HEIGHT;
      ctx = canvas.getContext('2d', { willReadFrequently: true });
    }
  };

  const mountHiddenVideo = () => {
    const v = document.createElement('video');
    v.muted = true;
    v.playsInline = true;
    v.autoplay = true;
    v.setAttribute('muted', '');
    v.setAttribute('playsinline', '');
    v.setAttribute('autoplay', '');
    Object.assign(v.style, {
      position: 'fixed', right: '8px', bottom: '8px', width: '96px', height: '72px',
      opacity: '0.02', pointerEvents: 'none', zIndex: '1',
    });
    document.body.appendChild(v);
    return v;
  };

  return {
    get source() { return source; },
    get active() { return source !== 'off'; },
    get devices() { return devices; },
    get selectedDeviceId() { return selectedDeviceId; },
    get fileName() { return fileName; },
    get bgLocked() { return bgLocked; },
    get previewLuma() { return currLuma; },
    get stream() { return stream; },
    get videoElement() { return video; },
    get roomPalette() { return roomPalette; },
    get resolution() {
      if (source === 'demo') return `Demo ${MOTION_WIDTH}×${MOTION_HEIGHT}`;
      if (source === 'video') return fileName ? `${fileName}` : 'Video clip';
      if (source === 'screen') return video && video.videoWidth > 0 ? `Screen · ${video.videoWidth}×${video.videoHeight}` : 'Screen capture';
      const label = devices.find(d => d.deviceId === selectedDeviceId)?.label || '';
      const short = label ? `${label} · ` : '';
      if (blackFrames > 25) return `${short}Camera image is black — pick another camera`;
      if (video && video.videoWidth > 0) return `${short}${video.videoWidth}×${video.videoHeight}`;
      return source === 'webcam' ? 'Starting camera…' : '';
    },
    async startWebcam(initialMirror: boolean, deviceId?: string) {
      stopCamera();
      mirror = initialMirror;
      if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getUserMedia) {
        throw new Error('Webcam capture is unavailable in this browser.');
      }
      const videoConstraint: boolean | MediaTrackConstraints = deviceId
        ? { deviceId: { exact: deviceId } }
        : true;
      stream = await navigator.mediaDevices.getUserMedia({ video: videoConstraint, audio: false });
      const activeTrack = stream.getVideoTracks()[0];
      selectedDeviceId = activeTrack?.getSettings?.().deviceId ?? deviceId ?? '';
      if (navigator.mediaDevices.enumerateDevices) {
        const list = await navigator.mediaDevices.enumerateDevices();
        devices = list
          .filter(d => d.kind === 'videoinput')
          .map((d, i) => ({ deviceId: d.deviceId, label: d.label || `Camera ${i + 1}` }));
      }
      const v = mountHiddenVideo();
      v.srcObject = stream;
      await v.play();
      video = v;
      ensureCanvas();
      hasPrev = false;
      lastSampleSec = -1;
      blackFrames = 0;
      source = 'webcam';
      return devices;
    },
    async startVideoFile(file: File, initialMirror: boolean) {
      stopCamera();
      mirror = initialMirror;
      videoUrl = URL.createObjectURL(file);
      const v = mountHiddenVideo();
      v.loop = true;
      v.crossOrigin = 'anonymous';
      v.src = videoUrl;
      await v.play();
      video = v;
      fileName = file.name;
      ensureCanvas();
      hasPrev = false;
      lastSampleSec = -1;
      blackFrames = 0;
      source = 'video';
    },
    async startScreen(initialMirror: boolean) {
      stopCamera();
      mirror = initialMirror;
      if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getDisplayMedia) {
        throw new Error('Screen capture is unavailable in this browser.');
      }
      stream = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: false });
      const track = stream.getVideoTracks()[0];
      if (track) track.addEventListener('ended', () => { stopCamera(); }, { once: true });
      const v = mountHiddenVideo();
      v.srcObject = stream;
      await v.play();
      video = v;
      ensureCanvas();
      hasPrev = false;
      lastSampleSec = -1;
      blackFrames = 0;
      source = 'screen';
    },
    startDemo() {
      stopCamera();
      source = 'demo';
    },
    lockBackground() {
      if (hasPrev) {
        bgLuma.set(currLuma);
        bgLocked = true;
      }
    },
    unlockBackground() {
      bgLocked = false;
    },
    setMirror(next: boolean) { mirror = next; },
    stop() { stopCamera(); },
    sample(sensitivity: number, nowSec: number): MotionFrame {
      if (source === 'off') return { ...IDLE_MOTION };
      if (source === 'demo') {
        if (lastSampleSec >= 0 && nowSec - lastSampleSec < 0.033) return lastFrame;
        lastSampleSec = nowSec;
        lastFrame = sampleDemoMotion(nowSec, outRgba, sensitivity, outCamera, ++demoFrameId);
        return lastFrame;
      }
      if (!video || !ctx || video.readyState < 2 || video.videoWidth === 0) return { ...IDLE_MOTION, active: 1 };
      if (hasPrev && lastSampleSec >= 0 && nowSec - lastSampleSec < 0.033) {
        return lastFrame;
      }
      lastSampleSec = nowSec;
      ctx.save();
      if (mirror) { ctx.translate(MOTION_WIDTH, 0); ctx.scale(-1, 1); }
      ctx.drawImage(video, 0, 0, MOTION_WIDTH, MOTION_HEIGHT);
      ctx.restore();
      const img = ctx.getImageData(0, 0, MOTION_WIDTH, MOTION_HEIGHT).data;
      let sumLuma = 0;
      for (let i = 0; i < total; i++) {
        const off = i * 4;
        const l = (img[off] * 0.299 + img[off + 1] * 0.587 + img[off + 2] * 0.114) / 255;
        currLuma[i] = l;
        sumLuma += l;
      }
      blackFrames = sumLuma / total < 0.004 ? blackFrames + 1 : 0;
      if (tracker.frameId % 8 === 0) roomPalette = buildRoomPalette(img);
      if (!hasPrev) {
        prevLuma.set(currLuma);
        bgLuma.set(currLuma);
        hasPrev = true;
        lastFrame = { ...IDLE_MOTION, active: 1 };
        return lastFrame;
      }
      lastFrame = computeMotionField(prevLuma, currLuma, presence, outRgba, MOTION_WIDTH, MOTION_HEIGHT, sensitivity, tracker, bgLuma, outCamera, bgLocked);
      const swap = prevLuma; prevLuma = currLuma; currLuma = swap;
      return lastFrame;
    },
    dispose() {
      stopCamera();
      canvas = null; ctx = null;
    },
  };
}
