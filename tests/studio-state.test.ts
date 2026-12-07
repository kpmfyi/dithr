import assert from 'node:assert/strict';
import test from 'node:test';
import { can, canvasError, initialStudioState, rendererLabel, studioReducer, type StudioAction, type StudioState } from '../src/workbench/studio-state.ts';

const run = (...actions: StudioAction[]) => actions.reduce(studioReducer, initialStudioState());
const ready = () => run({ type: 'hydrated', playing: true }, { type: 'connected', backend: 'webgl2' });

test('the renderer boots, connects and reports failures without a live runtime', () => {
  assert.equal(rendererLabel(run().renderer), 'connecting');
  assert.equal(run({ type: 'connected', backend: 'webgpu' }).renderer.phase, 'booting', 'nothing connects before hydration');
  const live = ready();
  assert.deepEqual(live.renderer, { phase: 'ready', backend: 'webgl2' });
  assert.equal(rendererLabel(live.renderer), 'WebGL2');
  const failed = run({ type: 'hydrated', playing: true }, { type: 'connectFailed', message: 'No WebGL2.' });
  assert.equal(canvasError(failed), 'No WebGL2.');
  assert.equal(rendererLabel(failed.renderer), 'unavailable');
  assert.ok(!can(failed, 'play') && !can(failed, 'exportStill') && can(failed, 'edit'));
});

test('a renderer that is already WebGL2 can still be retried', () => {
  const failed = studioReducer({ ...run({ type: 'hydrated', playing: false }), backend: 'webgl2' }, { type: 'connectFailed', message: 'Lost context.' });
  assert.equal(studioReducer(failed, { type: 'selectBackend', backend: 'webgl2' }), failed, 'reselecting the same backend changes nothing');
  const retried = studioReducer(failed, { type: 'retry' });
  assert.equal(retried.attempt, failed.attempt + 1);
  const reconnected = studioReducer(studioReducer(retried, { type: 'connecting' }), { type: 'connected', backend: 'webgl2' });
  assert.equal(canvasError(reconnected), '');
  assert.equal(studioReducer(ready(), { type: 'retry' }).attempt, 0, 'a healthy renderer is not rebuilt');
});

test('recipe render errors pause playback and clear on the next successful render', () => {
  const broken = studioReducer(ready(), { type: 'renderFailed', message: 'Time must be between 0 and 3600 seconds.' });
  assert.equal(broken.playing, false);
  assert.equal(canvasError(broken), 'Time must be between 0 and 3600 seconds.');
  assert.ok(can(broken, 'retry'));
  const fixed = studioReducer(broken, { type: 'rendered' });
  assert.equal(canvasError(fixed), '');
  assert.equal(studioReducer(fixed, { type: 'rendered' }), fixed, 'no new state when nothing changed');
  assert.equal(canvasError(studioReducer(broken, { type: 'connecting' })), '', 'a fresh renderer starts without the old error');
});

test('a task locks editing, playback and configuration until it finishes', () => {
  const recording = studioReducer(ready(), { type: 'recordingStarted' });
  assert.deepEqual(recording.task, { kind: 'recording', progress: 0 });
  assert.equal(recording.playing, false);
  for (const capability of ['edit', 'play', 'seek', 'exportStill', 'record', 'configure', 'retry'] as const) assert.equal(can(recording, capability), false, capability);
  assert.equal(studioReducer(recording, { type: 'selectBackend', backend: 'webgpu' }), recording, 'the recorded renderer cannot be replaced');
  assert.equal(studioReducer(recording, { type: 'togglePlaying' }).playing, false);
  assert.equal(studioReducer(recording, { type: 'stillStarted' }), recording, 'one task at a time');
  const halfway = studioReducer(recording, { type: 'recordingProgress', progress: .5 });
  assert.deepEqual(halfway.task, { kind: 'recording', progress: .5 });
  const encoding = studioReducer(halfway, { type: 'encodingStarted' });
  assert.deepEqual(encoding.task, { kind: 'encoding' });
  assert.equal(studioReducer(encoding, { type: 'recordingProgress', progress: .9 }), encoding, 'late progress does not reopen recording');
  const done = studioReducer(encoding, { type: 'taskFinished' });
  assert.ok(can(done, 'edit') && can(done, 'record'));
  assert.equal(done.playing, false, 'exports leave playback paused, as before');
});

test('tasks and playback need a ready renderer', () => {
  const connecting = run({ type: 'hydrated', playing: true });
  assert.equal(connecting.playing, true, 'reduced-motion preference is applied at hydration');
  for (const action of [{ type: 'stillStarted' }, { type: 'recordingStarted' }] as const) assert.equal(studioReducer(connecting, action), connecting);
  const paused = studioReducer(connecting, { type: 'setPlaying', playing: false });
  assert.equal(studioReducer(paused, { type: 'togglePlaying' }), paused, 'cannot start playback before the renderer is ready');
  const still = studioReducer(ready(), { type: 'stillStarted' });
  assert.deepEqual(still.task, { kind: 'still' });
  assert.equal(studioReducer(still, { type: 'taskFinished' }).task.kind, 'idle');
});

test('the reducer never accepts a task state from an unrelated phase', () => {
  const states: StudioState[] = [run(), run({ type: 'hydrated', playing: false }), ready(), studioReducer(ready(), { type: 'recordingStarted' })];
  for (const state of states) {
    assert.equal(studioReducer(state, { type: 'encodingStarted' }).task.kind === 'encoding', state.task.kind === 'recording');
    assert.equal(studioReducer(state, { type: 'connected', backend: 'webgpu' }).renderer.phase === 'ready', state.renderer.phase !== 'booting');
  }
});
