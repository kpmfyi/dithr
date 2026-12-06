import type { Recipe } from './recipes';

/** Aleatory studies 101–110: emergent fields, phase transitions, morphogenesis and pure entropy.
 * Registry data only (no three.js imports). */
export const aleatoryFamilies = [
  'vellum',
  'cleave',
  'lichen',
  'caustic-loom',
  'spiral-bz',
  'anneal',
  'mycelium',
  'aurora-drift',
  'turing-foam',
  'rps-vortex',
] as const;
export type AleatoryFamily = typeof aleatoryFamilies[number];
export const isAleatory = (family: string): family is AleatoryFamily => aleatoryFamilies.some(value => value === family);

export const aleatoryInfo: Record<AleatoryFamily, { name: string; subtitle: string; description: string; detail: string; number: string }> = {
  vellum: {
    name: 'Vellum',
    subtitle: 'Incompressible currents fold silk into silk.',
    description: 'Analytical divergence-free curl streams advect pigment with stochastic sub-pixel rounding and rank sharpening, drawing gossamer filaments without smear or scanlines.',
    detail: 'Filament shear',
    number: '101',
  },
  cleave: {
    name: 'Cleave',
    subtitle: 'Stress finds the invisible seam.',
    description: 'Recursive anisotropic half-space cleavages slip along wandering stress eigenvectors, concentrating luminous dithered veins along active faults.',
    detail: 'Fault depth',
    number: '102',
  },
  lichen: {
    name: 'Lichen',
    subtitle: 'Growth only where the edge is lonely.',
    description: 'A stochastic cellular growth automaton branches preferentially into sparse neighborhoods across a drifting nutrient field while older colonies dissolve into spore haze.',
    detail: 'Branching',
    number: '103',
  },
  'caustic-loom': {
    name: 'Caustic loom',
    subtitle: 'Where the map folds, light gathers.',
    description: 'The Jacobian determinant of a drifting non-periodic diffeomorphism focuses light into razor-sharp fold and cusp catastrophe webs.',
    detail: 'Fold tension',
    number: '104',
  },
  'spiral-bz': {
    name: 'Spiral BZ',
    subtitle: 'A chemical wave curls around its own wake.',
    description: 'A spatial excitable automaton propagates self-sustaining colliding wavefronts and spiral arms through refractory recovery with spontaneous pacemaker sparks.',
    detail: 'Excitability',
    number: '105',
  },
  anneal: {
    name: 'Anneal',
    subtitle: 'Order condenses at the edge of heat.',
    description: 'Checkerboard Metropolis spin-glass annealing cools discrete domains into sculptural marble where temperature drops and melts boundaries into critical-point dust where plumes pass.',
    detail: 'Criticality',
    number: '106',
  },
  mycelium: {
    name: 'Mycelium',
    subtitle: 'Five irrational rhythms never repeat.',
    description: 'Aperiodic 5-fold and 7-fold quasicrystalline wavevectors drift on independent random walks, dissolving and re-crystallizing through stochastic nearest-neighbor transport.',
    detail: 'Symmetry mix',
    number: '107',
  },
  'aurora-drift': {
    name: 'Aurora drift',
    subtitle: 'Weightless light takes sudden leaps.',
    description: 'Luminous wisps nucleate along wandering zero-crossings anywhere in the plane and ride heavy-tailed Lévy jumps and curl currents into floating ribbons.',
    detail: 'Jump spread',
    number: '108',
  },
  'turing-foam': {
    name: 'Turing foam',
    subtitle: 'Two rates compete and draw a labyrinth.',
    description: 'A 9-point isotropic activator-inhibitor reaction-diffusion PDE self-organizes from stochastic dust into living labyrinths, rosettes and dividing spots.',
    detail: 'Morphology',
    number: '109',
  },
  'rps-vortex': {
    name: 'RPS vortex',
    subtitle: 'Five species chase each other in spirals.',
    description: 'A 5-state cyclic dominance spatial ecology lets every palette role predate two others across a curl-biased lattice, weaving interlocking razor-sharp spiral territories.',
    detail: 'Mutation',
    number: '110',
  },
};

