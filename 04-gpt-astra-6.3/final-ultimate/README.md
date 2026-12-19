# UNCANNY EYE v4.3 Frankenstein — Финальный единый продукт (Rust/WASM)


> **v4.3 Frankenstein (??? ??????)** ? ??????????? ??????? ?? ?????? v4.2 ? arena v4.0:
> 15 ?????? (+ `curiosity`, `suspicion`, `awe`), 8 ???? ?????? (+ `expressive`), 27 ??????? (+ `celestial-jade`),
> ????????????? `microTremor`, `microRestless` ? `show_filaments/show_spores`.
> ?????????? ???? v4.2 ?????????: ????????? zero-dependency Rust-????, 16 ????????, `GlyphAtlas` + `composite_ascii()`,
> diff-ANSI, 69 WASM-?????????, UTF-8-?????????? `strScratch`, ?????????????????? ?????? WASM.
> ?????????-????????? v4.2 ? arena v4.0 ?? ??????????.


Единая, самая новая версия процедурного интерактивного глаза **UNCANNY EYE**, собранная из трёх финальных попыток репозитория `zorander08/eyesimulation` (**без старых движков и legacy-копий**):

- **`2nd-best-eye-v4-3rd-try`** → чистое Rust-ядро v4.1 (`0 unsafe` в `uncanny-eye-core`, `0` внешних крейтов), 26 радужек, 15 тонов кожи, 6 организмов, 16 пресетов, `GlyphAtlas` + `composite_ascii()`, строгий TypeScript.
- **`1st-best-eye-v4-3rd-try`** → каркас продукта, плоский буфер конфига (`64 × f32`), полный 7-вкладочный инспектор, консоль с автодополнением, экспорт PNG/ANSI/ANSI-256/text/JSON, CLI `--bench` (`avg/p50/p95/max/ns-px/180Hz%`) и `--dump-ppm`.
- **`3rd-best-eye-v4-3rd-try`** → цикл рендера **v180 без искусственного капа 14.5 мс**, Zen-режим, клавиатурный `GazePad`, доступные модальные окна (`role="dialog"`, `aria-modal`, focus trap, Escape), `aria-label` на canvas и `prefers-reduced-motion`.

## Что исправлено в v4.2.0-final

1. **WASM-ассет и рассинхрон `build-wasm`**: кроссплатформенный `scripts/build-wasm.mjs` (Windows / Linux / macOS) компилирует свежий `uncanny_eye_wasm.wasm`, копирует его в `public/wasm/uncanny_eye_unified.wasm` и синхронно генерирует `src/eye/wasmBytes.ts` с **SHA-256** и списком экспортов. Проверка: `node scripts/verify-wasm.mjs`.
2. **Буфер `strScratch` (UTF-8 кириллица)**: увеличен с 1024 до **4096 байт** с динамическим ростом (`ensureStrScratch`) и безопасной обрезкой по границам UTF-8 (`encodeUtf8Bounded`), чтобы длинные кириллические команды не могли переполнить буфер.
3. **`POST /api/presets` и `/api/skins`**: добавлен `PresetApiClient` (`src/eye/presetApi.ts`) с реальными `GET`/`POST`/`DELETE` при заданном REST URL (опционально) и чистым офлайн-режимом `localStorage` без ошибок сети в single-file `dist/index.html`.
4. **CLI `--stdin-json`**: реализован настоящий zero-dependency JSON-парсер для JSONL-объектов (`anatomy`, `emotion`, `intensity`, `style`, `color`, `fill`, `iris`, `skin`, `organism`, `pupil`, `heart`, `blink`, `tear`, `poke`, `yaw`, `pitch`, `pause`, `seed`) с JSONL-ответами и отклонением некорректного JSON.
5. **CLI `--fps` clamp**: ограничение расширено с `1..60` до **`1..240` FPS**.
6. **Производительность и память UI**: удалён кап `if (elapsed < 14.5)`, исправлен дублирующийся тернарник `pixelAA` (`cfg.pixelMode === 'hd' && cfg.pixelSmoothing`), кэшированы `Float32Array`-вьюхи (ноль аллокаций на кадр), `EyeThumbnail` использует встроенный `preview_renderer` единственного WASM-хендла (ноль утечек).
7. **Null-безопасность WASM ABI**: добавлены проверки `is_null()` на всех геттерах и добавлены `engine_export_diff_ansi` / `engine_version_ptr`.

## Структура проекта

- `unified-rust/` — Cargo workspace (`uncanny-eye-core`, `uncanny-eye-wasm`, `uncanny-eye-cli`), `0 unsafe` в ядре, `0` внешних крейтов.
- `src/eye/` — тонкая строгая TypeScript-обвязка (`wasmBridge.ts`, `presetApi.ts`, `catalog.ts`, `glyphAtlas.ts`, `storage.ts`, `wasmBytes.ts`).
- `src/components/` — `EyeCanvas`, 7-вкладочный `Inspector`, `GazePad`, `ConsoleDrawer`, `EyeThumbnail`, `ApiModal`, `HelpModal`.
- `scripts/` — `build-wasm.mjs` (+ `.sh`/`.ps1`), `verify-wasm.mjs`, `bench-wasm.mjs`.
- `tests/eye.test.mjs` — интеграционные тесты WASM/UTF-8/детерминизма/REST API.
- `benchmarks/results.json` — сырые результаты последних бенчмарков.

## Почему тонкий JS/TS остаётся вокруг Rust/WASM

