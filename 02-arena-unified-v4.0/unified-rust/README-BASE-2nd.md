# UNCANNY EYE v4.0 — Unified Rust/WASM Procedural Eye Studio

Единый продукт, объединяющий три самостоятельные реализации из репозитория `zorander08/eyesimulation` (`best-eye/`, `second-best-eye/`, `3d-best-eye/`) и ранний терминальный глаз из корневого `src/assets/eye.py`, с полной миграцией ядра симуляции, геометрии и рендеринга на **Rust → WebAssembly**.

Сборка браузерной версии выполняется в **один автономный файл `dist/index.html`** (709.7 KB, gzip 235.0 KB) со встроенным бинарником Rust WASM (218 KB) — приложение работает **100% офлайн** без внешних запросов, CDN и серверной части.

---

## Распределение визуальных моделей и источников

| Компонент | Основной источник | Что перенесено |
|---|---|---|
| **Masculine** (мужской глаз) | `second-best-eye/` (v2) | Кубические кривые Безье век (`MasculineRig`), низкая скульптурная бровь, вытянутый hunter-миндаль с позитивным наклоном, короткие острые ресницы, волокнистая радужка `steel`, изогнутый наклонный блик-окно; смягчена внешняя виньетка |
| **Feminine** (женский глаз) | `3d-best-eye/` (v3) | *Anime-Inspired Realism*: `feminine_curves`, плавная двойная складка века, 11 пучковых 5-волосковых вееров ресниц + 8×2 нижних, каллиграфическая подводка со стрелкой, многослойная радужка `cerulean-aria` с нижней каустикой, звёздными искрами и 4-точечным бликом |
| **Entity** (нечеловеческая сущность) | `best-eye/` + `second-best-eye/` | Плавающая органическая мышечная мантия с радиальными складками, хроматофорами, папиллами, ворсинками, дрейфующими био-нитями, спорами, оконным бликом с переплётом и предвычисленной LUT радужки 128×128 |
| **Визуальный стиль Dashboard** | `best-eye/` (v1) | Палитра `#060709` / `#ece8e1` / `#d8b87c`, правый инспектор 404 px с вертикальной иконочной панелью 62 px, плавающие HUD-пилюли, переключатель `ASCII / PIXEL`, точные слайдеры со сбросом двойным кликом, Zen-режим, мобильный bottom sheet |
| **Функциональность Dashboard** | v1 + v2 + v3 | Живые миниатюры `EyeThumbnail` через общий Rust/WASM-инстанс, 2D-трекпад `GazePad` (v1), гибридная консоль `ConsoleDrawer` (журнал и история ↑↓ из v3 `CliDrawer` + fuzzy-чипы Tab из v1 `CommandBar`), модалка `HelpModal` (v2/v3), API-модалка с тестами и экспортом |
| **Система цвета кожи** | `best-eye/` + `3d-best-eye/` | Объединены 15 пресетов — от **фарфорово-белого** до **почти чёрного** и **стилизованного чёрного** — плюс выбор своего базового `#hex`, слайдеры Hue / Яркость / Насыщенность / Температура и сохранение собственных оттенков в `localStorage`. Склера, радужка и зрачок никогда не окрашиваются |
| **Терминальный CLI** | `src/assets/eye.py` | Перенесён в нативный Rust-крейт `uncanny-eye-cli` на общем ядре `uncanny-eye-core` |

---

## Новые и улучшенные возможности

- **Узкий вертикальный зрачок при `Rage` на всех трёх профилях** — реальная геометрия зрачка (`evaluate_pupil` в `anatomy.rs`) плавно сужается в гладкую кошачью щель у `Masculine`, `Feminine` и `Entity` пропорционально интенсивности эмоции (можно включать/выключать и регулировать силу в разделе *Emotions*).
- **Усиленное расширение зрачка в `Love / Affection`** — зрачок плавно расширяется до `48%–89%` площади радужки (настраиваются максимальный размер и интенсивность), безопасно ограничиваясь внутри лимба; блики адаптируются, склера остаётся кристально чистой без покраснения.
- **Новая эмоция `Strongly in Love` (Сильная влюблённость)** — 12-я самостоятельная эмоция с **настоящей геометрической формой сердца** внутри радужки на основе точного 2D SDF Иниго Килеса (`sd_heart`), мягкой двухфазной пульсацией сердцебиения, свечением и адаптивным отображением в **Pixel RGB** и **ASCII** (`♥`/`♡` в Extended, `@#%*/+` в Classic ASCII). Все параметры (вкл/выкл, размер, цвет, сила, свечение, скорость и амплитуда пульсации) доступны в *Emotions* и через API.
- **Единый рендеринг (9 режимов)** — `Classic ASCII`, `Dense ASCII`, `Punctuation`, `Extended Symbols`, `Alphanumeric`, `Etching / Hatching`, `Custom Glyphs` (с автосортировкой, инверсией и контурами), `Full Color ASCII` и `Pixel RGB` (`Half-Block ▀▄ 2×Y` с AA/дизерингом/сеткой и `HD Square Pixel`), 10 цветовых режимов (`truecolor`, `ansi256`, `ansi16`, `mono`, `amber`, `cold-organic`, `biolum`, `thermal`, `sanguine`, `mycelium`), 7 фонов + произвольный цвет, 24 радужки, 6 оболочек Entity, 6+ цветов ресниц, 12 встроенных и пользовательские пресеты, детерминированный `seed`.

