# UNCANNY EYE — Agent Eye + OpenCode integration

Этот слой превращает глаз UNCANNY EYE в управляемый Rust-сервис для агентской
оболочки на базе OpenCode (или любого другого MCP/HTTP клиента).

## Из чего состоит

| Компонент | Что делает |
|---|---|
| `unified-rust/crates/uncanny-eye-agent` | Rust `eye-daemon` (HTTP JSON + SSE) и `eye-mcp` (MCP stdio сервер), общий `AgentHub` |
| `src/AgentOverlay.tsx` + `?overlay=1` | Прозрачный оверлей: только глаз, без дашборда; слушает SSE от `eye-daemon` и применяет команды к Rust/WASM ядру |
| `agent/eye.mjs` | Простой CLI-клиент для агента/скриптов |
| `integrations/opencode/opencode.jsonc` | Пример подключения MCP-сервера в OpenCode-совместимой оболочке |
| Studio (`dist/index.html` без `?overlay=1`) | Полноценная студия для человека: визуал, рендер, пресеты, панель «Анимация» |

## Архитектура

```
OpenCode / кастомная оболочка
        │  MCP stdio (eye-mcp) или HTTP/SSE
        ▼
   eye-daemon (Rust, 127.0.0.1:47822)
   ├── AgentHub: состояния, эмоции, интенсивность, взгляд, последовательности
   ├── GET  /health  /state  /manifest  /events (SSE)
   └── POST /command /emotion /sequence /interrupt /reset
        │  SSE events
        ▼
AgentOverlay (?overlay=1) / Tauri transparent window / Studio
        │
   Rust/WASM UNCANNY EYE core (15 эмоций, 8 зрачков, 27 радужек, ...)
```

Пользователь в Agent Eye видит только глаз и может менять внешность/рендер
(анатомия, радужка, кожа, организм, стиль), а поведением — эмоциями, взглядом,
морганием, переходами, последовательностями — управляет агент.

## Быстрый запуск

```powershell
cd unified-rust
cargo build --release -p uncanny-eye-agent --bins
# терминал 1:
.\target\release\eye-daemon.exe --port 47822
# терминал 2 (MCP для OpenCode/Claude/Cursor/любого MCP-клиента):
.\target\release\eye-mcp.exe
```

Порт можно задать через `UNCANNY_EYE_AGENT_PORT` (по умолчанию `47822`).

## Команды агента

Высокоуровневые состояния (одна команда — Rust сам подбирает эмоцию, интенсивность и поведение):

| state | emotion | intensity | behavior |
|---|---|---:|---|
| `idle` | neutral | 0.65 | auto |
| `listening` | curiosity | 0.72 | follow |
| `thinking` | focus | 0.82 | stare |
| `coding` | hunt | 0.78 | auto |
| `speaking` | neutral | 0.88 | auto |
| `success` | awe | 0.78 | auto |
| `error` | fear | 0.72 | follow |
| `sleep` | dream | 0.60 | auto |

Базовые команды (`POST /command` JSON или MCP tools):

- `set_state {state, intensity?, priority?}`
- `set_emotion {emotion, intensity?}`
- `pulse {emotion, intensity?, duration_ms?, priority?}`
- `set_intensity {intensity}`
- `look_at {x, y, space?, speed?}`
- `blink {count?, speed?}`
- `tear {level?, rate?}`, `startle {intensity?}`, `poke`
- `set_preset {preset}`, `set_appearance {anatomy?, iris?, skin?, organism?, render?, pupil_shape?}`
- `set_motion {motion:{...}}`
- `play_sequence {sequence_id?, cancel_on_user_input?, steps:[...]}` — шаги с `delay_ms`
- `interrupt {mode?, fallback_state?}`
- `reset`

Пример последовательности:

```json
{
  "cmd": "play_sequence",
  "sequence_id": "deploy-success",
  "steps": [
    {"cmd": "set_emotion", "emotion": "focus", "intensity": 0.85},
    {"delay_ms": 700, "cmd": "set_state", "state": "success"},
    {"delay_ms": 900, "cmd": "blink"},
    {"delay_ms": 500, "cmd": "set_state", "state": "idle"}
  ]
}
```

## MCP tools (`eye-mcp`)

`eye_set_state`, `eye_set_emotion`, `eye_pulse_emotion`, `eye_set_intensity`,
`eye_look_at`, `eye_blink`, `eye_tear`, `eye_startle`, `eye_poke`,
`eye_set_preset`, `eye_set_appearance`, `eye_set_motion`, `eye_play_sequence`,
`eye_interrupt`, `eye_reset`, `eye_get_state`, `eye_get_manifest`.

## Подключение к OpenCode-оболочке

Скопируй `integrations/opencode/opencode.jsonc` в конфиг OpenCode / своего форка
и поправь путь к `eye-mcp.exe`:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "uncanny-eye": {
      "type": "local",
      "command": ["C:\\path\\to\\eye-mcp.exe"],
      "environment": { "UNCANNY_EYE_AGENT_PORT": "47822" },
      "enabled": true
    }
  }
}
```

После этого агент может вызвать tool `eye_set_state` (например
`{"state":"thinking"}`) в ответ на свои действия: начало думать → `thinking`,
чтение/сборка → `coding`, успех → `success`, ошибка → `error`.

## Overlay (поверх всех окон)

`dist/index.html?overlay=1` (или `?mode=overlay`) — прозрачный режим: только глаз,
никакого инспектора/кнопок. Подключён к `http://127.0.0.1:47822/events` (SSE),
применяет события `command`, `state_changed`, `emotion_changed`, `pulse`,
`gaze_changed`, `blink`, `tear`, `startle`, `poke`, `motion_changed`.

Для Windows-оверлея поверх всех окон открывай этот URL в Tauri-окне с
`transparent: true`, `decorations: false`, `alwaysOnTop: true`,
`skipTaskbar: true`; click-through переключается Win32
`WS_EX_TRANSPARENT | WS_EX_LAYERED`. Рекомендации Gemini по токенам/архитектуре
лежат в `design-system/README.md`.

## Проверка

```powershell
cd unified-rust
cargo test -p uncanny-eye-agent
# e2e: запустить eye-daemon и отправить POST /command; eye-mcp принимает JSON-RPC по stdin
node agent/eye.mjs state
node agent/eye.mjs set-state thinking
node agent/eye.mjs emotion hunt 0.8
```
