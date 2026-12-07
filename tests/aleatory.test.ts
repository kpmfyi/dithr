import assert from 'node:assert/strict';
import test from 'node:test';
import { createKitEvolution } from '../src/seedbank/kit-evolution.ts';
import { aleatoryControls, aleatorySalt } from '../src/seedbank/aleatory-evolution.ts';
import { aleatoryFamilies, aleatoryPresets } from '../src/seedbank/aleatory-meta.ts';
import { advanceTime, timeLimit, parseRecipe, serializeRecipe, validateRecipe, families, presets } from '../src/seedbank/recipes.ts';

const score = (seed: number, family: typeof aleatoryFamilies[number]) =>
  createKitEvolution(seed, aleatorySalt, aleatoryControls(family));

const frames = [-129, -1, 0, 1, 4096, 11816, 4294967296, 1e10, 1e12 * 60 * 2 - 3];

test('aleatory controls are deterministic, finite, float32-safe and keep changing at late frames', () => {
  for (const family of aleatoryFamilies) for (const seed of [0, 10429, 65535]) {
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

test('anneal checkerboard parity alternates every frame and rps-vortex cycle wraps cleanly mod 5', () => {
  const anneal = score(18617, 'anneal');
  const rps = score(61909, 'rps-vortex');
  for (const frame of [0, 1, 2, 127, 4096, 1e10]) {
    assert.equal(anneal.sample(frame).control[0], ((frame % 2) + 2) % 2);
    assert.notEqual(anneal.sample(frame).control[0], anneal.sample(frame + 1).control[0]);
    assert.equal(rps.sample(frame).control2[0], ((frame % 5) + 5) % 5);
  }
});

test('aleatory recipes are studies 101–110, ship five-colour palettes and require generator 1.9.0', () => {
  assert.equal(aleatoryPresets.length, 10);
  assert.deepEqual(aleatoryPresets.map(r => r.family), [...aleatoryFamilies]);
  assert.deepEqual(presets.slice(100, 110).map(r => r.family), [...aleatoryFamilies]);
  for (const recipe of aleatoryPresets) {
    assert.ok(families[recipe.family]);
    const num = Number(families[recipe.family].number);
    assert.ok(num >= 101 && num <= 110, `${recipe.family} number ${num}`);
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
