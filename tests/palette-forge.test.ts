import assert from 'node:assert/strict';
import test from 'node:test';
import { ditherModeIndex, ditherModes, sanitizeLivePatch } from '../src/seedbank/audio.ts';
import { forgeSignalPalette, morphPalettesOklch, signalGrammars } from '../src/workbench/palette-forge.ts';

test('signal palette forge produces deterministic, distinct 5-color palettes across all grammars', () => {
  for (const { id } of signalGrammars) {
    for (const seed of [1, 10429, 65535]) {
      const a = forgeSignalPalette(id, seed);
      const b = forgeSignalPalette(id, seed);
      assert.deepEqual(a, b);
      assert.equal(a.length, 5);
      assert.equal(new Set(a).size, 5, `${id} seed ${seed} should produce 5 distinct colors`);
      assert.ok(a.every(hex => /^#[0-9a-f]{6}$/i.test(hex)));
    }
  }
});

test('morphPalettesOklch interpolates smoothly in OKLCH and preserves palette length', () => {
  const from = ['#f5f6f0', '#0055ff', '#1a2030'];
  const to = ['#0e131e', '#ff5a36', '#d8ff42'];
  const mid = morphPalettesOklch(from, to, 0.5, 0.25);
  assert.equal(mid.length, 3);
  assert.ok(mid.every(hex => /^#[0-9a-f]{6}$/i.test(hex)));
  assert.notDeepEqual(mid, from);
  assert.notDeepEqual(mid, to);
});

test('ditherMode and overridePalette are validated and bounded in sanitizeLivePatch', () => {
  assert.equal(ditherModes.length, 6);
  assert.equal(ditherModeIndex('bayer4'), 1);
  assert.equal(ditherModeIndex('threshold'), 5);
  assert.equal(ditherModeIndex(undefined), 0);
  const clean = sanitizeLivePatch({ ditherMode: 'stipple', overridePalette: ['#112233', '#445566', '#778899'] });
  assert.equal(clean.ditherMode, 'stipple');
  assert.deepEqual(clean.overridePalette, ['#112233', '#445566', '#778899']);
  const bad = sanitizeLivePatch({ ditherMode: 'invalid' as never, overridePalette: ['not-a-hex', '#123456'] });
  assert.equal(bad.ditherMode, 'default');
  assert.equal(bad.overridePalette, undefined);
});
