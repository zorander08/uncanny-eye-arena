# Автономная ночная сессия 2026-12-23: апгрейд агента UNCANNY EYE под Qwen4-35B-A3B / PolyStrata

Ветка: `autonomous/agent-upgrade-2026-12-23` (от `main` = `ac5a423`, main не изменён).
Репозиторий: `zorander08/uncanny-eye-arena`, папка `08-ultimate-v8`.
Стартовый чекпоинт: тег `checkpoint-pre-autonomous-2026-12-23` на `ac5a423`.

## Что сделано (25 коммитов, все с checkpoint-тегами)

### P0 — ядро агента
- **Workspace-инструменты** (`65403d3`): корень `%USERPROFILE%\uncanny-eye-workspace` (или `UNCANNY_WORKSPACE`), `safe_workspace_path` (без `..`/абсолютных путей), `fs_list/fs_read/fs_write/fs_append/fs_delete/grep`, `todo_write` (`.uncanny-todo.json`), `shell_run` (cwd = workspace, таймаут 20 с, deny-list, отключается `UNCANNY_ALLOW_SHELL=0`).
- **Нативный OpenAI tools-цикл** (`4f6a703`): `router_chat_message` с `tools`/`tool_choice:"auto"`, до 12 раундов, loop-guard (одинаковый вызов >2 раз), таймаут 180 с; XML `<tool>` fallback, если сервер не принял tools (400/422). Tool-output >4000 символов сохраняется в `workspace/.uncanny-artifacts/` и в контекст идёт превью 1500 символов.
- **ContextManager** (`4f6a703`, `1de05d7`): история ≤22 000 символов, каждый ход ≤2600, последние 24 хода; выброшенное сжимается в system-сводку; prompt ≤24 000 + пометка обрезки; в tools-цикле `trim_loop_messages` режет сообщения до 26 000 символов, сохраняя system и последние 4 сообщения без orphan tool (`1ebafd2`).
- **Профиль Qwen4 / PolyStrata** (`6c8b4e8`): модель `qwen4-local` → base `UNCANNY_POLYSTRATA_URL` (default `http://127.0.0.1:8080/v1`), ключ `UNCANNY_POLYSTRATA_API_KEY`/`UNCANNY_LOCAL_API_KEY` (default `local`), модель `UNCANNY_POLYSTRATA_MODEL` (default `qwen4-35b-a3b-ud-iq3_xxs`); `reasoning_effort` (env `UNCANNY_QWEN_REASONING`, default `low`) и `chat_template_kwargs: {preserve_thinking: false}` (`cc18136`).
- **Повтор при временных сбоях** (`70e2f68`): 5xx/обрыв соединения → пауза 450 мс и один повтор; 429 → fallback на `auto/best-free`.

### P1 — инструменты и безопасность
- `apply_patch` (точная замена старого фрагмента на новый, `replace_all`), `git_action` (init/status/diff/log/add/commit; push/reset запрещены), `web_search` (DuckDuckGo HTML, очистка тегов), `load_skill` (8 навыков из `skills/`, параметр `skill`), `cancel_agent_prompt` (`6c8b4e8`).
- **Health-check провайдеров** (`d4bd441`): `check_agent_provider(model)` — GET `/models` для OmniRoute/Qwen4/PolyStrata, `/api/tags` для Ollama, наличие ключей Gemini/OpenAI; статус и число моделей в меню модели.
- **Permission gate** (`46dc7f5`): `fs_delete`, `shell_run`, изменяющие `git_action` (add/commit/init) запрашивают подтверждение в UI (Разрешить/Отклонить), таймаут 90 с, отказ пишется в `.uncanny-audit.jsonl`; `UNCANNY_AUTO_APPROVE=1` — авто-разрешение.
- **Аудит** (`b79eee5`): каждый вызов инструмента пишет JSONL в `workspace/.uncanny-audit.jsonl` (ts, tool, args ≤400, ok, error).

