import assert from 'node:assert/strict';
import test from 'node:test';
import { createSongFormTracker } from '../src/workbench/song-form.ts';
import type { AudioFrame } from '../src/seedbank/audio.ts';

const frame = (bass: number, mid: number, treble: number, level: number, centroid = 0.4, onset = 0): AudioFrame => ({
  bass, mid, treble, onset, level, centroid,
});

test('SongFormTracker stays calm during steady verse and triggers on verse→chorus jump', () => {
  const tracker = createSongFormTracker();
  const verse = frame(0.18, 0.2, 0.14, 0.18, 0.25, 0.05);
  const chorus = frame(0.85, 0.72, 0.68, 0.82, 0.72, 0.4);

  // 8 seconds of steady verse at 30 Hz.
  let changes = 0;
  for (let i = 0; i < 240; i++) {
    const snap = tracker.update(verse, 1 / 30, 1.0);
    if (snap.justChanged) changes++;
  }
  assert.equal(changes, 0, 'steady verse should not trigger false section transitions');
  const preChorus = tracker.snapshot();
  assert.ok(preChorus.sectionAge > 0.25, 'sectionAge should advance monotonically during verse');

  // Drop into chorus for 4 seconds.
  let triggeredAt = -1;
  for (let i = 0; i < 120; i++) {
    const snap = tracker.update(chorus, 1 / 30, 1.0);
    if (snap.justChanged) {
      changes++;
      if (triggeredAt < 0) triggeredAt = i;
    }
  }
  assert.equal(changes, 1, 'verse→chorus jump should fire exactly one transition (cooldown guards chatter)');
  assert.ok(triggeredAt >= 0, 'chorus transition must fire');
  const postChorus = tracker.snapshot();
  assert.equal(postChorus.sectionId, 1);
  assert.ok(postChorus.tension > preChorus.tension + 0.15, 'tension should climb significantly into chorus');
  assert.ok(postChorus.phase === 'chorus' || postChorus.phase === 'drop');
});

test('SongFormTracker manualReset increments sectionId and resets sectionAge', () => {
  const tracker = createSongFormTracker();
  for (let i = 0; i < 90; i++) tracker.update(frame(0.5, 0.4, 0.3, 0.5), 1 / 30);
  const before = tracker.snapshot();
  assert.ok(before.sectionAge > 0.05);
  const resetSnap = tracker.manualReset();
  assert.equal(resetSnap.justChanged, true);
  assert.equal(resetSnap.sectionId, before.sectionId + 1);
  assert.equal(resetSnap.sectionAge, 0);
  assert.equal(resetSnap.transition, 1);
});
