import { createMechanism } from './mechanism';
import { createPattern } from './pattern';
import { createRaster } from './raster';
import { createMatter } from './matter';
import { createLogic } from './logic';
import { createAleatory } from './aleatory';
import { createTransient } from './transient';
import { createPresence } from './presence';
import { createProjection } from './projection';
import { createSynthesis } from './synthesis';
import { createIntricacy } from './intricacy';
import { createEntropy } from './entropy';
import { createDamage } from './damage';
import { Color, DataTexture, NearestFilter, NoColorSpace, RGBAFormat, UnsignedByteType, Vector3, Vector4, VideoTexture } from 'three';
import { MeshBasicNodeMaterial, type Node } from 'three/webgpu';
import { Fn, abs, cos, exp, float, floor, fract, fwidth, length, max, min, mix, sin, smoothstep, texture, uniform, uv, vec2, vec3 } from 'three/tsl';
import { isPattern, isRaster, isMatter, isLogic, isAleatory, isTransient, isPresence, isProjection, isMechanism, isSynthesis, isPixelSorter, isDeparture, isDamage, isEntropy, isIntricacy, type Recipe } from './recipes';
import { additionalColor } from './additional-effects';
import { createDeparture } from './departures';
import { createPixelSorter } from './pixel-sorters';
import { createBrokenLcd } from './broken-lcd';
import { ditherModeIndex, MOTION_HEIGHT, MOTION_WIDTH, sanitizeAudio, sanitizeLivePatch, SPECTRUM_BINS, type AudioFrame, type LiveAudioPatch } from './audio';

