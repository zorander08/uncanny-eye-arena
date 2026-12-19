import type { BenchmarkScenarioResult, WasmExports } from './wasmBridge';

// The browser and synchronous agent API use the same suite. A fresh engine
// prevents static poses and resolution changes from leaking into the stage.
export function measure(w: WasmExports, displayHz: number): BenchmarkScenarioResult[] {
  const engine = w.engine_new(1977);
  const addr = w.wasm_alloc(64 * 4);
  const output: BenchmarkScenarioResult[] = [];
  try {
    for (const [mode, cols, rows, cw, ch] of [
      ['ascii', 160, 52, 6, 12],
      ['pixel', 200, 56, 6, 12],
      ['pixel', 320, 90, 4, 8],
      ['hd', 144, 54, 4, 6],
    ] as const) {
      for (const anatomy of [1, 2, 0]) {
        if (mode === 'hd' && anatomy !== 2) continue;
        const heart = anatomy === 2 && cols === 200;
        const f = new Float32Array(w.memory.buffer, addr, 64);
        f.fill(0);
        f[0] = anatomy;
        f[1] = heart ? 3 : 0;
        f[2] = 0.95;
        f[6] = mode === 'ascii' ? 0 : 8;
        f[10] = f[11] = Number(mode === 'hd');
        f[16] = [0, 1, 12][anatomy];
        f[18] = Number(anatomy === 2);
        f.fill(1, 25, 33);
        f.set(
          [
            0.88,
            1,
            1,
            0.56,
            255,
            76,
            148,
            1,
            0.85,
            1.25,
            0.08,
            1,
            1,
            0.85,
            0.8,
            1,
            Number(!anatomy),
            1,
            1,
            0,
            1977,
          ],
          33,
        );
        w.engine_apply_config(engine, addr, 64);
        const times: number[] = [];
        for (let k = -6; k < 30; k++) {
          const start = performance.now();
          w.engine_render_static(
            engine,
            cols,
            rows,
            cols * cw,
            rows * ch,
            cw,
            ch,
            1,
            0.25 + Math.max(0, k) * 0.005,
          );
          if (k >= 0) times.push(performance.now() - start);
        }
        times.sort((a, b) => a - b);
        const avgMs = times.reduce((a, b) => a + b, 0) / times.length;
        const rw = mode === 'ascii' ? w.engine_cols(engine) : w.engine_pix_w(engine);
        const rh = mode === 'ascii' ? w.engine_rows(engine) : w.engine_pix_h(engine);
        const kind = ['entity', 'masc', 'fem'][anatomy];
        output.push({
          scenario: `${kind}${heart ? '_heart' : ''}_${mode}_${rw}x${rh}`,
          resolution: `${rw}×${rh}`,
          avgMs,
          p50Ms: times[15],
          p95Ms: times[28],
          rendererFps: 1000 / Math.max(0.05, avgMs),
          displayFps: displayHz,
          nsPerPx: (avgMs * 1e6) / (rw * rh),
          hit180Pct: Math.round((times.filter((t) => t <= 1000 / 180).length * 100) / times.length),
          memoryMb: w.memory.buffer.byteLength / 1048576,
        });
      }
    }
    return output;
  } finally {
    w.wasm_dealloc(addr, 64 * 4);
    w.engine_free(engine);
  }
}
