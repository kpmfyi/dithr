'use client';
import { useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState, type CSSProperties } from 'react';
import { advanceTime, families, GENERATOR_VERSION, presets, timeLimit, validateRecipe, type Recipe } from '../src/seedbank/recipes';
import type { Runtime } from '../src/seedbank/renderer';
import { findDemo } from '../src/demos/catalog';
import { defaultLocks, defaultScope, roll, type Locks, type RollScope } from '../src/workbench/exploration';
import { seriesOf, studiesIn } from '../src/workbench/series';
import { recipeFromHash, recipeHash } from '../src/workbench/share';
import { paletteTheme } from '../src/workbench/theme';
import { applyPalette } from '../src/workbench/exploration';
import type { OutputSettings } from '../src/workbench/export';
import { palettePresets } from '../src/workbench/palettes';
import { can, canvasError, initialStudioState, rendererLabel, studioReducer } from '../src/workbench/studio-state';
import { useRecipeHistory } from './components/use-recipe-history';
import { ShapeControls } from './components/tune-shape';
import { ColorControls } from './components/tune-color';
import { FrameControls } from './components/tune-frame';
import { AudioControls } from './components/tune-audio';
import { ditherModes, IDLE_MOTION, IDLE_POINTER, SILENT_AUDIO, type AudioFrame, type DitherMode, type MotionFrame, type PointerState, type SedimentMode, type VideoMixMode } from '../src/seedbank/audio';
import { createAudioEngine, defaultAudioRouting, evaluateAudioPatch, type AudioEngine, type AudioRouting, type AudioSourceKind } from '../src/workbench/audio-engine';
import { createMotionEngine, defaultMotionSettings, type CameraDevice, type MotionEngine, type MotionSettings, type MotionSourceKind } from '../src/workbench/motion-engine';
import { forgeSignalPalette, morphPalettesOklch, signalGrammars } from '../src/workbench/palette-forge';
import { defaultSongFormChoreography, type SongFormChoreography, type SongFormSnapshot } from '../src/workbench/song-form';
import { StudyDrawer } from './components/study-drawer';
import { PaletteDrawer, applyFilter, emptyFilter, type PaletteFilter } from './components/palette-drawer';
import { ExportDrawer, downloadFile, type RecordState } from './components/export-panel';
import { PaletteRail } from './components/palette-rail';
import { Icon } from './components/icons';
import { SiteCredit } from './components/site-credit';

const STORAGE = 'shader-seedbank.recipes.v1';
const scopeNames: [keyof RollScope, string, string][] = [
  ['study', 'Study', 'Pick a different study'], ['palette', 'Palette', 'Pick a palette from the palette pool'],
  ['shape', 'Shape', 'Roll scale, intensity and detail around the study defaults'], ['seed', 'Seed', 'New seed: same look, different events'],
];
const videoTypes = [['video/mp4;codecs=avc1.640028', 'mp4'], ['video/mp4', 'mp4'], ['video/webm;codecs=vp9', 'webm'], ['video/webm', 'webm']] as const;
const random32 = () => crypto.getRandomValues(new Uint32Array(1))[0];

