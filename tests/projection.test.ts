import assert from 'node:assert/strict';
import test from 'node:test';
import { createKitEvolution } from '../src/seedbank/kit-evolution.ts';
import { projectionControls, projectionSalt } from '../src/seedbank/projection-evolution.ts';
import { projectionFamilies, projectionPresets } from '../src/seedbank/projection-meta.ts';
import { advanceTime, timeLimit, parseRecipe, serializeRecipe, validateRecipe, families, presets } from '../src/seedbank/recipes.ts';

const score = (seed: number, family: typeof projectionFamilies[number]) =>
  createKitEvolution(seed, projectionSalt, projectionControls(family));

const frames = [-129, -1, 0, 1, 4096, 11816, 4294967296, 1e10, 1e12 * 60 * 2 - 3];

test('projection controls are deterministic, finite, float32-safe and keep changing at late frames', () => {
  for (const family of projectionFamilies) for (const seed of [0, 13109, 65535]) {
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

test('projection recipes are studies 131–140, ship five-colour palettes and require generator 1.9.0', () => {
  assert.equal(projectionPresets.length, 10);
  assert.deepEqual(projectionPresets.map(r => r.family), [...projectionFamilies]);
  assert.deepEqual(presets.slice(130).map(r => r.family), [...projectionFamilies]);
  for (const recipe of projectionPresets) {
    assert.ok(families[recipe.family]);
    const num = Number(families[recipe.family].number);
    assert.ok(num >= 131 && num <= 140, `${recipe.family} number ${num}`);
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