Браузерный DOM, Canvas 2D (`putImageData` / `requestAnimationFrame`), `localStorage`, буфер обмена и доступность (`role="dialog"`, `aria-live`, клавиатура) доступны только из JS/Web API. Вся симуляция, геометрия, эмоции, радужки, SDF-сердце, морфинг зрачков, ASCII/Pixel рендер и `composite_ascii()` выполняются **внутри Rust/WASM**.

## Быстрый старт

```bash
npm install
npm run dev      # разработка
npm run build    # сборка в единый офлайн-файл dist/index.html
```

## Сборка WASM (Linux / macOS / Windows)

Требуется Rust (`rustup`) с таргетом `wasm32-unknown-unknown`:

```bash
rustup target add wasm32-unknown-unknown
node scripts/build-wasm.mjs    # универсально (Linux / macOS / Windows)
# или:
./scripts/build-wasm.sh        # Linux / macOS
.\scripts\build-wasm.ps1       # Windows PowerShell
```

Проверка целостности и ABI:

```bash
node scripts/verify-wasm.mjs
```

## Тесты и воспроизводимые бенчмарки

```bash
# 23 Rust-теста (11 engine + 5 module/golden + 3 WASM ABI + 4 CLI)
cd unified-rust && cargo test --workspace && cd ..

# 5 Node/WASM интеграционных тестов (SHA-256, >4.5KB UTF-8 кириллица, детерминизм, POST /api/presets)
node --test tests/eye.test.mjs

# Воспроизводимый Node V8 WASM бенчмарк + PSNR
node scripts/bench-wasm.mjs
```

### Фактические результаты бенчмарков (измерено)

- **WASM-бинарник**: `379,973` байт (`371.1 KB`), `68` экспортов, `0` импортов, `0 unsafe` в `uncanny-eye-core`.
- **Node.js v20.20.2 V8 WebAssembly** (`benchmarks/results.json`, 30 кадров на сценарий):

| Сценарий | Разрешение | avg (мс) | p50 (мс) | p95 (мс) | FPS | ns/px | ≤ 5.56 мс |
|---|---|---:|---:|---:|---:|---:|---:|
| `masc_ascii_160x52` | 160×52 | 2.736 | 2.970 | 4.542 | 365.5 | 328.8 | 97% |
| `fem_ascii_160x52` | 160×52 | 2.755 | 2.530 | 3.750 | 362.9 | 331.2 | 100% |
| `entity_ascii_160x52` | 160×52 | 2.875 | 2.854 | 3.078 | 347.8 | 345.5 | 100% |
| `masc_pixel_200x112` | 200×112 | 4.177 | 3.987 | 5.346 | 239.4 | 186.5 | 100% |
| `fem_heart_pixel_200x112` | 200×112 | 5.921 | 5.564 | 7.318 | 168.9 | 264.3 | 50% |
| `entity_pixel_200x112` | 200×112 | 6.254 | 6.142 | 7.083 | 159.9 | 279.2 | 0% |
| `masc_pixel_320x180` | 320×180 | 9.447 | 9.055 | 11.894 | 105.9 | 164.0 | 0% |
| `fem_pixel_320x180` | 320×180 | 14.940 | 14.700 | 17.089 | 66.9 | 259.4 | 0% |
| `entity_pixel_320x180` | 320×180 | 16.441 | 15.774 | 21.882 | 60.8 | 285.4 | 0% |
| `composite_ascii (960×624)` | 960×624 | 1.403 | — | 2.599 | 712.8 | — | — |

- **Честное сравнение с `1st-best-eye-v4-3rd-try` (`masc_pixel_200x112`)**:
  - Скорость: `9.529 ms` → **`4.427 ms`** (**2.15× быстрее** в том же прогоне Node V8).
  - Побитовый детерминизм v4.2 (`seed=1977`): **`∞ dB`** (идентичные RGBA-буферы).
  - Межддвижковый PSNR (`1st-best-eye` vs `v4.2`): **`8.93 dB`** — ожидаемо из-за переработанной геометрии века, палитр и шейдинга радужки в ветке v4.1/v4.2.
- **Про «180 Гц»**: это **не** обещание фиксированных 180 FPS на любом разрешении. В режиме ASCII 160×52 и pixel 200×112 (`masculine`) движок стабильно укладывается в бюджет ≤ 5.56 мс; на тяжёлых `320×180` (`feminine`/`entity`) реальная скорость составляет ~60–106 FPS в WASM, а плавность в браузере также ограничена частотой обновления монитора.

## CLI (`uncanny-eye`)

```bash
cd unified-rust && cargo build --release -p uncanny-eye-cli

# Один кадр в терминал (ANSI TrueColor) или чистый UTF-8 (--plain)
./target/release/uncanny-eye --anatomy feminine --emotion strongly-in-love --style pixel --once
./target/release/uncanny-eye --anatomy entity --style extended --plain --once

# Бенчмарк с целевой частотой 180 FPS (без старого лимита 60)
./target/release/uncanny-eye --anatomy masculine --style pixel --cols 200 --rows 56 --fps 180 --bench 40

# Экспорт кадров
./target/release/uncanny-eye --anatomy feminine --cols 320 --rows 90 --dump-ppm out.ppm
./target/release/uncanny-eye --anatomy masculine --cols 320 --rows 90 --dump-raw out.rgba

# Настоящий агентский JSONL протокол
echo '{"anatomy":"feminine","emotion":"rage","intensity":0.95,"heart":false,"blink":true}' | ./target/release/uncanny-eye --stdin-json
```

## Лицензия

MIT — см. [`LICENSE`](LICENSE).
