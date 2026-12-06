'use client';
import { useEffect, useRef } from 'react';
import {
  ditherModes,
  MOTION_HEIGHT,
  MOTION_WIDTH,
  sedimentModes,
  videoMixModes,
  type AudioFrame,
  type DitherMode,
  type MotionFrame,
  type SedimentMode,
  type VideoMixMode,
} from '../../src/seedbank/audio';
import type { AudioRouting, AudioSourceKind } from '../../src/workbench/audio-engine';
import type { CameraDevice, MotionSettings, MotionSourceKind } from '../../src/workbench/motion-engine';
import type { SongFormChoreography, SongFormSnapshot } from '../../src/workbench/song-form';
import { PaletteRail } from './palette-rail';
import { fill } from './fields';

type Props = {
  source: AudioSourceKind;
  fileName: string;
  meter: AudioFrame;
  routing: AudioRouting;
  setRouting: (next: AudioRouting) => void;
  motionSource: MotionSourceKind;
  motionMeter: MotionFrame;
  motionStatus: string;
  motionStream: MediaStream | null;
  motionVideoEl: HTMLVideoElement | null;
  bgLocked: boolean;
  onToggleBgLock: () => void;
  onSelectVideoFile: (file: File) => void;
  cameraDevices: CameraDevice[];
  cameraDeviceId: string;
  onSelectCamera: (deviceId: string) => void;
  motionSettings: MotionSettings;
  setMotionSettings: (next: MotionSettings) => void;
  onSelectMotion: (kind: Exclude<MotionSourceKind, 'video'>) => void;
  videoMixMode: VideoMixMode;
  setVideoMixMode: (m: VideoMixMode) => void;
  videoMix: number;
  setVideoMix: (n: number) => void;
  ditherMode: DitherMode;
  setDitherMode: (mode: DitherMode) => void;
  morphEnabled: boolean;
  setMorphEnabled: (next: boolean) => void;
  morphTarget: readonly string[];
  onNewMorphTarget: () => void;
  chromaOverdrive: number;
  setChromaOverdrive: (n: number) => void;
  sedimentMode: SedimentMode;
  setSedimentMode: (m: SedimentMode) => void;
  sediment: number;
  setSediment: (n: number) => void;
  onCleaveSediment: () => void;
  songForm: SongFormSnapshot;
  choreography: SongFormChoreography;
  setChoreography: (next: SongFormChoreography) => void;
  onPhraseReset: () => void;
  busy: boolean;
  onSelectSource: (kind: Exclude<AudioSourceKind, 'file'>) => void;
  onSelectFile: (file: File) => void;
  onStrike: () => void;
};

const bands: readonly { key: keyof Pick<AudioFrame, 'bass' | 'mid' | 'treble' | 'onset'>; label: string }[] = [
  { key: 'bass', label: 'Bass' },
  { key: 'mid', label: 'Mid' },
  { key: 'treble', label: 'Treble' },
  { key: 'onset', label: 'Onset' },
];

const studioVideoMixModes = videoMixModes.filter(m => m.id !== 'deck-matte');

