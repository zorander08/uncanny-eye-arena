# Agent Shell — standalone Uncanny Eye agent

## Что это
`uncanny-eye-shell.exe` — самостоятельное Tauri 2 приложение: отдельный Rust-бэкенд
агента внутри бинарника, без запуска OpenCode CLI. Работает офлайн во встроенном
режиме и может подключать внешние модели по ключу из окружения.

## Интерфейс (`?mode=agent`)
- Терминальная среда Phosphor Console: тёплый графит, IBM Plex Mono, янтарный акцент.
- Сайдбар: реальные сессии (`localStorage`, `uncanny-eye:agent-workspace-v1`),
  новая сессия (`Ctrl+N` / кнопка), переключение без потери истории.
- Чат: история по сессиям сохраняется между запусками, роли `you` / `eye`,
  индикатор работы, быстрые запросы.
- Композер: вложения (до 6 файлов, текст до 256 КБ читается в контекст), выбор
  модели (`Uncanny Local`, Ollama, Google AI Studio, ChatGPT), микрофон
  (Web Speech API ru-RU, fallback getUserMedia), `Ctrl+K` — фокус, `Esc` — закрыть
  меню/настройки.
- Глаз: ASCII-рендер по умолчанию, крупный (до 430px) по центру над полем ввода,
  следит за курсором; после первого сообщения уменьшается и уплывает в правый
  верхний угол. Без рамки/кольца, радиальная маска. DPR до 2, ~68 колонок
  на 430px. Адаптивные 180 Hz.
- Настройки: 3 вкладки (`look` / `fx` / `motion`) — пресеты и профиль, цвета и
  облик, рендер, эффекты, движение; сброс вида.
- Когда открыт Studio/AgentShell, внешний прозрачный overlay скрывается; при
  скрытии/сворачивании окна — возвращается в правый нижний угол.

## Rust-бэкенд (`agent-shell/src-tauri/src/agent_backend.rs`)
`run_agent_prompt(prompt, session_id, model)` → `agent_backend::run`:
- `builtin` (по умолчанию, офлайн, zero external deps): детерминированные ответы на
  русском, управление эмоциями (`neutral`, `curiosity`, `focus`, `rage`, `love`,
  `strongly-in-love`, `awe`, `fear`, `hunt`, `sleepy`…) и действиями
  `open_settings` / `close_settings`;
- `ollama`: `UNCANNY_OLLAMA_URL` (по умолчанию `http://127.0.0.1:11434/api/chat`),
  `UNCANNY_OLLAMA_MODEL` (`qwen2.5:7b`);
- `gemini`: `GEMINI_API_KEY` / `GOOGLE_API_KEY` / `GOOGLE_AI_STUDIO_API_KEY`,
  `UNCANNY_GEMINI_MODEL` (`gemini-2.5-flash`), Google AI Studio `generateContent`;
- `openai`: `OPENAI_API_KEY`, `UNCANNY_OPENAI_URL` / `OPENAI_BASE_URL`,
  `UNCANNY_OPENAI_MODEL` (`gpt-4.1-mini`).
Внешний вызов идёт через системный `curl.exe` (без окна), системный промпт
`AGENT_SYSTEM_PROMPT.md` вшит через `include_str!`. При недоступности внешней
модели ответ даёт встроенный агент с пометкой. Ответ JSON: `output`, `engine`,
`session_id`, `standalone: true`, `emotion`, `intensity`, `action`.

## Overlay (`?overlay=1`)
- Прозрачный always-on-top оверлей глаза, синхронизация с Studio/AgentShell через
  `BroadcastChannel` + `localStorage` (`src/eye/sync.ts`), SSE daemon на 47822.
- Rust-поток опрашивает Win32 `GetCursorPos` каждые 16 мс и шлёт `cursor-gaze`.
- Кнопки микрофона и настроек в стиле Phosphor Console, статус-пилюля mono.

## Проверка
- `npm run typecheck && npm run build` — ок (`dist/index.html` ~1.07 MB);
- `node --test tests/eye.test.mjs` — 12/12 (включая дефолт ASCII + truecolor);
- `cargo test --manifest-path agent-shell/src-tauri/Cargo.toml` — тесты бэкенда;
- `cargo build --release --manifest-path agent-shell/src-tauri/Cargo.toml` — ок;
  exe копируется в `agent-shell/bin/uncanny-eye-shell.exe` и
  `C:\Users\zorander\Downloads\uncanny-eye\artifacts\agent-shell\`.

## Local OpenRouter и агентское чтение (v9+)

- В меню модели добавлен провайдер **Local OpenRouter** (`local-router`): OpenAI-совместимый endpoint по `UNCANNY_LOCAL_URL` (по умолчанию `http://127.0.0.1:20128/v1`), ключ в `UNCANNY_LOCAL_API_KEY` (не хранится в репозитории), модель в `UNCANNY_LOCAL_MODEL` (по умолчанию `auto/best-fast`). Поддерживается fallback на `reasoning_content` / `reasoning`, если `content` пуст.
- Глаз следит за глобальным курсором (Win32 `GetCursorPos` → Tauri `cursor-gaze` с window-local координатами для `dashboard` и `overlay`), учитывая фактический центр глаза на экране. Приоритет: управление агента/чтение > курсор; после ответа глаз сканирует строки ответа (reading gaze) и возвращается к курсору.
- Split-layout после первого сообщения: чат слева, крупный ASCII-глаз справа; количество колонок повышено (~104–190), DPR 2–3; по умолчанию ASCII.
- Тост `.agent-eye-toast` у глаза показывает превью ответа агента.
- Overlay: тёмное радиальное облако + чёрная обводка глифов для читаемости на светлом фоне; 80 FPS при активности / 30 FPS в простое.
- Сжатый `AGENT_SYSTEM_PROMPT.md` под контекст 32–64k и короткие навыки в `skills/`: `eye-control`, `cursor-awareness`, `overlay-interaction`, `agent-communication`.
