# UNCANNY EYE V8 · Motion Studio

Основа: `07-ultimate-v7` из zorander08/uncanny-eye-arena, commit `62cf98c011738204c86f5b0be70d4e6a172f9d24`. Это самостоятельная директория. Откройте `dist/index.html` офлайн. Сеть для инициализации WASM не нужна. Внешнее API пресетов включается отдельно. Поля версий 4.x у унаследованных пакетов/ABI не являются номером релиза студии.

## Управление

* Эмоции — 15 состояний, интенсивность, автовозврат и быстрые действия. При паузе выбор показывает статическую позу немедленно, в живом режиме центр движения не сбрасывается. Dream не участвует в автовозврате.
* Анимация — Calm, Natural, Expressive и Intense. Кнопка у заголовка профиля возвращает к последнему выбранному набору, нижний сброс возвращает Natural и стандартные параметры поведения. «Живость» управляет дыханием, дрейфом, саккадами, частотой морганий, тремором, пульсацией и характером реакции. При нуле по-прежнему можно изменить эмоцию и направить взгляд вручную.
* Длительность — опорное время отклика, не жёсткий дедлайн: характер эмоции, скорость, масса, жёсткость и затухание изменяют время успокоения. В тонкой настройке шаг 0–4 умножается на задержку; одинаковый шаг запускает части одновременно. Нулевой перелёт запрещает пересечение цели пружиной профиля. Порог нуля относится к переходу, а не к естественным движениям после него.
* «Ещё» открывает Рендер, Анатомию, Пресеты и Метрики. В пресетах можно сохранить текущую сцену вместе с motion. Настройки сохраняются локально после 220 мс покоя. Перенос между компьютерами — экспорт JSON, импорт в «Пресетах». Для старых файлов без motion включается Natural. Калибровка Love заменяет старое дефолтное значение радиуса 0.86 на 0.796, сохраняя пользовательские значения, отличные от дефолта. При освещении 0.6 это соответствует радиусу V7 на 70%; веко немного шире. См. `visual/love.png`.
* Пробел — моргнуть, Shift+пробел — дважды, Z — полноэкранная сцена, G — направление взгляда, I — инспектор, P — пиксельный режим, T — слеза, S — испуг, R — перезапуск, 1/2/3 — анатомия. Список команд — кнопка клавиатуры и консоль.

## Устройство

`src/eye/motion.json` — поля в порядке ABI, `[min,max,default,step]`. Порядок стабилен: новые поля дописываются в конец. После изменения запустите `node scripts/motion.mjs` и пересоберите WASM. `motion.ts` экспортирует типизированный набор, нормализацию и пресеты, генератор создаёт `uncanny-eye-core/src/motion.rs`. React пишет в `EyeController`, сохранение и импорт проходят через `sanitizeConfig`. В `engine_apply_config` сохранены прежние 64 слота, продолжение передаётся в том же Float32Array при изменении параметров. Старые буферы работают без расширения. Неизменённые анатомические параметры повторно не передаются. Spring-состояние, Pulse, AutoReturn и микродвижения считает Rust; ритм показа и адаптивное разрешение определяет клиент.

`window.__UNCANNY_EYE__` поддерживает `setMotion({life:0.9, duration:420, stagger:18})`, `getConfig().motion`, `setEmotion('love',1)`, `pulseEmotion('shock')`, `setConfig`, `getTelemetry`, `savePreset` и экспорт. Параметры, существовавшие в V7, остаются на верхнем уровне: `autoReturn`, `speed`, `blinkRate`, `smoothness`, `organicity`, `microTremor`, `microRestless`. В CLI: `cargo run --release --manifest-path unified-rust/Cargo.toml -p uncanny-eye-cli -- --emotion love --intensity 1 --motion life=0.85 --motion duration=420 --auto-return`. JSONL для `--stdin-json`: `{"motion.duration":420,"autoReturn":true,"pulse":"fear"}`. В браузере cap=0 означает rAF без таймера. Терминал использует собственный целевой шаг 180 Гц с переопределением через `--fps`. Параметры canvas не создают canvas в CLI.

## Сборка и проверки

Node 20.19+ либо 22.12+, Rust с wasm32-unknown-unknown. Из этой директории:

```sh
npm ci
(cd unified-rust && cargo test --workspace)
node scripts/build-wasm.mjs
node scripts/verify-wasm.mjs
node --test tests/eye.test.mjs
npm run typecheck
npm run build
node scripts/bench-wasm.mjs
```

Для проверки Chromium используйте Playwright (`PLAYWRIGHT_MODULE` может указывать на абсолютный путь к index.mjs, `CHROME_BIN` — на браузер). Соберите V7 отдельно во временной копии с теми же зависимостями. В `V7_HTML` укажите путь к её dist/index.html. Сценарии запускайте последовательно.

```sh
node scripts/smoke.mjs
node scripts/visual.mjs "$V7_HTML"
node scripts/love.mjs "$V7_HTML"
node scripts/studio-pair.mjs "$V7_HTML"
```

`visual/` содержит реальные снимки, включая три листа по 45 статических кадров. В каждом столбце проверены 15 разных изображений и соответствие идентификаторов кнопкам. `animation-transitions.png` — три живые последовательности с фактическими временами; это не проверка каждой возможной пары переходов. `benchmarks/browser.json` — smoke-тест, экспорт и память. `benchmarks/results.json` — отдельный тест производительности ядра без вывода на экран. Сравнение Chromium см. в `REPORT.md`. Старые файлы `paired*`, `v6*`, `pre-cache*`, `control*` — исторические материалы исходной версии, не измерения V8.

## Standalone Agent Shell (v9+)

`agent-shell` is now a standalone Tauri app with a built-in Rust agent backend
(`agent_backend.rs`): offline built-in responder plus optional Ollama, Google AI
Studio (Gemini) and OpenAI providers via environment keys. No OpenCode CLI is
required. The UI persists sessions/history/attachments/model choice, supports
file attachments, model dropdown, microphone input and keyboard shortcuts.
Fresh installs default to crisp ASCII (`renderMode: 'ascii'`, truecolor iris)
with a large centered eye that tracks the cursor and docks top-right after the
first message. See `AGENT_SHELL.md` and `AGENT_SYSTEM_PROMPT.md`.

## Local OpenRouter + reading eye (v9)

- **Local OpenRouter** provider in the model menu (`local-router`): set `UNCANNY_LOCAL_API_KEY`, optional `UNCANNY_LOCAL_URL` (default `http://127.0.0.1:20128/v1`) and `UNCANNY_LOCAL_MODEL` (default `auto/best-fast`). Key stays in user environment, never in git.
- Global cursor tracking (`cursor-gaze` window-local coords), split chat/eye layout after the first message, large sharp ASCII eye, reading-scan of answers, answer toast near the eye, overlay dark halo + glyph outline for light backgrounds, 80/30 FPS governor.
- Compact system prompt `AGENT_SYSTEM_PROMPT.md` + eight short skills in `skills/` (`eye-control`, `cursor-awareness`, `overlay-interaction`, `agent-communication`, `tool-safety`, `coding-workflow`, `debugging`, `context-management`) for local 32–64k models.
