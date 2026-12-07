import { hexToOklch, maxChroma, oklchToHex } from './oklab.ts';
import type { FiveColors } from './palettes.ts';

export type SignalGrammar = 'radioactive-stock' | 'chromatic-shadow' | 'mineral-tension' | 'nocturne-acid';

export const signalGrammars: readonly { id: SignalGrammar; label: string; note: string }[] = [
  { id: 'radioactive-stock', label: 'Radioactive stock', note: 'High-key paper ground + dark ink + two clashing hyper-chroma accents.' },
  { id: 'chromatic-shadow', label: 'Chromatic shadow', note: 'Saturated midtone ground + near-black and near-white dueling inks.' },
  { id: 'mineral-tension', label: 'Mineral tension', note: 'Warm stone ground + oxidized patina body + electric mineral accent.' },
  { id: 'nocturne-acid', label: 'Nocturne acid', note: 'Deep dark abyss + dual electric harmonics + luminous pale trace.' },
];

const hash = (seed: number, salt: number) => {
  let x = Math.imul((seed ^ salt) + 0x9e3779b9, 0x45d9f3b);
  x = Math.imul(x ^ (x >>> 16), 0x45d9f3b);
  return ((x ^ (x >>> 16)) >>> 0) / 4294967296;
};

const atRole = (L: number, relChroma: number, h: number) => {
  const hue = ((h % 360) + 360) % 360;
  return oklchToHex(L, maxChroma(L, hue) * Math.max(0, Math.min(1, relChroma)), hue);
};

/** Forges an asymmetrical, high-tension 5-color palette in OKLCH (ground, accent, ink, body, trace).
 * Purely deterministic in (grammar, seed). */
export function forgeSignalPalette(grammar: SignalGrammar, seed: number): FiveColors {
  const baseHue = hash(seed, 11) * 360;
  const split = 115 + hash(seed, 23) * 95; // asymmetrical 115..210 deg tension
  const sub = 35 + hash(seed, 37) * 55;
  const jitter = (hash(seed, 53) - 0.5) * 0.05;

  if (grammar === 'radioactive-stock') {
    const paperHue = baseHue + 40 + hash(seed, 71) * 40;
    return [
      atRole(0.955 + jitter * 0.4, 0.07 + hash(seed, 79) * 0.06, paperHue),
      atRole(0.56 + jitter, 0.96, baseHue),
      atRole(0.19 + jitter * 0.5, 0.28, baseHue + 195),
      atRole(0.58 + jitter, 0.24, baseHue + 165),
      atRole(0.84 + jitter * 0.5, 0.95, baseHue + split),
    ];
  }
  if (grammar === 'chromatic-shadow') {
    return [
      atRole(0.52 + jitter, 0.72, baseHue),
      atRole(0.88 + jitter * 0.4, 0.94, baseHue + split),
      atRole(0.15 + jitter * 0.4, 0.32, baseHue + 180),
      atRole(0.94 + jitter * 0.3, 0.14, baseHue - sub),
      atRole(0.72 + jitter, 0.95, baseHue + sub),
    ];
  }
  if (grammar === 'mineral-tension') {
    const warm = 55 + hash(seed, 89) * 45;
    return [
      atRole(0.92 + jitter * 0.4, 0.13, warm),
      atRole(0.57 + jitter, 0.92, baseHue),
      atRole(0.21 + jitter * 0.5, 0.3, warm + 160),
      atRole(0.55 + jitter, 0.38, baseHue + 145),
      atRole(0.78 + jitter * 0.5, 0.88, baseHue - split * 0.5),
    ];
  }
  // nocturne-acid
  return [
    atRole(0.13 + jitter * 0.4, 0.38, baseHue),
    atRole(0.74 + jitter, 0.96, baseHue + split),
    atRole(0.93 + jitter * 0.3, 0.18, baseHue + 35),
    atRole(0.36 + jitter, 0.62, baseHue + 20),
    atRole(0.68 + jitter, 0.95, baseHue - split * 0.65),
  ];
}

/** Smooth shortest-arc OKLCH interpolation between two palettes, with optional live chroma boost. */
export function morphPalettesOklch(
  from: readonly string[],
  to: readonly string[],
  t: number,
  chromaBoost = 0,
): string[] {
  const mix = Math.max(0, Math.min(1, t));
  const boost = Math.max(0, Math.min(0.6, chromaBoost));
  return from.map((hexA, i) => {
    const hexB = to[i % to.length] ?? hexA;
    const [L1, C1, h1] = hexToOklch(hexA);
    const [L2, C2, h2] = hexToOklch(hexB);
    let dh = ((h2 - h1 + 540) % 360) - 180;
    if (C1 < 0.008) dh = 0;
    const L = L1 + (L2 - L1) * mix;
    const h = C1 < 0.008 ? h2 : (h1 + dh * mix + 360) % 360;
    const baseC = C1 + (C2 - C1) * mix;
    const C = boost > 0 ? baseC + (maxChroma(L, h) - baseC) * boost : baseC;
    return oklchToHex(L, C, h);
  });
}
