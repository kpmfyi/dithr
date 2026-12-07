import type { Recipe } from './recipes';

/** Transient studies 111–120: kinetic afterimages, torn carriers, shock-coupled sorting
 * and ballistic impulses in the lineage of the first ten, with native audio hooks.
 * Registry data only (no three.js imports). */
export const transientFamilies = [
  'shock-sort',
  'dual-rake',
  'whiplash',
  'snapback',
  'detonate',
  'arc-weld',
  'split-cell',
  'slip-comb',
  'glitch-iris',
  'drop-fault',
] as const;
export type TransientFamily = typeof transientFamilies[number];
export const isTransient = (family: string): family is TransientFamily => transientFamilies.some(value => value === family);

export const transientInfo: Record<TransientFamily, { name: string; subtitle: string; description: string; detail: string; number: string }> = {
  'shock-sort': {
    name: 'Shock sort',
    subtitle: 'Calm stays frozen; impact liquefies.',
    description: 'Expanding radial shockwaves unlock directional pixel sorting inside their rings, combing crisp silhouettes into electric dithered wakes while untouched zones hold still.',
    detail: 'Ring bite',
    number: '111',
  },
  'dual-rake': {
    name: 'Dual rake',
    subtitle: 'Two carriers beat and tear the frame.',
    description: 'An oblique rake and a fast horizontal carrier collide at incommensurate phases, snagging bold graphic masses into fractured ribbons with lingering accent afterimages.',
    detail: 'Carrier shear',
    number: '112',
  },
  whiplash: {
    name: 'Whiplash',
    subtitle: 'Elastic streaks outrun their own ghosts.',
    description: 'High-velocity curving ribbons accelerate through changing bends and shed slow-decaying dithered afterimages that trail behind the crisp foreground ink.',
    detail: 'Tension',
    number: '113',
  },
  snapback: {
    name: 'Snapback',
    subtitle: 'Rows stretch until the latch breaks.',
    description: 'Unequal horizontal bands accumulate shear tension and snap in opposing directions on impulses, leaving ragged combed seams across a stark ground.',
    detail: 'Latch density',
    number: '114',
  },
  detonate: {
    name: 'Detonate',
    subtitle: 'Every impulse carves a fresh crater.',
    description: 'Irregular multi-epicenter shockfronts collide and shatter into eccentric arc fragments with incandescent rim afterimages that ignite on audio transients.',
    detail: 'Front fracture',
    number: '115',
  },
  'arc-weld': {
    name: 'Arc weld',
    subtitle: 'Live voltage etches persistent scars.',
    description: 'Tangled high-contrast electrical filaments race along warped curl ridges, burning crisp dithered afterimage traces that linger as the live arc leaps elsewhere.',
    detail: 'Arc density',
    number: '116',
  },
  'split-cell': {
    name: 'Split cell',
    subtitle: 'Membranes shear and trade territory.',
    description: 'Bold unequal cells stretch, cleave and erode along razor-sharp boundaries, leaving bright stippled wakes wherever a membrane ruptures.',
    detail: 'Membrane cut',
    number: '117',
  },
  'slip-comb': {
    name: 'Slip comb',
    subtitle: 'Opposing currents hook the signal.',
    description: 'Counter-flowing pixel streams tear contoured islands into long horizontal combs and hooked curl afterimages with high-contrast figure/ground separation.',
    detail: 'Current curl',
    number: '118',
  },
  'glitch-iris': {
    name: 'Glitch iris',
    subtitle: 'Eccentric torque tears the aperture.',
    description: 'Off-center spiral cuts twist coarse graphic blocks into stippled arc fragments and radial afterimage streaks that pulse with bass energy.',
    detail: 'Torque cuts',
    number: '119',
  },
  'drop-fault': {
    name: 'Drop fault',
    subtitle: 'Falling rakes meet diagonal slip.',
    description: 'Unequal vertical rain-rakes collide with diagonal shear faults, dragging fractured pigment shards and dithered ghosts across a restless signal field.',
    detail: 'Fault angle',
    number: '120',
  },
};

