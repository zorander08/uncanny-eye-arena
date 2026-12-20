# UNCANNY EYE — итоговый статус автономной доработки

## Что сделано
- База: `08-ultimate-v8` (Astra round 5) — Motion Studio, живые переходы эмоций, Love 70%→100%, переработанный дашборд, 42 Rust-теста + 12 Node-тестов.
- **Rust-агентский слой** (`crates/uncanny-eye-agent`):
  - `eye-daemon.exe` — локальный HTTP JSON + SSE сервер на `127.0.0.1:47822`;
  - `eye-mcp.exe` — MCP stdio сервер, 17 tools (`eye_set_state`, `eye_set_emotion`, `eye_look_at`, `eye_blink`, `eye_play_sequence`, `eye_get_manifest` и др.);
  - состояния `idle / listening / thinking / coding / speaking / success / error / sleep`, последовательности, пресеты, внешность, motion-настройки;
  - CLI `agent/eye.mjs`, конфиг `integrations/opencode/opencode.jsonc`, инструкция `OPENCODE_AGENT.md`.
- **Прозрачный оверлей** `?overlay=1` (`src/AgentOverlay.tsx`): только глаз, подключается к SSE daemon, применяет команды агента, показывает статус и живой FPS (Hz · ms).
- **Tauri 2 shell** (`agent-shell/`): окно-оверлей 380×380 без рамки, always-on-top, мягкая alpha-маска, правый нижний угол; трей (Studio, показать/скрыть глаз, click-through, выход); авто-запуск `eye-daemon.exe` без консоли; `set_ignore_cursor_events`.
- **Дизайн-система**: `design-system/README.md`, `design-system/tokens.css`, `src/tokens.css`; инспектор Studio переведён на 7 видимых прокручиваемых вкладок без белого нативного меню «Ещё».
- **Сборки**: `artifacts/agent-shell/uncanny-eye-shell.exe` (9.8 МБ), `eye-daemon.exe`, `eye-mcp.exe`; `dist/index.html` ~1.03 МБ.
- **Проверено вживую**: shell запускается, прозрачный оверлей виден поверх окон, `node agent/eye.mjs set-state thinking` меняет эмоцию/статус через SSE, exe не открывает консольное окно, `GET /health` → `ok:true`.

## Тесты
- `cargo test --workspace` — зелёный (42 core-теста + 3 теста агента и др.).
- `node --test tests/eye.test.mjs` — 12/12.
- `npm run typecheck`, `npm run build` — успешно.
- Практический e2e агента: `eye-daemon` + POST `/command` + `eye-mcp` (initialize/tools/list/tools/call) — пройдено.

## 180 FPS — факты
- Дисплей: NVIDIA RTX 4060 Ti, 2560×1440 @ **180 Гц**.
- Node WASM-бенчмарки (см. `LOCAL_BENCH.md`): masc ASCII 1014 FPS (p95 1.41 мс), masc Pixel 200×112 581 FPS (p95 2.36 мс), masc HD 320×180 203.5 FPS (p95 5.78 мс); fem/entity 320×180 ниже 180 FPS без adaptive quality.
- В Tauri-оверлее с `auto180Hz` адаптивный scale снизил compute p95 до 3.1 мс, но WebView2-компоновка прозрачного окна даёт ~**148 Гц**; для стабильных 180 Гц нужен нативный рендер (wgpu/DirectComposition), как советовал Gemini. Это зафиксировано как известное ограничение.

## Известные ограничения / возможные следующие шаги
- Нативный рендер оверлея (wgpu) для истинных 180 FPS на прозрачном окне.
- Дальнейшая глубокая редизайн-полировка Studio (сейчас обновлены вкладки/токены/панель анимации v8; MotionPanel уже есть).
- Интеграция в конкретный форк OpenCode: готов универсальный MCP+HTTP/SSE слой и конфиг; для встраивания прямо в фork нужно применить `integrations/opencode/opencode.jsonc` и запускать `eye-daemon.exe`.
