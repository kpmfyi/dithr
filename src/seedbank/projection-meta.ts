import type { Recipe } from './recipes';

/** Projection studies 131–140: full-resolution GPU VideoTexture-native stage,
 * portrait and crowd shaders built for projectors, LED walls and live performance.
 * Registry data only (no three.js imports). */
export const projectionFamilies = [
  'signal-mirror',
  'turing-skin',
  'strobe-stamp',
  'halftone-stage',
  'flow-prism',
  'bz-aura',
  'slit-scan',
  'voronoi-crowd',
  'gravity-rain',
  'laser-contour',
] as const;
export type ProjectionFamily = typeof projectionFamilies[number];
export const isProjection = (family: string): family is ProjectionFamily => projectionFamilies.some(value => value === family);

export const projectionInfo: Record<ProjectionFamily, { name: string; subtitle: string; description: string; detail: string; number: string }> = {
  'signal-mirror': {
    name: 'Signal mirror',
    subtitle: 'Crisp in stillness; torn in motion.',
    description: 'A full-resolution 5-color dithered camera portrait that holds razor-sharp detail at rest and tears into pixel-sorted wakes wherever you move or bass hits.',
    detail: 'Tear sensitivity',
    number: '131',
  },
  'turing-skin': {
    name: 'Turing skin',
    subtitle: 'Labyrinths grow along your outline.',
    description: 'Live full-resolution Sobel edges seed a 9-point Gray-Scott reaction-diffusion PDE, growing living coral labyrinths directly along faces, hands and silhouettes.',
    detail: 'Morphology',
    number: '132',
  },
  'strobe-stamp': {
    name: 'Strobe stamp',
    subtitle: 'Every beat freezes a ghost.',
    description: 'Audio onsets and movement surges stamp crisp frozen silhouettes into a decaying multi-layer chronophotograph while live motion continues around them.',
    detail: 'Stamp hold',
    number: '133',
  },
  'halftone-stage': {
    name: 'Halftone stage',
    subtitle: 'Live print screen under shear.',
    description: 'A rotating crisp-pixel print halftone driven by live camera luminance where optical flow shears ink registration apart during movement.',
    detail: 'Screen pitch',
    number: '134',
  },
  'flow-prism': {
    name: 'Flow prism',
    subtitle: 'Motion splits the ink plates.',
    description: 'Optical flow separates live camera contours into offset dithered ink plates like a misregistered risograph projection that snaps back in stillness.',
    detail: 'Plate split',
    number: '135',
  },
  'bz-aura': {
    name: 'BZ aura',
    subtitle: 'Chemical spirals launch from your fingertips.',
    description: 'Live Sobel edges continuously excite a 2D Belousov-Zhabotinsky cellular automaton, firing authentic colliding spiral waves off every moving edge.',
    detail: 'Excitability',
    number: '136',
  },
  'slit-scan': {
    name: 'Slit scan',
    subtitle: 'Every row remembers a different moment.',
    description: 'Time-displaced slit-scan feedback smears live camera silhouettes into fluid temporal ribbons whose direction responds to horizontal and vertical sweeps.',
    detail: 'Time lag',
    number: '137',
  },
  'voronoi-crowd': {
    name: 'Voronoi crowd',
    subtitle: 'Facets fracture around the stage.',
    description: 'Dynamic faceted Voronoi cells sample live camera luminance and shear apart along optical-flow vectors as performers cross the frame.',
    detail: 'Facet density',
    number: '138',
  },
  'gravity-rain': {
    name: 'Gravity rain',
    subtitle: 'Falling pixels pool on your hands.',
    description: 'Crisp dithered pixel rain cascades down the projection wall and catches on live Sobel edges—raise your arms to catch pools of light, drop them to release.',
    detail: 'Rain density',
    number: '139',
  },
  'laser-contour': {
    name: 'Laser contour',
    subtitle: 'Topographic lines cut across dark space.',
    description: 'Stark high-contrast topographic isolines and razor-sharp Sobel laser contours trace live movement on a deep venue ground for projectors and LED walls.',
    detail: 'Line density',
    number: '140',
  },
};