### P2 — UI, память, автономность
- **Live progress** (`8ea2ee2`, `b79eee5`, `34e156e`): Rust эмитит Tauri-событие `agent-progress` (`{message}`): раунды, шаги инструментов, результаты `Готово: <tool> — <превью>` / `Ошибка: ...`, отмена/таймаут; AgentShell показывает последние 3 шага в панели `.agent-progress` над композером.
- **Индикатор контекста** (`ff74d04`): оценка токенов = символы истории / 3, бюджет 32 768 для `qwen4*`, 64 000 иначе, предупреждение при ≥70%.
- **Восстановление сессий** (`1a49d4c`): `load_agent_session(session_id)` читает `workspace/.uncanny-sessions/<id>.jsonl`; UI при пустой истории подтягивает сообщения и заголовок.
- **Отложенные задачи** (`37105d1`): `schedule_task` (prompt, in_minutes 0..10080), `list_scheduled`, `cancel_scheduled`; фоновый таймер (10 с) эмитит `agent-reminder`, AgentShell запускает напоминание (или ставит в очередь, если агент занят).
- **Субагент** (`c022e84`): `spawn_task` (prompt, model? из `local-free|local-coding-free|local-router|qwen4-local|builtin`) — один вызов в чистом контексте без рекурсии.
- **MCP-клиент** (`9f14002`): `mcp_list`/`mcp_call` через stdio JSON-RPC; конфиг `workspace/.uncanny-mcp.json` (servers: name/command/args/env/enabled/allow_tools; allow_tools обязателен, `"*"` разрешает все). `mcp.example.json` (`5d0733a`) — выключенный шаблон для playwright/chrome-devtools/cua с узкими allow_tools и инструкцией подключения.
- **Бенчмарк Qwen4** (`82e15da`): `scripts/bench-qwen4.mjs` (`npm run bench:qwen4`) — health-check `/models`, 3 сценария (короткий ответ, нативный tool_call fs_write, код), avg/p50/min/max, tok/s, tool_calls; офлайн печатает `Qwen4/PolyStrata offline ... ECONNREFUSED` и выходит с кодом 2.
- **Тест компактности промпта** (`b585c8f`): `SYSTEM_PROMPT` 5599 символов (~1.8K токенов) ≤6500 и содержит `fs_read`/`load_skill`; навыки 414–1921 символ.
- **Qwen4/PolyStrata:** `qwen4-local` в меню модели, health-check, история сессии.

### Промпт и навыки
- `AGENT_SYSTEM_PROMPT.md` переписан под 32–64K: два способа вызова инструментов (native function calling + `<tool>` XML), до 12 раундов, артефакты, полный список инструментов, директива `<eye>{...}</eye>` (не говорить «нет доступа» к глазу, не выдумывать выполненные действия), 8 навыков через `load_skill`, правило про `schedule_task`/`spawn_task`.
- Навыки в `skills/`: `eye-control`, `cursor-awareness`, `overlay-interaction`, `agent-communication`, `tool-safety` (актуализирован `447b0ec`), `coding-workflow`, `debugging`, `context-management`.

