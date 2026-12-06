import assert from 'node:assert/strict';
import test from 'node:test';
import { IDLE_MOTION } from '../src/seedbank/audio.ts';
import { presets, type Recipe } from '../src/seedbank/recipes.ts';
import { createThereminSmoother, defaultThereminConfig, evaluateQuadMorph } from '../src/workbench/theremin.ts';
import type { SongFormSnapshot } from '../src/workbench/song-form.ts';

const idleForm: SongFormSnapshot = {
  tension: 0, sectionAge: 0, sectionId: 0, transition: 0, novelty: 0, energyDelta: 0, phase: 'still', justChanged: false,
};

test('ThereminSmoother ignores micro-jitter inside deadzone and tracks deliberate sweeps smoothly', () => {
  const smoother = createThereminSmoother();
  const cfg = { ...defaultThereminConfig, driver: 'camera' as const, smoothing: 0.7, deadzone: 0.06 };
  // Small jitter around 0.5 should be ignored.
  let st = smoother.step(cfg, { ...IDLE_MOTION, active: 1, cx: 0.53, cy: 0.48 }, idleForm, 1 / 60);
  assert.equal(st.x, 0.5);
  assert.equal(st.y, 0.5);

  // Deliberate sweep to right-top should glide smoothly toward (0.9, 0.85).
  for (let i = 0; i < 90; i++) {
    st = smoother.step(cfg, { ...IDLE_MOTION, active: 1, cx: 0.9, cy: 0.85, stillness: 0 }, idleForm, 1 / 60);
  }
  assert.ok(st.x > 0.75 && st.x <= 0.9, `expected smooth glide toward 0.9, got ${st.x}`);
  assert.ok(st.y > 0.7 && st.y <= 0.85, `expected smooth glide toward 0.85, got ${st.y}`);

  // Holding still drives crystallization toward 1.
  for (let i = 0; i < 120; i++) {
    st = smoother.step(cfg, { ...IDLE_MOTION, active: 1, cx: 0.9, cy: 0.85, stillness: 1 }, idleForm, 1 / 60);
  }
  assert.ok(st.crystallize > 0.8, `expected high crystallization when still, got ${st.crystallize}`);
});

test('evaluateQuadMorph bilinearly interpolates 4 Cue corners deterministically', () => {
  const base = presets[0];
  const corners: Recipe[] = [
    { ...presets[0], parameters: { ...presets[0].parameters, intensity: 0.4, detail: 0.2 }, palette: ['#101010', '#505050', '#f0f0f0'] },
    { ...presets[1], parameters: { ...presets[1].parameters, intensity: 1.4, detail: 0.8 }, palette: ['#101020', '#4060d0', '#ff4080'] },
    { ...presets[2], parameters: { ...presets[2].parameters, intensity: 0.6, detail: 0.4 }, palette: ['#201010', '#a05030', '#ffe070'] },
    { ...presets[3], parameters: { ...presets[3].parameters, intensity: 1.6, detail: 1.0 }, palette: ['#051812', '#20a070', '#c0ff80'] },
  ];

  // Center (0.5, 0.5) should equal the mean of all 4 corners.
  const mid = evaluateQuadMorph({ x: 0.5, y: 0.5, spread: 0.5, crystallize: 0, active: true }, base, corners);
  const expectedIntensity = (0.4 + 1.4 + 0.6 + 1.6) / 4;
  const expectedDetail = (0.2 + 0.8 + 0.4 + 1.0) / 4;
  assert.ok(Math.abs((base.parameters.intensity + mid.intensityDelta) - expectedIntensity) < 1e-6);
  assert.ok(Math.abs((base.parameters.detail + mid.detailDelta) - expectedDetail) < 1e-6);
  assert.equal(mid.overridePalette?.length, base.palette.length);
  assert.ok(mid.overridePalette?.every(c => /^#[0-9a-f]{6}$/i.test(c)));
});
