# UNCANNY EYE — Deep Repository Audit & Unified Assembly Blueprint

Audit date: 2026-12-17 · Branch `arena/697abeea-eyesimulation` · Evidence: full source inspection
of 11 codebases, 10/11 apps built and executed in headless Chromium (state-matrix screenshots +
FPS telemetry), original-reference PNG comparison, native Rust CLI benchmarks.

---

## A. Repository inventory

### A.1 Distinct projects actually found

The task assumed "≈7 versions". The truthful count: **8 independent application projects**
(7 attempt directories + the root app), plus **3 legacy TypeScript originals** (unique copies,
byte-identical duplicates inside three v4 folders — verified with `diff -rq`) and **1 standalone
Python terminal eye**. Nothing else exists in the repo (single commit `e33ceef`, no tags, no
submodules, only `main` + this work branch).

| # | Project | Stack | Role | Builds as committed? |
|---|---------|-------|------|----------------------|
| 0 | `src/` + `index.html` (root) | React 19 + TS, `src/assets/eye.py` | Early "Interactive Terminal Eye": ASCII/ANSI terminal aesthetic, 215×64 grid, 14 emotions, third eyelid, CLI console | ✅ 476 KB |
| 1 | `180-frames-best-eye/` | Rust/WASM (C-ABI) + React | The "smooth 180 frames" attempt: second-best-eye aesthetic, 15 irises, 7 skins, 16 presets, 9 documented bug fixes | ✅ 648 KB |
| 2 | `1st-best-eye-v3-1st-try/` | Rust/WASM (C-ABI) + React | 3 anatomies (modular `anatomy/{entity,masculine,feminine,pupil}.rs`), heart pupil, 7-tab dashboard, 13 tests | ✅ 688 KB |
| 3 | `1st-best-eye-v4-2nd-try/` | Rust/WASM (C-ABI) + React | First "all three combined": `engine.rs` façade + determinism tests, 22 irises, 14 skins, docs/refs before-after PNGs | ✅ 839 KB |
| 4 | `2nd-best-eye-v4-2nd-try/` | Rust/WASM (C-ABI) + React | "Unified Studio": 24 irises, 15 skins, hybrid console, 11 tests | ✅ 710 KB |
| 5 | `3d-best-eye-v4-2nd-try/` | Rust/WASM (**wasm-bindgen**) + React | Symplectic gaze integrator, crossterm CLI `--stdin-json`, profile look-memory | ❌ **missing `src/wasm/pkg/` glue (packaging defect)** |
| 6 | `4th-best-eye-v4-2nd-try/` | Rust/WASM (C-ABI) + React | Clean `shader.rs` split (masc/fem/entity shading), LTO=fat, 22 irises | ✅ 790 KB |
| 7 | `5th-best-eye-v4-2nd-try/` | Rust/WASM (wasm-bindgen) + React | Measured visual fidelity (99.77 %/99.39 %/99.13 % vs originals), 9 behavioral tests, `--dump-ppm` | ✅ 1.1 MB |
| L1 | `*/legacy/best-eye/` | React + TS | **Original v1** — entity + masculine "hunter", 7-tab dashboard style origin | ✅ 484 KB |
| L2 | `*/legacy/second-best-eye/` | React + TS | **Original v2** — masculine/feminine "painterly", 180-frame smoothness origin | ✅ 440 KB |
| L3 | `*/legacy/3d-best-eye/` | React + TS | **Original v3** — anime-feminine origin, `profiles.ts` | ✅ 452 KB |
| P | `src/assets/eye.py` | Python 3 | Standalone terminal eye: 8 styles × 10 colors × 3 fills, 14 emotions, third eyelid, `--stdin-json` | ✅ runs |

Discrepancy note: the README's "7 folders" = the 7 attempt directories. Counting the root app
(the 8th) and the 3 unique legacy originals (which the README mentions only in passing), the full
set is 12 runnable codebases — all audited here. The three `legacy/` trees are copies of the same
3 originals (identical across 3d/4th/5th folders), not 9 separate projects.

### A.2 Every attempt exposes the same agent contract