## Проверки
- `cargo test -j 2 --manifest-path agent-shell\src-tauri\Cargo.toml`: **34 passed, 0 failed** (включая тест компактности системного промпта: ≤6500 символов под контекст 32K, ~5.6K символов / ~1.8K токенов; 8 навыков по 400–1900 символов).
- `npm run typecheck`: ок.
- `node --test tests/eye.test.mjs`: **14/14**.
- `npm run build`: `dist/index.html` ≈ 1 135.73 kB (gzip ≈ 446.43 kB).
- Release exe: `uncanny-eye-shell.exe` собран, скопирован в `agent-shell\bin\` и `C:\Users\zorander\Downloads\uncanny-eye\artifacts\agent-shell\`.
- Секреты (ключ OmniRoute) в репозиторий не попали; ключ в User env `UNCANNY_LOCAL_API_KEY`.

## Живые тесты PolyStrata (2026-12-23, после запуска сервера)

- Сервер: `http://127.0.0.1:8080/v1`, модель `qwen4-35b-a3b-ud-iq3_xxs`, `/health`: `loaded: true`, `max_context: 131072`.
- Smoke-тесты (субагент, песочница `C:\Users\zorander\Downloads\uncanny-eye\sandbox\qwen4-api-2026-12-23`): `/health`, `/v1/models`, `/props`, короткий русский чат (3.9 с, usage 45/37/82), `reasoning_effort` none/low/medium/high, `preserve_thinking=false` (prompt 396→146 токенов в multi-turn), нативный tool calling + follow-up `role=tool`, SSE-стриминг (TTFT ~0.53 с, 34 события), ошибки 400/404. Нюанс: сервер не валидирует схему tool (принял `name: "bad name!"`).
- Глубокие тесты (субагент, песочница `C:\Users\zorander\Downloads\uncanny-eye\sandbox\qwen4-deep-2026-12-23`):
  - параллельные 3 `tool_calls` — 3885 мс, JSON аргументов валиден; цепочка из 3 раундов инструментов + финальный ответ — 10767 мс, все `tool_call_id` приняты;
  - длинный контекст без обрезки: 8192 токенов — TTFT 5.06 с, 32768 — 16.10 с, 65536 — 30.70 с (prefill ≈1.6–2.1K tok/s); маркеры во всех запросах найдены;
  - `reasoning_effort`: high ≈432 симв. reasoning / 260 токенов / 3.49 с, low ≈210 / 143 / 1.73 с, off — reasoning скрыт, но ответ длиннее (411–586 токенов) и формат нарушается;
  - устойчивость: 3 параллельных запроса — 200 и верные ответы; пустой/пробельный prompt — 200; `messages: []` и битый JSON — 400; сервер не падал.
- Наш `scripts/bench-qwen4.mjs --runs 1` на живом сервере: short_ru 2453 мс (~26.1 tok/s), tool_call 3480 мс (~33.9 tok/s, 1 tool_call), code_reasoning 6075 мс (~52.7 tok/s).
- End-to-end в AgentShell (qwen4-local): «Покажи восторг» → ответ «Показываю благоговение…», эмоция `Восторг`; «Запиши в workspace файл qwen-e2e-test.txt…» → нативный tool-loop создал и прочитал `C:\Users\zorander\uncanny-eye-workspace\qwen-e2e-test.txt` («привет»), ошибка первого `fs_read` до записи обработана и цикл продолжился. Индикатор контекста в UI показывает 128K.
- Исправлено по итогам: дефолт PolyStrata URL `8000` → `8080`, модель по умолчанию `qwen4-35b-a3b-ud-iq3_xxs`, бюджет Qwen4 в индикаторе контекста `32768` → `131072`, обновлены `bench-qwen4.mjs`, подсказка модели и документация.

## Что не сделано / ограничения
- Локальный OmniRoute (`127.0.0.1:20128`) во время сессии был офлайн; PolyStrata-тесты проведены на живом сервере `:8080` (см. выше).
- Browser/computer-use MCP-серверы не встроены (пункт плана открыт); `fetch_url`/`web_search` работают.
- Визуальная проверка выполнена через PrintWindow (GDI) в 05:51: тёмный split-UI, крупный женский ASCII-глаз, индикатор «контекст ~1%» в топбаре, сессии и OmniRoute-ответы отображаются корректно. CUA screenshot API в окружении недоступен (окно снимается с DPI-виртуализацией, правый край обрезается артефактом захвата, не вёрсткой).
- Streaming-ответов нет (ответ приходит целиком, прогресс — по шагам tool-loop).

