import assert from 'node:assert/strict';
import test from 'node:test';
import { IDLE_MOTION, MOTION_HEIGHT, MOTION_WIDTH, sanitizeMotion } from '../src/seedbank/audio.ts';
import { createKitEvolution } from '../src/seedbank/kit-evolution.ts';
import { presenceControls, presenceSalt } from '../src/seedbank/presence-evolution.ts';
import { presenceFamilies, presencePresets } from '../src/seedbank/presence-meta.ts';
import { advanceTime, timeLimit, parseRecipe, serializeRecipe, validateRecipe, families, presets } from '../src/seedbank/recipes.ts';
import { buildRoomPalette, computeMotionField, createMotionTracker, sampleDemoMotion } from '../src/workbench/motion-engine.ts';

const score = (seed: number, family: typeof presenceFamilies[number]) =>
  createKitEvolution(seed, presenceSalt, presenceControls(family));

const frames = [-129, -1, 0, 1, 4096, 11816, 4294967296, 1e10, 1e12 * 60 * 2 - 3];

test('presence controls are deterministic, finite, float32-safe and keep changing at late frames', () => {
  for (const family of presenceFamilies) for (const seed of [0, 12107, 65535]) {
    const evolution = score(seed, family);
    for (const frame of frames) {
      const a = evolution.sample(frame);
      assert.deepEqual(a, score(seed, family).sample(frame), `${family} ${frame}`);
      const values = [...a.control, ...a.control2];
      assert.ok(values.every(Number.isFinite), `${family} finite at ${frame}`);
      assert.ok(values.every(v => Math.abs(v) < 16777216), `${family} bounded at ${frame}: ${values}`);
      const later = evolution.sample(frame + 900);
      assert.notDeepEqual([a.control, a.control2, a.drift], [later.control, later.control2, later.drift], `${family} changes at ${frame}`);
    }
  }
});

test('presence recipes are studies 121–130, ship five-colour palettes and require generator 1.9.0', () => {
  assert.equal(presencePresets.length, 10);
  assert.deepEqual(presencePresets.map(r => r.family), [...presenceFamilies]);
  assert.deepEqual(presets.slice(120, 130).map(r => r.family), [...presenceFamilies]);
  for (const recipe of presencePresets) {
    assert.ok(families[recipe.family]);
    const num = Number(families[recipe.family].number);
    assert.ok(num >= 121 && num <= 130, `${recipe.family} number ${num}`);
    assert.equal(recipe.generatorVersion, '1.9.0');
    assert.equal(recipe.palette.length, 5);
    assert.deepEqual(validateRecipe(recipe), recipe);
    for (const time of [3600.1, 315360001, 1e10, timeLimit(recipe.family)]) {
      assert.deepEqual(parseRecipe(serializeRecipe({ ...recipe, time })), { ...recipe, time });
    }
    assert.equal(advanceTime(recipe.family, timeLimit(recipe.family), 1), timeLimit(recipe.family));
    for (const generatorVersion of ['1.0.0', '1.6.0', '1.7.0', '1.8.0']) {
      assert.throws(() => validateRecipe({ ...recipe, generatorVersion }), /requires generator/);
    }
  }
});

test('computeMotionField detects moving shapes, computes optical flow, Sobel edges and foreground delta', () => {
  const total = MOTION_WIDTH * MOTION_HEIGHT;
  const prev = new Float32Array(total);
  const curr = new Float32Array(total);
  const bg = new Float32Array(total);
  const presence = new Float32Array(total);
  const out = new Uint8Array(total * 4);
  const cam = new Uint8Array(total * 4);
  const tracker = createMotionTracker();

  // Paint a soft bright disc moving rightward on the right half of the frame.
  const paintDisc = (buf: Float32Array, cx: number, cy: number) => {
    for (let y = 0; y < MOTION_HEIGHT; y++) {
      for (let x = 0; x < MOTION_WIDTH; x++) {
        const d = Math.hypot(x - cx, y - cy);
        buf[y * MOTION_WIDTH + x] = Math.exp(-(d * d) / 48);
      }
    }
  };
  paintDisc(prev, 60, 36);
  paintDisc(curr, 66, 36);

  const frame = computeMotionField(prev, curr, presence, out, MOTION_WIDTH, MOTION_HEIGHT, 1.5, tracker, bg, cam);
  assert.equal(frame.active, 1);
  assert.equal(frame.frameId, 1);
  assert.ok(frame.energy > 0.04, `expected positive motion energy, got ${frame.energy}`);
  assert.ok(frame.cx > 0.5, `expected center of motion on right side, got ${frame.cx}`);
  assert.equal(frame.field?.length, total * 4);
  assert.equal(frame.camera?.length, total * 4);
  // Sobel edges (G) and foreground delta (B) should be populated on the moving disc.
  let maxEdge = 0, maxFg = 0;
  for (let i = 0; i < cam.length; i += 4) {
    if (cam[i + 1] > maxEdge) maxEdge = cam[i + 1];
    if (cam[i + 2] > maxFg) maxFg = cam[i + 2];
  }
  assert.ok(maxEdge > 80, `expected strong Sobel edge signal, got ${maxEdge}`);
  assert.ok(maxFg > 80, `expected strong foreground delta signal, got ${maxFg}`);
  assert.ok((frame.sweepX ?? 0) > 0, `expected positive rightward sweepX, got ${frame.sweepX}`);
  assert.ok((frame.spread ?? 0) > 0, `expected positive spread, got ${frame.spread}`);
  assert.equal(frame.stillness, 0);

  // Still frames with locked background ramp stillness while preserving foreground silhouette.
  const lockedBg = new Float32Array(total);
  let still = frame;
  for (let k = 0; k < 10; k++) {
    still = computeMotionField(curr, curr, presence, out, MOTION_WIDTH, MOTION_HEIGHT, 1.5, tracker, lockedBg, cam, true);
  }
  assert.ok((still.stillness ?? 0) > 0.2, `expected stillness to ramp, got ${still.stillness}`);
  assert.equal(lockedBg[36 * MOTION_WIDTH + 66], 0, 'locked background must not drift toward foreground');

  // Room color sync extracts a valid 5-color hex palette.
  const roomImg = new Uint8ClampedArray(MOTION_WIDTH * MOTION_HEIGHT * 4);
  for (let i = 0; i < roomImg.length; i += 4) { roomImg[i] = 40; roomImg[i + 1] = 120; roomImg[i + 2] = 230; roomImg[i + 3] = 255; }
  const roomPal = buildRoomPalette(roomImg);
  assert.equal(roomPal.length, 5);
  assert.ok(roomPal.every(hex => /^#[0-9a-f]{6}$/i.test(hex)));

  // Demo choreography also outputs bounded GPU-safe motion & camera fields.
  const demo = sampleDemoMotion(1.25, out, 1.4, cam, 2);
  assert.equal(demo.active, 1);
  assert.equal(demo.frameId, 2);
  assert.ok(demo.energy > 0);
  assert.equal(demo.camera?.length, total * 4);
  assert.deepEqual(sanitizeMotion(undefined), IDLE_MOTION);
  assert.equal(sanitizeMotion({ energy: 5, surge: -2, cx: NaN, cy: Infinity, active: 2, field: new Uint8Array(4) }).field, undefined);
});