All apps expose `window.__UNCANNY_EYE__` (1st-v3: `window.uncannyEye`) v4.0 with `setAnatomy`,
`setEmotion`, `setRenderMode`, `setSkin`, `setIris`, presets, `lookAt`, `blink`, `getTelemetry`,
`exportANSI`, `command`, `postMessage` bridge. Root is v2.0 (subset). This uniformity is what
makes the assembly feasible.

---

## B. Ranking (weights: Visual 30 % · Perf 20 % · Anatomy/Rendering 15 % · Animation 15 % ·
Features 10 % · UI/UX 5 % · Architecture 5 %)

Scores are evidence-based: state-matrix screenshots vs the three original reference PNGs,
measured in-app frame cost (identical headless environment, pixel mode, 1680×1000 viewport,
2-core CPU/software raster), source-level feature inventory, test counts.

| Rank | Project | Visual /30 | Perf /20 | Anat /15 | Anim /15 | Feat /10 | UI /5 | Arch /5 | Total |
|------|---------|-----------|----------|----------|----------|----------|-------|---------|-------|
| 1 | **2nd-best-eye-v4-2nd-try** | 27 | 17 | 14 | 12 | 9 | 5 | 4 | **88** |
| 2 | **180-frames-best-eye** | 25 | 19 | 13 | 13 | 8 | 4 | 4 | **86** |
| 3 | **5th-best-eye-v4-2nd-try** | 28 | 11 | 14 | 12 | 9 | 4 | 5 | **83** |
| 4 | **1st-best-eye-v4-2nd-try** | 25 | 12 | 13 | 12 | 9 | 4 | 5 | **80** |
| 5 | **1st-best-eye-v3-1st-try** | 23 | 13 | 14 | 12 | 8 | 5 | 5 | **80** |
| 6 | **4th-best-eye-v4-2nd-try** | 25 | 12 | 13 | 12 | 8 | 4 | 4 | **78** |
| 7 | **3d-best-eye-v4-2nd-try** | 26* | 11 | 13 | 14 | 9 | 4 | 3 | **80*** |
| 8 | root `src/` (terminal) | 20 | 5 | 9 | 10 | 6 | 4 | 3 | **57** |
| — | legacy TS originals | (reference ground truth — not candidates) | | | | | | | |

\* 3d was scored from its committed real screenshots (24 PNGs in `docs/screenshots/`) and source:
its `pkg/` glue is missing so it cannot run as committed — architecture capped at 3 and marked.

Measured in-app frame cost (pixel mode, software raster — same environment, ordering is what
matters; absolute numbers are far below real-GPU results):

| App | frame ms | ≈fps | Notes |
|-----|----------|------|-------|
| 180-frames | **14.6** | 46 | bounded 306×230 buffer + scale blit, MANTLE_LUT |
| 2nd-v4 | **17.4** | 46 | bounded buffer, wasm-chosen pix size |
| 1st-v3 | 21.2 | 20 | bounded 359×281 |
| root TS | 20.7 | 27 | TS engine at 215×64 grid (its floor) |
| legacy-second TS | 14.3 | 53 | the "180-frames" TS parent — still fast |
| legacy-3d TS | 16.1 | 48 | |
| 4th-v4 | 85.0 | 23 | full device-res raster (~3.8 M px) |
| 5th-v4 | 87.4 | 11 | full device-res raster |
| 1st-v4 | 92.8 | 10 | full device-res raster + preview renderer |
| legacy-best TS | 210 | 10 | original TS renderer (the motivation for Rust) |

Native engine benchmarks (`cargo build --release` + built-in CLI bench, rustc 1.99.0):

| Attempt | Measurement | Result |
|---------|-------------|--------|
| 180-frames `--bench 200` | pixel 100×34 entity | **2.117 ms/frame → 472 FPS** |
| 2nd-v4 `--bench 200` | pixel 100×32 (pix 100×64) | **1.979 ms/frame → 505 FPS** |
| 1st-v3 `--bench` | `step()` only | 0.0003 ms/frame |
| 1st-v3 `--bench` | ASCII 140×40 (masc/rage) | 1.267 ms/frame → 789 FPS |
| 1st-v3 `--bench` | pixel 480×270 AA (fem/heart) | 19.10 ms/frame → 52 FPS |
| 5th / 3d | native build | ❌ blocked: `serde` external dep needs crates.io (unreachable here) |

