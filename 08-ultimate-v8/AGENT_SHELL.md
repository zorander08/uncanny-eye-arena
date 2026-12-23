# UNCANNY EYE — Agent Shell v10

`unified-rust` остаётся ядром без внешних зависимостей. Studio открывается по `/` или `?mode=studio`, агент — `?mode=agent`, оверлей — `?overlay=1`. В Tauri 2 стартует агент. В браузере доступен локальный демонстрационный ответ, **не HTTP-вызов модели**. Выбор модели сохраняется. В Tauri команды `run_agent_prompt` выполняются в `spawn_blocking`, без OpenCode CLI.

## Интерфейс

- Новый профиль: `fem-cerulean`, ASCII, truecolor. Сохранённые конфигурации v4/v5 не сбрасываются при отсутствии маркера миграции. Вкладки настроек: вид, эффекты, движение.
- Новая сессия — кнопка или Ctrl+N, фокус ввода — Ctrl+K, перенос строки — Shift+Enter, закрытие панелей — Esc. В браузере сочетания может перехватывать ОС. На телефоне сессии и Studio открываются кнопкой меню слева. На широком экране после отправки чат слева, глаз справа. Кнопка разворота временно скрывает чат.
- История в `localStorage` (`uncanny-eye:agent-workspace-v1`) не зашифрована. Не вставляйте ключи в чат или файлы. Вложения передаются с текущим запросом, в истории остаются имена. Удержание направления по команде имеет приоритет над чтением, чтение — над курсором. Тост можно закрыть. Голос зависит от Web Speech API и разрешений WebView.
- Оверлей 380×380 логических пикселей, 96 базовых колонок до поправок плотности, DPR 2–3. В ASCII фон заполняет оптическую поверхность, а не кожу вокруг глаза. Обводка чёрная, без размытия. Координаты Win32 обновляются при движении мыши и изменении геометрии окна. Стартовая позиция справа внизу; в пределах одного запуска повторное сворачивание не должно сбрасывать перемещение. Клики насквозь переключаются в трее.
- Обмен конфигурациями через BroadcastChannel и storage; команды eye-daemon — SSE `http://127.0.0.1:47822/events`. Лимиты отрисовки — до 80 FPS в активности и до 30 FPS после 1,2 с простоя, не гарантия фактической частоты.

## OmniRoute / Local OpenRouter

На новой установке выбран `local-router`. В окружении **процесса оболочки**, не в `VITE_*`, задайте `UNCANNY_LOCAL_API_KEY` через менеджер секретов. Для совместимости поддерживается `LOCAL_OPENROUTER_API_KEY`; общий облачный `OPENROUTER_API_KEY` автоматически на локальный адрес не отправляется. Не коммитьте `.env`, не помещайте ключ в URL. После изменения окружения перезапустите приложение, включая процесс в трее.

- `UNCANNY_LOCAL_URL`: `http://localhost:20128/v1` или полный адрес `/v1/chat/completions`. Для нелокального сервера используйте только доверенный HTTPS.
- `UNCANNY_LOCAL_MODEL`: `auto/best-fast`. Проверьте наличие **именно этого** маршрута/комбо через `/v1/models` или панель управления вашего экземпляра OmniRoute. При необходимости укажите доступный ID. Локальный маршрутизатор может передавать запросы внешним провайдерам.
- Запрос POST: `model`, `messages`, `temperature`, `max_tokens`, `stream:false`. Системный промпт из `AGENT_SYSTEM_PROMPT.md`, до 16 последних сообщений активной сессии (только user/assistant, до 3000 символов каждого), затем текущий запрос. Не принимаются системные сообщения из локальной истории. Используется `choices[0].message.content`, а не внутренние рассуждения модели.
- Требуется системный curl. Заголовки и JSON передаются через стандартный ввод, без временного файла или ключа в аргументах. Таймаут подключения 5 с, общий 90 с. Нет автоматических редиректов; при ошибке вместо тела ответа или stderr показывается безопасная причина и пометка встроенного ответа.
- Остальные провайдеры: `builtin` без сети, `ollama` (`UNCANNY_OLLAMA_URL`, `UNCANNY_OLLAMA_MODEL`), `gemini` (`GEMINI_API_KEY` / `GOOGLE_API_KEY` / `GOOGLE_AI_STUDIO_API_KEY`, `UNCANNY_GEMINI_MODEL`), `openai` (`OPENAI_API_KEY`, `UNCANNY_OPENAI_URL` / `OPENAI_BASE_URL`, `UNCANNY_OPENAI_MODEL`). История в сетевом запросе этой версии реализована для OmniRoute.