/** Original TSL graphs. Time and seed are inputs, never implicit globals. */
export function createEffect(recipe: Recipe) {
  const spectrumData = new Uint8Array(SPECTRUM_BINS * 4);
  const spectrumTex = new DataTexture(spectrumData, SPECTRUM_BINS, 1, RGBAFormat, UnsignedByteType);
  spectrumTex.minFilter = NearestFilter;
  spectrumTex.magFilter = NearestFilter;
  spectrumTex.generateMipmaps = false;
  spectrumTex.colorSpace = NoColorSpace;
  spectrumTex.needsUpdate = true;
  const motionData = new Uint8Array(MOTION_WIDTH * MOTION_HEIGHT * 4);
  const cameraData = new Uint8Array(MOTION_WIDTH * MOTION_HEIGHT * 4);
  const resetMotionBytes = () => {
    for (let i = 0; i < motionData.length; i += 4) {
      motionData[i] = 0; motionData[i + 1] = 128; motionData[i + 2] = 128; motionData[i + 3] = 0;
    }
    cameraData.fill(0);
  };
  resetMotionBytes();
  const motionTex = new DataTexture(motionData, MOTION_WIDTH, MOTION_HEIGHT, RGBAFormat, UnsignedByteType);
  motionTex.minFilter = NearestFilter;
  motionTex.magFilter = NearestFilter;
  motionTex.generateMipmaps = false;
  motionTex.colorSpace = NoColorSpace;
  motionTex.needsUpdate = true;
  const cameraTex = new DataTexture(cameraData, MOTION_WIDTH, MOTION_HEIGHT, RGBAFormat, UnsignedByteType);
  cameraTex.minFilter = NearestFilter;
  cameraTex.magFilter = NearestFilter;
  cameraTex.generateMipmaps = false;
  cameraTex.colorSpace = NoColorSpace;
  cameraTex.needsUpdate = true;
  const videoFallback = new DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1, RGBAFormat, UnsignedByteType);
  videoFallback.minFilter = NearestFilter;
  videoFallback.magFilter = NearestFilter;
  videoFallback.generateMipmaps = false;
  videoFallback.colorSpace = NoColorSpace;
  videoFallback.needsUpdate = true;
  const videoNode = texture(videoFallback);
  let activeVideoTex: VideoTexture | null = null;
  let activeVideoEl: HTMLVideoElement | null = null;
  const u = {
    time: uniform(recipe.time), seed: uniform(recipe.seed / 65535 * 60),
    scale: uniform(recipe.parameters.scale), speed: uniform(recipe.parameters.speed),
    intensity: uniform(recipe.parameters.intensity), detail: uniform(recipe.parameters.detail),
    aspect: uniform(1), audio: uniform(new Vector4(0, 0, 0, 0)), ditherMode: uniform(0),
    spectrum: spectrumTex,
    motion: motionTex,
    camera: cameraTex,
    videoNode,
    videoMeta: uniform(new Vector4(0, 1, 1 / 320, 1 / 240)),
    motionMeta: uniform(new Vector4(0, 0.5, 0.5, 0)),
    motionGesture: uniform(new Vector4(0, 0, 0, 0)),
    motionSurge: uniform(0),
    pointer: uniform(new Vector4(0.5, 0.5, 0, 0)),
    pointerActive: uniform(0),
    colors: recipe.palette.map(hex => { const c = new Color(hex); return uniform(new Vector3(c.r, c.g, c.b)); }),
  };
  const feedback = isPattern(recipe.family) ? createPattern(u, recipe.family) : isRaster(recipe.family) ? createRaster(u, recipe.family) : isMatter(recipe.family) ? createMatter(u, recipe.family) : isLogic(recipe.family) ? createLogic(u, recipe.family) : isAleatory(recipe.family) ? createAleatory(u, recipe.family) : isTransient(recipe.family) ? createTransient(u, recipe.family) : isPresence(recipe.family) ? createPresence(u, recipe.family) : isProjection(recipe.family) ? createProjection(u, recipe.family) : isMechanism(recipe.family) ? createMechanism(u, recipe.family) : isSynthesis(recipe.family) ? createSynthesis(u, recipe.family) : recipe.family === 'broken-lcd' ? createBrokenLcd(u) : isPixelSorter(recipe.family) ? createPixelSorter(u, recipe.family) : isDeparture(recipe.family) ? createDeparture(u, recipe.family) : isDamage(recipe.family) ? createDamage(u, recipe.family) : isEntropy(recipe.family) ? createEntropy(u, recipe.family) : isIntricacy(recipe.family) ? createIntricacy(u, recipe.family) : undefined;
  const material = feedback?.material ?? new MeshBasicNodeMaterial();
  material.depthTest = false;
  material.depthWrite = false;
  material.toneMapped = false;
  if (!feedback) material.colorNode = Fn(() => {
    const p = uv().sub(0.5).mul(vec2(u.aspect, 1));
    const t = u.time.mul(u.speed);
    const s = u.seed;
    // In expanded palettes, evaluate the existing graph as three pigment
    // weights. This decouples geometry from the user's chosen RGB values.
    const [paper, mid, light] = recipe.palette.length === 3 ? u.colors : [vec3(1, 0, 0), vec3(0, 1, 0), vec3(0, 0, 1)];
    if (recipe.family === 'caustics') {
      const q = p.mul(u.scale).add(vec2(s, s.mul(0.71))).toVar();
      q.addAssign(vec2(sin(q.y.mul(1.7).add(t.mul(0.7))), cos(q.x.mul(1.3).sub(t.mul(0.6)))).mul(0.48));
      q.addAssign(vec2(cos(q.y.mul(2.3).sub(t.mul(0.5))), sin(q.x.mul(2).add(t.mul(0.8)))).mul(0.22));
      // Intersecting interference fields form moving, focused caustic ridges.
      const a = sin(q.x.mul(2.8).add(sin(q.y.mul(2.1).add(t))).add(t.mul(0.45)));
      const b = cos(q.y.mul(2.7).add(sin(q.x.mul(1.8).sub(t.mul(0.65)))));
      const field = abs(a.add(b).mul(0.5));
      const focus = mix(6, 28, u.detail);
      const ridge = exp(field.mul(focus).negate());
      const echo = exp(abs(a.sub(b).mul(0.5)).mul(focus.mul(0.65)).negate()).mul(0.28);
      const depth = sin(q.x.add(q.y).mul(0.7).add(t.mul(0.2))).mul(0.12).add(0.2);
      const color = mix(paper, mid, depth.add(ridge.mul(0.45)));
      const vignette = float(1).sub(length(p.mul(0.6)).mul(0.38)).max(0.3);
      return color.add(light.mul(ridge.add(echo).pow(1.4)).mul(u.intensity).mul(0.7)).mul(vignette);
    }
    if (recipe.family === 'phosphor') {
      const barrel = p.mul(float(1).add(p.dot(p).mul(0.14)));
      const x = barrel.x.mul(u.scale);
      const wave = sin(x.mul(3).add(t.mul(1.4)).add(s)).mul(0.14)
        .add(sin(x.mul(7.1).sub(t.mul(0.9))).mul(0.055));
      const distance = abs(barrel.y.sub(wave));
      const trace = exp(distance.mul(-160)).mul(1.6).add(exp(distance.mul(-25)).mul(0.2));
      const ghost = exp(abs(barrel.y.add(wave.mul(0.6)).add(0.13)).mul(-75)).mul(0.25);
      const gridUV = fract(barrel.mul(vec2(14, 10)).add(0.5));
      const grid = float(1).sub(smoothstep(0.013, 0.024, min(gridUV.x, gridUV.y))).mul(0.045);
      const scan = float(1).sub(sin(uv().y.mul(1100)).pow(2).mul(u.detail).mul(0.45));
      const refresh = exp(fract(uv().y.add(t.mul(0.22))).mul(-14)).mul(0.16).add(0.85);
      const grille = sin(uv().x.mul(1900)).mul(0.06).add(0.94);
      const edge = float(1).sub(smoothstep(0.42, 0.52, max(abs(barrel.x.div(u.aspect)), abs(barrel.y))));
      const color = vec3(paper).add(mid.mul(grid.add(ghost))).add(light.mul(trace).mul(u.intensity));
      return color.mul(scan).mul(refresh).mul(grille).mul(edge);
    }
    if (recipe.family !== 'halftone') return additionalColor(recipe.family, p, t, s, u.scale, u.intensity, u.detail, [paper, mid, light]);
    // A procedural ink field sampled at screen centers, rather than per pixel,
    // keeps each dot a clean circle as the underlying field breathes.
    const angle = float(0.36);
    const rotated = vec2(p.x.mul(cos(angle)).sub(p.y.mul(sin(angle))), p.x.mul(sin(angle)).add(p.y.mul(cos(angle))));
    const cells = rotated.mul(u.scale.mul(9));
    const center = floor(cells).add(0.5).div(u.scale.mul(9));
    const field = sin(center.x.mul(7).add(t).add(s)).mul(cos(center.y.mul(6).sub(t.mul(0.7))))
      .add(sin(length(center.add(vec2(0.25, -0.12))).mul(14).sub(t.mul(1.2))).mul(0.4));
    const tone = field.mul(0.3).add(0.42).mul(u.intensity).clamp(0.04, 0.96);
    const radius = tone.sqrt().mul(0.55);
    const d = length(fract(cells).sub(0.5));
    const aa = fwidth(d).max(0.008);
    const ink = float(1).sub(smoothstep(radius.sub(aa), radius.add(aa), d));
    const other = cells.add(vec2(u.detail.mul(1.8), u.detail.mul(0.7)));
    const d2 = length(fract(other).sub(0.5));
    const radius2 = float(0.65).sub(tone.mul(0.5)).max(0.05);
    const ink2 = float(1).sub(smoothstep(radius2.sub(aa), radius2.add(aa), d2));
    const grain = fract(sin(floor(uv().x.mul(1400)).mul(12.9898).add(floor(uv().y.mul(1000)).mul(78.233)).add(s)).mul(43758.5453)).mul(0.04);
    return mix(mix(paper, mid, ink2.mul(0.85)), light, ink.mul(0.92)).mul(float(1).sub(grain));
  })();
  if (!feedback && recipe.palette.length !== 3) {
    // The archived effects keep smooth lighting. Additional pigments share
    // the original middle and highlight weights; no extra geometry or clock.
    const original = material.colorNode as Node<'vec3'>;
    material.colorNode = Fn(() => {
      const weights = original.max(0).toVar();
      const middle = u.colors.length >= 4 ? mix(u.colors[1], u.colors[3], weights.y.div(weights.y.add(.15))) : u.colors[1];
      const highlight = u.colors.length === 5 ? mix(u.colors[2], u.colors[4], weights.z.div(weights.z.add(.15))) : u.colors[2] ?? u.colors[1];
      return u.colors[0].mul(weights.x).add(middle.mul(weights.y)).add(highlight.mul(weights.z));
    })();
  }
  let baseRecipe = recipe;
  let audioActive = false;
  let lastMotionFrameId = -1;
  let lastPaletteSig = '';
  const scratchColor = new Color();
  const baseRgb = recipe.palette.map(hex => { scratchColor.set(hex); return [scratchColor.r, scratchColor.g, scratchColor.b] as [number, number, number]; });
  return {
    material, uniforms: u, feedback,
    setVideoSource(video: HTMLVideoElement | null, mirror = true) {
      if (!video) {
        if (activeVideoTex) { activeVideoTex.dispose(); activeVideoTex = null; }
        activeVideoEl = null;
        videoNode.value = videoFallback;
        u.videoMeta.value.set(0, mirror ? 1 : 0, 1 / 320, 1 / 240);
        return;
      }
      if (video !== activeVideoEl) {
        if (activeVideoTex) activeVideoTex.dispose();
        const vt = new VideoTexture(video);
        vt.minFilter = NearestFilter;
        vt.magFilter = NearestFilter;
        vt.generateMipmaps = false;
        vt.colorSpace = NoColorSpace;
        activeVideoTex = vt;
        activeVideoEl = video;
        videoNode.value = vt;
      }
      const w = Math.max(1, video.videoWidth || 320);
      const h = Math.max(1, video.videoHeight || 240);
      u.videoMeta.value.set(video.readyState >= 2 && video.videoWidth > 0 ? 1 : 0, mirror ? 1 : 0, 1 / w, 1 / h);
    },
    disposeResources() {
      spectrumTex.dispose(); motionTex.dispose(); cameraTex.dispose();
      if (activeVideoTex) { activeVideoTex.dispose(); activeVideoTex = null; }
      videoFallback.dispose();
    },
    applyAudio(audio?: Partial<AudioFrame> | null, live?: LiveAudioPatch | null) {
      if (!audio && !live) {
        if (!audioActive) return;
        audioActive = false;
        lastMotionFrameId = -1;
        lastPaletteSig = '';
        u.audio.value.set(0, 0, 0, 0);
        u.ditherMode.value = 0;
        u.pointer.value.set(0.5, 0.5, 0, 0);
        u.pointerActive.value = 0;
        u.motionMeta.value.set(0, 0.5, 0.5, 0);
        u.motionGesture.value.set(0, 0, 0, 0);
        u.motionSurge.value = 0;
        spectrumData.fill(0);
        spectrumTex.needsUpdate = true;
        resetMotionBytes();
        motionTex.needsUpdate = true;
        cameraTex.needsUpdate = true;
        u.intensity.value = baseRecipe.parameters.intensity;
        u.detail.value = baseRecipe.parameters.detail;
        for (let i = 0; i < baseRgb.length; i++) u.colors[i].value.set(baseRgb[i][0], baseRgb[i][1], baseRgb[i][2]);
        return;
      }
      audioActive = true;
      const frame = sanitizeAudio(audio);
      const patch = sanitizeLivePatch(live);
      u.audio.value.set(frame.bass, frame.mid, frame.treble, frame.onset);
      u.ditherMode.value = ditherModeIndex(patch.ditherMode);
      u.pointer.value.set(patch.pointer.x, patch.pointer.y, patch.pointer.vx, patch.pointer.vy);
      u.pointerActive.value = patch.pointer.active;
      u.motionMeta.value.set(patch.motion.energy, patch.motion.cx, patch.motion.cy, patch.motion.active);
      u.motionGesture.value.set(patch.motion.sweepX ?? 0, patch.motion.sweepY ?? 0, patch.motion.spread ?? 0, patch.motion.stillness ?? 0);
      u.motionSurge.value = patch.motion.surge;
      if (activeVideoEl && activeVideoEl.readyState >= 2 && activeVideoEl.videoWidth > 0) {
        u.videoMeta.value.x = 1;
        u.videoMeta.value.z = 1 / activeVideoEl.videoWidth;
        u.videoMeta.value.w = 1 / activeVideoEl.videoHeight;
      }
      if (patch.motion.active > 0) {
        const fid = patch.motion.frameId;
        if (fid === undefined || fid !== lastMotionFrameId) {
          if (fid !== undefined) lastMotionFrameId = fid;
          if (patch.motion.field) {
            motionData.set(patch.motion.field);
            motionTex.needsUpdate = true;
          }
          if (patch.motion.camera) {
            cameraData.set(patch.motion.camera);
            cameraTex.needsUpdate = true;
          }
        }
      }
      if (frame.spectrum) {
        for (let i = 0; i < SPECTRUM_BINS; i++) {
          const byte = Math.round(frame.spectrum[i] * 255);
          const off = i * 4;
          spectrumData[off] = byte;
          spectrumData[off + 1] = byte;
          spectrumData[off + 2] = byte;
          spectrumData[off + 3] = 255;
        }
        spectrumTex.needsUpdate = true;
      }
      u.intensity.value = Math.max(0.1, Math.min(2.4, baseRecipe.parameters.intensity + patch.intensityDelta));
      u.detail.value = Math.max(0, Math.min(1, baseRecipe.parameters.detail + patch.detailDelta));
      const hasOverride = !!patch.overridePalette && patch.overridePalette.length === baseRecipe.palette.length;
      const n = baseRecipe.palette.length;
      const shift = ((patch.roleShift % n) + n) % n;
      const sig = hasOverride ? `${shift}:${patch.overridePalette!.join('')}` : `${shift}:base`;
      if (sig !== lastPaletteSig) {
        lastPaletteSig = sig;
        if (hasOverride) {
          const src = patch.overridePalette!;
          for (let i = 0; i < n; i++) {
            scratchColor.set(src[(i + shift) % n]);
            u.colors[i].value.set(scratchColor.r, scratchColor.g, scratchColor.b);
          }
        } else {
          for (let i = 0; i < n; i++) {
            const rgb = baseRgb[(i + shift) % n];
            u.colors[i].value.set(rgb[0], rgb[1], rgb[2]);
          }
        }
      }
    },
    update(next: Recipe) {
      // Palette edits affect only display uniforms. Keep the transported field
      // intact instead of replaying feedback while the user drags a color picker.
      const simulationChanged = baseRecipe.seed !== next.seed ||
        (['scale', 'speed', 'intensity', 'detail'] as const).some(key => baseRecipe.parameters[key] !== next.parameters[key]);
      if (simulationChanged) feedback?.reset();
      baseRecipe = next;
      lastPaletteSig = '';
      u.seed.value = next.seed / 65535 * 60;
      for (const key of ['scale', 'speed', 'intensity', 'detail'] as const) u[key].value = next.parameters[key];
      next.palette.forEach((hex, i) => {
        scratchColor.set(hex);
        baseRgb[i] = [scratchColor.r, scratchColor.g, scratchColor.b];
        u.colors[i].value.set(scratchColor.r, scratchColor.g, scratchColor.b);
      });
    },
  };
}