Scaling read-out: engine cost is dominated by raster pixels (~0.15 µs/px in the current shaders,
more with heavy entity effects). 180 FPS (5.56 ms) is met today at ≈200×200 internal buffers and
below; at 320×240 the current shaders need ≈2× optimization — an explicit build-phase work item
(see §F). The **single biggest performance determinant is buffer architecture**, not Rust vs Rust:
bounded internal pixel buffer + scale blit (180-frames, 2nd-v4, legacy-second) runs ~5× faster per
frame than full-resolution rasterization (1st-v4, 4th, 5th) in identical conditions.

### Ranking rationale (short)

1. **2nd-v4 (88)** — best fidelity-per-source routing (masc=v2 exact, fem=v3 exact, entity=v1+v2
   combined), richest palettes (24 irises / 15 skins), hybrid console, live thumbnails, AND the
   fast bounded-buffer renderer. The strongest all-rounder.
2. **180-frames (86)** — performance champion (smallest wasm 195 KB, MANTLE_LUT, font-rasterized
   glyph atlas composited in Rust, in-bounds early-out) and the most production-hardened
   (9 documented bug fixes incl. the 120/144 Hz dt fix, hover-freeze fix, straight-alpha fix).
   Loses points: 11 emotions (no Strongly-in-Love), 7 skins only.
3. **5th-v4 (83)** — highest proven fidelity (MAE 0.58/1.55/2.21 measured vs originals), best
   behavioral test suite (9 tests: determinism, profile memory, slit geometry, heart symmetry,
   sclera isolation, config roundtrip), but the heaviest, slowest full-res architecture
   (1.1 MB dist, wasm-bindgen bloat, 87 ms frames).
4/5. **1st-v4 / 1st-v3 (80)** — 1st-v4: clean `EyeEngine` façade + determinism tests + the
   complete `docs/refs` before/after set; 1st-v3: most modular anatomy, richest Inspector
   (53 sliders), heart-pupil origin, 13 tests, but v3-era visuals and heavy grid.
7. **4th-v4 (78)** — cleanest shader split (`shader.rs`), LTO=fat; otherwise middle of the pack,
   fewest tests.
6/7. **3d-v4 (80\*)** — unique symplectic (4-substep semi-implicit) gaze spring integrator
   (hitch-stable — best animation engine in the repo), profile look-memory, crossterm CLI;
   penalized for the unbuildable `pkg/` packaging and wasm-bindgen weight.
8. **root (57)** — a different product tier (terminal aesthetic): the emotion set is the
   richest (14) and `eye.py` adds third eyelid + light control, but the TS engine caps at
   ~20 ms/frame and it has one anatomy.

---

## C. Component selection matrix (with "combine" notes)