export const transientPresets: Recipe[] = [
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-shock-sort', name: 'Shock sort / transient study', kind: 'animated-shader', family: 'shock-sort', seed: 11213, time: 3.25, parameters: { scale: 2.4, speed: 1.55, intensity: 1.18, detail: 0.62 }, palette: ['#f5f6f0', '#0055ff', '#b2ff2e', '#1a2030', '#ff3b6b'], tags: ['transient', 'signal', 'pixel sorting', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-dual-rake', name: 'Dual rake / transient study', kind: 'animated-shader', family: 'dual-rake', seed: 23197, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.15, detail: 0.64 }, palette: ['#f4efe6', '#ff3d2e', '#141926', '#00a896', '#ffe033'], tags: ['transient', 'signal', 'carrier', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-whiplash', name: 'Whiplash / transient study', kind: 'animated-shader', family: 'whiplash', seed: 34871, time: 3.25, parameters: { scale: 2.3, speed: 1.55, intensity: 1.18, detail: 0.6 }, palette: ['#12101f', '#ff4d6d', '#e4ff47', '#352a5c', '#45f0df'], tags: ['transient', 'signal', 'ribbons', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-snapback', name: 'Snapback / transient study', kind: 'animated-shader', family: 'snapback', seed: 46103, time: 3.25, parameters: { scale: 2.6, speed: 1.55, intensity: 1.15, detail: 0.62 }, palette: ['#f2f4ee', '#1045e8', '#151a22', '#ff4d94', '#c2ff3d'], tags: ['transient', 'signal', 'shear', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-detonate', name: 'Detonate / transient study', kind: 'animated-shader', family: 'detonate', seed: 57923, time: 3.25, parameters: { scale: 2.2, speed: 1.55, intensity: 1.2, detail: 0.58 }, palette: ['#0e131e', '#ff5a36', '#d8ff42', '#263859', '#6ef3d6'], tags: ['transient', 'signal', 'shockfront', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-arc-weld', name: 'Arc weld / transient study', kind: 'animated-shader', family: 'arc-weld', seed: 14929, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.16, detail: 0.66 }, palette: ['#0a1d26', '#ff6442', '#f2eed8', '#1b4965', '#62f5c8'], tags: ['transient', 'signal', 'filament', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-split-cell', name: 'Split cell / transient study', kind: 'animated-shader', family: 'split-cell', seed: 28057, time: 3.25, parameters: { scale: 2.4, speed: 1.5, intensity: 1.14, detail: 0.62 }, palette: ['#141b24', '#f7e49e', '#ff5468', '#2f455c', '#5ce6c0'], tags: ['transient', 'signal', 'membrane', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-slip-comb', name: 'Slip comb / transient study', kind: 'animated-shader', family: 'slip-comb', seed: 39619, time: 3.25, parameters: { scale: 2.6, speed: 1.55, intensity: 1.14, detail: 0.6 }, palette: ['#f6f3ec', '#d6289f', '#192231', '#38e8b0', '#ffb830'], tags: ['transient', 'signal', 'pixel sorting', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-glitch-iris', name: 'Glitch iris / transient study', kind: 'animated-shader', family: 'glitch-iris', seed: 51347, time: 3.25, parameters: { scale: 2.5, speed: 1.5, intensity: 1.16, detail: 0.58 }, palette: ['#efe8d8', '#ff3b24', '#161f2e', '#3262ff', '#d6ff3d'], tags: ['transient', 'signal', 'radial', 'audio', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'transient-drop-fault', name: 'Drop fault / transient study', kind: 'animated-shader', family: 'drop-fault', seed: 62819, time: 3.25, parameters: { scale: 2.4, speed: 1.55, intensity: 1.15, detail: 0.64 }, palette: ['#f1f4f6', '#0e47e6', '#eaff3b', '#1c2433', '#ff4785'], tags: ['transient', 'signal', 'faultline', 'audio', 'crisp'], review: 'candidate' },
];
