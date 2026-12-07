// Curation review sheets: every active study × 6 palettes × 3 times, a short clip,
// technical hints and a local review page for keep / merge / cut decisions.
// Output goes to a fresh ignored directory; existing studies are resumed, never overwritten.
//
//   node --experimental-strip-types scripts/review-sheets.mjs --out artifacts/review-curation-01 [--only 1,34,90] [--backend webgl2]
//
// The hints are technical evidence only. They do not establish aesthetic acceptance.
import { mkdir, writeFile, readFile, access, readdir, rm } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { presets, families, validateRecipe, GENERATOR_VERSION, isPixelSorter, isDeparture, isDamage, isEntropy, isIntricacy, isSynthesis, isMechanism, isPattern, isRaster, isMatter, isLogic, isAleatory, isTransient, isPresence, isProjection } from '../src/seedbank/recipes.ts';
import { palettePresets, paletteVariant } from '../src/workbench/palettes.ts';
import { launch, openConsumer } from './browser-support.mjs';

const run = promisify(execFile);
const args = process.argv.slice(2);
const allowed = new Set(['--out', '--url', '--backend', '--only', '--seconds', '--fps']);
for (let i = 0; i < args.length; i += 2) if (!allowed.has(args[i]) || !args[i + 1]) throw new Error(`Unknown or incomplete option: ${args[i]}`);
const option = (key, fallback) => { const i = args.indexOf(key); return i < 0 ? fallback : args[i + 1]; };
const out = resolve(option('--out', 'artifacts/review-curation-01'));
const url = option('--url', process.env.SEEDBANK_URL || 'http://127.0.0.1:5187');
const backend = option('--backend', 'webgl2');
const seconds = Number(option('--seconds', '10'));
const fps = Number(option('--fps', '20'));
if (!['webgl2', 'webgpu'].includes(backend)) throw new Error('--backend must be webgl2 or webgpu.');
if (!(seconds > 0 && seconds <= 30 && Number.isInteger(fps) && fps >= 5 && fps <= 30)) throw new Error('Clip must be ≤30 s at 5–30 fps.');
const only = option('--only', '') ? new Set(option('--only').split(',').map(Number)) : null;

// Fixed reference palettes so every study is judged against the same colors.
const REFERENCE = ['electric-paper', 'thermal', 'silver', 'print-rose-risograph', 'night-lagoon-nocturne'];
const reference = REFERENCE.map(id => { const p = palettePresets.find(item => item.id === id); if (!p) throw new Error(`Missing palette ${id}`); return p; });
const OFFSETS = [0, 12, 90];
const W = 960, H = 640;

const group = family => family === 'broken-lcd' ? 'Signal' : isPixelSorter(family) ? 'Pixel sorter' : isDeparture(family) ? 'Departure'
  : isDamage(family) ? 'Damage' : isEntropy(family) ? 'Entropy' : isIntricacy(family) ? 'Intricacy' : isSynthesis(family) ? 'Synthesis'
  : isMechanism(family) ? 'Mechanism' : isPattern(family) ? 'Pattern' : isRaster(family) ? 'Raster' : isMatter(family) ? 'Matter' : isLogic(family) ? 'Logic' : isAleatory(family) ? 'Aleatory' : isTransient(family) ? 'Transient' : isPresence(family) ? 'Presence' : isProjection(family) ? 'Projection' : 'Other';

const exists = async path => { try { await access(path); return true; } catch { return false; } };
await mkdir(out, { recursive: true });
const configPath = join(out, 'curation.json');
const config = { tool: 'review-sheets', version: 1, backend, seconds, fps, size: [W, H], offsets: OFFSETS, reference: REFERENCE };
if (await exists(configPath)) {
  const previous = JSON.parse(await readFile(configPath, 'utf8'));
  if (JSON.stringify({ ...previous, environment: undefined }) !== JSON.stringify(config)) throw new Error('Output directory holds a different review configuration. Choose a fresh --out directory.');
} else if ((await readdir(out)).length) throw new Error('Output directory is not empty and was not created by this tool. Choose a fresh --out directory.');