| Component | Best source | Why | Reuse plan |
|-----------|-------------|-----|------------|
| **Masculine anatomy** | `5th-v4` renderer+anatomy (v2 lineage) — cross-check `180-frames` brow/lash flavor | 5th measures 99.77 % similarity (MAE 0.58/255, PSNR 45.7 dB) vs `second-best-eye` original | Port 5th's masculine rig + shading as the base; adopt 180-frames' lash/brow detail sliders (7 geometry sliders) |
| **Feminine anatomy** | `5th-v4` (v3 lineage) — `2nd-v4` equivalent | 99.39 % similarity (MAE 1.55/255) vs `3d-best-eye` original; tufted 5-strand lash fans, calligraphic wing | Port 5th's feminine rig (`shapedArch`/`betaArch`, `FEMININE_LASHES`) verbatim |
| **Entity anatomy** | `2nd-v4` entity (v1+v2 combined) + `3d-v4` 256-pt polar LUT details + `5th-v4` fold/cilia counts | 2nd-v4's mantle/droplets/cilia closest to `orig_best_entity` in side-by-side; 5th adds 30 folds / 116 cilia / 16 bio-threads | Base = 2nd-v4 entity shading; merge 5th's thread/cilia tables & 3d's papilla placement; keep `orig_best_entity` as the pixel-diff target |
| **Pupil system** | `1st-v3` `anatomy/pupil.rs` + `180-frames` PupilShapeId set | 1st-v3: analytic heart-SDF (Quilez) with 7 settings, continuous rage-slit morphing; 180-frames adds `Expressive` + `Auto` cat-slit policy | Union of 8 shapes: Auto, Round, Expressive, Ovoid, Slit, Diamond, WBar, Heart |
| **Iris detail** | `2nd-v4` 24-iris palette + 180-frames' 3 unique (`amethyst-rose`, `celestial-jade`, `obsidian-silver`) + 1st-v4's `honey-topaz`/`sakura-amber` | Largest color inventory; unique entries only exist in specific attempts | Build one `IRISES` table ≈28-30 entries (union, source colors preserved) |
| **128×128 iris LUT** | shared v4 tech (present in 2nd/3d/4th/5th) | Precomputed crypt/fleck texture | Keep as-is (already common) |
| **Renderer core** | `5th-v4` shader (fidelity) + `180-frames` optimization & bug fixes + `4th-v4` module split | 5th = verified look; 180 = MANTLE_LUT, glyph-alpha atlas compositor, `in_bounds_fast`, straight-alpha fix, dithering-order fix; 4th = maintainable `shader.rs` split | One `renderer/` module: `shade_{masculine,feminine,entity}.rs`, `raster.rs`, `glyphs_composite.rs` (atlas), pixel buffer bounded/adaptive |
| **Glyph system** | `180-frames` `glyphAtlas.ts` + Rust compositor; `1st-v3` `CompiledCustomRamp` | Font-rasterized HiDPI alpha atlas uploaded to Rust = accurate glyphs at O(1) per cell; custom ramp ink-density autosort | Keep TS-side font raster (needs canvas API), Rust-side composition; port 1st-v3's custom ramp compiler |
| **Animation engine** | `3d-v4` symplectic integrator + `180-frames` dt fix + `5th-v4` emotion-blend tests | 3d: 4-substep semi-implicit springs (unconditionally stable on frame hitches); 180: correct dt integration at 60/120/144/240 Hz | One `animation.rs` with substepped springs + per-Hz-correct dt + seeded PRNG |
| **Emotions** | v4 standard 12 + root/eye.py's `curiosity`, `suspicion`, `awe` | The 3 extras exist only in root+eye.py (14-emo set) — dropping them would lose original functionality | 15 emotions total; `affection` kept as alias of `love`; per-emotion exit-tau fix from 180-frames |
| **Tears / wetness** | `3d-v4` tear physics + `180-frames` tear trail + root `moisture` flag | 3d has the most complete tear pipeline (pool, trail, drop) | Merge; add `triggerTear` API (already in v4 API) |
| **Third eyelid (nictitating)** | root `src/eye/*` + `eye.py` | **Missing from all 7 Rust attempts** — original feature lost | Port from root's TS (`n` key behavior) into Rust behavior/animation |
| **Behavior modes** | v4 standard 6 (follow, auto, stare, reading, scan, manual) + root `restlessness`/`tremor` micro-behavior flags | Restlessness/tremor are root-only polish | 6 modes + micro-behavior flags as config |
| **Skins** | `2nd-v4` 15 + `180-frames` `moonlight` | 2nd-v4 has the widest tone range (porcelain→deep-ebony→stylized-noir) with HSL adjust | 16 skins; keep sclera-isolation guarantee (5th tests it) |
| **Lash/brow colors** | `180-frames` 7-color system (auto/obsidian/espresso/ash/indigo/auburn/frost) | Only 180-frames exposes this | Port |
| **Backgrounds** | `180-frames` 8 (incl. `studio-halo`, arbitrary hex) | Widest set | Port |
| **Color systems** | shared 10 (truecolor, ansi256, ansi16, mono, amber, cold-organic, biolum, thermal, sanguine, mycelium) | Identical in all v4 | Keep |
| **Render modes** | shared 9 (ASCII, Dense, Punctuation, Extended, Alphanumeric, Etching, Custom, FullColorASCII, Pixel RGB: HalfBlock+HD) | Identical everywhere | Keep; add pixel `hd`/`halfblock` sub-mode from 180-frames |
| **Presets** | `180-frames` 16 curated + `5th-v4` 13 + `2nd-v4` 12 (dedup union) | Preset names/looks differ per attempt | One catalog ≈20 curated presets (union of names), user presets in localStorage (shared system) |
| **Dashboard shell** | `2nd-v4` studio chrome (icon rail 62 px + inspector 404 px + HUD pills + Zen + mobile sheet) | Closest to the best-eye visual identity, most complete shell | Shell from 2nd-v4; tab IA (Overview/Anatomy/Rendering/Emotions/Appearance/Animation/Customization — shared by 1st-v3/2nd/5th) |
| **Inspector controls** | `1st-v3` Inspector (53 sliders) + `5th-v4` (51) + 180-frames' 7 geometry sliders | 1st-v3 is control-richest | Merge all sliders into one Inspector (union), double-click reset from 2nd-v4 |
| **Console** | `2nd-v4` `ConsoleDrawer` (journal + history + fuzzy Tab chips) | Best hybrid | Port |
| **GazePad / thumbnails / HelpModal / ApiModal** | `2nd-v4`/`5th-v4` (live thumbnails via shared wasm instance) | Best implementation | Port |
| **Agent API** | `1st-v4` `wasmBridge.ts` (most methods) + root postMessage compat | Widest surface (v4.0 + v3.0 aliases) | One API module, version `4.1` with v4.0/v3.0 compat |
| **CLI** | `180-frames` `eye-cli` (`--bench`, live diff-ANSI) + `5th-v4` `--dump-ppm` + `4th-v4` `--frames` | Each attempt's unique flags | One CLI with the union of flags |
| **Terminal aesthetic mode** | root (window chrome, RU/EN status lines) + `eye.py` style/colour/fill matrix | Distinctive identity element | Keep as an optional "Terminal" UI theme + the CLI covers the standalone case |
| **Tests** | `5th-v4` 9 behavioral + `1st-v3` 13 + `2nd-v4` 11 + `1st-v4` determinism | Each suite tests different invariants | Consolidated suite (~30 tests) incl. pixel-diff regression vs `docs/refs` originals |
| **Perf engineering** | `180-frames` (LUTs, atlas, bounds, straight-alpha) + `4th-v4` (`lto=fat`, `panic=abort`, `strip`) + `2nd-v4` bounded buffer | Proven by measurement | All of it, plus adaptive quality tiers |
| **Build pipeline** | `180-frames`/`2nd-v4` `scripts/build-wasm.sh` (C-ABI → base64 `wasmBytes.ts` → single-file dist) | Offline single-file requirement | C-ABI zero-dep pipeline (see §E) |

