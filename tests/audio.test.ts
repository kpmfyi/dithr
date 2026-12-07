import assert from 'node:assert/strict';
import test from 'node:test';
import { deckBlendIndex, IDLE_MOTION, IDLE_POINTER, SILENT_AUDIO, SPECTRUM_BINS, sanitizeAudio, sanitizeLivePatch, sanitizePointer, sedimentModeIndex, videoMixIndex } from '../src/seedbank/audio.ts';
import { createFeatureTracker, defaultAudioRouting, evaluateAudioPatch, extractAudioFeatures } from '../src/workbench/audio-engine.ts';
import { exampleHtml, integrationCode } from '../src/workbench/export.ts';
import { presets } from '../src/seedbank/recipes.ts';

test('sanitizeAudio and sanitizeLivePatch clamp untrusted and non-finite inputs safely', () => {
  assert.deepEqual(sanitizeAudio(undefined), SILENT_AUDIO);
  assert.deepEqual(sanitizeAudio({ bass: 5, mid: -2, treble: NaN, onset: Infinity, level: 0.4, centroid: -Infinity, tension: 2, sectionAge: -1, sectionId: 1030.7, transition: 0.5 }), {
    bass: 1, mid: 0, treble: 0, onset: 0, level: 0.4, centroid: 0, tension: 1, sectionAge: 0, sectionId: 6, transition: 0.5,
  });
  assert.deepEqual(sanitizeLivePatch({ intensityDelta: 10, detailDelta: -5, roleShift: 2.9 }), {
    intensityDelta: 1.5, detailDelta: -1, roleShift: 2, ditherMode: 'default', overridePalette: undefined, pointer: IDLE_POINTER, deckMix: 0, deckBlend: 'bayer', motion: IDLE_MOTION,
    videoMix: 0, videoMixMode: 'off', sediment: 0, sedimentMode: 'off', sedimentReset: 0,
  });
  assert.deepEqual(sanitizeLivePatch({ intensityDelta: NaN, detailDelta: Infinity, roleShift: NaN, deckMix: 5, deckBlend: 'luma', videoMix: 2, videoMixMode: 'edge-inlay', sediment: -1, sedimentMode: 'crystallize', sedimentReset: 4.9 }), {
    intensityDelta: 0, detailDelta: 0, roleShift: 0, ditherMode: 'default', overridePalette: undefined, pointer: IDLE_POINTER, deckMix: 1, deckBlend: 'luma', motion: IDLE_MOTION,
    videoMix: 1, videoMixMode: 'edge-inlay', sediment: 0, sedimentMode: 'crystallize', sedimentReset: 4,
  });
  assert.deepEqual(sanitizePointer({ x: 2, y: -1, vx: 4, vy: -9, active: 2 }), { x: 1, y: 0, vx: 1, vy: -1, active: 1 });
  assert.equal(deckBlendIndex('xor'), 3);
  assert.equal(deckBlendIndex(undefined), 0);
  assert.equal(videoMixIndex('edge-inlay'), 3);
  assert.equal(videoMixIndex('deck-matte'), 6);
  assert.equal(sedimentModeIndex('crystallize'), 1);
  assert.equal(sedimentModeIndex('erode'), 3);
});

test('extractAudioFeatures separates bass, mid and treble bands and detects sudden onsets', () => {
  const sampleRate = 48000;
  const bins = new Uint8Array(512);
  const tracker = createFeatureTracker();
  // Quiet baseline
  const quiet = extractAudioFeatures(bins, sampleRate, tracker, 1);
  assert.equal(quiet.bass, 0);
  assert.equal(quiet.onset, 0);
  // Inject a strong bass kick (~46–140 Hz -> bins 1..3)
  bins[1] = 255; bins[2] = 255; bins[3] = 255;
  const kick = extractAudioFeatures(bins, sampleRate, tracker, 1);
  assert.ok(kick.bass > 0.5, `expected strong bass, got ${kick.bass}`);
  assert.ok(kick.onset > 0.5, `expected strong onset on kick, got ${kick.onset}`);
  assert.equal(kick.treble, 0);
  assert.equal(kick.spectrum?.length, SPECTRUM_BINS);
  assert.ok((kick.spectrum?.[4] ?? 0) > 0.2, 'low spectrum bins should reflect kick energy');
  // Inject high-frequency hi-hat (~6–10 kHz -> bins 130..210)
  bins.fill(0);
  for (let i = 130; i <= 210; i++) bins[i] = 220;
  const hat = extractAudioFeatures(bins, sampleRate, tracker, 1);
  assert.ok(hat.treble > 0.25, `expected treble energy, got ${hat.treble}`);
  assert.ok(hat.centroid > kick.centroid, 'treble energy should raise spectral centroid');
});

test('evaluateAudioPatch routes bands cleanly and gates beatRoleShift', () => {
  const frame = sanitizeAudio({ bass: 0.8, mid: 0.3, treble: 0.7, onset: 0.9, level: 0.75, centroid: 0.6 });
  const offShift = evaluateAudioPatch(frame, { ...defaultAudioRouting, beatRoleShift: false }, 3);
  assert.equal(offShift.live.roleShift, 0);
  assert.ok((offShift.live.intensityDelta ?? 0) > 0);
  assert.ok((offShift.live.detailDelta ?? 0) > 0);
  assert.ok(offShift.timeScale > 1.5);
  const onShift = evaluateAudioPatch(frame, { ...defaultAudioRouting, beatRoleShift: true }, 3);
  assert.equal(onShift.live.roleShift, 3);
});

test('audioReactive code export embeds Web Audio bridge only when enabled', () => {
  const base = { width: 960, height: 640, animate: true, backend: 'auto' as const };
  const plainJs = integrationCode(presets[0], base);
  assert.ok(!plainJs.includes('enableAudio'));
  const plainHtml = exampleHtml(base);
  assert.ok(!plainHtml.includes('id="audio"'));

  const audioJs = integrationCode(presets[0], { ...base, audioReactive: true });
  assert.ok(audioJs.includes('enableAudio'));
  assert.ok(audioJs.includes('study.render(time, audio'));
  const audioHtml = exampleHtml({ ...base, audioReactive: true });
  assert.ok(audioHtml.includes('id="audio"'));
});