const studies = presets.map((recipe, index) => ({ recipe, number: index + 1 })).filter(item => !only || only.has(item.number));
const browser = await launch();
let failed = false, environment = null;
try {
  const { page, errors } = await openConsumer(browser, url, backend);
  environment = await page.evaluate(() => window.seedbank.runtime.environment());
  await writeFile(configPath, JSON.stringify({ ...config, environment }, null, 2));
  await page.evaluate(({ W, H }) => {
    const glCanvas = document.querySelector('#canvas');
    const scratch = document.createElement('canvas'); scratch.width = W; scratch.height = H;
    const ctx = scratch.getContext('2d', { willReadFrequently: true });
    const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
    // Draw in the same task as render so the drawing buffer is still valid.
    const grab = t => { window.seedbank.runtime.render(t); ctx.clearRect(0, 0, W, H); ctx.drawImage(glCanvas, 0, 0); return ctx.getImageData(0, 0, W, H).data; };
    const roles = (data, palette) => {
      const colors = palette.map(rgb), map = new Uint8Array(W * H), counts = new Array(palette.length).fill(0);
      for (let p = 0, i = 0; p < map.length; p++, i += 4) {
        let best = 0, distance = Infinity;
        for (let c = 0; c < colors.length; c++) { const d = (data[i] - colors[c][0]) ** 2 + (data[i + 1] - colors[c][1]) ** 2 + (data[i + 2] - colors[c][2]) ** 2; if (d < distance) { distance = d; best = c; } }
        map[p] = best; counts[best]++;
      }
      return { map, coverage: counts.map(n => n / map.length) };
    };
    const structure = map => {
      let ex = 0, ey = 0, runsX = 0, runsY = 0;
      for (let y = 0; y < H; y++) { runsX++; for (let x = 1; x < W; x++) if (map[y * W + x] !== map[y * W + x - 1]) { ex++; runsX++; } }
      for (let x = 0; x < W; x++) { runsY++; for (let y = 1; y < H; y++) if (map[y * W + x] !== map[(y - 1) * W + x]) { ey++; runsY++; } }
      return { edgeX: ex / (H * (W - 1)), edgeY: ey / (W * (H - 1)), meanRunX: (W * H) / runsX, meanRunY: (W * H) / runsY };
    };
    const changed = (a, b) => { let n = 0; for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) n++; return n / a.length; };
    window.review = {
      async stills(recipe, palettes, offsets) {
        const runtime = window.seedbank.runtime, result = [];
        for (const palette of palettes) {
          runtime.setRecipe({ ...recipe, palette: palette.colors, ...(palette.generatorVersion ? { generatorVersion: palette.generatorVersion } : {}) }); await runtime.compile();
          const row = { id: palette.id, name: palette.name, extra: !!palette.extra, colors: palette.colors, frames: [] };
          let first = null;
          for (const offset of offsets) {
            const data = grab(recipe.time + offset);
            const { map, coverage } = roles(data, palette.colors);
            row.frames.push({ offset, png: scratch.toDataURL('image/png'), coverage, ...structure(map), changeFromFirst: first ? changed(first, map) : 0 });
            first ??= map;
          }
          result.push(row);
        }
        runtime.setRecipe(recipe);
        return result;
      },
      async clip(recipe, start, count, fps) {
        const runtime = window.seedbank.runtime; runtime.setRecipe(recipe);
        const frames = [], changes = [];
        let previous = window.review.previous;
        for (let i = start; i < start + count; i++) {
          const { map } = roles(grab(recipe.time + i / fps), recipe.palette);
          if (previous) changes.push(changed(previous, map));
          previous = map; frames.push(scratch.toDataURL('image/png'));
        }
        window.review.previous = previous;
        return { frames, changes };
      },
      reset() { window.review.previous = null; },
    };
  }, { W, H });

  for (const { recipe: raw, number } of studies) {
    const recipe = validateRecipe(raw);
    const id = `${String(number).padStart(3, '0')}-${recipe.family}`;
    const dir = join(out, id);
    if (await exists(join(dir, 'study.json'))) { console.log(`Resume: keeping ${id}`); continue; }
    await rm(dir, { recursive: true, force: true });
    await mkdir(join(dir, 'stills'), { recursive: true });
    const started = Date.now();
    try {
      const size = recipe.palette.length;
      const palettes = [{ id: 'own', name: 'Own palette', colors: recipe.palette },
        ...reference.map(p => ({ id: p.id, name: p.name, colors: paletteVariant(p.colors, size) }))];
      // Older studies were authored with three colors; also show them at five so the
      // comparison with the five-color studies judges the design, not the color count.
      // As in the studio, a palette-size change moves the recipe to the current generator.
      if (size < 5) palettes.push({ id: 'own-x5', name: 'Own palette, expanded to 5', colors: paletteVariant(recipe.palette, 5), extra: true, generatorVersion: GENERATOR_VERSION },
        { id: `${reference[0].id}-x5`, name: `${reference[0].name}, 5 colors`, colors: reference[0].colors, extra: true, generatorVersion: GENERATOR_VERSION });
      const rows = await page.evaluate(({ recipe, palettes, offsets }) => window.review.stills(recipe, palettes, offsets), { recipe, palettes, offsets: OFFSETS });
      for (const row of rows) for (const frame of row.frames) {
        await writeFile(join(dir, 'stills', `${row.id}-t${frame.offset}.png`), Buffer.from(frame.png.split(',')[1], 'base64'));
        delete frame.png;
      }
      // Clip: own palette, explicit time steps, encoded with nearest-neighbor-safe settings.
      const frameDir = join(dir, 'frames'); await mkdir(frameDir, { recursive: true });
      const total = Math.round(seconds * fps), changes = [];
      await page.evaluate(() => window.review.reset());
      for (let start = 0; start < total; start += 20) {
        const chunk = await page.evaluate(({ recipe, start, count, fps }) => window.review.clip(recipe, start, count, fps), { recipe, start, count: Math.min(20, total - start), fps });
        changes.push(...chunk.changes);
        for (let i = 0; i < chunk.frames.length; i++) await writeFile(join(frameDir, `${String(start + i).padStart(4, '0')}.png`), Buffer.from(chunk.frames[i].split(',')[1], 'base64'));
      }
      await run('ffmpeg', ['-y', '-loglevel', 'error', '-framerate', String(fps), '-i', join(frameDir, '%04d.png'), '-c:v', 'libx264', '-preset', 'slow', '-crf', '22', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', join(dir, 'clip.mp4')]);
      await rm(frameDir, { recursive: true, force: true });
      if (errors.length) throw new Error(errors.splice(0).join('\n'));
      const sorted = [...changes].sort((a, b) => a - b);
      const study = {
        ...families[recipe.family], number, id, family: recipe.family, group: group(recipe.family), recipe, paletteSize: size, rows,
        motion: { fps, seconds, medianChange: sorted[Math.floor(sorted.length / 2)], p90Change: sorted[Math.floor(sorted.length * .9)], minChange: sorted[0], series: changes.map(v => +v.toFixed(4)) },
        renderSeconds: (Date.now() - started) / 1000,
      };
      await writeFile(join(dir, 'study.json'), JSON.stringify(study, null, 2));
      console.log(`${id}: ${study.renderSeconds.toFixed(1)} s, median frame change ${(study.motion.medianChange * 100).toFixed(2)}%`);
    } catch (error) { failed = true; await writeFile(join(dir, 'failure.txt'), error.stack || String(error)); console.error(id, error.message); }
  }
  await page.close();
} finally { await browser.close(); }

// ---- Hints and similarity (technical only) --------------------------------------
const entries = [];
for (const name of (await readdir(out)).sort()) if (await exists(join(out, name, 'study.json'))) entries.push({ ...JSON.parse(await readFile(join(out, name, 'study.json'), 'utf8')), number: Number(name.slice(0, 3)) });
const mean = values => values.reduce((a, b) => a + b, 0) / values.length;
for (const s of entries) {
  const own = s.rows[0], native = s.rows.filter(r => !r.extra), all = native.flatMap(r => r.frames);
  const visible = cov => cov.filter(c => c > .01).length;
  const flags = [];
  if (s.motion.medianChange < .002) flags.push(['still', 'Under 0.2% of pixels change between frames']);
  if (s.motion.medianChange > .35) flags.push(['strobing', 'Over 35% of pixels change every frame']);
  if (all.some(f => Math.max(...f.coverage) > .85)) flags.push(['dominant', 'One color covers over 85% of some frame']);
  if (mean(native.map(r => visible(r.frames[0].coverage))) < s.paletteSize - 1) flags.push(['underused', 'On average two or more palette roles are barely visible']);
  if (own.frames[2].changeFromFirst < .08) flags.push(['settled', 'Under 8% of pixels differ between the first frame and 90 s later']);
  s.flags = flags;
  // Role-agnostic fingerprint over native-count palettes and times.
  const f = all;
  const sortedCoverage = [0, 1, 2].map(k => mean(f.map(x => [...x.coverage].sort((a, b) => b - a)[k] ?? 0)));
  s.fingerprint = [...sortedCoverage, mean(f.map(x => x.edgeX)), mean(f.map(x => x.edgeY)), Math.log(mean(f.map(x => x.meanRunX))), Math.log(mean(f.map(x => x.meanRunY))),
    Math.log(mean(f.map(x => x.meanRunX)) / mean(f.map(x => x.meanRunY))), Math.log(1e-4 + s.motion.medianChange), mean(native.map(r => r.frames[2].changeFromFirst))];
}
if (entries.length > 1) {
  const dims = entries[0].fingerprint.length;
  const mu = Array.from({ length: dims }, (_, d) => mean(entries.map(e => e.fingerprint[d])));
  const sd = Array.from({ length: dims }, (_, d) => Math.sqrt(mean(entries.map(e => (e.fingerprint[d] - mu[d]) ** 2))) || 1);
  const z = e => e.fingerprint.map((v, d) => (v - mu[d]) / sd[d]);
  for (const a of entries) a.neighbors = entries.filter(b => b !== a).map(b => ({ id: b.id, number: b.number, name: b.name, distance: Math.hypot(...z(a).map((v, d) => v - z(b)[d])) }))
    .sort((x, y) => x.distance - y.distance).slice(0, 4).map(n => ({ ...n, distance: +n.distance.toFixed(2) }));
}
const slim = entries.map(({ rows, recipe, motion, ...rest }) => ({ ...rest, seed: recipe.seed, time: recipe.time, palette: recipe.palette, parameters: recipe.parameters,
  rows: rows.map(r => ({ id: r.id, name: r.name, extra: r.extra, colors: r.colors, frames: r.frames.map(f => ({ offset: f.offset, coverage: f.coverage.map(c => +c.toFixed(3)), changeFromFirst: +f.changeFromFirst.toFixed(3) })) })),
  motion: { ...motion, series: motion.series.filter((_, i) => i % 2 === 0) } }));
await writeFile(join(out, 'review-data.json'), JSON.stringify(slim));
const template = await readFile(new URL('./review-sheets.html', import.meta.url), 'utf8');
await writeFile(join(out, 'index.html'), template.replace('/*DATA*/null', JSON.stringify({ config: { ...config, environment, references: reference.map(p => ({ id: p.id, name: p.name, collection: p.collection })) }, studies: slim }).replace(/</g, '\\u003c')));
console.log(`Review page: ${join(out, 'index.html')} (${entries.length} studies)`);
if (failed) process.exitCode = 1;