---

## D. Visual preservation plan (no new designs)

1. **Ground truth**: the three legacy TS originals (`orig_best_entity`, `orig_second_masculine`,
   `orig_3d_feminine` reference PNGs already in `docs/refs/`) are the pixel-diff targets.
2. **Port, don't redraw**: anatomy curves (Bezier rigs), lash tables (`LASHES_MASC`,
   `FEMININE_LASHES`), iris palettes (color arrays copied byte-for-byte from the winning source),
   shading constants (LIGHT/HALF/RIM vectors, color constants) are copied from the selected
   sources with only mechanical adaptation (module paths, types).
3. **Regression harness**: the unified test suite renders the 3 profiles × key states at
   320×180 and compares to reference captures (MAE/PSNR), continuing 5th-v4's methodology.
   Where 5th already measured 99 %+ vs originals, the unified build must stay within that band.
4. **UI identity**: dashboard chrome (`#060709`/`#ece8e1`/`#d8b87c`, 404 px inspector, 62 px icon
   rail, HUD pills), typography and slider styles come from the `best-eye` design as implemented
   by 2nd-v4/5th-v4 CSS. No new visual language.
5. **Allowed deltas** (explicitly justified, not redesign): performance-driven bounded pixel
   buffer with scale blit (identical output at normal quality), and bug fixes listed in
   180-frames' README (they *restore* the intended look — e.g. straight-alpha edge fix).

## E. Rust architecture