## Проверка из 08-ultimate-v8

```sh
npm ci
(cd unified-rust && cargo test --workspace)
# Для обновления WASM после правок ядра: rustup target add wasm32-unknown-unknown && npm run wasm:build
npm run wasm:verify
node --test tests/eye.test.mjs
npm run typecheck
npm run build
cargo test --locked --manifest-path agent-shell/src-tauri/Cargo.toml
cargo run --locked --manifest-path agent-shell/src-tauri/Cargo.toml
```

Для shell требуются системные зависимости Tauri 2. Тесты TCP на loopback проверяют curl без настоящего ключа или платных вызовов. Они **не** проверяют доступность внешнего сервера.

Ручная приёмка Windows: проверьте реальный выбор модели и два последовательных сообщения с тестовым словом, затем отсутствие слова в новой сессии. Остановите маршрутизатор и проверьте пометку встроенного ответа. На светлом и тёмном рабочем столе сверните окно, перетащите глаз, восстановите из трея, затем повторите с Alt+Tab и мониторами разного DPI. Убедитесь, что обычная потеря фокуса не вызывает оверлей, а явная команда взгляда не прерывается мышью.


## Оверлей, остановка ответа и безопасность агента

- Перетаскивание оверлея сохраняет позицию в %APPDATA%\uncanny-eye\overlay-position.json (дебаунс 450 мс). При запуске позиция восстанавливается, если центр окна попадает на один из мониторов; иначе оверлей встаёт в правый нижний угол.
- Кнопка «Остановить» в композере отменяет ожидание ответа, сбрасывает статус и возвращает нейтральную эмоцию; поздний ответ игнорируется.
- Системный промпт и навыки `skills/tool-safety`, `skills/coding-workflow`, `skills/debugging`, `skills/context-management` запрещают выдумывать результаты команд/тестов и требуют подтверждать реальные действия; «нет доступа» относится только к управлению глазом.
- Локальные действия на рабочем столе выполняются в Rust по `<tool>{"name":"mkdir|write_file|list_desktop",...}</tool>` или по явной русской команде («создай папку X на рабочем столе», «покажи рабочий стол»); без подтверждённой tool-команды модель не может заявить об успешном создании папки/файла.
- Workspace-инструменты (по умолчанию реальный проект `%USERPROFILE%\Downloads\uncanny-eye` при наличии, иначе `%USERPROFILE%\uncanny-eye-workspace`; переопределяется `UNCANNY_WORKSPACE`): `fs_list`, `fs_read` (offset/limit в символах), `fs_write`, `fs_append`, `fs_delete`, `grep`, `todo_write`, `apply_patch`, `git_action`, `shell_run {command, cwd?, timeout_sec?}` (включён по умолчанию, отключается `UNCANNY_ALLOW_SHELL=0`, таймаут 30 с / `timeout_sec` до 600 / env `UNCANNY_SHELL_TIMEOUT`, deny-list), `shell_start` (фоновый процесс, лог в `.uncanny-artifacts/bg-N.log`), `shell_status`, `shell_logs`, `shell_kill`, `fetch_url` и desktop-инструменты.
- Полный доступ: env `UNCANNY_FULL_ACCESS=1` снимает ограничение workspace — абсолютные пути и `..` разрешены для файловых инструментов и `cwd` shell (по умолчанию выключено; permission gate для `fs_delete`/`shell_run`/`shell_start` остаётся).
- LocalRouter/Qwen4/PolyStrata: нативный OpenAI `tools`-цикл (function calling) до 16 раундов (таймаут 300 с), защита от повторных одинаковых вызовов; если сервер вернул XML-директивы `<tool>` — они тоже исполняются. Остальные провайдеры — prompt-loop с `<tool>` до 12 раундов.
- Локальные профили: `local-router` (OmniRoute `UNCANNY_LOCAL_URL`/`UNCANNY_LOCAL_API_KEY`/`UNCANNY_LOCAL_MODEL`), `local-free` (`auto/best-free`), `local-coding-free` (`auto/coding:free`) и `qwen4-local` (PolyStrata: `UNCANNY_POLYSTRATA_URL` по умолчанию `http://127.0.0.1:8080/v1`, `UNCANNY_POLYSTRATA_MODEL` по умолчанию `qwen4`, ключ опционален). Для Qwen4/PolyStrata в тело запроса добавляются `reasoning_effort` (env `UNCANNY_QWEN_REASONING`, по умолчанию `low`) и `chat_template_kwargs.preserve_thinking=false` — предыдущие блоки размышлений не раздувают контекст 32K. Если сервер отвечает 429 — один retry на `auto/best-free`; если сервер отвергает поле `tools` (400/422) — retry без native tools, работает XML-fallback. На HTTP 500/502/503/504/529 и «Нет соединения» (например, Qwen4 ещё грузит шарды) — пауза 450 мс и один повтор того же запроса.
- ContextManager: каждый ход ограничен 8000 символов, история (до 48 реплик) укладывается в бюджет 100 000 символов, запрос — до 64 000, старые реплики сжимаются в системную сводку; крупный вывод инструмента (>4000 символов) сохраняется в `workspace/.uncanny-artifacts/`, а в контекст и чат идёт сокращённый фрагмент; перед каждым раундом нативного tools-цикла история режется до 150 000 символов (`trim_loop_messages`, старые пары assistant/tool удаляются целиком, системный промпт и последние шаги остаются); в системный промпт подставляются фактический путь workspace и инструкции проекта (`UNCANNY_AGENTS.md`/`AGENTS.md`/`.uncanny-instructions.md`, до 4000 символов); AgentShell передаёт для `qwen4*` последние 48 сообщений по 16 000 символов. Журнал сессий пишется в `workspace/.uncanny-sessions/<id>.jsonl`; при пустой истории сессии AgentShell подтягивает последние 100 записей через Tauri-команду `load_agent_session`.
- P1-инструменты: `apply_patch` (точечная замена old→new, защита от неоднозначности), `git_action` (init/status/diff/log/add/commit, push/reset запрещены), `load_skill` (ленивая загрузка 8 встроенных навыков), `web_search` (DuckDuckGo HTML), `mcp_list`/`mcp_call` (stdio MCP-клиент по `workspace/.uncanny-mcp.json`, обязательный allow_tools). Кнопка Stop вызывает Tauri-команду `cancel_agent_prompt`, которая выставляет атомарный флаг и прерывает цикл между шагами.