export const aleatoryPresets: Recipe[] = [
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-vellum', name: 'Vellum / aleatory study', kind: 'animated-shader', family: 'vellum', seed: 10429, time: 3.25, parameters: { scale: 2.8, speed: 1.4, intensity: 1.15, detail: 0.62 }, palette: ['#0c1118', '#e8c57a', '#f4f0e6', '#2c4a66', '#ff6e54'], tags: ['aleatory', 'curl flow', 'filaments', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-cleave', name: 'Cleave / aleatory study', kind: 'animated-shader', family: 'cleave', seed: 21787, time: 3.25, parameters: { scale: 2.5, speed: 1.35, intensity: 1.15, detail: 0.58 }, palette: ['#f3efe6', '#d9483b', '#171d26', '#7b8794', '#f2b84b'], tags: ['aleatory', 'tectonic', 'fracture', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-lichen', name: 'Lichen / aleatory study', kind: 'animated-shader', family: 'lichen', seed: 33461, time: 3.25, parameters: { scale: 2.6, speed: 1.4, intensity: 1.12, detail: 0.56 }, palette: ['#111917', '#a8e86c', '#eef3df', '#2d574c', '#f5a962'], tags: ['aleatory', 'growth', 'automaton', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-caustic-loom', name: 'Caustic loom / aleatory study', kind: 'animated-shader', family: 'caustic-loom', seed: 44893, time: 3.25, parameters: { scale: 2.7, speed: 1.35, intensity: 1.2, detail: 0.64 }, palette: ['#090f1f', '#4ee6d4', '#f7f5eb', '#23427a', '#ff7096'], tags: ['aleatory', 'caustics', 'jacobian', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-spiral-bz', name: 'Spiral BZ / aleatory study', kind: 'animated-shader', family: 'spiral-bz', seed: 55109, time: 3.25, parameters: { scale: 2.4, speed: 1.45, intensity: 1.15, detail: 0.58 }, palette: ['#120e1c', '#ff5e7e', '#f8f2dc', '#4c3575', '#52e5c7'], tags: ['aleatory', 'excitable', 'spirals', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-anneal', name: 'Anneal / aleatory study', kind: 'animated-shader', family: 'anneal', seed: 18617, time: 3.25, parameters: { scale: 2.5, speed: 1.4, intensity: 1.1, detail: 0.55 }, palette: ['#efe9dc', '#2653d6', '#16181f', '#9ba8b8', '#f05d3b'], tags: ['aleatory', 'ising', 'phase transition', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-mycelium', name: 'Mycelium / aleatory study', kind: 'animated-shader', family: 'mycelium', seed: 29411, time: 3.25, parameters: { scale: 3.1, speed: 1.35, intensity: 1.12, detail: 0.6 }, palette: ['#16131c', '#e6b85c', '#f2ece1', '#5a436e', '#63d9b4'], tags: ['aleatory', 'quasicrystal', 'aperiodic', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-aurora-drift', name: 'Aurora drift / aleatory study', kind: 'animated-shader', family: 'aurora-drift', seed: 41203, time: 3.25, parameters: { scale: 2.6, speed: 1.4, intensity: 1.2, detail: 0.62 }, palette: ['#080d1a', '#5df2b8', '#f0f7f4', '#264878', '#b87cff'], tags: ['aleatory', 'levy', 'ribbons', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-turing-foam', name: 'Turing foam / aleatory study', kind: 'animated-shader', family: 'turing-foam', seed: 52837, time: 3.25, parameters: { scale: 2.5, speed: 1.4, intensity: 1.15, detail: 0.54 }, palette: ['#f2ede2', '#d9534f', '#19222b', '#6d8c89', '#e8b647'], tags: ['aleatory', 'reaction diffusion', 'morphogenesis', 'crisp'], review: 'candidate' },
  { schemaVersion: 1, generatorVersion: '1.9.0', id: 'aleatory-rps-vortex', name: 'RPS vortex / aleatory study', kind: 'animated-shader', family: 'rps-vortex', seed: 61909, time: 3.25, parameters: { scale: 2.4, speed: 1.45, intensity: 1.1, detail: 0.5 }, palette: ['#141824', '#ff6452', '#f2e8cf', '#3a7d7c', '#9c6ade'], tags: ['aleatory', 'cyclic', 'ecology', 'crisp'], review: 'candidate' },
];