```
unified-rust/
├── Cargo.toml                  # workspace: opt-level=3, lto=fat, codegen-units=1, strip, panic=abort(wasm)
├── crates/
│   ├── uncanny-core/           # 100 % simulation + rendering, ZERO external crates
│   │   └── src/
│   │       ├── math.rs         # noise, bayer, sd_heart, Mulberry32 (from best of 180/1st-v3)
│   │       ├── types.rs        # unified enums: 3 anatomies, 15 emotions, 8 pupil shapes, 9 render modes
│   │       ├── palettes.rs     # ~30 irises, 16 skins, 7 lash colors, 8 backgrounds, 10 color systems
│   │       ├── anatomy/        # masculine.rs, feminine.rs, entity.rs, pupil.rs (1st-v3 modularity)
│   │       ├── emotions.rs     # 15 emotions, asymmetric blend, per-emotion exit-tau
│   │       ├── behavior.rs     # 6 modes + micro-behavior + third eyelid (restored from root)
│   │       ├── animation.rs    # symplectic springs (3d), Hz-correct dt (180), tears (3d+180)
│   │       ├── glyphs.rs       # 9 glyph modes + custom ramp compiler (1st-v3) + atlas compositor (180)
│   │       ├── renderer/       # shade_{masc,fem,entity}.rs, raster.rs (4th split + 5th fidelity
│   │       │                   #   + 180 LUT/atlas/bounds/straight-alpha fixes)
│   │       ├── presets.rs      # ~20 curated presets (union)
│   │       ├── engine.rs       # EyeEngine façade (1st-v4) + CLI command interpreter (2nd/3d)
│   │       └── bench.rs        # built-in frame benchmark harness (--bench engine + metrics)
│   ├── uncanny-wasm/           # thin cdylib: extern "C" zero-copy ABI (180-frames/2nd/4th style)
│   └── uncanny-cli/            # native ANSI/truecolor CLI, union of all CLI flags
├── src/                        # minimal React 19 + Tailwind 4 shell (visuals from 2nd-v4/1st-v3)
│   ├── wasm/                   # wasmBytes.ts (generated) + bridge.ts (typed wrappers)
│   ├── eye/glyphAtlas.ts       # browser font rasterizer → atlas upload (180-frames)
│   └── components/             # EyeCanvas (blit only), Inspector, ConsoleDrawer, GazePad,
│                               # EyeThumbnail, ApiModal, HelpModal, TerminalTheme
├── scripts/build-wasm.sh       # rustc→wasm32→base64 inline (offline single-file)
└── tests/                      # core unit + pixel-diff regression vs docs/refs
```

**Why C-ABI zero-dep instead of wasm-bindgen** (decision, not dogma):
- The build environment cannot reach crates.io (the wasm-bindgen dependency graph would need
  vendoring of ~40 crates); 5 of 7 attempts already use zero-dep C-ABI and it measurably produces
  the smallest wasm (180-frames: 195 KB vs wasm-bindgen 504-521 KB in 3d/5th).
- C-ABI zero-copy buffers avoid per-frame JS marshaling — directly serves the 180 FPS budget.
- The UI stays on thin React/TS because the font rasterizer (glyph atlas), CSS dashboard fidelity
  (best-eye identity) and `localStorage` are browser-domain concerns; forcing them into a Rust UI
  framework (Leptos/Yew) would *change* the preserved visuals and grow the bundle.
- The engine exposes exactly the same conceptual API; a `wasm-bindgen` facade can be added later
  without touching the core.

## F. Performance plan (180 FPS target = 5.56 ms/frame)

Evidence so far shows the frame budget is decided by (1) raster work per pixel and (2) buffer
architecture. Plan:

1. **Engine budget**: bounded adaptive pixel buffer (default ≈320×240, scale-blitted;
   quality tiers 240p/320p/480p/native), MANTLE_LUT + iris LUT + in-bounds early-out +
   glyph-alpha atlas (all from 180-frames), zero per-frame allocations (already common).
   Native `--bench` measures pure `step+render` time: target < 2 ms at 320×240 (< 1.1 ms at
   240p) — the 180 FPS ceiling then depends on presentation, not the engine.
