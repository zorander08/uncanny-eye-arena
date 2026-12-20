# Agent Shell v9 — что добавлено

## AgentShell (`?mode=agent`)
Основное окно Tauri теперь открывает агентскую среду в духе OpenCode:

- тёмный сайдбар с сессиями, кнопкой «Новая сессия» и переходом в Studio;
- чат с сообщениями пользователя/агента, индикатором «думаю» и быстрыми запросами;
- композер с полем ввода, выбором `opencode · general`, кнопками вложения и микрофона;
- плавающий «глаз в облаке» изначально расположен по центру над полем ввода и после первого запроса плавно перелетает в правый верхний угол (CSS transition 0.85s);
- на облаке глаза есть кнопки **настроек** и **микрофона**;
- панель настроек: анатомия, режим рендера, радужка, кожа, организм, свет, адаптивный 180 Hz, микро-тремор и микро-непоседливость;
- глаз следит за курсором;
- запрос отправляется в Rust-команду `run_agent_prompt`, которая запускает локальный OpenCode CLI (`opencode run --format default`); если CLI не найден, работает локальный fallback, который понимает эмоции («злость», «восторг», «любовь», «страх», «любопытство» и т.д.).

## AgentOverlay (`?overlay=1`)
- Добавлены кнопки настроек (открывает агентскую среду/панель) и микрофона рядом с облаком глаза;
- глобальное слежение за курсором: Rust-поток опрашивает Win32 `GetCursorPos` каждые 16 мс и шлёт в overlay событие `cursor-gaze` с нормализованными координатами;
- синхронизация конфигурации (внешность, эмоции, рендер, свет) с AgentShell и Studio через `BroadcastChannel` + `localStorage` fallback;
- микрофон использует Web Speech API (ru-RU), при недоступности — fallback на `getUserMedia`; распознанный текст транслируется в агентскую среду.

## Rust (`agent-shell/src-tauri/src/main.rs`)
- Win32 `GetCursorPos` polling → событие `cursor-gaze`;
- команда `run_agent_prompt` (async, `spawn_blocking`) ищет OpenCode CLI (`UNCANNY_OPENCODE_BIN`, `%APPDATA%\\rune-opencode.stable\\cli\\*\\opencode-cli.exe`, PATH) и выполняет `opencode run --format default` без console-окна;
- окно `dashboard` теперь открывает `index.html?mode=agent`.

## Проверка
- `npm run typecheck` — ок;
- `npm run build` — ок (`dist/index.html` ≈ 1.07 MB);
- `node --test tests/eye.test.mjs` — 12/12;
- `cargo check` / `cargo build --release` в `agent-shell/src-tauri` — ок; свежий `uncanny-eye-shell.exe` лежит в `agent-shell/bin/` и `artifacts/agent-shell/`.

## Phosphor Console + terminal default (v9)

- New design system: warm graphite surfaces, hairline rules, IBM Plex Mono chrome,
  single amber accent, 2–4px radii, no gradients/glass/glow. Tokens live in
  `src/tokens.css` and mirror `design-system/tokens.css`.
- Default look for fresh and existing installs is ASCII + amber (`applyPhosphorDefaults`
  migrates existing localStorage once). Overlay buttons and status pill restyled to match.
- Compact system prompt: `AGENT_SYSTEM_PROMPT.md` is bundled into the desktop shell
  via `include_str!` and prepended to every agent prompt.

## Terminal TUI pass + integrated big eye

- AgentShell is now fully monospace with path bar (`~/uncanny-eye`), prompt marker `›`,
  transcript roles `you` / `eye`, and key-hint status line.
- The eye starts large (up to 430px) centered above the composer, tracks the cursor,
  then shrinks and docks top-right after the first message.
- The floating desktop overlay is hidden while the dashboard is open/focused, and
  returns in the bottom-right corner when the dashboard is hidden or minimized.