## P2: live progress steps
- Rust agent backend emits `agent-progress` events during model rounds, tool calls and cancellation; `run_agent_prompt` installs a per-request progress sink tied to the Tauri `AppHandle`.
- AgentShell subscribes to `agent-progress` and shows up to three latest steps in the `.agent-progress` terminal-style panel above the composer while a request is running.
- После каждого инструмента backend эмитит строку результата (`Готово: <tool> — <превью до 140 символов>` или `Ошибка: ...`) — шаги видны в панели прогресса, а не только запросы к модели.

## P2: отложенные задачи и субагент
- `schedule_task` (`prompt`, `in_minutes` 0..10080, до 7 дней), `list_scheduled`, `cancel_scheduled` — хранение в `workspace/.uncanny-schedules.json`; таймер в `main.rs` каждые 10 с забирает созревшие через `take_due_tasks()` и эмитит `agent-reminder`, UI запускает или ставит в очередь.
- `spawn_task` (`prompt`, `model?`, `tools?`) — субагент с чистым контекстом; при `tools:true` он получает собственный нативный tool-loop (вложенные субагенты запрещены, глубина 1), иначе один вызов без инструментов (по умолчанию `local-free` → `auto/best-free`); разрешены `local-free`, `local-coding-free`, `local-router`, `qwen4-local`, `builtin`; prompt до 6000 символов, ответ до 6000/8000 символов, в прогресс идёт `Субагент (<model>) обрабатывает задачу…`.
- Фоновые shell-процессы: `shell_start`/`shell_status`/`shell_logs`/`shell_kill` — процессы живут в реестре `BG_PROCESSES`, логи пишутся в `workspace/.uncanny-artifacts/bg-N.log`, `shell_status` показывает «работает»/«завершена (код N)», `shell_logs` отдаёт хвост до 20000 символов.