---

## Архитектура Rust и обоснование выбора

### Структура Cargo workspace

```text
Cargo.toml                     # единый workspace (opt-level=3, lto=true, strip=true)
crates/
  uncanny-eye-core/            # 100% ядро симуляции и рендеринга (0 внешних зависимостей)
    src/
      math.rs                  # детерминированный PRNG (Mulberry32), vnoise/fbm2, Bayer4, HSV/тон
      types.rs                 # единые модели состояния, конфига, поз и CellRegion
      palettes.rs              # 24 радужки, 6 оболочек, 15 скинов + SkinAdjust, 10 color modes, ANSI
      anatomy.rs               # Entity, Masculine (v2), Feminine (v3), LUT 128×128, evaluate_pupil + sd_heart
      emotions.rs              # 12 эмоций и плавное экспоненциальное смешивание
      behavior.rs              # 6 режимов поведения, саккады, моргание, REM
      animation.rs             # пружинная баллистика взгляда, веки, рефлекс зрачка, слёзы
      glyphs.rs                # zero-alloc выбор Unicode-глифа (включая HeartPupil/HeartRim)
      renderer.rs              # 3 раздельных шейдера, AA, дизеринг, HalfBlock/HD/ASCII, to_ansi/to_text
      lib.rs                   # фасад EyeEngine + 11 unit/integration/regression-тестов
  uncanny-eye-wasm/            # cdylib WASM-обёртка (0 зависимостей, zero-copy C-ABI)
  uncanny-eye-cli/             # нативный ANSI-терминальный CLI (замена legacy eye.py)
scripts/
  build-wasm.sh                # сборка wasm32-unknown-unknown -> src/eye/wasmBytes.ts
src/                           # минимальный UI-слой React 19 + Tailwind 4 (стиль best-eye/)
legacy/                        # архив исходников best-eye/, second-best-eye/, 3d-best-eye/, root-src/
docs/screenshots/              # контрольные PNG «до» (v1/v2/v3) и «после» (Rust WASM)
```

### Почему Rust → WASM (C-ABI) + тонкий React-интерфейс?

1. **Вся критическая логика (анатомия, геометрия, эмоции, поведение, анимация, зрачок, цвет, глифы, рендеринг, экспорт ANSI/TXT) работает в Rust/WASM** с нулевыми аллокациями на кадр после инициализации буферов.
2. **Zero-copy передача кадров**: JS читает `Uint8ClampedArray` (RGBA) и `Uint32Array`/`Uint8Array` (ASCII) напрямую из линейной памяти WASM (`memory.buffer`) и отправляет конфиг через один плоский буфер на 64 `f32` без сериализации JSON.
3. **Гарантированная офлайн-сборка в один файл**: `scripts/build-wasm.sh` инлайнит `uncanny_eye_wasm.wasm` (218 KB) в `src/eye/wasmBytes.ts`, а `vite-plugin-singlefile` собирает всё в один `dist/index.html` без `fetch()` и без зависимости от `vite.config.ts` / `package.json`.
4. **Почему не Leptos/Dioxus/Yew**: фреймворки Rust DOM приносят большой overhead на сборку/размер бандла и затрудняют точное сохранение готового Tailwind-дизайна `best-eye/`. Тонкий React-слой не содержит логики симуляции и занимается только отрисовкой Canvas и UI-контролов.

---

## Установка, сборка и запуск

### Требования
- Rust toolchain (`rustup`, target `wasm32-unknown-unknown`, компоненты `rustfmt` и `clippy`)
- Node.js 20+ и npm

### Сборка Rust WASM и браузерного приложения

```bash
# 1. Собрать Rust WASM-ядро и обновить src/eye/wasmBytes.ts
./scripts/build-wasm.sh

# 2. Установить зависимости UI (если ещё не установлены)
npm install

# 3. Запустить dev-сервер или собрать единый офлайн-файл dist/index.html
npm run dev
npm run build
```

### Запуск терминального CLI

```bash
cargo build --release -p uncanny-eye-cli

# Одиночный кадр в терминале (TrueColor ASCII)
./target/release/uncanny-eye-cli --anatomy feminine --emotion strongly-in-love --style extended --once

# Мужской глаз в ярости (Pixel RGB half-block ▀▄)
./target/release/uncanny-eye-cli --anatomy masculine --emotion rage --style pixel --cols 120 --rows 36

# Бенчмарк рендеринга
./target/release/uncanny-eye-cli --anatomy entity --style pixel --cols 320 --rows 100 --bench 30
```