export default function Studio() {
  const history = useRecipeHistory(presets[0]);
  const { recipe, setRecipe, begin, end, reset } = history;
  const [locks, setLocks] = useState<Locks>(defaultLocks);
  const [scope, setScope] = useState<RollScope>(defaultScope);
  const [seriesFilter, setSeriesFilter] = useState('all');
  const [paletteFilter, setPaletteFilter] = useState<PaletteFilter>(emptyFilter);
  const pool = useMemo(() => applyFilter(paletteFilter), [paletteFilter]);
  const [drawer, setDrawer] = useState<null | 'studies' | 'palettes' | 'export'>(null);
  const [tab, setTab] = useState<'shape' | 'color' | 'frame' | 'audio'>('shape');
  const [audioSource, setAudioSource] = useState<AudioSourceKind>('off');
  const [audioFileName, setAudioFileName] = useState('');
  const [audioRouting, setAudioRouting] = useState<AudioRouting>(defaultAudioRouting);
  const [audioMeter, setAudioMeter] = useState<AudioFrame>(SILENT_AUDIO);
  const [motionSource, setMotionSource] = useState<MotionSourceKind>('off');
  const [motionSettings, setMotionSettings] = useState<MotionSettings>(defaultMotionSettings);
  const [motionMeter, setMotionMeter] = useState<MotionFrame>(IDLE_MOTION);
  const [motionStatus, setMotionStatus] = useState('');
  const [bgLocked, setBgLocked] = useState(false);
  const [cameraDevices, setCameraDevices] = useState<CameraDevice[]>([]);
  const [cameraDeviceId, setCameraDeviceId] = useState('');
  const [ditherMode, setDitherMode] = useState<DitherMode>('default');
  const [morphEnabled, setMorphEnabled] = useState(false);
  const [morphTarget, setMorphTarget] = useState<string[]>(() => forgeSignalPalette('nocturne-acid', 7919));
  const [chromaOverdrive, setChromaOverdrive] = useState(0.35);
  const [videoMixMode, setVideoMixMode] = useState<VideoMixMode>('off');
  const [videoMix, setVideoMix] = useState(0.55);
  const [sedimentMode, setSedimentMode] = useState<SedimentMode>('off');
  const [sediment, setSediment] = useState(0.72);
  const [choreography, setChoreography] = useState<SongFormChoreography>(defaultSongFormChoreography);
  const [songFormMeter, setSongFormMeter] = useState<SongFormSnapshot>({ tension: 0, sectionAge: 0, sectionId: 0, transition: 0, novelty: 0, energyDelta: 0, phase: 'still', justChanged: false });
  const audioEngine = useRef<AudioEngine | null>(null);
  const motionEngine = useRef<MotionEngine | null>(null);
  const sedimentResetRef = useRef(0);
  const pointerRef = useRef<PointerState>({ ...IDLE_POINTER });
  const draggingPointer = useRef(false);
  const audioRoutingRef = useRef(audioRouting);
  const motionSettingsRef = useRef(motionSettings);
  const liveConfigRef = useRef({ ditherMode, morphEnabled, morphTarget, chromaOverdrive, videoMixMode, videoMix, sedimentMode, sediment, choreography });
  const beatRoleShift = useRef(0);
  const beatCooldown = useRef(0);
  const [rollLog, setRollLog] = useState<Recipe[]>([]);
  const [saved, setSaved] = useState<Recipe[]>([]);
  // Renderer lifecycle, the one running task (still export or recording) and playback
  // live in one reducer, so every control asks the same question before it acts.
  const [studio, dispatch] = useReducer(studioReducer, undefined, initialStudioState);
  const { backend, attempt, playing } = studio;
  const ready = studio.renderer.phase === 'ready', hydrated = studio.renderer.phase !== 'booting';
  const busy = studio.task.kind !== 'idle', error = canvasError(studio);
  const record: RecordState = studio.task.kind === 'recording' ? { phase: 'recording', progress: studio.task.progress } : studio.task.kind === 'encoding' ? { phase: 'encoding', progress: 1 } : { phase: 'idle', progress: 0 };
  const [status, setStatus] = useState('');
  const [time, setTime] = useState(recipe.time);
  const [output, setOutput] = useState<OutputSettings>({ width: 1920, height: 1280, animate: true, backend: 'auto' });
  const [previewEdge, setPreviewEdge] = useState(960);
  const [videoType, setVideoType] = useState<readonly [string, string] | null>(null);
  const previewSettings = useRef({ output, previewEdge });
  const resizePreview = useRef<(() => void) | null>(null);
  // Synchronous half of the task lock: set before a task's first await, so input
  // arriving before React re-renders cannot slip through.
  const exporting = useRef(false);
  const studioRef = useRef(studio);
  const recording = useRef<{ stop: () => void } | null>(null);
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const frame = useRef<HTMLDivElement>(null);
  const runtime = useRef<Runtime | null>(null);
  const current = useRef(recipe);
  const clock = useRef(recipe.time);
  const renderedRecipe = useRef<Recipe | null>(null);
  const seek = useRef(false);
  useLayoutEffect(() => {
    current.current = recipe; previewSettings.current = { output, previewEdge }; studioRef.current = studio;
    audioRoutingRef.current = audioRouting;
    motionSettingsRef.current = motionSettings;
    liveConfigRef.current = { ditherMode, morphEnabled, morphTarget, chromaOverdrive, videoMixMode, videoMix, sedimentMode, sediment, choreography };
  });
  useEffect(() => () => {
    audioEngine.current?.dispose(); audioEngine.current = null;
    motionEngine.current?.dispose(); motionEngine.current = null;
  }, []);
  useEffect(() => { audioEngine.current?.setSynthParams(audioRouting.synthBpm, audioRouting.synthAudible); }, [audioRouting.synthBpm, audioRouting.synthAudible]);
  useEffect(() => {
    motionEngine.current?.setMirror(motionSettings.mirror);
    if (runtime.current && motionEngine.current?.videoElement) {
      runtime.current.setVideoSource(motionEngine.current.videoElement, motionSettings.mirror);
    }
  }, [motionSettings.mirror]);
  useEffect(() => {
    if (runtime.current) {
      runtime.current.setVideoSource(motionEngine.current?.videoElement ?? null, motionSettings.mirror);
    }
  }, [ready, motionSource, motionSettings.mirror]);
  const editable = useCallback(() => !exporting.current && can(studioRef.current, 'edit'), []);
  const info = families[recipe.family];
  const theme = useMemo(() => paletteTheme(recipe.palette), [recipe.palette]);
  const themeStyle = { '--p0': theme.roles[0], '--p1': theme.roles[1], '--p2': theme.roles[2], '--p3': theme.roles[3], '--p4': theme.roles[4], '--accent': theme.accent, '--on-accent': theme.onAccent, '--accent-text': theme.accentText } as CSSProperties;

  // Toasts clear themselves; screen readers still hear them through role=status.
  useEffect(() => { if (!status) return; const id = setTimeout(() => setStatus(''), 4200); return () => clearTimeout(id); }, [status]);
  useEffect(() => {
    setVideoType(typeof MediaRecorder === 'undefined' ? null : videoTypes.find(([type]) => MediaRecorder.isTypeSupported(type)) ?? null);
    let initial: Recipe | null = null;
    const params = new URLSearchParams(location.search);
    try { initial = recipeFromHash(location.hash); if (initial) setStatus('Opened a shared recipe.'); }
    catch (e) { setStatus(`${(e as Error).message} Showing a random study instead.`); }
    const demo = params.get('demo'), study = params.get('study');
    if (!initial && demo) { const found = findDemo(demo); if (found) { initial = validateRecipe(found.recipe); setStatus(`Loaded the tuned recipe for “${found.title}”.`); } }
    if (!initial && study) initial = presets.find(p => p.family === study) ?? null;
    if (!initial) initial = presets[random32() % presets.length];
    reset(initial); clock.current = initial.time; setTime(initial.time);
    try { const data = JSON.parse(localStorage.getItem(STORAGE) || '[]'); if (!Array.isArray(data) || data.length > 48) throw new Error(); setSaved(data.map(validateRecipe)); }
    catch { setStatus('Saved presets on this device could not be read.'); }
    dispatch({ type: 'hydrated', playing: !matchMedia('(prefers-reduced-motion: reduce)').matches });
  }, [reset]);
  // The address bar always holds the current recipe, so copying it shares the result.
  useEffect(() => {
    if (!hydrated) return;
    const id = setTimeout(() => { try { window.history.replaceState(null, '', `${location.pathname}${recipeHash(recipe)}`); } catch { /* storage-less embeds */ } }, 350);
    return () => clearTimeout(id);
  }, [recipe, hydrated]);
  useEffect(() => {
    if (!hydrated) return;
    let stopped = false, owned: Runtime | null = null, observer: ResizeObserver | null = null;
    dispatch({ type: 'connecting' });
    // A fresh canvas per renderer: a disposed renderer may lose its context, and a
    // canvas cannot switch between WebGPU and WebGL once a context exists.
    const target = document.createElement('canvas');
    target.setAttribute('role', 'img');
    frame.current!.prepend(target); canvas.current = target;
    import('../src/seedbank/renderer').then(({ createSeedbank }) => createSeedbank(target, current.current, backend)).then(instance => {
      owned = instance;
      if (stopped) { instance.dispose(); return; }
      runtime.current = instance;
      instance.setRecipe(current.current);
      renderedRecipe.current = current.current;
      const resize = () => {
        if (!frame.current || exporting.current) return;
        const { output, previewEdge } = previewSettings.current;
        const ratio = previewEdge / Math.max(output.width, output.height);
        instance.resize(Math.max(1, Math.round(output.width * ratio)), Math.max(1, Math.round(output.height * ratio)));
        instance.render(clock.current);
      };
      resizePreview.current = resize; resize(); observer = new ResizeObserver(resize); observer.observe(frame.current!);
      dispatch({ type: 'connected', backend: instance.backend === 'webgpu' ? 'webgpu' : 'webgl2' });
    }).catch(e => { if (!stopped) dispatch({ type: 'connectFailed', message: String(e.message || e) }); });
    return () => { stopped = true; observer?.disconnect(); if (runtime.current === owned) { runtime.current = null; resizePreview.current = null; } owned?.dispose(); target.remove(); if (canvas.current === target) canvas.current = null; };
  }, [backend, attempt, hydrated]);
  useEffect(() => { canvas.current?.setAttribute('aria-label', `${info.name} animated shader`); }, [info.name, ready]);
  useEffect(() => { resizePreview.current?.(); }, [output.width, output.height, previewEdge]);
  useEffect(() => {
    const previous = renderedRecipe.current;
    const jump = seek.current || !previous || previous.family !== recipe.family || previous.id !== recipe.id || previous.time !== recipe.time;
    const changed = !previous || previous.family !== recipe.family || previous.seed !== recipe.seed || previous.time !== recipe.time || JSON.stringify(previous.parameters) !== JSON.stringify(recipe.parameters) || JSON.stringify(previous.palette) !== JSON.stringify(recipe.palette);
    renderedRecipe.current = recipe; seek.current = false;
    if (!changed && !jump) return; // Renaming must not restart the feedback.
    if (jump) { clock.current = recipe.time; setTime(recipe.time); }
    if (!runtime.current) return;
    try { runtime.current.setRecipe(recipe); runtime.current.render(clock.current); dispatch({ type: 'rendered' }); }
    catch (e) { dispatch({ type: 'renderFailed', message: (e as Error).message }); }
  }, [recipe]);
  useEffect(() => {
    if (!ready || !playing || busy) return;
    let request = 0, previous = performance.now(), display = 0, meterDisplay = 0;
    const tick = (now: number) => {
      if (!document.hidden) {
        const dt = Math.min((now - previous) / 1000, .05);
        const engine = audioEngine.current;
        const mEngine = motionEngine.current;
        const routing = audioRoutingRef.current;
        const mCfg = motionSettingsRef.current;
        const liveCfg = liveConfigRef.current;
        const ptr = pointerRef.current;
        if (!draggingPointer.current && ptr.active > 0) {
          ptr.active = ptr.active > 0.02 ? ptr.active * 0.86 : 0;
          ptr.vx *= 0.8; ptr.vy *= 0.8;
        }
        const videoMixActive = liveCfg.videoMixMode !== 'off' && liveCfg.videoMix > 0.001 && !!mEngine?.active;
        const sedimentActive = liveCfg.sedimentMode !== 'off' && liveCfg.sediment > 0.001;
        const liveActive = !!engine?.active || !!mEngine?.active || liveCfg.ditherMode !== 'default' || liveCfg.morphEnabled || ptr.active > 0.001 || videoMixActive || sedimentActive;
        if (liveActive) {
          const choreo = liveCfg.choreography;
          const frame = engine?.active ? engine.sample(routing.gain, choreo.sensitivity) : SILENT_AUDIO;
          const form: SongFormSnapshot = engine?.active ? engine.getSongForm() : { tension: 0, sectionAge: 0, sectionId: 0, transition: 0, novelty: 0, energyDelta: 0, phase: 'still', justChanged: false };
          const mFrame = mEngine?.active ? mEngine.sample(mCfg.sensitivity, now / 1000) : IDLE_MOTION;
          if (form.justChanged) {
            if (choreo.autoSedimentReset) sedimentResetRef.current += 1;
            if (choreo.autoRoleShift) beatRoleShift.current += 1;
          }
          if (routing.beatRoleShift && (frame.onset > 0.62 || mFrame.surge > 0.68) && now - beatCooldown.current > 240) {
            beatRoleShift.current += 1;
            beatCooldown.current = now;
          }
          const { live, timeScale } = evaluateAudioPatch(frame, routing, beatRoleShift.current);
          if (choreo.autoRoleShift && !routing.beatRoleShift) {
            live.roleShift = beatRoleShift.current;
          }
          if (engine?.active && choreo.tensionToDetail) {
            live.detailDelta = (live.detailDelta ?? 0) + (form.tension - 0.3) * 0.45;
          }
          if (mEngine?.active && mCfg.motionToIntensity) {
            live.intensityDelta = (live.intensityDelta ?? 0) + mFrame.energy * 0.55 + mFrame.surge * 0.4;
          }
          live.ditherMode = liveCfg.ditherMode;
          live.pointer = ptr.active > 0.001 ? { ...ptr } : undefined;
          live.motion = mEngine?.active ? mFrame : undefined;
          live.videoMixMode = videoMixActive ? liveCfg.videoMixMode : 'off';
          live.videoMix = videoMixActive ? liveCfg.videoMix : 0;
          live.sedimentMode = sedimentActive ? liveCfg.sedimentMode : 'off';
          live.sediment = sedimentActive ? liveCfg.sediment : 0;
          live.sedimentReset = sedimentResetRef.current;
          if (liveCfg.morphEnabled || (engine?.active && choreo.tensionToMorph && form.tension > 0.04) || (mEngine?.active && mCfg.roomColorSync && (mEngine.source === 'webcam' || mEngine.source === 'video' || mEngine.source === 'screen'))) {
            const targetPalette = mEngine?.active && mCfg.roomColorSync && (mEngine.source === 'webcam' || mEngine.source === 'video' || mEngine.source === 'screen')
              ? mEngine.roomPalette
              : liveCfg.morphTarget;
            const wave = Math.sin(now * 0.00055) * 0.5 + 0.5;
            const t = mCfg.roomColorSync && !liveCfg.morphEnabled
              ? Math.min(1, 0.55 + mFrame.energy * 0.35)
              : engine?.active && choreo.tensionToMorph && !liveCfg.morphEnabled
                ? Math.min(1, form.tension * 0.95 + form.transition * 0.35)
                : Math.min(1, wave * 0.72 + frame.bass * 0.35 + frame.onset * 0.25 + mFrame.energy * 0.3 + form.tension * 0.25);
            const boost = (frame.bass * 0.45 + frame.onset * 0.35 + mFrame.surge * 0.4 + form.tension * 0.3) * liveCfg.chromaOverdrive;
            live.overridePalette = morphPalettesOklch(current.current.palette, targetPalette, t, boost);
          }
          const motionScale = mEngine?.active && mCfg.motionToSpeed ? 1 + mFrame.energy * 0.9 + mFrame.surge * 1.4 : 1;
          clock.current = advanceTime(current.current.family, clock.current, dt * (engine?.active ? timeScale : 1) * motionScale);
          try { runtime.current?.render(clock.current, frame, live); } catch (e) { dispatch({ type: 'renderFailed', message: (e as Error).message }); return; }
          if (now - meterDisplay > 100) {
            setAudioMeter(frame);
            setMotionMeter(mFrame);
            setSongFormMeter(form);
            const nextStatus = mEngine?.resolution ?? '';
            setMotionStatus(prev => prev === nextStatus ? prev : nextStatus);
            meterDisplay = now;
          }
        } else {
          clock.current = advanceTime(current.current.family, clock.current, dt);
          try { runtime.current?.render(clock.current); } catch (e) { dispatch({ type: 'renderFailed', message: (e as Error).message }); return; }
          if (now - meterDisplay > 200) {
            setAudioMeter(prev => prev.level > 0 ? SILENT_AUDIO : prev);
            setMotionMeter(prev => prev.active > 0 ? IDLE_MOTION : prev);
            meterDisplay = now;
          }
        }
        if (now - display > 150) { setTime(clock.current); display = now; }
      }
      previous = now; request = requestAnimationFrame(tick);
    };
    request = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(request);
  }, [playing, ready, busy]);

  const ensureAudio = () => { if (!audioEngine.current) audioEngine.current = createAudioEngine(); return audioEngine.current; };
  const selectAudioSource = async (kind: Exclude<AudioSourceKind, 'file'>) => {
    const engine = ensureAudio();
    if (kind === 'off') {
      engine.stop(); setAudioSource('off'); setAudioFileName(''); setAudioMeter(SILENT_AUDIO);
      runtime.current?.render(clock.current);
      return;
    }
    try {
      if (kind === 'synth') {
        await engine.startSynth(audioRouting.synthBpm, audioRouting.synthAudible);
        setStatus(`Beat synth running at ${audioRouting.synthBpm} BPM.`);
      } else {
        await engine.startMic();
        setStatus('Microphone audio connected.');
      }
      setAudioSource(kind); setAudioFileName('');
      if (!playing) dispatch({ type: 'setPlaying', playing: true });
    } catch (e) {
      setStatus(`Audio input unavailable: ${(e as Error).message}`);
      setAudioSource('off');
    }
  };
  const selectAudioFile = async (file: File) => {
    const engine = ensureAudio();
    try {
      await engine.startFile(file);
      setAudioSource('file'); setAudioFileName(file.name);
      setStatus(`Playing “${file.name}” through the audio patchbay.`);
      if (!playing) dispatch({ type: 'setPlaying', playing: true });
    } catch (e) {
      setStatus(`Could not play audio file: ${(e as Error).message}`);
      setAudioSource('off');
    }
  };
  const triggerStrike = () => {
    ensureAudio().strike();
    if (!playing) dispatch({ type: 'setPlaying', playing: true });
  };
  const newMorphTarget = () => {
    const g = signalGrammars[random32() % signalGrammars.length].id;
    setMorphTarget(forgeSignalPalette(g, random32()));
  };
  const cycleDither = () => {
    const idx = ditherModes.findIndex(m => m.id === ditherMode);
    setDitherMode(ditherModes[(idx + 1) % ditherModes.length].id);
  };
  const ensureMotion = () => { if (!motionEngine.current) motionEngine.current = createMotionEngine(); return motionEngine.current; };
  const selectMotionSource = async (kind: Exclude<MotionSourceKind, 'video'>, deviceId?: string) => {
    const mEngine = ensureMotion();
    if (kind === 'off') {
      mEngine.stop(); setMotionSource('off'); setMotionMeter(IDLE_MOTION); setMotionStatus(''); setBgLocked(false);
      runtime.current?.setVideoSource(null);
      runtime.current?.render(clock.current);
      return;
    }
    try {
      if (kind === 'webcam') {
        const devs = await mEngine.startWebcam(motionSettings.mirror, deviceId);
        setCameraDevices(devs);
        setCameraDeviceId(mEngine.selectedDeviceId);
        setBgLocked(false);
        runtime.current?.setVideoSource(mEngine.videoElement, motionSettings.mirror);
        setStatus('Full-res GPU webcam + optical flow active.');
      } else if (kind === 'screen') {
        await mEngine.startScreen(false);
        setBgLocked(false);
        setMotionSettings(s => ({ ...s, mirror: false }));
        runtime.current?.setVideoSource(mEngine.videoElement, false);
        setStatus('Screen capture active through GPU VideoTexture.');
      } else {
        mEngine.startDemo();
        setBgLocked(false);
        runtime.current?.setVideoSource(null);
        setStatus('Simulated crowd choreography active.');
      }
      setMotionSource(kind);
      if (!playing) dispatch({ type: 'setPlaying', playing: true });
    } catch (e) {
      setStatus(`Camera unavailable: ${(e as Error).message}`);
      setMotionSource('off');
    }
  };
  const selectVideoFile = async (file: File) => {
    const mEngine = ensureMotion();
    try {
      await mEngine.startVideoFile(file, motionSettings.mirror);
      setBgLocked(false);
      runtime.current?.setVideoSource(mEngine.videoElement, motionSettings.mirror);
      setMotionSource('video');
      setStatus(`Looping “${file.name}” through GPU VideoTexture + optical flow.`);
      if (!playing) dispatch({ type: 'setPlaying', playing: true });
    } catch (e) {
      setStatus(`Could not play video file: ${(e as Error).message}`);
      setMotionSource('off');
    }
  };
  const cleaveSediment = () => {
    sedimentResetRef.current += 1;
    setStatus('Sediment cleaved.');
  };
  const triggerPhraseReset = () => {
    const form = ensureAudio().triggerSectionReset();
    setSongFormMeter(form);
    if (choreography.autoSedimentReset) sedimentResetRef.current += 1;
    if (choreography.autoRoleShift) beatRoleShift.current += 1;
    setStatus(`Phrase reset · Section §${form.sectionId + 1}.`);
  };
  const toggleBgLock = () => {
    const mEngine = motionEngine.current;
    if (!mEngine) return;
    if (mEngine.bgLocked) { mEngine.unlockBackground(); setBgLocked(false); setStatus('Adaptive background resumed.'); }
    else { mEngine.lockBackground(); setBgLocked(true); setStatus('Clean background locked.'); }
  };
  const liveInstrumentOn = audioSource !== 'off' || motionSource !== 'off' || ditherMode !== 'default' || morphEnabled || videoMixMode !== 'off' || sedimentMode !== 'off';

  // Every recipe change goes through these; none of them act while a task holds the renderer.
  const choose = useCallback((next: Recipe) => { if (!editable()) return; end(); seek.current = true; setRecipe(validateRecipe(next)); }, [editable, end, setRecipe]);
  const travel = useCallback((direction: 'undo' | 'redo') => { if (!editable()) return; seek.current = true; history[direction](); }, [editable, history]);
  const navigate = useCallback((direction: number) => { const at = presets.findIndex(p => p.family === current.current.family); const next = presets[(Math.max(0, at) + direction + presets.length) % presets.length]; choose({ ...next, generatorVersion: GENERATOR_VERSION, palette: current.current.palette }); }, [choose]);
  const canRoll = Object.values(scope).some(Boolean);
  const doRoll = useCallback(() => {
    if (!editable() || !canRoll) return;
    end();
    const next = roll(current.current, scope, random32(), locks, pool, studiesIn(seriesFilter));
    seek.current = true; setRecipe(next); setRollLog(log => [next, ...log.filter(r => r.id !== next.id || JSON.stringify(r.palette) !== JSON.stringify(next.palette))].slice(0, 10));
  }, [editable, canRoll, end, scope, locks, pool, seriesFilter, setRecipe]);
  const save = useCallback(() => {
    try {
      const item = validateRecipe({ ...current.current, id: `saved-${crypto.randomUUID().slice(0, 8)}`, review: 'candidate' });
      if (saved.length >= 48) throw new Error('Your saved shelf is full (48). Remove one in Studies › Saved first.');
      const next = [item, ...saved]; localStorage.setItem(STORAGE, JSON.stringify(next)); setSaved(next); setStatus(`Saved “${item.name}” on this device.`);
    } catch (e) { setStatus((e as Error).message); }
  }, [saved]);
  const remove = (id: string) => { const next = saved.filter(item => item.id !== id); try { localStorage.setItem(STORAGE, JSON.stringify(next)); setSaved(next); setStatus('Removed from this device.'); } catch { setStatus('Storage is unavailable in this browser.'); } };
  const share = async () => {
    const link = `${location.origin}${location.pathname}${recipeHash(recipe)}`;
    try { await navigator.clipboard.writeText(link); setStatus('Link copied. It opens this exact recipe.'); } catch { window.history.replaceState(null, '', recipeHash(recipe)); setStatus('Copy the address bar to share this recipe.'); }
  };
  const seekTo = (value: number) => { if (!editable()) return; dispatch({ type: 'setPlaying', playing: false }); clock.current = value; setTime(value); seek.current = true; setRecipe(r => ({ ...r, time: value })); if (recipe.time === value) runtime.current?.render(value); };
  const freeze = () => { if (!editable()) return; end(); seekTo(Math.min(timeLimit(recipe.family), +clock.current.toFixed(6))); setStatus(`Frozen at ${clock.current.toFixed(3)} s. Exports start here.`); };
  const fullscreen = () => { if (frame.current?.requestFullscreen) void frame.current.requestFullscreen().catch(() => setStatus('Full screen is unavailable here.')); else setStatus('Full screen is unavailable here.'); };
  const exportStill = async (scale: number) => {
    if (!runtime.current || exporting.current || !can(studio, 'exportStill')) return;
    exporting.current = true; dispatch({ type: 'stillStarted' });
    try {
      runtime.current.resize(output.width, output.height);
      let blob = await runtime.current.capture(recipe.time);
      clock.current = recipe.time; setTime(recipe.time);
      if (scale > 1) {
        // Hard-edged enlargement: every rendered pixel becomes a scale × scale block.
        const bitmap = await createImageBitmap(blob), big = document.createElement('canvas');
        big.width = output.width * scale; big.height = output.height * scale;
        const ctx = big.getContext('2d')!; ctx.imageSmoothingEnabled = false; ctx.drawImage(bitmap, 0, 0, big.width, big.height);
        blob = await new Promise<Blob>((resolve, reject) => big.toBlob(b => b ? resolve(b) : reject(new Error('PNG export failed.')), 'image/png'));
      }
      downloadFile(blob, `${recipe.id}-${output.width * scale}x${output.height * scale}-t${recipe.time.toFixed(2)}.png`);
      setStatus(`Downloaded a ${output.width * scale} × ${output.height * scale} PNG.`);
    } catch (e) { setStatus((e as Error).message); } finally { exporting.current = false; resizePreview.current?.(); dispatch({ type: 'taskFinished' }); }
  };
  const recordVideo = (seconds: number, fps: number) => {
    const target = canvas.current, instance = runtime.current, type = videoType;
    if (!target || !instance || !type || exporting.current || !can(studio, 'record')) return;
    const clip = recipe, from = clip.time;
    exporting.current = true;
    let stream: MediaStream | null = null, recorder: MediaRecorder;
    const chunks: Blob[] = [];
    // `cancelled` discards the file; `failure` explains why. Only a recorder that is
    // still capturing can be cancelled, so Stop while encoding keeps the finished clip.
    let request = 0, cancelled = false, failure = '', shown = -1;
    const release = () => { cancelAnimationFrame(request); stream?.getTracks().forEach(t => t.stop()); exporting.current = false; resizePreview.current?.(); recording.current = null; };
    try {
      instance.resize(output.width, output.height);
      const videoStream = target.captureStream(fps);
      const audioTracks = audioEngine.current?.getAudioTracks() ?? [];
      stream = new MediaStream([...videoStream.getVideoTracks(), ...audioTracks]);
      recorder = new MediaRecorder(stream, { mimeType: type[0], videoBitsPerSecond: Math.round(Math.min(40e6, Math.max(6e6, output.width * output.height * fps * .12))) });
      recorder.ondataavailable = e => { if (e.data.size) chunks.push(e.data); };
      recorder.onerror = () => { failure ||= 'The browser stopped the recording.'; cancelled = true; if (recorder.state !== 'inactive') recorder.stop(); };
      recorder.onstop = () => {
        release();
        if (!cancelled && chunks.length) { downloadFile(new Blob(chunks, { type: type[0] }), `${clip.id}-${seconds}s.${type[1]}`); setStatus(`Downloaded a ${seconds} s ${type[1].toUpperCase()} clip.`); }
        else setStatus(failure ? `${failure} Nothing was saved.` : cancelled ? 'Recording stopped. Nothing was saved.' : 'The recording was empty. Nothing was saved.');
        dispatch({ type: 'taskFinished' });
      };
      recorder.start(500);
    } catch (e) {
      // Constructor, captureStream or start failures leave nothing running: restore the preview.
      release();
      setStatus(`Recording could not start: ${(e as Error).message}`);
      return;
    }
    dispatch({ type: 'recordingStarted' });
    const start = performance.now();
    const tick = (now: number) => {
      const elapsed = (now - start) / 1000;
      clock.current = Math.min(timeLimit(clip.family), from + elapsed);
      try {
        const engine = audioEngine.current;
        const mEngine = motionEngine.current;
        const routing = audioRoutingRef.current;
        const mCfg = motionSettingsRef.current;
        const liveCfg = liveConfigRef.current;
        const videoMixOn = liveCfg.videoMixMode !== 'off' && liveCfg.videoMix > 0.001 && !!mEngine?.active;
        const sedimentOn = liveCfg.sedimentMode !== 'off' && liveCfg.sediment > 0.001;
        if (engine?.active || mEngine?.active || liveCfg.ditherMode !== 'default' || liveCfg.morphEnabled || videoMixOn || sedimentOn) {
          const frame = engine?.active ? engine.sample(routing.gain, liveCfg.choreography.sensitivity) : SILENT_AUDIO;
          const mFrame = mEngine?.active ? mEngine.sample(mCfg.sensitivity, now / 1000) : IDLE_MOTION;
          const { live } = evaluateAudioPatch(frame, routing, beatRoleShift.current);
          live.ditherMode = liveCfg.ditherMode;
          live.motion = mEngine?.active ? mFrame : undefined;
          live.videoMixMode = videoMixOn ? liveCfg.videoMixMode : 'off';
          live.videoMix = videoMixOn ? liveCfg.videoMix : 0;
          live.sedimentMode = sedimentOn ? liveCfg.sedimentMode : 'off';
          live.sediment = sedimentOn ? liveCfg.sediment : 0;
          live.sedimentReset = sedimentResetRef.current;
          if (liveCfg.morphEnabled) {
            const t = Math.min(1, (Math.sin(now * 0.00055) * 0.5 + 0.5) * 0.72 + frame.bass * 0.35);
            live.overridePalette = morphPalettesOklch(clip.palette, liveCfg.morphTarget, t, frame.bass * 0.4 * liveCfg.chromaOverdrive);
          }
          instance.render(clock.current, frame, live);
        } else {
          instance.render(clock.current);
        }
      }
      catch (e) {
        failure = `Recording stopped: ${(e as Error).message}`; cancelled = true; recorder.stop();
        if (runtime.current === instance) dispatch({ type: 'renderFailed', message: (e as Error).message });
        return;
      }
      if (elapsed >= seconds) { dispatch({ type: 'encodingStarted' }); recorder.stop(); return; }
      const percent = Math.floor(elapsed / seconds * 100);
      if (percent !== shown) { shown = percent; dispatch({ type: 'recordingProgress', progress: percent / 100 }); }
      request = requestAnimationFrame(tick);
    };
    recording.current = { stop: () => { if (recorder.state === 'recording') { cancelled = true; recorder.stop(); } } };
    request = requestAnimationFrame(tick);
  };

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (drawer) return;
      const target = e.target as HTMLElement;
      const typing = target.matches('input, textarea, select, [contenteditable=true]');
      const k = e.key.toLowerCase();
      // travel, doRoll and navigate refuse while a task holds the renderer.
      if ((e.metaKey || e.ctrlKey) && k === 'z' && !typing) { e.preventDefault(); travel(e.shiftKey ? 'redo' : 'undo'); return; }
      if ((e.metaKey || e.ctrlKey) && k === 's') { e.preventDefault(); save(); return; }
      if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === ' ' && target.closest('button, a, summary')) return;
      if (e.key === ' ' || k === 'r') { e.preventDefault(); doRoll(); }
      else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { if (!target.closest('[role=tablist]')) { e.preventDefault(); navigate(e.key === 'ArrowRight' ? 1 : -1); } }
      else if (k === 'k' || k === 'p') { setTime(clock.current); dispatch({ type: 'togglePlaying' }); }
      else if (k === 'b') triggerStrike();
      else if (k === 'f') fullscreen();
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });

  const tabs = ['shape', 'color', 'frame', 'audio'] as const;
  return <div className="studio" style={themeStyle}>
    <header className="topbar">
      {/* A full reload is intentional: it starts a fresh session with a new random study. */}
      {/* eslint-disable-next-line @next/next/no-html-link-for-pages */}
      <a className="wordmark" href="/" aria-label="Dithr, start over"><span className="wordmark-pixels" aria-hidden="true">{Array.from({ length: 9 }, (_, i) => <i key={i}/>)}</span><span className="wordmark-text">dithr</span></a>
      <nav className="topnav" aria-label="Browse">
        <button className="btn" aria-expanded={drawer === 'studies'} disabled={busy} onClick={() => setDrawer('studies')}>Studies <span className="count">{presets.length}</span></button>
        <button className="btn" aria-expanded={drawer === 'palettes'} disabled={busy} onClick={() => setDrawer('palettes')}>Palettes <span className="count">{palettePresets.length}</span></button>
        <a className="btn" href={`/demos?study=${recipe.family}`}>In context</a>
      </nav>
      <div className="topactions">
        <button className="btn" onClick={share} title="Copy a link to this exact recipe"><Icon name="link"/><span className="label">Share</span></button>
        <button className="btn" onClick={save} disabled={busy} aria-label="Save preset" title="Save to this device (Ctrl/⌘ S)"><Icon name={saved.some(s => s.family === recipe.family && s.seed === recipe.seed && JSON.stringify(s.palette) === JSON.stringify(recipe.palette) && JSON.stringify(s.parameters) === JSON.stringify(recipe.parameters)) ? 'saved' : 'save'}/><span className="label">Save</span></button>
        <button className="btn btn-fill" onClick={() => { end(); setDrawer('export'); }} aria-label="Export"><Icon name="download"/><span className="label">Export</span></button>
      </div>
    </header>
    <main className="workspace">
      <div className="stage-column">
        <section className="stage" aria-label="Shader preview">
          <div className="stage-fit">
            <div
              className="canvas-frame"
              ref={frame}
              style={{ '--ratio': output.width / output.height } as CSSProperties}
              onPointerDown={e => {
                const rect = e.currentTarget.getBoundingClientRect();
                const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / Math.max(1, rect.width)));
                const y = Math.max(0, Math.min(1, 1 - (e.clientY - rect.top) / Math.max(1, rect.height)));
                draggingPointer.current = true;
                pointerRef.current = { x, y, vx: 0, vy: 0, active: 1 };
                if (!playing) dispatch({ type: 'setPlaying', playing: true });
              }}
              onPointerMove={e => {
                if (!draggingPointer.current) return;
                const rect = e.currentTarget.getBoundingClientRect();
                const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / Math.max(1, rect.width)));
                const y = Math.max(0, Math.min(1, 1 - (e.clientY - rect.top) / Math.max(1, rect.height)));
                const prev = pointerRef.current;
                pointerRef.current = {
                  x, y,
                  vx: Math.max(-1, Math.min(1, (x - prev.x) * 18)),
                  vy: Math.max(-1, Math.min(1, (y - prev.y) * 18)),
                  active: 1,
                };
              }}
              onPointerUp={() => { draggingPointer.current = false; }}
              onPointerCancel={() => { draggingPointer.current = false; }}
              onPointerLeave={() => { draggingPointer.current = false; }}
            >
              {!ready && !error && <div className="canvas-note">Starting the renderer…</div>}
              {error && <div className="canvas-note"><strong>This study could not render.</strong><p>{error}</p>
                {backend === 'webgl2'
                  ? <button className="btn" disabled={!can(studio, 'retry')} onClick={() => dispatch({ type: 'retry' })}>Try again</button>
                  : <button className="btn" disabled={!can(studio, 'configure')} onClick={() => dispatch({ type: 'selectBackend', backend: 'webgl2' })}>Try WebGL2</button>}</div>}
              {record.phase !== 'idle' && <div className="recording-badge"><i/>Recording {Math.round(record.progress * 100)}%</div>}
            </div>
          </div>
        </section>
        <div className="identity">
          <div className="identity-name"><h1>{info.name}</h1><p><span className="series-name">{seriesOf(recipe.family)?.name ?? 'Archive'}</span> {info.subtitle}</p></div>
          <div className="stepper"><button className="btn icon-btn" aria-label="Previous study" title="Previous study, keeping your colors (←)" disabled={busy} onClick={() => navigate(-1)}><Icon name="left"/></button><output className="tabular">{info.number} / {presets.length}</output><button className="btn icon-btn" aria-label="Next study" title="Next study, keeping your colors (→)" disabled={busy} onClick={() => navigate(1)}><Icon name="right"/></button></div>
          <div className="transport">
            <button className="btn icon-btn" disabled={!can(studio, 'play')} aria-label={playing ? 'Pause animation' : 'Play animation'} title="Play or pause (K)" onClick={() => { setTime(clock.current); dispatch({ type: 'togglePlaying' }); }}><Icon name={playing ? 'pause' : 'play'}/></button>
            <output className="tabular">{time.toFixed(2)} s</output>
            <button className="btn icon-btn" aria-label="Full screen" title="Full screen (F)" onClick={fullscreen}><Icon name="expand"/></button>
          </div>
        </div>
        {liveInstrumentOn && (
          <div className="live-strip" role="region" aria-label="Live instrument strip">
            <span className="live-strip-label">Live</span>
            <div className="live-strip-bars" aria-hidden="true">
              <i style={{ height: `${Math.max(12, Math.round(audioMeter.bass * 100))}%` }} />
              <i style={{ height: `${Math.max(12, Math.round(audioMeter.mid * 100))}%` }} />
              <i style={{ height: `${Math.max(12, Math.round(audioMeter.treble * 100))}%` }} />
              <i style={{ height: `${Math.max(12, Math.round(audioMeter.onset * 100))}%` }} />
            </div>
            <div className="live-strip-actions">
              <button className="btn" disabled={busy} onClick={triggerStrike} title="Punch impulse (B)">Strike</button>
              <button className="btn" disabled={busy} onClick={triggerPhraseReset} title="Trigger a clean section transition & sediment cleave">Phrase</button>
              <button className="btn" disabled={busy} onClick={cycleDither} title="Cycle live dither screen">
                Screen: {ditherModes.find(m => m.id === ditherMode)?.label}
              </button>
              <button className="btn" aria-pressed={morphEnabled} disabled={busy} onClick={() => setMorphEnabled(v => !v)}>Morph</button>
              <button className="btn btn-ghost" disabled={busy} onClick={() => {
                void selectAudioSource('off');
                void selectMotionSource('off');
                setDitherMode('default');
                setMorphEnabled(false);
                setVideoMixMode('off');
                setSedimentMode('off');
              }}>Reset live</button>
            </div>
          </div>
        )}
        <div className="rollbar">
          <button className="roll-button" onClick={doRoll} disabled={busy || !canRoll} aria-keyshortcuts="Space R" title="Roll a new variation (Space)"><span className="roll-label">Roll</span><span className="roll-key" aria-hidden="true">Space</span></button>
          <fieldset className="scope"><legend>Changes</legend>{scopeNames.map(([key, name, hint]) => <button key={key} className="btn" aria-pressed={scope[key]} title={hint} onClick={() => setScope(s => ({ ...s, [key]: !s[key] }))}>{name}</button>)}</fieldset>
          <div className="history"><button className="btn icon-btn" aria-label="Undo recipe change" title="Undo (Ctrl/⌘ Z)" disabled={busy || !history.canUndo} onClick={() => travel('undo')}><Icon name="undo"/></button><button className="btn icon-btn" aria-label="Redo recipe change" title="Redo (Shift Ctrl/⌘ Z)" disabled={busy || !history.canRedo} onClick={() => travel('redo')}><Icon name="redo"/></button></div>
          {rollLog.length > 1 && <div className="roll-log" aria-label="Recent rolls">{rollLog.map(r => <button key={`${r.id}-${r.palette.join('')}`} aria-current={r.id === recipe.id && JSON.stringify(r.palette) === JSON.stringify(recipe.palette)} aria-label={`Return to ${r.name}`} title={r.name} disabled={busy} onClick={() => choose(r)}><PaletteRail colors={r.palette}/><span className="tabular">{families[r.family].number}</span></button>)}</div>}
        </div>
      </div>
      <aside className="tune" aria-label="Tune">
        <div className="tune-tabs" role="tablist" aria-label="Tune">{tabs.map(name => <button key={name} role="tab" id={`tab-${name}`} aria-controls={`panel-${name}`} aria-selected={tab === name} tabIndex={tab === name ? 0 : -1}
          onKeyDown={e => { if (['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) { e.preventDefault(); const next = e.key === 'Home' ? 'shape' : e.key === 'End' ? 'audio' : tabs[(tabs.indexOf(name) + (e.key === 'ArrowRight' ? 1 : tabs.length - 1)) % tabs.length]; end(); setTab(next); document.getElementById(`tab-${next}`)?.focus(); } }}
          onClick={() => { end(); setTab(name); }}>{{ shape: 'Shape', color: 'Color', frame: 'Frame', audio: 'Live' }[name]}{name === 'audio' && (audioSource !== 'off' || motionSource !== 'off') && <i className="audio-dot" aria-hidden="true"/>}</button>)}</div>
        <div className="tune-body" role="tabpanel" id={`panel-${tab}`} aria-labelledby={`tab-${tab}`}>
          {tab === 'shape' && <ShapeControls {...history} locks={locks} setLocks={setLocks} busy={busy} onMessage={setStatus}/>}
          {tab === 'color' && <ColorControls {...history} locks={locks} setLocks={setLocks} busy={busy} onMessage={setStatus} openPalettes={() => setDrawer('palettes')} pool={pool}/>}
          {tab === 'frame' && <FrameControls recipe={recipe} time={time} busy={busy} ready={ready} begin={begin} end={end} onSeek={seekTo} onFreeze={freeze} output={output} setOutput={setOutput} previewEdge={previewEdge} setPreviewEdge={setPreviewEdge} backend={backend} setBackend={next => dispatch({ type: 'selectBackend', backend: next })} actualBackend={rendererLabel(studio.renderer)}/>}
          {tab === 'audio' && <AudioControls source={audioSource} fileName={audioFileName} meter={audioMeter} routing={audioRouting} setRouting={setAudioRouting} motionSource={motionSource} motionMeter={motionMeter} motionStatus={motionStatus} motionStream={motionEngine.current?.stream ?? null} motionVideoEl={motionEngine.current?.videoElement ?? null} bgLocked={bgLocked} onToggleBgLock={toggleBgLock} onSelectVideoFile={f => { void selectVideoFile(f); }} cameraDevices={cameraDevices} cameraDeviceId={cameraDeviceId} onSelectCamera={id => { void selectMotionSource('webcam', id); }} motionSettings={motionSettings} setMotionSettings={setMotionSettings} onSelectMotion={k => { void selectMotionSource(k); }} videoMixMode={videoMixMode} setVideoMixMode={setVideoMixMode} videoMix={videoMix} setVideoMix={setVideoMix} ditherMode={ditherMode} setDitherMode={setDitherMode} morphEnabled={morphEnabled} setMorphEnabled={setMorphEnabled} morphTarget={morphTarget} onNewMorphTarget={newMorphTarget} chromaOverdrive={chromaOverdrive} setChromaOverdrive={setChromaOverdrive} sedimentMode={sedimentMode} setSedimentMode={setSedimentMode} sediment={sediment} setSediment={setSediment} onCleaveSediment={cleaveSediment} songForm={songFormMeter} choreography={choreography} setChoreography={setChoreography} onPhraseReset={triggerPhraseReset} busy={busy} onSelectSource={selectAudioSource} onSelectFile={selectAudioFile} onStrike={triggerStrike}/>}
        </div>
        <SiteCredit palette={recipe.palette}/>
      </aside>
    </main>
    {drawer === 'studies' && <StudyDrawer current={recipe} saved={saved} onChoose={r => { choose(r.id.startsWith('saved-') ? r : { ...r, palette: r.palette }); setDrawer(null); }} onRemove={remove} onClose={() => setDrawer(null)} seriesFilter={seriesFilter} setSeriesFilter={setSeriesFilter}/>}
    {drawer === 'palettes' && <PaletteDrawer recipe={recipe} filter={paletteFilter} setFilter={setPaletteFilter} pool={pool} locked={locks.palette.some(Boolean)} onClose={() => setDrawer(null)}
      onChoose={colors => { if (!editable()) return; end(); setRecipe(r => ({ ...r, review: 'candidate', palette: applyPalette(r.palette, colors, locks.palette) })); }}/>}
    {drawer === 'export' && <ExportDrawer recipe={recipe} output={output} setOutput={setOutput} busy={busy} ready={ready} onStill={exportStill} onFreeze={freeze} onRecord={recordVideo} onCancelRecord={() => recording.current?.stop()} record={record}
      videoFormat={videoType?.[1] ?? ''} onImport={r => { if (!editable()) { setStatus('Finish the export before importing a recipe.'); return; } choose(r); setDrawer(null); setStatus('Recipe imported. Save it to keep it on this device.'); }} onShare={share} onMessage={setStatus} onClose={() => setDrawer(null)}/>}
    <div role="status" aria-live="polite" className="toast">{status}</div>
  </div>;
}
