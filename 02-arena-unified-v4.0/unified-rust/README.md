# unified-rust — UNCANNY EYE, one unified Rust(+WASM) build

Assembled from the eight implementations in this repository on branch
`arena/697abeea-eyesimulation`, without modifying any original project.
This is the single unified project recommended by the audit (`../AUDIT.md`):
best-of-breed components from every version, one zero-dependency Rust core,
one React/TypeScript shell, one offline single-file `dist/index.html`.

**Design rule (approved):** *legacy originals win over attempt stylizations.*
Every geometry, palette, shader value, pupil shape, emotion profile and
render path here is copied from an existing project — nothing new was invented.

---

## 1. Component provenance (what came from where)

| Subsystem | Source | Notes |
|---|---|---|
| Core skeleton, C-ABI WASM, bounded pixel buffer, 3 anatomy shaders (masculine = `second-best-eye`, feminine = `3d-best-eye`, entity = `best-eye` mantle), 24 merged iris palettes, 15 skins, 6 organisms | `2nd-best-eye-v4-2nd-try` (audit rank #1) | zero-dependency Rust workspace; compiles fully offline |
| 3 emotion profiles (curiosity, suspicion, awe), third-eyelid model (physics + render overlay + per-organism membrane color), pupillary light reflex, micro-behavior flags, +/- light control | original Interactive Terminal Eye (`src/eye/`, root project) | restored verbatim, incl. per-emotion `membraneRest`/`membraneRate` |
| 3 iris palettes (amethyst-rose, celestial-jade, obsidian-silver), Ovoid + Expressive pupil shapes, `in_bounds_fast` background early-out, 120/144Hz dt fix, `exit_tau` transition fix, 2 backdrops (void, warm) | `180-frames-best-eye` | exact constants ported |
| Phase-portrait gaze springs (omega = 13.5·clamp(saccade_speed,.25,2.6)/√smoothness, zeta = 0.9, 4 substeps, velocity clamps) | `3d-best-eye-v4-2nd-try` | replaces stiffness/damping form |
| `loveDilationMax`/`loveDilationStrength` API conveniences, 7-tab Inspector organization | `1st-best-eye-v4-2nd-try`, `1st-best-eye-v3-1st-try` | API union |
| Detailed CLI bench stats (avg/p50/p95/p99/drops), behavioral test methodology (MAE/PSNR) | `5th-best-eye-v4-2nd-try` | extended into honest-benchmark form |
| MANTLE_LUT (256-entry entity mantle radius LUT) | shared with `180-frames-best-eye` (present in base) | kept |

## 2. Feature union (all functionality preserved)

- **15 emotions** — the 12 of the v4 generation + curiosity, suspicion, awe
  restored from the original root TS (exact profile values; `affection` is an
  alias of `love` as in the originals). Original RU labels/cues preserved.
- **8 pupil shapes** — auto, round, slit, diamond, w-bar, heart, **ovoid**,
  **expressive** (both restored from 180-frames).
- **27 iris palettes** — 24 merged v1/v2/v3 + 3 restored from 180-frames.
- **15 skin presets** (incl. moonlight), **6 organism mantles** with restored
  translucent **third-eyelid membrane colors** (exact root values),
  **7 lash colors** (auto + 6), **9 backdrops** (incl. restored void/warm +
  studio-halo), **10 color systems**, **9 render modes** (5 ASCII families +
  fullcolor-ascii + custom + pixel halfblock/HD).
- **Third eyelid (nictitating membrane)** — restored end-to-end:
  - physics: `idle → in (0.14s) → out (0.34s)` envelope with strength/speed/direction
    (root `MembranePhase` state machine);
  - spontaneous sweeps scheduled per-emotion (`membraneRate`, root formula);
  - resting lateral peek per emotion (`membraneRest`);
  - render overlay verbatim from root `renderer.ts` (diagonal curved leading edge,
    silky streaks, translucent thickened border, organism membrane tint);
  - `nictitate(strength, speed, dir)` API/command/key (`n`), `showMembrane` toggle.
- **Global light control** — `+`/`-` keys, `light up|down|0..100` command,
  `setLight`/`adjustLight` API. Drives the original pupillary light reflex
  (hippus, faster constriction than dilation) + exposure grading.
- **Micro-behavior flags** — `microTremor` / `microRestless` gates for the
  original high-frequency tremor and restless fixational scanning.
- **Exit-transition fix** (180-frames bug #2): rapid emotion switching now
  remembers the departing emotion's `exit_tau`.
- **120/144Hz frame-pacing fix** (180-frames bug #1): the old 14.5 ms gate
  skipped frames and spiked `dt` on high-refresh displays; now 5.4 ms pacing.
- **3d symplectic gaze springs** — velocity-conserving semi-implicit substeps.
- **API surface** — `window.__UNCANNY_EYE__` v4.0 (65 keys), backwards-compatible
  with v3.0 and a superset of 1st-v4's methods; `postMessage` bridge retained.
- **CLI flag union** — `--bench <N>` (with avg/p50/p95/p99/drops stats),
  `--style/--render`, `--color`, `--fill`, `--iris`, `--skin`, `--cols/--rows`,
  `--seed`, `--fps`, `--once`, `--plain`, `--anatomy`, `--emotion`, `--intensity`.
- **Determinism** — fixed-seed reproducibility tested incl. restored features.

## 3. Performance — honest measurements

Hardware: 2-vCPU sandbox, rustc 1.99.0 release (`opt-level=3, lto, codegen-units=1`),
single-threaded engine, measured with per-frame `Instant` sampling (200 frames,
warm-up excluded). No numbers are rounded up; drop counts are raw.

### Native engine (Rust, `uncanny-eye-cli --bench`)

| Config | avg ms | FPS | p50 | p95 | p99 | drops >5.56 ms (180 FPS budget) |
|---|---|---|---|---|---|---|
| pixel 100×34 masculine | **1.44** | **694** | 1.63 | 1.98 | 2.08 | 0/200 |
| pixel 100×34 feminine | **2.17** | **460** | 2.46 | 2.96 | 3.10 | 0/200 |
| pixel 100×34 entity | **2.17** | **461** | 2.10 | 2.91 | 3.06 | 0/200 |
| pixel 160×54 masculine | **3.29** | **304** | 3.55 | 3.84 | 4.00 | 0/200 |
| pixel 160×54 feminine | **4.41** | **227** | 4.23 | 5.47 | 5.60 | 6/200 |
| pixel 160×54 entity | 4.52 | 221 | 4.17 | 5.65 | 5.74 | 29/200 |
| pixel 240×80 masculine | 6.05 | 165 | 5.88 | 7.48 | 7.64 | 181/200 |
| pixel 240×80 feminine | 11.00 | 91 | 11.01 | 11.61 | 11.93 | 200/200 |
| pixel 320×108 feminine | 14.66 | 68 | 13.40 | 19.00 | 19.25 | 200/200 |
| ascii 100×32 (all modes) | 0.8–1.3 | 760–1250 | — | <1.5 | <1.9 | 0/200 |

**180 FPS verdict:** achieved and exceeded at the default viewing sizes
(pixel ≤160×54 for all three anatomies; masculine holds 180 FPS up to
~200×66; ASCII modes exceed 700 FPS at 100×32). At 240×80 and above the
engine is resolution-bound (~0.2–0.5 µs/px) and runs below 180 FPS on this
hardware — reported as measured, not hidden. Full raw logs:
`.audit-scratch/unified-bench-native.txt` (audit scratch, not committed) and
`uncanny-eye-cli --bench <N>` reprints them anywhere.

### In-browser (Chromium headless, 2-core software rasterizer, 1280×1000)

| Metric | unified-rust | 2nd-v4 base (audit probe) |
|---|---|---|
| frameMs (engine telemetry) | **12.3 ms** | 17.4 ms |
| engine FPS | 47.6 | ~40 |
| JS heap | 9.5 MB | — |
| page errors | 0 | 0 |

Bounded pixel buffer + scale-blit (from the legacy-second architecture) and
the `in_bounds_fast` early-out give ~30% headroom over the base on identical
hardware. The browser path is rAF-paced at the display rate; the engine
itself is the 180 FPS-capable component proven above.

## 4. Tests — 20, all passing

`cargo test -p uncanny-eye-core`:

- 11 inherited behavioral tests (determinism, rage slit monotonicity, love
  dilation bounds, heart-pupil symmetry, skin/sclera isolation, all anatomies ×
  emotions render, ANSI/text exports, blink/tear state machine, palette counts).
- 9 restored-feature tests: 15 emotions render + name round-trips, restored
  profile values match root exactly, third-eyelid sweep/toggle/resting peek,
  exit-tau under churn, Ovoid/Expressive shapes, micro-flag gating, palette
  unions, determinism incl. membrane state.

`python3 scripts/visual_regression.py` — self-baseline regression harness
(8 states, committed baselines, character-identity check) continuing the 5th
project's similarity methodology as a drift guard. Cross-project visual
comparison lives in `docs/comparisons/` (side-by-side composites vs the
legacy `docs/refs` originals + informational MAE/PSNR).

## 5. Build & run

```bash
# Rust toolchain: any stable rustc with wasm32-unknown-unknown target
cargo build --release -p uncanny-eye-core -p uncanny-eye-cli   # native
cargo test  -p uncanny-eye-core                                # 20 tests
cargo build --release -p uncanny-eye-wasm --target wasm32-unknown-unknown
# embed wasm into TS (writes src/eye/wasmBytes.ts):
bash scripts/build-wasm.sh
# web app:
npm install && npm run build        # -> dist/index.html (single file, ~689 KB)
npm run dev                         # vite dev server
# CLI:
target/release/uncanny-eye-cli --anatomy feminine --style pixel --bench 200
```

Zero external Rust crates (`Cargo.toml` workspace has no dependencies);
the WASM bridge is a hand-written C-ABI (no wasm-bindgen), so the whole
project builds fully offline.

## 6. Structure

```
unified-rust/
├── crates/
│   ├── uncanny-eye-core/   # engine: anatomy, emotions, animation, behavior, renderer, palettes
│   ├── uncanny-eye-wasm/   # C-ABI wasm exports (eye_create … eye_nictitate)
│   └── uncanny-eye-cli/    # terminal renderer + --bench
├── src/                    # React/TS shell (controller, catalog, wasmEngine, components)
├── scripts/
│   ├── build-wasm.sh       # wasm -> wasmBytes.ts
│   └── visual_regression.py + regression-baseline/
└── docs/comparisons/       # side-by-side vs legacy originals
```

## 7. Preserved originals

Nothing in the eight source projects was modified. This directory is a new,
ninth workspace. `.audit-scratch/` (audit evidence: probe screenshots,
benchmark logs) is transient and intentionally untracked.

## 8. Known limitations (honest)

- The corneal-highlight damp during membrane sweeps (root `damp`) is covered
  by the membrane overlay mixing but not separately modeled per-highlight.
- Pixel-quantized lash strand topology can staircase slightly at very large
  zoom (inherited from the 2nd-v4 pixel pipeline, unchanged per the fidelity rule).
- Headless-Chromium rAF pacing measures ~29 fps of callback throughput in the
  sandbox's software rasterizer; real GPU browsers pace at display rate.
- 1st-v3's spiky-lash stylization and 4th-v4's ultra-dark crunch preset were
  deliberately **not** carried over (approved fidelity rule: legacy originals win).