### Тестирование и проверки

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
npx tsc --noEmit
npm run build
```

---

## API для внешнего AI-агента (`window.__UNCANNY_EYE__` v4.0)

Обратно совместим с v3.0. Поддерживает как прямой вызов, так и `window.postMessage({ source: 'uncanny-eye-agent', id, method, args })`.

```js
const eye = window.__UNCANNY_EYE__;
eye.setAnatomy('masculine'); // 'entity' | 'masculine' | 'feminine'
eye.setEmotion('strongly-in-love', 1.0); // 12 эмоций
eye.setHeartPupil({ enabled: true, size: 0.56, color: '#ff2a7a', intensity: 1.0, glowIntensity: 1.2, pulseSpeed: 1.35, pulseAmount: 0.12 });
eye.setLoveDilation({ maxSize: 0.85, intensity: 1.0 });
eye.setRageSlit({ humanEnabled: true, intensity: 1.0 });
eye.setSkin('stylized-black'); // 15 пресетов
eye.setSkinAdjust({ hueShift: 0, brightness: 1.0, saturation: 1.0, temperature: -0.2 });
eye.setRenderMode('pixel'); // 'ascii' | 'dense' | 'punctuation' | 'extended' | 'alphanumeric' | 'etching' | 'custom' | 'fullcolor-ascii' | 'pixel'
eye.setSeed(2026);
eye.lookAt(0.3, -0.1, 2.0);
eye.blink({ double: true });
const ansi = eye.exportANSI('truecolor');
const text = eye.exportText();
const state = eye.getState();
```

---

## Измеренные результаты производительности

Все замеры выполнены в одной среде (`x86_64`, 2 vCPU, Node.js, `rustc 1.100.1`, `--release`, открытый глаз, `Pixel RGB Half-Block`, включая AA/дизеринг и упаковку `▀▄`):

### Сетка `320×200` пикселей (64 000 сэмплов/кадр)

| Профиль | Оригинал TS | Rust WASM | Ускорение WASM | Нативный Rust CLI | Ускорение Native |
|---|---:|---:|---:|---:|---:|
| **Masculine** (vs v2 TS) | 40.57 ms | 24.15 ms (41.4 FPS) | **1.7×** | 10.10 ms (99.1 FPS) | **4.0×** |
| **Feminine** (vs v3 TS) | 83.58 ms | 29.46 ms (33.9 FPS) | **2.8×** | 14.34 ms (69.8 FPS) | **5.8×** |
| **Entity** (vs v1 TS) | 144.82 ms | 27.04 ms (37.0 FPS) | **5.4×** | 15.36 ms (65.1 FPS) | **9.4×** |

### Типичная экранная сетка `200×124` (24 800 сэмплов/кадр) и ASCII `140×50`

| Сценарий | Оригинал TS | Rust WASM | Ускорение WASM | Нативный Rust CLI | Ускорение Native |
|---|---:|---:|---:|---:|---:|
| **Masculine** `200×124` | 19.75 ms | 10.02 ms (99.8 FPS) | **2.0×** | 4.20 ms (238.3 FPS) | **4.7×** |
| **Feminine** `200×124` | 32.12 ms | 12.00 ms (83.3 FPS) | **2.7×** | 5.92 ms (168.9 FPS) | **5.4×** |
| **Entity** `200×124` | 57.55 ms | 12.29 ms (81.4 FPS) | **4.7×** | 6.38 ms (156.7 FPS) | **9.0×** |
| **Feminine ASCII** `140×50` | 12.02 ms | 3.85 ms (259.7 FPS) | **3.1×** | — | — |

### Память и размеры артефактов

- Линейная память Rust WASM после рендера: **2.44 MB** (39 страниц по 64 KB).
- `target/wasm32-unknown-unknown/release/uncanny_eye_wasm.wasm`: **218 KB** (222 319 байт).
- `target/release/uncanny-eye-cli`: **579 KB**.
- Итоговый единый офлайн-файл `dist/index.html`: **709.71 KB** (**235.02 KB** gzip) — для сравнения, одни только неминифицированные бандлы TS-движков оригиналов без React/UI составляли 306 KB (v1), 246 KB (v2) и 277 KB (v3).

---

## Известные ограничения

- В песочнице отсутствует headless-браузер (Chromium/Playwright), поэтому визуальная сверка выполнена по реальным PNG, отрендеренным непосредственно исходными TS-движками и скомпилированным Rust WASM-бинарником (`docs/screenshots/`), а UI проверен через строгий `tsc --noEmit` и `vite build`.
- В песочнице нет учётных данных GitHub для push-операции и создания Pull Request в `zorander08/eyesimulation`; исходный репозиторий был клонирован локально с актуальной ветки `main` (`cfa1788`), а вся объединённая реализация готова в рабочем каталоге.
- Интерактивный режим клавиатуры/JSON-стриминга из `eye.py` (`--stdin-json`) пока не добавлен в `uncanny-eye-cli` (поддерживаются `--once`, непрерывная анимация с `--fps`, `--plain`, `--bench` и все флаги профилей/эмоций/стилей/палитр/кожи).
