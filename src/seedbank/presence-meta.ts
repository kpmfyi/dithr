import type { Recipe } from './recipes';

/** Presence studies 121–130: camera & crowd optical-flow reactive projections.
 * Built for stage backdrops, crowd-facing cameras and webcam performance; runs
 * an autonomous deterministic choreography when no camera is attached.
 * Registry data only (no three.js imports). */
export const presenceFamilies = [
  'crowd-wake',
  'silhouette-tear',
  'aura-shock',
  'mirror-swarm',
  'echo-shadow',
  'thermal-bloom',
  'curtain-part',
  'kinetic-caustic',
  'ripple-stage',
  'crowd-sort',
] as const;
export type PresenceFamily = typeof presenceFamilies[number];
export const isPresence = (family: string): family is PresenceFamily => presenceFamilies.some(value => value === family);

export const presenceInfo: Record<PresenceFamily, { name: string; subtitle: string; description: string; detail: string; number: string }> = {
  'crowd-wake': {
    name: 'Crowd wake',
    subtitle: 'Every gesture drags a ribbon of ink.',
    description: 'Live optical flow pulls crisp nearest-neighbor ink ribbons in the exact direction of moving hands, dancers or crowd waves, leaving electric dithered wakes.',
    detail: 'Wake trail',
    number: '121',
  },
  'silhouette-tear': {
    name: 'Silhouette tear',
    subtitle: 'Your outline fractures the carrier.',
    description: 'Moving silhouettes tear horizontal scanline bands and lock pixel-sorting combs onto active body contours in the stark, high-contrast lineage of the first ten.',
    detail: 'Row fracture',
    number: '122',
  },
  'aura-shock': {
    name: 'Aura shock',
    subtitle: 'Jumps and waves fire shockfronts.',
    description: 'Sudden movement surges launch expanding high-contrast concentric shockrings from the weighted center of motion across the projection wall.',
    detail: 'Ring bite',
    number: '123',
  },
  'mirror-swarm': {
    name: 'Mirror swarm',
    subtitle: 'A dithered cloud gathers where you move.',
    description: 'Crisp dithered pixel clusters gravitate toward active presence zones and scatter into swirling filaments whenever someone sweeps across the camera.',
    detail: 'Swarm scatter',
    number: '124',
  },
  'echo-shadow': {
    name: 'Echo shadow',
    subtitle: 'Layered time-ghosts of every pose.',
    description: 'Records staggered contour strata of moving silhouettes across distinct palette roles like a living chronophotograph behind a performer.',
    detail: 'Contour steps',
    number: '125',
  },
  'thermal-bloom': {
    name: 'Thermal bloom',
    subtitle: 'Movement melts order into plasma.',
    description: 'A 2D spin-glass lattice stays sculptural in stillness and heats above criticality wherever people move, dissolving borders into shimmering dithered dust.',
    detail: 'Heat spread',
    number: '126',
  },
  'curtain-part': {
    name: 'Curtain part',
    subtitle: 'The projection veil parts as you pass.',
    description: 'Dense oblique graphic curtains physically bend, part and snap back around moving bodies and crowd ripples.',
    detail: 'Veil tension',
    number: '127',
  },
  'kinetic-caustic': {
    name: 'Kinetic caustic',
    subtitle: 'Motion bends light into sharp webs.',
    description: 'Live optical flow warps a 2D diffeomorphism, focusing luminous fold-and-cusp catastrophe caustics onto every gesture across the stage.',
    detail: 'Fold focus',
    number: '128',
  },
  'ripple-stage': {
    name: 'Ripple stage',
    subtitle: 'Every step sends waves across the wall.',
    description: 'A damped 2D wave tank injects kinetic impulses wherever motion occurs, sending crisp colliding interference crests across the entire backdrop.',
    detail: 'Wave sharpness',
    number: '129',
  },
  'crowd-sort': {
    name: 'Crowd sort',
    subtitle: 'Stillness holds; motion sorts the frame.',
    description: 'Untouched areas remain crisp and graphic while active motion zones unlock directional pixel sorting aligned with the local optical-flow vector.',
    detail: 'Sort reach',
    number: '130',
  },
};

