// Custom glyph ink-density auto-sorting (merged from best-eye) +
// pre-rasterized monospace glyph alpha atlas for the Rust WASM compositor.

const inkCache = new Map<string, number>();
let measureCtx: CanvasRenderingContext2D | null | undefined;

function fallbackInk(ch: string): number {
  const order = " `.'·,^\":;-_~<>!i|l1/\\(){}[]?+r*tfjcxvunzsoae=023456789◇○△▽◈◆●░▒▓#%$&@MWBQ█";
  const idx = order.indexOf(ch);
  return idx >= 0 ? idx / order.length : 0.5;
}

function measureGlyphInk(ch: string): number {
  const cached = inkCache.get(ch);
  if (cached !== undefined) return cached;
  if (measureCtx === undefined) {
    if (typeof document !== 'undefined') {
      const c = document.createElement('canvas');
      c.width = 20;
      c.height = 28;
      measureCtx = c.getContext('2d', { willReadFrequently: true });
    } else {
      measureCtx = null;
    }
  }
  let score: number;
  if (measureCtx) {
    measureCtx.clearRect(0, 0, 20, 28);
    measureCtx.fillStyle = '#fff';
    measureCtx.font = '500 20px "IBM Plex Mono", ui-monospace, monospace';
    measureCtx.textAlign = 'center';
    measureCtx.textBaseline = 'middle';
    measureCtx.fillText(ch, 10, 14);
    const data = measureCtx.getImageData(0, 0, 20, 28).data;
    let sum = 0;
    for (let i = 3; i < data.length; i += 4) sum += data[i];
    score = sum / (20 * 28 * 255);
  } else {
    score = fallbackInk(ch);
  }
  if (inkCache.size >= 2048) inkCache.clear();
  inkCache.set(ch, score);
  return score;
}

const rampCache = new Map<string, Uint32Array>();

/** Compiles a user glyph string into a Uint32Array of Unicode code points for Rust WASM. */
export function compileCustomRamp(raw: string, autoSort: boolean, invert: boolean): Uint32Array {
  const key = `${autoSort ? 1 : 0}|${invert ? 1 : 0}|${raw}`;
  const hit = rampCache.get(key);
  if (hit) return hit;

  let chars: string[];
  if (autoSort) {
    const seen = new Set<string>();
    chars = [];
    for (const ch of Array.from(raw || ' .:-=+*#%@')) {
      if (/\s/.test(ch)) continue;
      if (!seen.has(ch)) {
        seen.add(ch);
        chars.push(ch);
      }
    }
    if (chars.length === 0) chars = ['.', ':', '-', '=', '+', '*', '#', '@'];
    chars.sort((a, b) => measureGlyphInk(a) - measureGlyphInk(b));
    if (invert) chars.reverse();
    chars = [' ', ...chars];
  } else {
    chars = Array.from(raw || ' .:-=+*#%@');
    if (chars.length === 0) chars = [' ', '.', '*', '#'];
    if (invert) chars.reverse();
  }

  const out = new Uint32Array(chars.length);
  for (let i = 0; i < chars.length; i++) {
    out[i] = chars[i].codePointAt(0) ?? 32;
  }
  if (rampCache.size > 48) rampCache.clear();
  rampCache.set(key, out);
  return out;
}

// Built-in Unicode glyphs used across all 9 render styles (plus printable ASCII 32..126).
const BASE_UNICODE_CHARS = '·≈∿⟨⟩─│━┃╲╱◇◈◆○●◦◌◎¤✦░▒▓█•△▽▀▄♥♡★☆';

function buildBaseCodepoints(extraRamp?: Uint32Array): Uint32Array {
  const set = new Set<number>();
  for (let cp = 32; cp < 127; cp++) set.add(cp);
  for (const ch of Array.from(BASE_UNICODE_CHARS)) {
    const cp = ch.codePointAt(0);
    if (cp !== undefined) set.add(cp);
  }
  if (extraRamp) {
    for (let i = 0; i < extraRamp.length; i++) set.add(extraRamp[i]);
  }
  return Uint32Array.from(set);
}

export interface RasterizedAtlas {
  cellW: number;
  cellH: number;
  codepoints: Uint32Array;
  alpha: Uint8Array;
  key: string;
}

const atlasCache = new Map<string, RasterizedAtlas>();

/** Rasterizes all needed glyph alpha masks once per integer `(cellPxW, cellPxH)` & custom set. */
export function getGlyphAtlas(cellPxW: number, cellPxH: number, extraRamp?: Uint32Array, fontGen = 0): RasterizedAtlas | null {
  if (typeof document === 'undefined') return null;
  const gw = Math.max(3, Math.round(cellPxW));
  const gh = Math.max(5, Math.round(cellPxH));
  let extraSig = '';
  if (extraRamp) {
    for (let i = 0; i < extraRamp.length; i++) {
      const cp = extraRamp[i];
      if (cp >= 127) extraSig += String.fromCodePoint(cp);
    }
  }
  const key = `${gw}x${gh}|${fontGen}|${extraSig}`;
  const hit = atlasCache.get(key);
  if (hit) return hit;

  const codepoints = buildBaseCodepoints(extraRamp);
  const count = codepoints.length;
  const canvas = document.createElement('canvas');
  canvas.width = gw;
  canvas.height = gh;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  if (!ctx) return null;

  const fontSize = Math.max(5.5, gh * 0.96);
  ctx.font = `500 ${fontSize.toFixed(1)}px "IBM Plex Mono", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = '#ffffff';

  const stride = gw * gh;
  const alpha = new Uint8Array(count * stride);
  const cx = gw * 0.5;
  const cy = gh * 0.54;

  for (let i = 0; i < count; i++) {
    const cp = codepoints[i];
    if (cp === 32) continue;
    ctx.clearRect(0, 0, gw, gh);
    ctx.fillText(String.fromCodePoint(cp), cx, cy);
    const data = ctx.getImageData(0, 0, gw, gh).data;
    const base = i * stride;
    for (let p = 0; p < stride; p++) {
      alpha[base + p] = data[(p << 2) | 3];
    }
  }

  const atlas: RasterizedAtlas = { cellW: gw, cellH: gh, codepoints, alpha, key };
  if (atlasCache.size > 16) {
    const first = atlasCache.keys().next().value;
    if (first !== undefined) atlasCache.delete(first);
  }
  atlasCache.set(key, atlas);
  return atlas;
}

export function clearGlyphAtlasCache() {
  rampCache.clear();
  atlasCache.clear();
  inkCache.clear();
}