export const projectionPresets: Recipe[] = [
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-signal-mirror', name: 'Signal mirror / projection study', kind: 'animated-shader', family: 'signal-mirror', seed: 13109, time: 3.25, parameters: { scale: 2.5, speed: 1.45, intensity: 1.16, detail: 0.62 }, palette: ['#f4f6f0', '#0055ff', '#141a26', '#7a879e', '#b5ff2e'], tags: ['projection', 'video', 'portrait', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-turing-skin', name: 'Turing skin / projection study', kind: 'animated-shader', family: 'turing-skin', seed: 23173, time: 3.25, parameters: { scale: 2.4, speed: 1.4, intensity: 1.18, detail: 0.56 }, palette: ['#0c121a', '#52f2c8', '#f5f2e6', '#24486b', '#ff6452'], tags: ['projection', 'video', 'reaction diffusion', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-strobe-stamp', name: 'Strobe stamp / projection study', kind: 'animated-shader', family: 'strobe-stamp', seed: 33223, time: 3.25, parameters: { scale: 2.3, speed: 1.5, intensity: 1.2, detail: 0.6 }, palette: ['#100d1c', '#ff3d7f', '#f6f4ea', '#3a2b6e', '#d9ff3b'], tags: ['projection', 'video', 'strobe', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-halftone-stage', name: 'Halftone stage / projection study', kind: 'animated-shader', family: 'halftone-stage', seed: 43291, time: 3.25, parameters: { scale: 2.8, speed: 1.4, intensity: 1.14, detail: 0.64 }, palette: ['#f3ede0', '#e83b28', '#151b26', '#2864d8', '#ffd23f'], tags: ['projection', 'video', 'halftone', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-flow-prism', name: 'Flow prism / projection study', kind: 'animated-shader', family: 'flow-prism', seed: 53359, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.16, detail: 0.62 }, palette: ['#f5f1e6', '#ff2f8f', '#122038', '#00b8a9', '#ffe033'], tags: ['projection', 'video', 'risograph', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-bz-aura', name: 'BZ aura / projection study', kind: 'animated-shader', family: 'bz-aura', seed: 17417, time: 3.25, parameters: { scale: 2.4, speed: 1.45, intensity: 1.18, detail: 0.58 }, palette: ['#0e0c1a', '#ff5e7e', '#f7f3df', '#3d2c70', '#4ef2d2'], tags: ['projection', 'video', 'excitable', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-slit-scan', name: 'Slit scan / projection study', kind: 'animated-shader', family: 'slit-scan', seed: 27481, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.15, detail: 0.64 }, palette: ['#121824', '#3ef0c8', '#f5f2e8', '#33588c', '#ff6b4a'], tags: ['projection', 'video', 'slit-scan', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-voronoi-crowd', name: 'Voronoi crowd / projection study', kind: 'animated-shader', family: 'voronoi-crowd', seed: 37549, time: 3.25, parameters: { scale: 2.6, speed: 1.45, intensity: 1.16, detail: 0.58 }, palette: ['#f2eee4', '#d9483b', '#171d26', '#567885', '#f2b84b'], tags: ['projection', 'video', 'voronoi', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-gravity-rain', name: 'Gravity rain / projection study', kind: 'animated-shader', family: 'gravity-rain', seed: 47623, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.18, detail: 0.62 }, palette: ['#09101a', '#66f5ff', '#f4f7f2', '#1d4469', '#ff5488'], tags: ['projection', 'video', 'particles', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'projection-laser-contour', name: 'Laser contour / projection study', kind: 'animated-shader', family: 'laser-contour', seed: 57709, time: 3.25, parameters: { scale: 2.6, speed: 1.45, intensity: 1.22, detail: 0.66 }, palette: ['#07090f', '#00ffaa', '#f6f8f5', '#1b2c4a', '#ff2e63'], tags: ['projection', 'video', 'laser', 'stage', 'crisp'], review: 'candidate' },
];