export function AudioControls({
  source, fileName, meter, routing, setRouting,
  motionSource, motionMeter, motionStatus, motionStream, motionVideoEl, bgLocked, onToggleBgLock, onSelectVideoFile,
  cameraDevices, cameraDeviceId, onSelectCamera, motionSettings, setMotionSettings, onSelectMotion,
  videoMixMode, setVideoMixMode, videoMix, setVideoMix,
  ditherMode, setDitherMode, morphEnabled, setMorphEnabled, morphTarget, onNewMorphTarget,
  chromaOverdrive, setChromaOverdrive,
  sedimentMode, setSedimentMode, sediment, setSediment, onCleaveSediment,
  songForm, choreography, setChoreography, onPhraseReset,
  busy, onSelectSource, onSelectFile, onStrike,
}: Props) {
  const fileInput = useRef<HTMLInputElement>(null);
  const videoFileInput = useRef<HTMLInputElement>(null);
  const motionCanvas = useRef<HTMLCanvasElement>(null);
  const motionVideo = useRef<HTMLVideoElement>(null);
  const previewImgRef = useRef<ImageData | null>(null);
  const patch = (partial: Partial<AudioRouting>) => setRouting({ ...routing, ...partial });
  const patchMotion = (partial: Partial<MotionSettings>) => setMotionSettings({ ...motionSettings, ...partial });
  const patchChoreo = (partial: Partial<SongFormChoreography>) => setChoreography({ ...choreography, ...partial });

  useEffect(() => {
    const v = motionVideo.current;
    if (!v) return;
    if ((motionSource === 'webcam' || motionSource === 'screen') && motionStream) {
      if (v.srcObject !== motionStream) {
        v.src = '';
        v.srcObject = motionStream;
        void v.play().catch(() => {});
      }
    } else if (motionSource === 'video' && motionVideoEl?.src) {
      v.srcObject = null;
      if (v.src !== motionVideoEl.src) {
        v.src = motionVideoEl.src;
        v.loop = true;
        void v.play().catch(() => {});
      }
    } else {
      v.srcObject = null;
      v.src = '';
    }
  }, [motionSource, motionStream, motionVideoEl]);

  useEffect(() => {
    const el = motionCanvas.current;
    if (!el || motionSource === 'off') return;
    const ctx = el.getContext('2d');
    if (!ctx) return;
    if (!previewImgRef.current || previewImgRef.current.width !== MOTION_WIDTH || previewImgRef.current.height !== MOTION_HEIGHT) {
      previewImgRef.current = ctx.createImageData(MOTION_WIDTH, MOTION_HEIGHT);
    }
    const img = previewImgRef.current;
    const data = img.data;
    const field = motionMeter.field;
    const cam = motionMeter.camera;
    const isDemo = motionSource === 'demo';
    for (let y = 0; y < MOTION_HEIGHT; y++) {
      const srcRow = MOTION_HEIGHT - 1 - y;
      for (let x = 0; x < MOTION_WIDTH; x++) {
        const dst = (y * MOTION_WIDTH + x) * 4;
        if (!field) {
          data[dst] = 0; data[dst + 1] = 0; data[dst + 2] = 0; data[dst + 3] = isDemo ? 255 : 0;
        } else {
          const src = (srcRow * MOTION_WIDTH + x) * 4;
          const mag = field[src];
          const pres = field[src + 3];
          const edge = cam ? cam[src + 1] : 0;
          data[dst] = Math.min(255, Math.round(pres * 0.35 + mag + edge * 0.45));
          data[dst + 1] = Math.min(255, Math.round(pres * 0.75 + mag * 0.45 + edge * 0.95));
          data[dst + 2] = Math.min(255, Math.round(pres * 0.45 + edge * 0.85));
          data[dst + 3] = isDemo ? 255 : Math.min(235, Math.round(pres * 0.65 + mag * 0.9 + edge * 0.85));
        }
      }
    }
    ctx.putImageData(img, 0, 0);
    const cx = Math.round(motionMeter.cx * (MOTION_WIDTH - 1));
    const cy = Math.round((1 - motionMeter.cy) * (MOTION_HEIGHT - 1));
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(Math.max(0, cx - 3), cy, 7, 1);
    ctx.fillRect(cx, Math.max(0, cy - 3), 1, 7);
  }, [motionSource, motionMeter]);

  return (
    <div
      onDragOver={e => { e.preventDefault(); }}
      onDrop={e => {
        e.preventDefault();
        const file = e.dataTransfer.files?.[0];
        if (!file) return;
        if (file.type.startsWith('audio/')) onSelectFile(file);
        else if (file.type.startsWith('video/')) onSelectVideoFile(file);
      }}
    >
      <section className="tune-section" aria-label="Camera and video channel mix">
        <header>
          <h2>Camera &amp; video</h2>
          <button
            className="btn"
            aria-pressed={motionSettings.mirror}
            disabled={busy}
            onClick={() => patchMotion({ mirror: !motionSettings.mirror })}
          >
            {motionSettings.mirror ? 'Mirrored' : 'Normal'}
          </button>
        </header>
        <div className="audio-sources" role="group" aria-label="Camera source" style={{ gridTemplateColumns: 'repeat(3, minmax(0, 1fr))' }}>
          <button className="btn" aria-pressed={motionSource === 'off'} disabled={busy} onClick={() => onSelectMotion('off')}>Off</button>
          <button className="btn" aria-pressed={motionSource === 'webcam'} disabled={busy} onClick={() => onSelectMotion('webcam')}>Webcam</button>
          <button className="btn" aria-pressed={motionSource === 'screen'} disabled={busy} onClick={() => onSelectMotion('screen')}>Screen</button>
          <button className="btn" aria-pressed={motionSource === 'video'} disabled={busy} onClick={() => videoFileInput.current?.click()}>Video clip</button>
          <button className="btn" aria-pressed={motionSource === 'demo'} disabled={busy} onClick={() => onSelectMotion('demo')}>Demo</button>
        </div>
        <input
          ref={videoFileInput}
          type="file"
          accept="video/*"
          hidden
          onChange={e => {
            const file = e.target.files?.[0];
            if (file) onSelectVideoFile(file);
            e.target.value = '';
          }}
        />
        {motionSource !== 'off' && (
          <>
            {motionSource === 'webcam' && cameraDevices.length > 0 && (
              <label className="field-row" style={{ marginBottom: 8 }}>Camera
                <select className="select" aria-label="Webcam device" value={cameraDeviceId} disabled={busy} onChange={e => onSelectCamera(e.target.value)}>
                  {cameraDevices.map(d => <option key={d.deviceId} value={d.deviceId}>{d.label}</option>)}
                </select>
              </label>
            )}
            <div className="motion-preview-row">
              <div className="motion-preview-box">
                {(motionSource === 'webcam' || motionSource === 'video' || motionSource === 'screen') && (
                  <video ref={motionVideo} className="motion-video" style={motionSettings.mirror ? { transform: 'scaleX(-1)' } : undefined} muted playsInline autoPlay />
                )}
                <canvas ref={motionCanvas} width={MOTION_WIDTH} height={MOTION_HEIGHT} className="motion-preview" aria-label="Live motion preview" />
              </div>
              <div className="motion-preview-meta">
                <span className="motion-status">{motionStatus || 'Listening…'}</span>
                <div className="audio-meter">
                  <div className="audio-meter-head"><span>Energy</span><span className="tabular">{Math.round(motionMeter.energy * 100)}%</span></div>
                  <div className="audio-meter-track"><div className="audio-meter-fill" style={{ width: `${Math.round(motionMeter.energy * 100)}%` }} /></div>
                </div>
              </div>
            </div>
            <label className="hue-field">
              Sensitivity <output className="tabular">{motionSettings.sensitivity.toFixed(2)}×</output>
              <input aria-label="Motion sensitivity" type="range" min={0.3} max={3} step={0.05} value={motionSettings.sensitivity} style={fill(motionSettings.sensitivity, 0.3, 3)} onChange={e => patchMotion({ sensitivity: Number(e.target.value) })} />
            </label>
            {(motionSource === 'webcam' || motionSource === 'video' || motionSource === 'screen') && (
              <div className="audio-sources" style={{ marginTop: 8, marginBottom: 4 }}>
                <button className="btn" aria-pressed={bgLocked} onClick={onToggleBgLock}>{bgLocked ? 'Bg locked' : 'Lock background'}</button>
                <button className="btn" aria-pressed={motionSettings.roomColorSync} onClick={() => patchMotion({ roomColorSync: !motionSettings.roomColorSync })}>Room color sync</button>
              </div>
            )}
            <label className="field-row" style={{ marginTop: 8 }}>Channel mix
              <select className="select" aria-label="Video and shader channel mix mode" value={videoMixMode} disabled={busy} onChange={e => setVideoMixMode(e.target.value as VideoMixMode)}>
                {studioVideoMixModes.map(m => <option key={m.id} value={m.id}>{m.label}</option>)}
              </select>
            </label>
            {videoMixMode !== 'off' && (
              <label className="hue-field">
                Mix amount <output className="tabular">{Math.round(videoMix * 100)}%</output>
                <input aria-label="Video channel mix strength" type="range" min={0} max={1} step={0.02} value={videoMix} style={fill(videoMix, 0, 1)} onChange={e => setVideoMix(Number(e.target.value))} />
              </label>
            )}
          </>
        )}
        <p className="hint">Local on-device camera tracking and crisp palette-locked channel mixing. Drop any video or audio file onto this panel.</p>
      </section>

      <section className="tune-section" aria-label="Music and song form">
        <header>
          <h2>Music &amp; song form</h2>
          <span className="phase-pill" data-phase={songForm.phase}>{songForm.phase} · §{songForm.sectionId + 1}</span>
        </header>
        <div className="audio-sources" role="group" aria-label="Audio source">
          <button className="btn" aria-pressed={source === 'off'} disabled={busy} onClick={() => onSelectSource('off')}>Off</button>
          <button className="btn" aria-pressed={source === 'synth'} disabled={busy} onClick={() => onSelectSource('synth')}>Beat synth</button>
          <button className="btn" aria-pressed={source === 'mic'} disabled={busy} onClick={() => onSelectSource('mic')}>Microphone</button>
          <button className="btn" aria-pressed={source === 'file'} disabled={busy} onClick={() => fileInput.current?.click()}>
            {source === 'file' && fileName ? 'Change file' : 'Audio file'}
          </button>
        </div>
        <input ref={fileInput} type="file" accept="audio/*" hidden onChange={e => { const f = e.target.files?.[0]; if (f) onSelectFile(f); e.target.value = ''; }} />
        {source === 'file' && fileName && <p className="hint" style={{ marginTop: 0 }}>Playing: {fileName}</p>}
        {source === 'synth' && (
          <div className="audio-synth-row">
            <label className="hue-field">
              Tempo <output className="tabular">{routing.synthBpm} BPM</output>
              <input aria-label="Beat synth tempo" type="range" min={80} max={160} step={1} value={routing.synthBpm} style={fill(routing.synthBpm, 80, 160)} onChange={e => patch({ synthBpm: Number(e.target.value) })} />
            </label>
            <label className="check-row">
              <input type="checkbox" checked={routing.synthAudible} onChange={e => patch({ synthAudible: e.target.checked })} />
              Monitor through speakers
            </label>
          </div>
        )}
        <div className="audio-meters">
          {bands.map(({ key, label }) => {
            const pct = Math.round(meter[key] * 100);
            return (
              <div className="audio-meter" key={key}>
                <div className="audio-meter-head"><span>{label}</span><span className="tabular">{pct}%</span></div>
                <div className="audio-meter-track"><div className="audio-meter-fill" style={{ width: `${pct}%` }} /></div>
              </div>
            );
          })}
        </div>
        <label className="hue-field">
          Reactivity <output className="tabular">{routing.gain.toFixed(2)}×</output>
          <input aria-label="Audio reactivity" type="range" min={0.2} max={2.5} step={0.05} value={routing.gain} style={fill(routing.gain, 0.2, 2.5)} onChange={e => patch({ gain: Number(e.target.value) })} />
        </label>
        <div className="audio-sources" style={{ marginTop: 8 }}>
          <button className="btn" disabled={busy} onClick={onStrike} title="Fire impulse (B)">Strike (B)</button>
          <button className="btn" disabled={busy} onClick={onPhraseReset}>Phrase reset</button>
          <button className="btn" aria-pressed={choreography.autoRoleShift} onClick={() => patchChoreo({ autoRoleShift: !choreography.autoRoleShift })}>Section → Palette</button>
          <button className="btn" aria-pressed={choreography.autoSedimentReset} onClick={() => patchChoreo({ autoSedimentReset: !choreography.autoSedimentReset })}>Section → Cleave</button>
        </div>
      </section>

      <section className="tune-section" aria-label="Look and cumulative memory">
        <header>
          <h2>Look &amp; memory</h2>
          <button className="btn" disabled={busy || sedimentMode === 'off'} onClick={onCleaveSediment}>Cleave</button>
        </header>
        <label className="field-row">Dither screen
          <select className="select" aria-label="Live dither screen" value={ditherMode} disabled={busy} onChange={e => setDitherMode(e.target.value as DitherMode)}>
            {ditherModes.map(m => <option key={m.id} value={m.id}>{m.label}</option>)}
          </select>
        </label>
        <label className="field-row" style={{ marginTop: 8 }}>Sediment
          <select className="select" aria-label="Sediment accumulation mode" value={sedimentMode} disabled={busy} onChange={e => setSedimentMode(e.target.value as SedimentMode)}>
            {sedimentModes.map(m => <option key={m.id} value={m.id}>{m.label}</option>)}
          </select>
        </label>
        {sedimentMode !== 'off' && (
          <label className="hue-field">
            Persistence <output className="tabular">{Math.round(sediment * 100)}%</output>
            <input aria-label="Sediment persistence" type="range" min={0} max={1} step={0.02} value={sediment} style={fill(sediment, 0, 1)} onChange={e => setSediment(Number(e.target.value))} />
          </label>
        )}
        <div className="audio-morph-row">
          <label className="check-row">
            <input type="checkbox" checked={morphEnabled} onChange={e => setMorphEnabled(e.target.checked)} />
            Live OKLCH palette morph
          </label>
          <div className="audio-morph-target">
            <PaletteRail colors={morphTarget} />
            <button className="btn" disabled={busy} onClick={onNewMorphTarget}>New target</button>
          </div>
          <label className="hue-field">
            Chroma overdrive <output className="tabular">{Math.round(chromaOverdrive * 100)}%</output>
            <input aria-label="Chroma overdrive" type="range" min={0} max={1} step={0.05} value={chromaOverdrive} style={fill(chromaOverdrive, 0, 1)} onChange={e => setChromaOverdrive(Number(e.target.value))} />
          </label>
        </div>
      </section>
    </div>
  );
}
