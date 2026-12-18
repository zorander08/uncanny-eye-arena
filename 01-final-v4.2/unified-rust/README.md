# UNCANNY EYE v4.1 — Unified Rust/WASM Build (180 Hz Target)

Объединённый процедурный интерактивный глаз, собранный из сильнейших существующих компонентов репозитория [`zorander08/eyesimulation`](https://github.com/zorander08/eyesimulation) **без изобретения нового визуального дизайна**. Все исходные проекты на ветке `main` сохранены без изменений.

## Источники компонентов

- **Базовое ядро и архитектура**: `1st-best-eye-v4-2nd-try` (0 внешних Rust-крейтов, 0 `unsafe` в `uncanny-eye-core`, встроенный парсер команд, чистая модульная структура).
- **Masculine**: `second-best-eye` (через `1st-best-eye-v4-2nd-try` с исправленным швом нижней ватерлинии и смягчённой виньеткой).
- **Feminine**: `3d-best-eye` (Anime-Inspired Realism, 11×5 перьевых пучков ресниц, 3-зонная радужка).
- **Entity**: `best-eye` + `second-best-eye` (мышечная мантия, 256-LUT, 34 папиллы, 116 ресничек, 16 био-нитей).
- **Глиф-атлас и 180 Hz композитинг**: `180-frames-best-eye` (`GlyphAtlas` + `composite_ascii()` → 1× `putImageData` вместо тысяч `ctx.fillText()`).
- **Исправления эмоций и управления**: `180-frames-best-eye` (`departing_exit_tau`, `is_preview`, горячие клавиши `e.code`, отсутствие искусственного лимита 60 FPS).
- **Расширенные палитры и кожа**: `2nd-best-eye-v4-2nd-try` (+4 радужки → **26**, +`deep-ebony` → **15** тонов кожи, +4 пресета → **16**).
- **Зрачок-сердце (`Strongly in Love`)**: `1st-v4` SDF (Inigo Quilez) + бархатная глубина края из `4th-best-eye-v4-2nd-try`.
- **CLI**: `uncanny-eye-cli` с `--once`, `--stdin-cmd`, `--bench <N>`, `--dump-raw <path>` и diff-ANSI.

## Сборка и проверка

```bash
cargo test --workspace
cargo build --release --target wasm32-unknown-unknown -p uncanny-eye-wasm
cargo build --release -p uncanny-eye-cli
./target/release/uncanny-eye --anatomy feminine --emotion strongly-in-love --style pixel --bench 40
```

## Измеренные ускорения WASM (Node.js V8, vs `1st-best-eye-v4-2nd-try`)

- `masc_pix_200x112`: `6.53 ms (153 FPS)` → **`3.83 ms (261.0 FPS)`** (`1.70×`, PSNR `66.84 dB`, сходство `99.99%`)
- `masc_pix_320x180`: `15.41 ms (65 FPS)` → **`9.03 ms (110.7 FPS)`** (`1.71×`)
- `fem_pix_320x180`: `22.18 ms (45 FPS)` → **`13.82 ms (72.4 FPS)`** (`1.60×`, PSNR `61.76 dB`, `99.99%`)
- `entity_pix_320x180`: `23.04 ms (43 FPS)` → **`14.76 ms (67.8 FPS)`** (`1.56×`, PSNR `54.17 dB`, `99.98%`)
- `masc_ascii_160x52`: `2.91 ms (344 FPS)` → **`1.92 ms (520.6 FPS)`** (`1.52×`)
- `composite_ascii (960×624)`: **`1.18 ms (845.6 FPS)`**
- Размер `.wasm`: `366.7 KB` (0 внешних импортов), `0` `unsafe` в ядре, 11/11 тестов пройдены.
