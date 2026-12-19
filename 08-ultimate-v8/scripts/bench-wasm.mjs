import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = resolve(__dirname, '..');
const pubWasm = join(rootDir, 'public', 'wasm', 'uncanny_eye_unified.wasm');
const outJson = process.env.EYE_REPORT || join(rootDir, 'benchmarks', 'results.json');
const N = 120;
const warmup = 20;

const wasmBytes = readFileSync(process.env.EYE_WASM || pubWasm);
const mod = new WebAssembly.Module(wasmBytes);
const inst = new WebAssembly.Instance(mod);
const w = inst.exports;

const ptr = w.engine_new(1977);
const cfgPtr = w.wasm_alloc(64 * 4);

function applyCfg({ anatomy, emotion, renderMode, iris, skin, hd }) {
  const f = new Float32Array(w.memory.buffer, cfgPtr, 64);
  f.fill(0);
  f[0] = anatomy;
  f[1] = emotion;
  f[2] = 0.95; // intensity
  f[6] = renderMode;
  f[10] = f[11] = hd ? 1 : 0;
  f[16] = iris;
  f[18] = skin;
  f[25] = 1.0; // brightness
  f[26] = 1.0; // contrast
  f[27] = 1.0; // saturation
  f[28] = 1.0; // reflections
  f[29] = 1.0; // detail
  f[30] = 1.0; // light
  f[31] = 1.0; // pupil_scale
  f[32] = 1.0; // rage_slit_strength
  f[33] = 0.88; // love_dilation_max
  f[34] = 1.0; // love_dilation_strength
  f[35] = 1.0; // heart enabled
  f[36] = 0.56; // heart size
  f[37] = 255;
  f[38] = 76;
  f[39] = 148;
  f[40] = 1.0; // heart intensity
  f[41] = 0.85; // heart glow
  f[42] = 1.25; // heart pulse speed
  f[43] = 0.08; // heart pulse amount
  f[44] = 1.0; // speed
  f[45] = 1.0; // blink rate
  f[46] = 0.85; // organicity
  f[47] = 0.8; // smoothness
  f[48] = 1.0; // show_filaments
  f[49] = anatomy === 0 ? 1.0 : 0.0; // show_spores
  f[50] = 1.0; // zoom
  f[51] = 1.0; // density
  f[53] = 1977; // seed
  w.engine_apply_config(ptr, cfgPtr, 64);
}

const CASES = [
  {
    name: 'masc_ascii_160x52',
    anatomy: 1,
    emotion: 0,
    renderMode: 0,
    iris: 1,
    skin: 0,
    cols: 160,
    rows: 52,
    cw: 6,
    ch: 12,
  },
  {
    name: 'fem_ascii_160x52',
    anatomy: 2,
    emotion: 0,
    renderMode: 0,
    iris: 12,
    skin: 1,
    cols: 160,
    rows: 52,
    cw: 6,
    ch: 12,
  },
  {
    name: 'entity_ascii_160x52',
    anatomy: 0,
    emotion: 0,
    renderMode: 0,
    iris: 0,
    skin: 0,
    cols: 160,
    rows: 52,
    cw: 6,
    ch: 12,
  },
  {
    name: 'masc_pixel_200x112',
    anatomy: 1,
    emotion: 0,
    renderMode: 8,
    iris: 1,
    skin: 0,
    cols: 200,
    rows: 56,
    cw: 6,
    ch: 12,
  },
  {
    name: 'fem_heart_pixel_200x112',
    anatomy: 2,
    emotion: 3,
    renderMode: 8,
    iris: 12,
    skin: 1,
    cols: 200,
    rows: 56,
    cw: 6,
    ch: 12,
  },
  {
    name: 'entity_pixel_200x112',
    anatomy: 0,
    emotion: 0,
    renderMode: 8,
    iris: 0,
    skin: 0,
    cols: 200,
    rows: 56,
    cw: 6,
    ch: 12,
  },
  {
    name: 'masc_pixel_320x180',
    anatomy: 1,
    emotion: 0,
    renderMode: 8,
    iris: 1,
    skin: 0,
    cols: 320,
    rows: 90,
    cw: 4,
    ch: 8,
  },
  {
    name: 'fem_pixel_320x180',
    anatomy: 2,
    emotion: 0,
    renderMode: 8,
    iris: 12,
    skin: 1,
    cols: 320,
    rows: 90,
    cw: 4,
    ch: 8,
  },
  {
    name: 'entity_pixel_320x180',
    anatomy: 0,
    emotion: 0,
    renderMode: 8,
    iris: 0,
    skin: 0,
    cols: 320,
    rows: 90,
    cw: 4,
    ch: 8,
  },
  {
    name: 'masc_hd_320x180',
    anatomy: 1, emotion: 0, renderMode: 8, iris: 1, skin: 0,
    cols: 144, rows: 54, cw: 4, ch: 6, hd: true,
  },
  {
    name: 'fem_hd_320x180',
    anatomy: 2,
    emotion: 0,
    renderMode: 8,
    iris: 12,
    skin: 1,
    cols: 144,
    rows: 54,
    cw: 4,
    ch: 6,
    hd: true,
  },
];

