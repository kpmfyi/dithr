import { SILENT_AUDIO, SPECTRUM_BINS, sanitizeAudio, type AudioFrame, type LiveAudioPatch } from '../seedbank/audio.ts';
import { createSongFormTracker, type SongFormSnapshot } from './song-form.ts';

export type AudioSourceKind = 'off' | 'synth' | 'mic' | 'file';

export type AudioRouting = {
  /** Input sensitivity multiplier (0.2–2.5). */
  gain: number;
  /** Bass -> intensity bloom (0–1). */
  bassToIntensity: number;
  /** Onset -> time surge multiplier (0–1). */
  onsetToSpeed: number;
  /** Treble -> detail shimmer (0–1). */
  trebleToDetail: number;
  /** Rotate palette roles on strong beat onsets without resetting feedback. */
  beatRoleShift: boolean;
  /** Built-in beat synth BPM (80–160). */
  synthBpm: number;
  /** Whether the built-in beat synth plays out loud through speakers. */
  synthAudible: boolean;
};

export const defaultAudioRouting: AudioRouting = {
  gain: 1.15,
  bassToIntensity: 0.65,
  onsetToSpeed: 0.55,
  trebleToDetail: 0.35,
  beatRoleShift: false,
  synthBpm: 124,
  synthAudible: true,
};

export type FeatureTracker = {
  avgEnergy: number;
  onsetEnv: number;
  strikeEnv: number;
};

export const createFeatureTracker = (): FeatureTracker => ({ avgEnergy: 0, onsetEnv: 0, strikeEnv: 0 });

const clamp01 = (n: number) => Math.max(0, Math.min(1, n));

/** Pure FFT spectrum -> normalized AudioFrame extractor (testable without Web Audio). */
export function extractAudioFeatures(
  bins: Uint8Array,
  sampleRate: number,
  tracker: FeatureTracker,
  gain = 1,
  spectrumOut?: Float32Array,
): AudioFrame {
  const n = bins.length;
  if (n === 0 || sampleRate <= 0) return { ...SILENT_AUDIO };
  const nyquist = sampleRate / 2;
  const binHz = nyquist / n;
  const bandAvg = (loHz: number, hiHz: number) => {
    const a = Math.max(0, Math.floor(loHz / binHz));
    const b = Math.min(n - 1, Math.ceil(hiHz / binHz));
    if (b < a) return 0;
    let sum = 0;
    for (let i = a; i <= b; i++) sum += bins[i] / 255;
    return sum / (b - a + 1);
  };
  const bassRaw = bandAvg(20, 180);
  const midRaw = bandAvg(180, 2000);
  const trebleRaw = bandAvg(2000, 12000);
  let weighted = 0, total = 0;
  for (let i = 0; i < n; i++) {
    const v = bins[i] / 255;
    weighted += v * (i / n);
    total += v;
  }
  const centroid = total > 0.001 ? clamp01(weighted / total * 2.2) : 0;
  const energy = bassRaw * 0.65 + midRaw * 0.35;
  const flux = Math.max(0, energy - tracker.avgEnergy * 1.12);
  tracker.avgEnergy = tracker.avgEnergy * 0.88 + energy * 0.12;
  tracker.onsetEnv = Math.max(tracker.onsetEnv * 0.78, clamp01(flux * 4.5 * gain));
  tracker.strikeEnv *= 0.86;
  const onset = clamp01(Math.max(tracker.onsetEnv, tracker.strikeEnv));
  const spec = spectrumOut && spectrumOut.length === SPECTRUM_BINS ? spectrumOut : new Float32Array(SPECTRUM_BINS);
  const loLog = Math.log(30), hiLog = Math.log(Math.min(14000, nyquist));
  for (let i = 0; i < SPECTRUM_BINS; i++) {
    const f0 = Math.exp(loLog + (hiLog - loLog) * (i / SPECTRUM_BINS));
    const f1 = Math.exp(loLog + (hiLog - loLog) * ((i + 1) / SPECTRUM_BINS));
    spec[i] = clamp01(Math.max(bandAvg(f0, f1) * gain, tracker.strikeEnv * (1 - i / SPECTRUM_BINS) * 0.75));
  }
  return sanitizeAudio({
    bass: clamp01(Math.max(bassRaw * gain, tracker.strikeEnv * 0.9)),
    mid: clamp01(Math.max(midRaw * gain, tracker.strikeEnv * 0.55)),
    treble: clamp01(Math.max(trebleRaw * gain, tracker.strikeEnv * 0.45)),
    onset,
    level: clamp01(Math.max((bassRaw * 0.45 + midRaw * 0.35 + trebleRaw * 0.2) * gain, tracker.strikeEnv * 0.85)),
    centroid,
    spectrum: spec,
  });
}

