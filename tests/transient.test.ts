import assert from 'node:assert/strict';
import test from 'node:test';
import { createKitEvolution } from '../src/seedbank/kit-evolution.ts';
import { transientControls, transientSalt } from '../src/seedbank/transient-evolution.ts';
import { transientFamilies, transientPresets } from '../src/seedbank/transient-meta.ts';
import { advanceTime, timeLimit, parseRecipe, serializeRecipe, validateRecipe, families, presets } from '../src/seedbank/recipes.ts';

const score = (seed: number, family: typeof transientFamilies[number]) =>
  createKitEvolution(seed, transientSalt, transientControls(family));

const frames = [-129, -1, 0, 1, 4096, 11816, 4294967296, 1e10, 1e12 * 60 * 2 - 3];

test('transient controls are deterministic, finite, float32-safe and keep changing at late frames', () => {
  for (const family of transientFamilies) for (const seed of [0, 11213, 65535]) {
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

test('transient recipes are studies 111–120, ship five-colour palettes and require generator 1.9.0', () => {
  assert.equal(transientPresets.length, 10);
  assert.deepEqual(transientPresets.map(r => r.family), [...transientFamilies]);
  assert.deepEqual(presets.slice(110, 120).map(r => r.family), [...transientFamilies]);
  for (const recipe of transientPresets) {
    assert.ok(families[recipe.family]);
    const num = Number(families[recipe.family].number);
    assert.ok(num >= 111 && num <= 120, `${recipe.family} number ${num}`);
    assert.equal(recipe.generatorVersion, '1.9.0');
    assert.equal(recipe.palette.length, 5);
    assert.ok(recipe.parameters.speed >= 1.45, 'transient studies keep the energetic momentum of the first ten');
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
