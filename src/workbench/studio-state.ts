import type { Backend } from '../seedbank/recipes.ts';

/** The renderer's lifecycle. Only `ready` has a live runtime that can draw. */
export type RendererState =
  | { phase: 'booting' }
  | { phase: 'connecting' }
  | { phase: 'ready'; backend: 'webgpu' | 'webgl2' }
  | { phase: 'failed'; message: string };

/** One long-running studio task at a time. Any task other than idle locks the recipe. */
export type StudioTask =
  | { kind: 'idle' }
  | { kind: 'still' }
  | { kind: 'recording'; progress: number }
  | { kind: 'encoding' };

export type StudioState = {
  renderer: RendererState;
  task: StudioTask;
  /** Requested backend; `attempt` changes force a fresh renderer with the same backend. */
  backend: Backend;
  attempt: number;
  /** The viewer's intent to animate. Starting a task pauses it. */
  playing: boolean;
  /** A recipe failed to draw on an otherwise working renderer. */
  renderError: string | null;
};

export type StudioAction =
  | { type: 'hydrated'; playing: boolean }
  | { type: 'connecting' }
  | { type: 'connected'; backend: 'webgpu' | 'webgl2' }
  | { type: 'connectFailed'; message: string }
  | { type: 'selectBackend'; backend: Backend }
  | { type: 'retry' }
  | { type: 'rendered' }
  | { type: 'renderFailed'; message: string }
  | { type: 'setPlaying'; playing: boolean }
  | { type: 'togglePlaying' }
  | { type: 'stillStarted' }
  | { type: 'recordingStarted' }
  | { type: 'recordingProgress'; progress: number }
  | { type: 'encodingStarted' }
  | { type: 'taskFinished' };

/** edit: change the recipe · play/seek: move the clock · configure: backend, output and preview size. */
export type StudioCapability = 'edit' | 'play' | 'seek' | 'exportStill' | 'record' | 'configure' | 'retry';

export const initialStudioState = (): StudioState => ({
  renderer: { phase: 'booting' }, task: { kind: 'idle' }, backend: 'auto', attempt: 0, playing: false, renderError: null,
});

export function can(state: StudioState, capability: StudioCapability): boolean {
  const idle = state.task.kind === 'idle', ready = state.renderer.phase === 'ready';
  switch (capability) {
    case 'edit': case 'configure': return idle;
    case 'play': case 'seek': case 'exportStill': case 'record': return idle && ready;
    case 'retry': return idle && (state.renderer.phase === 'failed' || state.renderError !== null);
  }
}

export function studioReducer(state: StudioState, action: StudioAction): StudioState {
  switch (action.type) {
    case 'hydrated':
      return state.renderer.phase === 'booting' ? { ...state, renderer: { phase: 'connecting' }, playing: action.playing } : state;
    case 'connecting':
      return state.renderer.phase === 'booting' ? state : { ...state, renderer: { phase: 'connecting' }, renderError: null };
    case 'connected':
      return state.renderer.phase === 'connecting' ? { ...state, renderer: { phase: 'ready', backend: action.backend }, renderError: null } : state;
    case 'connectFailed':
      return state.renderer.phase === 'connecting' ? { ...state, renderer: { phase: 'failed', message: action.message } } : state;
    case 'selectBackend':
      return can(state, 'configure') && action.backend !== state.backend ? { ...state, backend: action.backend } : state;
    case 'retry':
      return can(state, 'retry') ? { ...state, attempt: state.attempt + 1 } : state;
    case 'rendered':
      return state.renderError === null ? state : { ...state, renderError: null };
    case 'renderFailed':
      return { ...state, renderError: action.message, playing: false };
    case 'setPlaying':
      if (!action.playing) return state.playing ? { ...state, playing: false } : state;
      return can(state, 'play') && !state.playing ? { ...state, playing: true } : state;
    case 'togglePlaying':
      return studioReducer(state, { type: 'setPlaying', playing: !state.playing });
    case 'stillStarted':
      return can(state, 'exportStill') ? { ...state, task: { kind: 'still' }, playing: false } : state;
    case 'recordingStarted':
      return can(state, 'record') ? { ...state, task: { kind: 'recording', progress: 0 }, playing: false } : state;
    case 'recordingProgress':
      return state.task.kind === 'recording' && state.task.progress !== action.progress ? { ...state, task: { kind: 'recording', progress: Math.max(0, Math.min(1, action.progress)) } } : state;
    case 'encodingStarted':
      return state.task.kind === 'recording' ? { ...state, task: { kind: 'encoding' } } : state;
    case 'taskFinished':
      return state.task.kind === 'idle' ? state : { ...state, task: { kind: 'idle' } };
  }
}

/** Short renderer label for the Frame tab. */
export function rendererLabel(renderer: RendererState) {
  return renderer.phase === 'ready' ? (renderer.backend === 'webgpu' ? 'WebGPU' : 'WebGL2') : renderer.phase === 'failed' ? 'unavailable' : 'connecting';
}

/** The message shown over the canvas: a failed renderer first, then a failed recipe. */
export function canvasError(state: StudioState) {
  return state.renderer.phase === 'failed' ? state.renderer.message : state.renderError ?? '';
}