const results = [];
for (const c of CASES) {
  applyCfg(c);
  for (let i = 0; i < warmup; i++) {
    w.engine_render_static(ptr, c.cols, c.rows, c.cols * c.cw, c.rows * c.ch, c.cw, c.ch, 1.0, 0.25);
  }

  const times = [];
  for (let i = 0; i < N; i++) {
    const t0 = performance.now();
    w.engine_render_static(
      ptr,
      c.cols,
      c.rows,
      c.cols * c.cw,
      c.rows * c.ch,
      c.cw,
      c.ch,
      1.0,
      0.25 + i * 0.005,
    );
    times.push(performance.now() - t0);
  }
  times.sort((a, b) => a - b);
  const avg = times.reduce((s, v) => s + v, 0) / N;
  const p50 = times[Math.floor(N * 0.5)];
  const p95 = times[Math.min(N - 1, Math.floor(N * 0.95))];
  const max = times[N - 1];
  const rw = c.renderMode === 8 ? w.engine_pix_w(ptr) : w.engine_cols(ptr);
  const rh = c.renderMode === 8 ? w.engine_pix_h(ptr) : w.engine_rows(ptr);
  const hit180 = Math.round((times.filter((t) => t <= 5.556).length / N) * 100);
  results.push({
    scenario: c.name,
    digest: createHash('sha256')
      .update(
        new Uint8Array(
          w.memory.buffer,
          c.renderMode === 8 ? w.engine_pix_rgba_ptr(ptr) : w.engine_chars_ptr(ptr),
          rw * rh * 4,
        ),
      )
      .digest('hex'),
    resolution: `${rw}x${rh}`,
    frames: N,
    avgMs: Number(avg.toFixed(3)),
    p50Ms: Number(p50.toFixed(3)),
    p95Ms: Number(p95.toFixed(3)),
    maxMs: Number(max.toFixed(3)),
    fps: Number((1000 / avg).toFixed(1)),
    nsPerPx: Number(((avg * 1e6) / Math.max(1, rw * rh)).toFixed(1)),
    hit180Pct: hit180,
  });
}

// GlyphAtlas composite benchmark (160x52 grid, 6x12px cells = 960x624 RGBA)
applyCfg(CASES[0]);
w.engine_render_static(ptr, 160, 52, 960, 624, 6, 12, 1.0, 0.25);
const cps = [];
for (let cp = 32; cp < 127; cp++) cps.push(cp);
for (const ch of '¤·∿≈─━│╱╲▓◆◇◈○♡♥✦⟨⟩▀▄█') cps.push(ch.codePointAt(0));
const cpPtr = w.engine_atlas_cp_ptr(ptr, cps.length);
new Uint32Array(w.memory.buffer, cpPtr, cps.length).set(cps);
const alphaPtr = w.engine_atlas_alloc_alpha(ptr, 6, 12, cps.length);
new Uint8Array(w.memory.buffer, alphaPtr, cps.length * 6 * 12).fill(180);
function composite(animated) {
  const samples = [];
  let misses = 0;
  for (let i = -warmup; i < N; i++) {
    if (animated) {
      w.engine_step(ptr, 1 / 120);
      w.engine_shade(ptr, 160, 52, 960, 624, 6, 12, 1);
    }
    const start = performance.now();
    const absent = w.engine_composite_ascii(ptr, 1);
    const elapsed = performance.now() - start;
    if (i >= 0) {
      samples.push(elapsed);
      misses += absent;
    }
  }
  samples.sort((a, b) => a - b);
  const avg = samples.reduce((sum, t) => sum + t, 0) / N;
  const pixels = new Uint8Array(w.memory.buffer, w.engine_ascii_rgba_ptr(ptr), 960 * 624 * 4);
  return {
    p50Ms: +samples[Math.floor(N * 0.5)].toFixed(4),
    avgMs: +avg.toFixed(4),
    p95Ms: +samples[Math.floor(N * 0.95)].toFixed(4),
    fps: +(1000 / avg).toFixed(1),
    misses,
    digest: createHash('sha256').update(pixels).digest('hex'),
  };
}
const compositeAscii960x624 = composite(false);
const animatedAscii960x624 = composite(true);

w.wasm_dealloc(cfgPtr, 64 * 4);
w.engine_free(ptr);

const report = {
  generatedAt: new Date().toISOString(),
  runtime: `Node.js ${process.version} V8 WebAssembly`,
  wasmBytes: wasmBytes.length,
  wasmKb: Number((wasmBytes.length / 1024).toFixed(1)),
  scenarios: results,
  warmup,
  frames: N,
  compositeAscii960x624,
  animatedAscii960x624,
  sha256: createHash('sha256').update(wasmBytes).digest('hex'),
};

mkdirSync(dirname(outJson), { recursive: true });
writeFileSync(outJson, JSON.stringify(report, null, 2), 'utf8');

console.log(`\nUNCANNY EYE Ultimate WASM Benchmarks (${report.wasmKb} KB, ${report.runtime}):`);
console.table(results.map(({ digest, ...row }) => row));
console.log(
  `composite_ascii (960x624): avg=${report.compositeAscii960x624.avgMs}ms p95=${report.compositeAscii960x624.p95Ms}ms (${report.compositeAscii960x624.fps} FPS)`,
);
console.log('animated composite', animatedAscii960x624);
console.log(`Saved report to ${outJson}`);