export const presencePresets: Recipe[] = [
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-crowd-wake', name: 'Crowd wake / presence study', kind: 'animated-shader', family: 'crowd-wake', seed: 12107, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.18, detail: 0.62 }, palette: ['#0b0f18', '#00e5ff', '#f5f6f0', '#243b6b', '#ff3d7f'], tags: ['presence', 'camera', 'optical flow', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-silhouette-tear', name: 'Silhouette tear / presence study', kind: 'animated-shader', family: 'silhouette-tear', seed: 22193, time: 3.25, parameters: { scale: 2.4, speed: 1.55, intensity: 1.16, detail: 0.64 }, palette: ['#f4f6f0', '#0055ff', '#b5ff2e', '#151b26', '#ff3366'], tags: ['presence', 'camera', 'signal', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-aura-shock', name: 'Aura shock / presence study', kind: 'animated-shader', family: 'aura-shock', seed: 32411, time: 3.25, parameters: { scale: 2.3, speed: 1.5, intensity: 1.2, detail: 0.58 }, palette: ['#100d1c', '#ff5436', '#e4ff47', '#35245e', '#4ef2d2'], tags: ['presence', 'camera', 'shockfront', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-mirror-swarm', name: 'Mirror swarm / presence study', kind: 'animated-shader', family: 'mirror-swarm', seed: 42709, time: 3.25, parameters: { scale: 2.6, speed: 1.45, intensity: 1.15, detail: 0.6 }, palette: ['#0c1618', '#a6ff4d', '#f2f5e6', '#214d52', '#ff8c42'], tags: ['presence', 'camera', 'swarm', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-echo-shadow', name: 'Echo shadow / presence study', kind: 'animated-shader', family: 'echo-shadow', seed: 52919, time: 3.25, parameters: { scale: 2.4, speed: 1.45, intensity: 1.15, detail: 0.62 }, palette: ['#f2ece1', '#d9385a', '#161b29', '#3a66c9', '#f5c23b'], tags: ['presence', 'camera', 'silhouette', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-thermal-bloom', name: 'Thermal bloom / presence study', kind: 'animated-shader', family: 'thermal-bloom', seed: 16223, time: 3.25, parameters: { scale: 2.5, speed: 1.45, intensity: 1.14, detail: 0.56 }, palette: ['#12141f', '#ff643d', '#f5f0dc', '#4b3b75', '#ffd84d'], tags: ['presence', 'camera', 'ising', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-curtain-part', name: 'Curtain part / presence study', kind: 'animated-shader', family: 'curtain-part', seed: 26489, time: 3.25, parameters: { scale: 2.7, speed: 1.5, intensity: 1.16, detail: 0.64 }, palette: ['#efe9dc', '#1842e8', '#151822', '#7a879e', '#ff477e'], tags: ['presence', 'camera', 'veil', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-kinetic-caustic', name: 'Kinetic caustic / presence study', kind: 'animated-shader', family: 'kinetic-caustic', seed: 36821, time: 3.25, parameters: { scale: 2.6, speed: 1.4, intensity: 1.2, detail: 0.62 }, palette: ['#09101f', '#4af2d8', '#f6f5ea', '#204585', '#ff6b9c'], tags: ['presence', 'camera', 'caustics', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-ripple-stage', name: 'Ripple stage / presence study', kind: 'animated-shader', family: 'ripple-stage', seed: 47119, time: 3.25, parameters: { scale: 2.4, speed: 1.45, intensity: 1.18, detail: 0.58 }, palette: ['#0c1926', '#3ef0c8', '#f2f5eb', '#1f4e78', '#ff7052'], tags: ['presence', 'camera', 'waves', 'stage', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'presence-crowd-sort', name: 'Crowd sort / presence study', kind: 'animated-shader', family: 'crowd-sort', seed: 57413, time: 3.25, parameters: { scale: 2.5, speed: 1.55, intensity: 1.16, detail: 0.62 }, palette: ['#f3f4ed', '#e82975', '#141a26', '#00a896', '#d8ff3b'], tags: ['presence', 'camera', 'pixel sorting', 'stage', 'crisp'], review: 'candidate' },
];