## Аудит инструментов и прогресс
- Каждый вызов `execute_tool_value` пишет строку JSONL в `workspace/.uncanny-audit.jsonl`: время, имя инструмента, аргументы (до 400 символов), ok/error.
- `run` эмитит `agent-progress` («Принял запрос…», раунды, шаги инструментов, «Готово.»/«Остановлено…»), UI показывает последние шаги.

## P1: health-check провайдеров

В меню модели кнопка проверки (Tauri-команда check_agent_provider, GET /models) показывает доступность выбранного маршрута: OmniRoute (uto/best-fast/uto/best-free), Qwen4/PolyStrata (127.0.0.1:8080, env UNCANNY_POLYSTRATA_URL), Ollama (/api/tags), а также наличие ключей Gemini/OpenAI. Ключи и тела ошибок провайдера не возвращаются в UI.


## P1: подтверждение опасных действий (permission gate)

Перед s_delete, shell_run и изменяющими git_action (commit/add/init) Rust-бэкенд отправляет событие gent-permission и ждёт до 90 секунд ответа из диалога AgentShell (gent_permission: Разрешить/Отклонить) через команду 
espond_agent_permission. Без UI-приёмника (тесты, headless) и при UNCANNY_AUTO_APPROVE=1 проверка прозрачна. Каждый вызов инструмента пишется в .uncanny-audit.jsonl. 27 Rust-тестов.


## P2: отложенные задачи (schedule_task)

- Инструменты `schedule_task` (`prompt`, `in_minutes`), `list_scheduled`, `cancel_scheduled` (`id`): хранятся в `workspace/.uncanny-schedules.json`.
- Shell запускает фоновый таймер (каждые 10 с): `agent_backend::take_due_tasks()` забирает созревшие задачи и шлёт Tauri-событие `agent-reminder` `{id, prompt}`.
- AgentShell слушает `agent-reminder`: показывает тост «Напоминание: …» и автоматически запускает prompt через `submit`; если агент занят — ставит в очередь и выполняет после завершения текущего ответа. 31 Rust-тест.

## MCP: подключение браузера и computer-use
- Шаблон: `08-ultimate-v8/mcp.example.json` (playwright, chrome-devtools, cua — все `enabled: false`).
- Скопируйте нужный сервер в `%USERPROFILE%\uncanny-eye-workspace\.uncanny-mcp.json` (или `UNCANNY_WORKSPACE`), поставьте `enabled: true` и оставьте в `allow_tools` только нужные инструменты (`"*"` разрешает все — используйте осознанно).
- Агент увидит серверы через `mcp_list` и вызовет разрешённые инструменты через `mcp_call` (stdio JSON-RPC, initialize → tools/list → tools/call, таймаут 10 с).
- `dsh --profile cua-mcp` требует установленный DeepSeek Harness CLI и consent; для Playwright/Chrome DevTools нужен Node/npx.
