import { Color, DataTexture, Mesh, NearestFilter, NoToneMapping, OrthographicCamera, PlaneGeometry, RGBAFormat, RenderTarget, Scene, SRGBColorSpace, UnsignedByteType, Vector2, Vector4, VideoTexture } from 'three';
import { MeshBasicNodeMaterial, QuadMesh, WebGPURenderer } from 'three/webgpu';
import { Fn, abs, clamp, dot, float, floor, fract, max, mix, sin, step, texture, uniform, uv, vec2, vec3 } from 'three/tsl';
import { probeWebGPU } from './capabilities';
import { createEffect } from './effects';
import { bayer } from './kit';
import { timeLimit, validateRecipe, type Backend, type Recipe } from './recipes';
import { MOTION_HEIGHT, MOTION_WIDTH, deckBlendIndex, sanitizeLivePatch, sedimentModeIndex, videoMixIndex, type AudioFrame, type LiveAudioPatch } from './audio';

export type Runtime = Awaited<ReturnType<typeof createSeedbank>>;
export async function createSeedbank(canvas: HTMLCanvasElement, input: Recipe, backend: Backend = 'auto') {
  let recipe = validateRecipe(input);
  if (!['auto', 'webgpu', 'webgl2'].includes(backend)) throw new Error('Unknown renderer backend.');
  const capability = backend === 'webgl2' ? null : await probeWebGPU();
  if (backend === 'webgpu' && !capability?.supported) throw new Error(capability?.reason || 'WebGPU is unavailable.');
  const fallbackReason = backend === 'auto' && !capability?.supported ? capability?.reason : undefined;
  const renderer = new WebGPURenderer({ canvas, antialias: false, alpha: false, forceWebGL: backend === 'webgl2' || !!fallbackReason });
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.toneMapping = NoToneMapping;
  renderer.setPixelRatio(1);
  let effect = createEffect(recipe);
  const scene = new Scene();
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0, 2);
  camera.position.z = 1;
  const geometry = new PlaneGeometry(2, 2);
  const mesh = new Mesh(geometry, effect.material);
  mesh.frustumCulled = false;
  scene.add(mesh);
  // Optional Deck B + Universal Video Channel Mixer + Cumulative Sediment GPU compositor (allocated lazily).
  let deckBRecipe: Recipe | null = null;
  let effectB: ReturnType<typeof createEffect> | null = null;
  let videoSource: { el: HTMLVideoElement; mirror: boolean } | null = null;
  let compVideoTex: VideoTexture | null = null;
  const dummyVideoTex = new DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1, RGBAFormat, UnsignedByteType);
  dummyVideoTex.minFilter = NearestFilter; dummyVideoTex.magFilter = NearestFilter; dummyVideoTex.needsUpdate = true;
  const compCamBuf = new Uint8Array(MOTION_WIDTH * MOTION_HEIGHT * 4);
  const compCamTex = new DataTexture(compCamBuf, MOTION_WIDTH, MOTION_HEIGHT, RGBAFormat, UnsignedByteType);
  compCamTex.minFilter = NearestFilter; compCamTex.magFilter = NearestFilter; compCamTex.needsUpdate = true;
  let lastCompFrameId = -1;
  let sceneB: Scene | null = null;
  let meshB: Mesh | null = null;
  let rtA: RenderTarget | null = null;
  let rtB: RenderTarget | null = null;
  let rtComp: RenderTarget | null = null;
  let rtSedA: RenderTarget | null = null;
  let rtSedB: RenderTarget | null = null;
  let mixQuad: QuadMesh | null = null;
  let mixMaterial: MeshBasicNodeMaterial | null = null;
  let sedQuad: QuadMesh | null = null;
  let sedMaterial: MeshBasicNodeMaterial | null = null;
  let blitQuad: QuadMesh | null = null;
  let blitMaterial: MeshBasicNodeMaterial | null = null;
  let compVideoNode: ReturnType<typeof texture> | null = null;
  let sedPrevNode: ReturnType<typeof texture> | null = null;
  let blitSrcNode: ReturnType<typeof texture> | null = null;
  let sedPrimed = false;
  let lastSedReset = -1;
  let sedTick = 0;
  const deckMixU = uniform(0);
  const deckBlendU = uniform(0);
  const deckHasBU = uniform(0);
  const deckScreenU = uniform(new Vector2(960, 640));
  const videoMixU = uniform(0);
  const videoMixModeU = uniform(0);
  const compVideoMetaU = uniform(new Vector4(0, 1, 0, 0));
  const compPalU = [0, 1, 2, 3, 4].map(() => uniform(new Color('#000000')));
  const compPalCountU = uniform(3);
  const sedAmountU = uniform(0);
  const sedModeU = uniform(0);
  const sedResetU = uniform(1);
  const sedTickU = uniform(0);
  const compScratch = new Color();
  let lastCompPalSig = '';

  const syncCompPalette = (colors: readonly string[], shift: number) => {
    const n = colors.length;
    const normShift = n > 0 ? ((shift % n) + n) % n : 0;
    const sig = `${colors.join(',')}|${normShift}`;
    if (sig === lastCompPalSig) return;
    lastCompPalSig = sig;
    compPalCountU.value = n;
    for (let i = 0; i < 5; i++) {
      const hex = colors[(Math.min(i, n - 1) + normShift) % n] ?? '#000000';
      compScratch.set(hex);
      compPalU[i].value.copy(compScratch);
    }
  };

  const makeTarget = (w: number, h: number) =>
    new RenderTarget(w, h, { minFilter: NearestFilter, magFilter: NearestFilter, depthBuffer: false, stencilBuffer: false, generateMipmaps: false });

  const ensureCompositor = () => {
    if (rtA && rtB && mixQuad) return;
    const w = Math.max(1, canvas.width), h = Math.max(1, canvas.height);
    rtA = makeTarget(w, h);
    rtB = makeTarget(w, h);
    const texA = texture(rtA.texture);
    const texB = texture(rtB.texture);
    const camNode = texture(compCamTex);
    compVideoNode = texture(compVideoTex ?? dummyVideoTex);
    mixMaterial = new MeshBasicNodeMaterial();
    mixMaterial.depthTest = false; mixMaterial.depthWrite = false; mixMaterial.toneMapped = false;
    mixMaterial.colorNode = Fn(() => {
      const st = uv();
      const px = floor(st.mul(deckScreenU));
      const a = texA.sample(st).rgb;
      const b = texB.sample(st).rgb;
      const b4 = bayer(px, 4).add(1 / 32);
      const ign = fract(float(52.9829189).mul(fract(px.x.mul(.06711056).add(px.y.mul(.00583715)))));
      const lumaB = dot(b, vec3(.299, .587, .114));
      // Sample live video (full-res GPU VideoTexture when available, else 96×72 cameraTex).
      const camSample = camNode.sample(st);
      const vuv = vec2(mix(st.x, float(1).sub(st.x), compVideoMetaU.y), st.y);
      const invStep = vec2(1, 1).div(max(deckScreenU, vec2(1, 1))).mul(1.5);
      const vc = compVideoNode!.sample(vuv).rgb;
      const vl = dot(vc, vec3(.299, .587, .114));
      const vL = dot(compVideoNode!.sample(clamp(vuv.add(vec2(invStep.x.negate(), 0)), 0, 1)).rgb, vec3(.299, .587, .114));
      const vR = dot(compVideoNode!.sample(clamp(vuv.add(vec2(invStep.x, 0)), 0, 1)).rgb, vec3(.299, .587, .114));
      const vD = dot(compVideoNode!.sample(clamp(vuv.add(vec2(0, invStep.y.negate())), 0, 1)).rgb, vec3(.299, .587, .114));
      const vU = dot(compVideoNode!.sample(clamp(vuv.add(vec2(0, invStep.y)), 0, 1)).rgb, vec3(.299, .587, .114));
      const vEdge = clamp(abs(vR.sub(vL)).add(abs(vU.sub(vD))).mul(2.8), 0, 1);
      const hasVid = step(.5, compVideoMetaU.x);
      const vidLuma = mix(camSample.r, vl, hasVid);
      const vidEdge = mix(camSample.g, vEdge, hasVid);
      const fgMask = camSample.b;
      // Quantize video luma into active 2–5 color palette with crisp Bayer 4×4 dithering.
      const maxIdx = max(float(1), compPalCountU.sub(1));
      const q = clamp(floor(vidLuma.mul(maxIdx).add(b4)), 0, maxIdx);
      const palVid = mix(
        mix(
          mix(mix(compPalU[0], compPalU[1], step(.5, q)), compPalU[2], step(1.5, q)),
          compPalU[3],
          step(2.5, q),
        ),
        compPalU[4],
        step(3.5, q),
      );
      const accent = mix(
        mix(mix(compPalU[1], compPalU[2], step(2.5, compPalCountU)), compPalU[3], step(3.5, compPalCountU)),
        compPalU[4],
        step(4.5, compPalCountU),
      );
      // Deck A × Deck B composite (optionally matte-driven by video in mode 6).
      const m0 = step(b4, deckMixU);
      const m1 = step(ign, deckMixU);
      const m2 = step(float(1).sub(deckMixU), lumaB);
      const m3 = step(st.x, deckMixU);
      const deckMaskStd = mix(mix(mix(m0, m1, step(.5, deckBlendU)), m2, step(1.5, deckBlendU)), m3, step(2.5, deckBlendU));
      const isDeckMatte = step(5.5, videoMixModeU);
      const matteSignal = clamp(fgMask.mul(.65).add(vidLuma.mul(.35)), 0, 1);
      const matteMask = step(float(1).sub(clamp(videoMixU.mul(1.15), 0, 1)).add(b4.sub(.5).mul(.35)), matteSignal);
      const deckMask = mix(deckMaskStd, matteMask, isDeckMatte).mul(deckHasBU);
      const base = mix(a, b, deckMask);
      // Universal Video × Shader Channel Mix modes (1..5):
      // 1 = Foreground key, 2 = Luma split, 3 = Edge inlay, 4 = Channel weave, 5 = Video deck.
      const fgKey = step(float(1).sub(videoMixU).add(b4.sub(.5).mul(.25)), fgMask);
      const resFg = mix(base, palVid, fgKey);
      const lumaKey = step(float(1).sub(videoMixU).add(b4.sub(.5).mul(.22)), vidLuma);
      const resLuma = mix(base, palVid, lumaKey);
      const edgeHit = step(float(.55).sub(videoMixU.mul(.46)), vidEdge);
      const resEdge = mix(base, accent, edgeHit);
      const weaveOdd = step(.5, fract(px.x.add(px.y).mul(.5)));
      const weaveMask = step(b4, videoMixU);
      const weaveRgb = vec3(mix(base.r, palVid.r, weaveMask), mix(base.g, palVid.g, weaveOdd.mul(weaveMask)), mix(base.b, palVid.b, float(1).sub(weaveOdd).mul(weaveMask)));
      const resDeck = mix(base, palVid, step(b4, videoMixU));
      let out = base;
      out = mix(out, resFg, step(.5, videoMixModeU).mul(step(videoMixModeU, 1.5)));
      out = mix(out, resLuma, step(1.5, videoMixModeU).mul(step(videoMixModeU, 2.5)));
      out = mix(out, resEdge, step(2.5, videoMixModeU).mul(step(videoMixModeU, 3.5)));
      out = mix(out, weaveRgb, step(3.5, videoMixModeU).mul(step(videoMixModeU, 4.5)));
      out = mix(out, resDeck, step(4.5, videoMixModeU).mul(step(videoMixModeU, 5.5)));
      return out;
    })();
    mixQuad = new QuadMesh(mixMaterial);
  };

  const ensureSediment = () => {
    ensureCompositor();
    if (rtComp && rtSedA && rtSedB && sedQuad && blitQuad) return;
    const w = Math.max(1, canvas.width), h = Math.max(1, canvas.height);
    rtComp = makeTarget(w, h);
    rtSedA = makeTarget(w, h);
    rtSedB = makeTarget(w, h);
    const curNode = texture(rtComp.texture);
    sedPrevNode = texture(rtSedA.texture);
    sedMaterial = new MeshBasicNodeMaterial();
    sedMaterial.depthTest = false; sedMaterial.depthWrite = false; sedMaterial.toneMapped = false;
    sedMaterial.colorNode = Fn(() => {
      const st = uv();
      const px = floor(st.mul(deckScreenU));
      const cur = curNode.sample(st).rgb;
      const prev = sedPrevNode!.sample(st).rgb;
      const lCur = dot(cur, vec3(.299, .587, .114));
      const lPrev = dot(prev, vec3(.299, .587, .114));
      // Deterministic crisp-pixel hash that drifts slowly per frame so sediment updates cleanly without smearing.
      const h = fract(sin(dot(px.add(vec2(sedTickU.mul(.37), sedTickU.mul(.19))), vec2(12.9898, 78.233))).mul(43758.5453));
      const retain = float(.72).add(sedAmountU.mul(.275));
      // Mode 1: Crystallize — keeps brighter/higher-contrast structure from history, yields on slow deterministic thaw.
      const keepCryst = step(lCur.add(.04), lPrev).mul(step(h, retain));
      const mCryst = mix(cur, prev, keepCryst);
      // Mode 2: Layer strata — crisp Bayer-like palimpsest accumulation across a verse/chorus.
      const keepLayer = step(h, retain);
      const mLayer = mix(cur, prev, keepLayer);
      // Mode 3: Erode carve — retains bright skeleton of history while high-energy dark/contrasting strokes carve into it.
      const carve = step(float(.18).add(sedAmountU.mul(.25)), abs(lCur.sub(lPrev)));
      const keepErode = step(h, retain).mul(float(1).sub(carve.mul(.55)));
      const mErode = mix(cur, prev, keepErode);
      let out = cur;
      out = mix(out, mCryst, step(.5, sedModeU).mul(step(sedModeU, 1.5)));
      out = mix(out, mLayer, step(1.5, sedModeU).mul(step(sedModeU, 2.5)));
      out = mix(out, mErode, step(2.5, sedModeU));
      return mix(out, cur, step(.5, sedResetU));
    })();
    sedQuad = new QuadMesh(sedMaterial);
    blitSrcNode = texture(rtSedB.texture);
    blitMaterial = new MeshBasicNodeMaterial();
    blitMaterial.depthTest = false; blitMaterial.depthWrite = false; blitMaterial.toneMapped = false;
    blitMaterial.colorNode = Fn(() => blitSrcNode!.sample(uv()).rgb)();
    blitQuad = new QuadMesh(blitMaterial);
  };
  const disposeDeckB = () => {
    effectB?.feedback?.dispose(); effectB?.disposeResources(); effectB?.material.dispose();
    effectB = null; deckBRecipe = null;
    if (meshB && sceneB) sceneB.remove(meshB);
    meshB = null; sceneB = null;
  };
  try {
    await renderer.init();
    const actual = (renderer.backend as unknown as { isWebGPUBackend?: boolean }).isWebGPUBackend ? 'webgpu' : 'webgl2';
    if (backend === 'webgpu' && actual !== 'webgpu') throw new Error('WebGPU is unavailable on this browser. Choose WebGL2 or Auto.');
  } catch (error) {
    effect.feedback?.dispose(); effect.material.dispose(); geometry.dispose(); renderer.dispose(); throw error;
  }
  const actualBackend = (renderer.backend as unknown as { isWebGPUBackend?: boolean }).isWebGPUBackend ? 'webgpu' : 'webgl2';
  let disposed = false;
  const alive = () => { if (disposed) throw new Error('Renderer has been disposed.'); };
  const runtime = {
    backend: actualBackend, fallbackReason,
    get recipe() { return validateRecipe(recipe); },
    setRecipe(input: Recipe) {
      alive();
      const next = validateRecipe(input);
      if (next.family !== recipe.family || next.palette.length !== recipe.palette.length) {
        const old = effect;
        effect = createEffect(next);
        effect.uniforms.aspect.value = canvas.width / canvas.height;
        mesh.material = effect.material;
        effect.feedback?.resize(canvas.width, canvas.height);
        if (videoSource) effect.setVideoSource(videoSource.el, videoSource.mirror);
        old.feedback?.dispose(); old.disposeResources(); old.material.dispose();
      } else effect.update(next);
      recipe = next;
    },
    setVideoSource(video: HTMLVideoElement | null, mirror = true) {
      alive();
      videoSource = video ? { el: video, mirror } : null;
      effect.setVideoSource(video, mirror);
      effectB?.setVideoSource(video, mirror);
      if (compVideoTex) { compVideoTex.dispose(); compVideoTex = null; }
      if (video) {
        compVideoTex = new VideoTexture(video);
        compVideoTex.minFilter = NearestFilter;
        compVideoTex.magFilter = NearestFilter;
        compVideoTex.generateMipmaps = false;
        if (compVideoNode) compVideoNode.value = compVideoTex;
        compVideoMetaU.value.set(1, mirror ? 1 : 0, 0, 0);
      } else {
        if (compVideoNode) compVideoNode.value = dummyVideoTex;
        compVideoMetaU.value.set(0, mirror ? 1 : 0, 0, 0);
      }
    },
    setDeckB(input: Recipe | null) {
      alive();
      if (!input) { disposeDeckB(); return; }
      const next = validateRecipe(input);
      if (effectB && deckBRecipe && next.family === deckBRecipe.family && next.palette.length === deckBRecipe.palette.length) {
        effectB.update(next);
        deckBRecipe = next;
        return;
      }
      disposeDeckB();
      ensureCompositor();
      effectB = createEffect(next);
      effectB.uniforms.aspect.value = canvas.width / canvas.height;
      effectB.feedback?.resize(canvas.width, canvas.height);
      if (videoSource) effectB.setVideoSource(videoSource.el, videoSource.mirror);
      sceneB = new Scene();
      meshB = new Mesh(geometry, effectB.material);
      meshB.frustumCulled = false;
      sceneB.add(meshB);
      deckBRecipe = next;
    },
    resize(width: number, height: number) {
      alive();
      if (![width, height].every(n => Number.isInteger(n) && n >= 1 && n <= 2048)) throw new Error('Render size must be 1–2048 pixels per side.');
      renderer.setSize(width, height, false);
      effect.uniforms.aspect.value = width / height;
      effect.feedback?.resize(width, height);
      deckScreenU.value.set(width, height);
      if (rtA && rtB) { rtA.setSize(width, height); rtB.setSize(width, height); }
      if (rtComp && rtSedA && rtSedB) { rtComp.setSize(width, height); rtSedA.setSize(width, height); rtSedB.setSize(width, height); sedPrimed = false; }
      if (effectB) { effectB.uniforms.aspect.value = width / height; effectB.feedback?.resize(width, height); }
    },
    render(time: number, audio?: Partial<AudioFrame> | null, live?: LiveAudioPatch | null) {
      alive();
      if (!Number.isFinite(time) || time < 0 || time > timeLimit(recipe.family)) throw new Error(`Time must be between 0 and ${timeLimit(recipe.family)} seconds.`);
      effect.applyAudio(audio, live);
      effect.uniforms.time.value = time;
      effect.feedback?.advance(renderer, time);
      const patch = live ? sanitizeLivePatch(live) : null;
      const useDeckB = !!(effectB && sceneB && deckBRecipe && patch && (patch.deckMix > 0.001 || (patch.videoMixMode === 'deck-matte' && patch.videoMix > 0.001)));
      const useVideoMix = !!(patch && patch.videoMixMode !== 'off' && patch.videoMix > 0.001 && (videoSource || patch.motion.active > 0.5));
      const useSediment = !!(patch && patch.sedimentMode !== 'off' && patch.sediment > 0.001);
      if (useDeckB || useVideoMix || useSediment) {
        if (useSediment) ensureSediment();
        else ensureCompositor();
        if (patch?.motion.camera && (patch.motion.frameId === undefined || patch.motion.frameId !== lastCompFrameId)) {
          compCamBuf.set(patch.motion.camera);
          compCamTex.needsUpdate = true;
          if (patch.motion.frameId !== undefined) lastCompFrameId = patch.motion.frameId;
        }
        const vidReady = !!(videoSource && videoSource.el.readyState >= 2 && videoSource.el.videoWidth > 0);
        compVideoMetaU.value.set(vidReady ? 1 : 0, videoSource?.mirror ? 1 : 0, 0, 0);
        syncCompPalette(patch?.overridePalette ?? recipe.palette, patch?.roleShift ?? 0);
        deckMixU.value = useDeckB ? (patch?.deckMix ?? 0) : 0;
        deckBlendU.value = deckBlendIndex(patch?.deckBlend);
        deckHasBU.value = useDeckB ? 1 : 0;
        videoMixU.value = useVideoMix ? (patch?.videoMix ?? 0) : 0;
        videoMixModeU.value = useVideoMix ? videoMixIndex(patch?.videoMixMode) : 0;
        renderer.setRenderTarget(rtA!);
        renderer.render(scene, camera);
        if (useDeckB && effectB && sceneB && deckBRecipe) {
          const timeB = Math.min(timeLimit(deckBRecipe.family), time);
          effectB.applyAudio(audio, live);
          effectB.uniforms.time.value = timeB;
          effectB.feedback?.advance(renderer, timeB);
          renderer.setRenderTarget(rtB!);
          renderer.render(sceneB, camera);
        }
        if (useSediment && rtComp && rtSedA && rtSedB && sedQuad && blitQuad && sedPrevNode && blitSrcNode) {
          renderer.setRenderTarget(rtComp);
          mixQuad!.render(renderer);
          const resetNow = !sedPrimed || patch!.sedimentReset !== lastSedReset;
          sedAmountU.value = patch!.sediment;
          sedModeU.value = sedimentModeIndex(patch!.sedimentMode);
          sedResetU.value = resetNow ? 1 : 0;
          sedTick = (sedTick + 1) % 65536;
          sedTickU.value = sedTick;
          sedPrevNode.value = rtSedA.texture;
          renderer.setRenderTarget(rtSedB);
          sedQuad.render(renderer);
          blitSrcNode.value = rtSedB.texture;
          renderer.setRenderTarget(null);
          blitQuad.render(renderer);
          const swap = rtSedA; rtSedA = rtSedB; rtSedB = swap;
          sedPrimed = true;
          lastSedReset = patch!.sedimentReset;
          return;
        }
        sedPrimed = false;
        renderer.setRenderTarget(null);
        mixQuad!.render(renderer);
        return;
      }
      sedPrimed = false;
      renderer.setRenderTarget(null);
      renderer.render(scene, camera);
    },
    async compile() { alive(); await effect.feedback?.compile(renderer); await renderer.compileAsync(scene, camera); },
    async capture(time = recipe.time) {
      runtime.render(time);
      return new Promise<Blob>((resolve, reject) => canvas.toBlob(blob => blob ? resolve(blob) : reject(new Error('PNG export failed.')), 'image/png'));
    },
    async measure(samples = 60) {
      alive();
      if (!Number.isInteger(samples) || samples < 10 || samples > 240) throw new Error('Measurement requires 10–240 frames.');
      const timings: number[] = [];
      for (let i = 0; i < samples + 10; i++) {
        await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
        const start = performance.now(); runtime.render(Math.min(timeLimit(recipe.family), recipe.time + i / 60));
        if (i >= 10) timings.push(performance.now() - start);
      }
      timings.sort((a, b) => a - b);
      runtime.render(recipe.time);
      return { ...runtime.environment(), samples, warmupFrames: 10, metric: 'CPU render submission (not GPU execution or FPS)', medianMs: timings[Math.floor(samples / 2)], p95Ms: timings[Math.floor(samples * 0.95)], measuredAt: new Date().toISOString() };
    },
    environment() {
      const native = renderer.backend as unknown as { gl?: WebGL2RenderingContext; device?: { adapterInfo?: { vendor: string; architecture: string; device: string; description: string } } };
      const gl = native.gl;
      const ext = gl?.getExtension('WEBGL_debug_renderer_info');
      const info = native.device?.adapterInfo;
      return { ...effect.feedback?.environment(), backend: actualBackend, fallbackReason, browser: navigator.userAgent, width: canvas.width, height: canvas.height, pixelRatio: 1, adapter: gl ? (ext ? String(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL)) : String(gl.getParameter(gl.RENDERER))) : info ? `${info.vendor} ${info.architecture} ${info.device} ${info.description}`.trim() : 'not exposed' };
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      disposeDeckB();
      rtA?.dispose(); rtB?.dispose(); rtComp?.dispose(); rtSedA?.dispose(); rtSedB?.dispose();
      mixMaterial?.dispose(); sedMaterial?.dispose(); blitMaterial?.dispose();
      compVideoTex?.dispose(); dummyVideoTex.dispose(); compCamTex.dispose();
      effect.feedback?.dispose(); effect.disposeResources(); effect.material.dispose();
      geometry.dispose(); renderer.dispose();
    },
  };
  try {
    runtime.resize(960, 640);
    await runtime.compile();
    runtime.render(recipe.time);
  } catch (error) { runtime.dispose(); throw error; }
  return runtime;
}