/** Pure patchbay evaluator: turns an AudioFrame + routing into GPU live patch + time-rate multiplier. */
export function evaluateAudioPatch(
  frame: AudioFrame,
  routing: AudioRouting,
  roleShift: number,
): { live: LiveAudioPatch; timeScale: number } {
  const intensityDelta = frame.bass * routing.bassToIntensity * 0.95 + frame.onset * routing.bassToIntensity * 0.35;
  const detailDelta = (frame.treble - 0.15) * routing.trebleToDetail * 0.55;
  const timeScale = 1 + frame.onset * routing.onsetToSpeed * 2.4 + frame.bass * routing.onsetToSpeed * 0.45;
  return {
    live: {
      intensityDelta,
      detailDelta,
      roleShift: routing.beatRoleShift ? roleShift : 0,
    },
    timeScale,
  };
}

export type AudioEngine = {
  readonly source: AudioSourceKind;
  readonly fileName: string;
  readonly active: boolean;
  startSynth(bpm: number, audible: boolean): Promise<void>;
  setSynthParams(bpm: number, audible: boolean): void;
  startMic(): Promise<void>;
  startFile(file: File): Promise<void>;
  stop(): void;
  strike(): void;
  sample(gain: number, sectionSensitivity?: number): AudioFrame;
  /** Returns latest multi-timescale song-form & section state. */
  getSongForm(): SongFormSnapshot;
  /** Manually trigger a clean phrase/section transition reset. */
  triggerSectionReset(): SongFormSnapshot;
  /** Returns live audio tracks for muxing into MediaRecorder video clips (empty if silent). */
  getAudioTracks(): MediaStreamTrack[];
  dispose(): void;
};

