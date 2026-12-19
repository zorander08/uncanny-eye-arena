# UNCANNY EYE Agent Shell (Tauri 2, Rust)

Нативная оболочка для **Agent Eye**:

- **Оверлей** — отдельное прозрачное always-on-top окно (`index.html?overlay=1`) без рамки и taskbar, с мягкой alpha-маской; позиционируется в правом нижнем углу (можно перетаскивать через `data-tauri-drag-region`).
- **Studio** — обычное окно с полной студией (`index.html`), открывается из трея.
- **Трей** — «Открыть Studio», «Показать / скрыть глаз», «Сквозные клики (click-through)», «Выход».
- **Автозапуск daemon** — при старте ищет `eye-daemon.exe` рядом с exe и запускает без console-окна; оверлей подключается к `http://127.0.0.1:47822/events` (SSE).
- **Click-through** — Tauri `set_ignore_cursor_events` (Win32 WS_EX_TRANSPARENT на уровне окна).

## Сборка

```powershell
# 1. Собрать dist Studio (из корня 08-ultimate-v8)
npm ci
npm run build

# 2. Собрать Rust-сервисы
cd unified-rust
cargo build --release -p uncanny-eye-agent --bins

# 3. Собрать Tauri shell
cargo build --release --manifest-path ..\agent-shell\src-tauri\Cargo.toml
```

Готовые бинарники:

- `uncanny-eye-shell.exe` — окно-оверлей + Studio + трей;
- `eye-daemon.exe` — HTTP/SSE агентский мост (запускается автоматически shell-ом, если лежит рядом);
- `eye-mcp.exe` — MCP stdio сервер для OpenCode / Claude / Cursor.

Положить все три `.exe` в одну папку и запустить `uncanny-eye-shell.exe`.

## Управление

```powershell
# из корня 08-ultimate-v8 (CLI-обёртка над eye-daemon)
node agent/eye.mjs state
node agent/eye.mjs set-state thinking
node agent/eye.mjs emotion awe 0.8
node agent/eye.mjs look 0.4 -0.2 normalized
node agent/eye.mjs sequence '[{"cmd":"set_emotion","emotion":"focus"},{"delay_ms":500,"cmd":"set_state","state":"success"}]'
```

MCP: см. [`../OPENCODE_AGENT.md`](../OPENCODE_AGENT.md) и
[`../integrations/opencode/opencode.jsonc`](../integrations/opencode/opencode.jsonc).

## Проверено локально

- `cargo test --workspace` — все тесты Rust зелёные (включая 3 теста `uncanny-eye-agent`).
- `npm run typecheck`, `npm run build` — успешно (`dist/index.html` ~1.03 MB).
- Запуск `uncanny-eye-shell.exe`: в правом нижнем углу появляется прозрачный оверлей глаза без консольного окна, `GET /health` отвечает `ok:true`; `node agent/eye.mjs set-state thinking` меняет эмоцию и статус оверлея (`thinking`) через SSE.

## Ограничения / дальнейшие шаги

- 180 FPS: на текущем дисплее/в headless-бенчмарках не подтверждены стабильные 180 FPS (rAF привязан к герцовке монитора; см. `REPORT.md` v8). Нужны профилирование и adaptive quality на целевом 180 Гц мониторе.
- Дизайн-система: токены и оверлей готовы; полный редизайн Studio-инспектора (убрать нативный select «Ещё») — следующий этап.
