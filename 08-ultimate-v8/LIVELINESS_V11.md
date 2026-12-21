# Eye Liveliness V11

Base: `main` at `4320d8e3ee656252983333ca3bee1926fff8d1da`.
Branch: `arena/eye-liveliness-v11`.

## Changes

- Added `BlinkKind::{Spontaneous, Reflex, Emotional}` without changing WASM exports.
- Kept spontaneous scheduling independent of emotion changes and cursor events.
- Added a 2.4-second emotional refractory timer, a 0.75-second reflex refractory timer, and post-blink recovery. Reflex stimuli coalesce instead of accumulating queued blinks.
- Preserved explicit double blinks, including their depth and origin, with a visible 0.10-second open-eye gap.
- Added a shared critically damped expressed-intensity drive. Retargeting preserves existing expression spring momentum; paused edits and static previews still snap immediately.
- Made large saccades slightly longer, fixation dwell distance-aware, drift temporally correlated, and microcorrections smooth and suppressed during fast eye movements.
- Coordinated eyelids and brows with gaze/breathing and shortened physiological pupil lag. Static expression endpoints remain unchanged.
- Rebuilt both `public/wasm/uncanny_eye_unified.wasm` and `src/eye/wasmBytes.ts` from the final Rust sources.

## Verification

- `cargo test --workspace`: 56 passed, including 11 new tests in `unified-rust/crates/uncanny-eye-core/tests/liveliness_tests.rs`.
- `node scripts/build-wasm.mjs`: passed; 412152 bytes.
- `node scripts/verify-wasm.mjs`: passed; exactly 68 exports, zero imports, embedded/public binaries synchronized.
- Compared final export names and kinds against the original binary: exact match. The WASM ABI implementation source was not modified.
- `node --test tests/eye.test.mjs`: 14 passed, including the feminine ASCII web default and all catalog counts.
- `npm run typecheck`: passed.
- `npm run build`: passed.
- Compared 90 static baseline/current WASM frames: byte-identical across three anatomies, ASCII/pixel modes, and all 15 emotions.
- New tests cover cursor event storms, all three blink origins, reflex coalescing, emotional cooldowns, double-blink recovery, intensity inertia, paused edits, 30-240 Hz intensity stability, fixation continuity, channel synchronization, catalog preservation, and deterministic mixed stimuli.

## Scope

No UI, AgentShell, Tauri, agent backend, renderer, palettes, presets, or WASM export declarations were changed. All 15 emotions, 8 pupil shapes, 27 irises, 15 skins, 6 organisms, and 16 presets remain available. No membrane or extra eyelid behavior was added. The native CLI retains its existing Pixel default; the web controller retains its feminine ASCII default.

No sudo, apt, browser automation, Chromium, Playwright, Tauri release build, or computer-use was run. Rust and the WASM target were installed in the user-local toolchain. Browser visual inspection was intentionally not performed; static byte comparisons and Node/WASM integration tests were used instead.