/** Browser Web Audio analyzer supporting built-in beat synth, mic/line-in, and audio files. */
export function createAudioEngine(): AudioEngine {
  let ctx: AudioContext | null = null;
  let analyser: AnalyserNode | null = null;
  let streamDest: MediaStreamAudioDestinationNode | null = null;
  let bins = new Uint8Array(512);
  const spectrumBuf = new Float32Array(SPECTRUM_BINS);
  let source: AudioSourceKind = 'off';
  let fileName = '';
  let micStream: MediaStream | null = null;
  let audioEl: HTMLAudioElement | null = null;
  let fileUrl: string | null = null;
  let sourceNode: AudioNode | null = null;
  let synthGain: GainNode | null = null;
  let synthOut: GainNode | null = null;
  let synthTimer: ReturnType<typeof setInterval> | null = null;
  let synthBpm = 124;
  let synthStep = 0;
  const tracker = createFeatureTracker();
  const songForm = createSongFormTracker();
  let lastSampleAt = 0;
  let lastForm: SongFormSnapshot = songForm.snapshot();

  const ensureContext = async () => {
    if (!ctx) {
      const Ctor = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      ctx = new Ctor();
      analyser = ctx.createAnalyser();
      analyser.fftSize = 1024;
      analyser.smoothingTimeConstant = 0.72;
      streamDest = ctx.createMediaStreamDestination();
      bins = new Uint8Array(analyser.frequencyBinCount);
    }
    if (ctx.state === 'suspended') await ctx.resume();
    return { ctx, analyser: analyser! };
  };

  const cleanupSource = () => {
    if (synthTimer) { clearInterval(synthTimer); synthTimer = null; }
    try { sourceNode?.disconnect(); } catch { /* ignore */ }
    try { synthGain?.disconnect(); } catch { /* ignore */ }
    try { synthOut?.disconnect(); } catch { /* ignore */ }
    sourceNode = null; synthGain = null; synthOut = null;
    if (micStream) { micStream.getTracks().forEach(t => t.stop()); micStream = null; }
    if (audioEl) { audioEl.pause(); audioEl.src = ''; audioEl = null; }
    if (fileUrl) { URL.revokeObjectURL(fileUrl); fileUrl = null; }
    source = 'off';
    fileName = '';
  };

  const triggerSynthStep = () => {
    if (!ctx || !synthGain) return;
    const now = ctx.currentTime;
    const step = synthStep++ % 16;
    // 4-on-the-floor kick with syncopated ghost hit on step 14.
    if (step % 4 === 0 || step === 14) {
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = 'sine';
      const punch = step % 4 === 0 ? 1 : 0.55;
      osc.frequency.setValueAtTime(145, now);
      osc.frequency.exponentialRampToValueAtTime(42, now + 0.11);
      g.gain.setValueAtTime(0.9 * punch, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.24);
      osc.connect(g); g.connect(synthGain);
      osc.start(now); osc.stop(now + 0.25);
    }
    // Crisp filtered noise hi-hat on off-beats and 16ths.
    if (step % 2 === 1 || step % 4 === 2) {
      const len = Math.floor(ctx.sampleRate * 0.045);
      const buf = ctx.createBuffer(1, len, ctx.sampleRate);
      const ch = buf.getChannelData(0);
      for (let i = 0; i < len; i++) ch[i] = (Math.random() * 2 - 1) * (1 - i / len);
      const noise = ctx.createBufferSource();
      noise.buffer = buf;
      const hp = ctx.createBiquadFilter();
      hp.type = 'highpass'; hp.frequency.value = step % 4 === 2 ? 5200 : 8200;
      const g = ctx.createGain();
      g.gain.setValueAtTime(step % 4 === 2 ? 0.32 : 0.16, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.045);
      noise.connect(hp); hp.connect(g); g.connect(synthGain);
      noise.start(now);
    }
    // Resonant sub-acid bassline notes on a hypnotic minor pattern.
    const notes = [55, 0, 55, 65.4, 0, 73.4, 55, 0, 82.4, 0, 73.4, 65.4, 55, 0, 98, 0];
    const freq = notes[step];
    if (freq > 0) {
      const osc = ctx.createOscillator();
      const filt = ctx.createBiquadFilter();
      const g = ctx.createGain();
      osc.type = 'sawtooth';
      osc.frequency.setValueAtTime(freq, now);
      filt.type = 'lowpass';
      filt.Q.value = 7;
      filt.frequency.setValueAtTime(950, now);
      filt.frequency.exponentialRampToValueAtTime(180, now + 0.16);
      g.gain.setValueAtTime(0.28, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.connect(filt); filt.connect(g); g.connect(synthGain);
      osc.start(now); osc.stop(now + 0.19);
    }
  };

  const rescheduleSynth = () => {
    if (synthTimer) clearInterval(synthTimer);
    const stepMs = Math.max(60, Math.round(60000 / synthBpm / 4));
    synthTimer = setInterval(triggerSynthStep, stepMs);
  };

  return {
    get source() { return source; },
    get fileName() { return fileName; },
    get active() { return source !== 'off' || tracker.strikeEnv > 0.01; },
    async startSynth(bpm: number, audible: boolean) {
      cleanupSource();
      const { ctx: c, analyser: a } = await ensureContext();
      synthBpm = Math.max(80, Math.min(160, bpm));
      synthStep = 0;
      synthGain = c.createGain();
      synthGain.gain.value = 0.85;
      synthOut = c.createGain();
      synthOut.gain.value = audible ? 0.35 : 0;
      synthGain.connect(a);
      if (streamDest) synthGain.connect(streamDest);
      synthGain.connect(synthOut);
      synthOut.connect(c.destination);
      source = 'synth';
      triggerSynthStep();
      rescheduleSynth();
    },
    setSynthParams(bpm: number, audible: boolean) {
      const nextBpm = Math.max(80, Math.min(160, bpm));
      if (synthOut && ctx) synthOut.gain.setTargetAtTime(audible ? 0.35 : 0, ctx.currentTime, 0.02);
      if (source === 'synth' && nextBpm !== synthBpm) {
        synthBpm = nextBpm;
        rescheduleSynth();
      } else {
        synthBpm = nextBpm;
      }
    },
    async startMic() {
      cleanupSource();
      const { ctx: c, analyser: a } = await ensureContext();
      micStream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false } });
      const mic = c.createMediaStreamSource(micStream);
      mic.connect(a);
      if (streamDest) mic.connect(streamDest);
      sourceNode = mic;
      source = 'mic';
    },
    async startFile(file: File) {
      cleanupSource();
      const { ctx: c, analyser: a } = await ensureContext();
      fileUrl = URL.createObjectURL(file);
      const el = new Audio(fileUrl);
      el.loop = true;
      el.crossOrigin = 'anonymous';
      const media = c.createMediaElementSource(el);
      media.connect(a);
      if (streamDest) media.connect(streamDest);
      a.connect(c.destination);
      audioEl = el;
      sourceNode = media;
      source = 'file';
      fileName = file.name;
      await el.play();
    },
    stop() {
      cleanupSource();
      songForm.reset();
      lastForm = songForm.snapshot();
      lastSampleAt = 0;
      try { analyser?.disconnect(); } catch { /* ignore */ }
    },
    strike() {
      tracker.strikeEnv = 1;
    },
    sample(gain: number, sectionSensitivity = 1.0): AudioFrame {
      const now = performance.now();
      const dt = lastSampleAt > 0 ? Math.min(0.25, Math.max(0.001, (now - lastSampleAt) / 1000)) : 1 / 60;
      lastSampleAt = now;
      if (source === 'off') {
        if (tracker.strikeEnv <= 0.005) {
          tracker.strikeEnv = 0;
          spectrumBuf.fill(0);
          lastForm = songForm.update(SILENT_AUDIO, dt, sectionSensitivity);
          return { ...SILENT_AUDIO, tension: lastForm.tension, sectionAge: lastForm.sectionAge, sectionId: lastForm.sectionId, transition: lastForm.transition };
        }
        tracker.strikeEnv *= 0.86;
        const s = clamp01(tracker.strikeEnv);
        for (let i = 0; i < SPECTRUM_BINS; i++) spectrumBuf[i] = s * (1 - i / SPECTRUM_BINS) * 0.75;
        const strikeFrame = sanitizeAudio({ bass: s * 0.9, mid: s * 0.55, treble: s * 0.45, onset: s, level: s * 0.85, centroid: 0.5, spectrum: spectrumBuf });
        lastForm = songForm.update(strikeFrame, dt, sectionSensitivity);
        return { ...strikeFrame, tension: lastForm.tension, sectionAge: lastForm.sectionAge, sectionId: lastForm.sectionId, transition: lastForm.transition };
      }
      if (!analyser || !ctx) return { ...SILENT_AUDIO };
      analyser.getByteFrequencyData(bins);
      const raw = extractAudioFeatures(bins, ctx.sampleRate, tracker, gain, spectrumBuf);
      lastForm = songForm.update(raw, dt, sectionSensitivity);
      return {
        ...raw,
        tension: lastForm.tension,
        sectionAge: lastForm.sectionAge,
        sectionId: lastForm.sectionId,
        transition: lastForm.transition,
      };
    },
    getSongForm() {
      return lastForm;
    },
    triggerSectionReset() {
      lastForm = songForm.manualReset();
      return lastForm;
    },
    getAudioTracks() {
      if (source === 'off' || !streamDest) return [];
      return streamDest.stream.getAudioTracks();
    },
    dispose() {
      cleanupSource();
      if (ctx) { void ctx.close(); ctx = null; analyser = null; }
    },
  };
}