## Запуск и проверка вручную
1. Запустить `artifacts\agent-shell\uncanny-eye-shell.exe` (или `repo\08-ultimate-v8\agent-shell\bin\uncanny-eye-shell.exe`).
2. В меню модели выбрать `OmniRoute`, `OmniRoute Free` (`auto/best-free`), `Qwen4 · PolyStrata` (нужен поднятый локальный сервер) или `Uncanny Local`.
3. В настройках/меню модели виден health-check (число моделей или `offline`), в топбаре — индикатор контекста.
4. Для проверки агентных инструментов: «создай в workspace файл notes.txt и прочитай его», «покажи todo», «поставь напоминание через 1 минуту …».

## Откат
- Вся работа — в ветке `autonomous/agent-upgrade-2026-12-23`; `main` остался на `ac5a423`.
- Точка до старта: `git checkout checkpoint-pre-autonomous-2026-12-23`.
- Любой промежуточный этап: `git checkout checkpoint-YYYYMMDD-HHMM` (список: `git tag -l "checkpoint-*"`).
- Вернуться на основную: `git switch main`.

## Дальше (после поднятия локального сервера)
- Бенчмарк Qwen4/PolyStrata: `node scripts/bench-qwen4.mjs` (health-check `/models`, 3 сценария: короткий ответ, нативный tool_call, код; avg/p50/min/max, tok/s, tool_calls) — готовый харнесс `scripts/bench-qwen4.mjs`, офлайн печатает `offline` и выходит с кодом 2.
- Browser/computer-use MCP в allowlist.
- Streaming/таймлайн шагов в UI.


## ???????? ?????????? 2026-12-23: ????? ? OpenCode

- Workspace ?? ????????? ? ???????? ?????? `%USERPROFILE%\Downloads\uncanny-eye` (???? ??????????; ????? `%USERPROFILE%\uncanny-eye-workspace`), override `UNCANNY_WORKSPACE`. ? ????????? ?????? ????????????? ??????????? ???? workspace ? ?????????? ??????? (`UNCANNY_AGENTS.md`, `AGENTS.md`, `.uncanny-instructions.md`, ?? 4000 ????????).
- ContextManager ???????? ??? ????????? 128K Qwen4: ??????? ?? 48 ?????? / 100 000 ????????, ??? ?? 8000 ????????, ?????? ?? 64 000, tool-loop ?? 150 000 ????????; AgentShell ???????? ??? `qwen4*` ????????? 48 ????????? ?? 16 000 ????????.
- ???????? tools-???? ? ?? 16 ??????? ? 300 ?. `shell_run` ????????? `cwd` ? `timeout_sec` (5?600; ?? ????????? 30 ? / `UNCANNY_SHELL_TIMEOUT`).
- ?????? ??????: `UNCANNY_FULL_ACCESS=1` ??????? ??????????? workspace ??? fs-???????????? ? `cwd` shell (?????????? ???? ? `..`); ?? ????????? ????????, permission gate ??? `fs_delete`/`shell_run`/`shell_start` ???????????.
- ??????? ????????: `shell_start {command, cwd?}`, `shell_status {id?}`, `shell_logs {id, limit?}`, `shell_kill {id}`; ???? ? `workspace/.uncanny-artifacts/bg-N.log`, ?????? ??????????/?????????? (??? N)?.
- ???????? `spawn_task {prompt, model?, tools?}`: ??? `tools:true` ???????? ??????????? ???????? tool-loop (????????? ????????? ?????????, ??????? 1).
- E2E ?? ????? PolyStrata `:8080` (Qwen4 128K): ????? ?????? ? `fs_list repo/08-ultimate-v8` + `fs_read AGENT_SYSTEM_PROMPT.md` ? ?????????? ?????? ?????? ? ???? workspace; ????????? ????? ??????. MCP-???? ????????? ?? `.cjs` (? `Downloads\uncanny-eye` ???? `package.json` ? `"type":"module"`).
- ????????: shell-????? **35/35** (???????? ???? ???????? shell: start ? logs ? ?????????? ? kill), Node 14/14, typecheck/build ??, release exe ?????????? ? ???????.