2. **Presentation**: one `putImageData` + one `drawImage` upscale per frame (180-frames design);
   `requestAnimationFrame` loop with dt integration correct at 60/120/144/240 Hz.
3. **Adaptive quality**: automatic tier drop when frame-time p95 exceeds budget (memory-safe,
   restores level after headroom), preserving the *default* look exactly.
4. **Measurement** (honest, three layers as the task requires):
   - engine processing FPS: `cargo run --release -p uncanny-cli -- --bench` (native, this repo's
     machines) + in-app `telemetry.frameMs`;
   - animation update rate: engine `step()` calls/sec (counted);
   - display refresh: browser rAF rate (capped by monitor/headless compositor — in this sandbox
     with software raster it measures 23-46 fps for the fast attempts; on a GPU + 180 Hz monitor
     the rAF loop is the cap, not the engine).
   - Report percentiles (p50/p95/p99), frame drops, startup time, wasm size, memory (wasm linear
     + JS heap), all at comparable settings.
5. If a target class (e.g. full native-res pixel mode on CPU-only machines) cannot hit 180 FPS,
   report the real number and the bottleneck — never fake it.

## G. Risks & incompatibilities (and resolutions)

1. **3d-v4 does not build as committed** (wasm-bindgen `pkg/` not committed). Resolution: port
   its Rust source (symplectic integrator, controller, tear physics) into the unified core — the
   source is complete; only the JS glue artifact is missing. Also fix the packaging story in the
   unified repo (C-ABI avoids the class of problem).
2. **Emotion set conflict**: root/eye.py have 14 emotions (curiosity, suspicion, awe unique),
   180-frames has 11, v4s have 12. Resolution: 15-emotion union (affection = love alias).
   Cost: 3 extra emotion profiles (small, source exists in root's `emotions.ts`).
3. **Palette conflicts**: same iris names with different color values across attempts. Resolution:
   one canonical table per name (prefer the attempt where the name originated), extras appended;
   visual regression tests catch drift.
4. **CPU-only sandbox**: browser FPS here is software-rasterized; absolute 180 FPS claims must
   come from engine-side numbers + real-hardware instructions. All cross-attempt comparisons use
   identical conditions, so ranking is sound.
5. **crates.io unreachable in this environment**: zero-dep Rust core is both a workaround and the
   repo's established best practice (smallest wasm). Empirically confirmed: 3d-v4 and 5th-v4 cores
   depend on external `serde` and cannot be rebuilt offline, while 180-frames/1st-v3/1st-v4/2nd-v4/
   4th-v4 are truly zero-dep and build offline. Documented; unified core has 0 external crates so
   anyone can build with plain rustc.
6. **Scale of the union** (~30 irises, 16 skins, 15 emotions, 8 pupil shapes, ~20 presets,
   9 render modes): mitigated by strict data-table structure and the consolidated test suite.
7. **UI merge conflicts** (three dashboard generations share the best-eye identity but differ in
   details): resolved by taking 2nd-v4's chrome + 1st-v3's control inventory — both already use
   the same 7-tab IA, so this is a union of controls, not a redesign.

---

## Appendix — test & inventory counts

| Project | Rust tests | wasm size | dist size | irises | skins | emotions | presets |
|---------|-----------|-----------|-----------|--------|-------|----------|---------|
| 180-frames | 9 | 195 KB | 648 KB | 15 | 7 | 11 | 16 |
| 1st-v3 | 13 | 242 KB | 688 KB | 22* | 9 | 12 | — |
| 1st-v4 | 8 | 316 KB | 839 KB | 22 | 14 | 12 | 12 |
| 2nd-v4 | 11 | 217 KB | 710 KB | 24 | 15 | 12 | 12 |
| 3d-v4 | 9 | 504 KB | 1075 KB | 22 | 15 | 12 | — |
| 4th-v4 | 7 | 277 KB | 790 KB | 22 | 14 | 12 | — |
| 5th-v4 | 9 | 521 KB | 1121 KB | 22 | 13 | 12 | 13 |
| root | (py) | — | 476 KB | 1 | — | 14 | — |

\* iris counts from README claims cross-checked against catalog keys where available.
