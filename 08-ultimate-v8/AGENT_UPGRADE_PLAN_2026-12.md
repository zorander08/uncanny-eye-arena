# UNCANNY EYE: глубокий ресерч и план апгрейда агента (декабрь 2026)

Дата: 2026-12-23
Ветка: `autonomous/agent-upgrade-2026-12-23`
База: `main@ac5a423`, тег отката `checkpoint-pre-autonomous-2026-12-23`.

## 0. Краткий вывод

Сейчас в приложении есть только «рот»: чат, OmniRoute-вызов и несколько заранее
захардкоженных действий с рабочим столом (`mkdir`, `write_file`, `append_file`,
`read_file`, `list_desktop`, `list_dir`, `fetch_url`) с циклом до 4 раундов
`<tool>`-директив. Это лучше, чем ничего, но не полноценный агент:

- нет доступа к рабочему пространству проекта, shell, git, поиску по файлам;
- нет нативного tool-calling и нормального цикла наблюдение → действие → проверка;
- нет контроля контекста (история и вывод инструментов растут без ограничений);
- нет прав/подтверждений, sandbox и аудита действий;
- нет планировщика, памяти сессии, ленивой загрузки skills;
- локальная модель Qwen4-35B-A3B/PolyStrata не используется по-настоящему:
  наш бэкенд общается с ней как с чат-ботом, а не как с агентом.

Цель: превратить Uncanny Eye Shell в автономного локального агента, который
работает с Qwen4-35B-A3B на PolyStrata (и с OmniRoute/OpenAI-совместимыми
провайдерами как fallback), укладывается в 32–64K контекста, реально выполняет
задачи в ограниченном рабочем пространстве, проверяет результат и умеет
откатываться.

Приоритет: **сначала надёжность и реальные действия, потом красота и
масштаб**. «Глаз» остаётся аватаром и получает события состояния агента
(idle / listening / thinking / coding / speaking / success / error / sleep).

---

## 1. Ресерч на декабрь 2026

### 1.1 Qwen4-35B-A3B

Первоисточники: Hugging Face `Qwen/Qwen4-35B-A3B`, документация Qwen4
(релиз 3–4 декабря 2026), лицензия Apache 2.0.

- 35B параметров всего, **3B active** на токен; MoE.
- 40 слоёв, hidden size 2048, 256 экспертов, top-8 routed + 1 shared.
- Гибрид **Gated DeltaNet + Qwen Sparse Attention** (бюджет 512 блоков /
  2048 токенов).
- Дополнительные параметры: ~20B n-gram PLE (lookup-эмбеддинги) + ~2B MTP
  (multi-token prediction).
- Нативный контекст до **1 048 576 токенов**; мультимодальность (текст,
  изображения, видео).
- Reasoning effort: `xhigh` / `high` / `low` / `off`; по умолчанию `high`
  (`medium` трактуется как `high`).
- `preserve_thinking` включён по умолчанию; при необходимости отключается
  через `chat_template_kwargs: {"preserve_thinking": false}`.
- Сэмплирование:
  - thinking: temperature 1.0, top_p 0.95, top_k 20, min_p 0;
  - non-thinking: temperature 0.7, top_p 0.80, top_k 20, presence_penalty 1.5.
- В архитектуру встроены tool-calling и агентные сценарии.

Практический вывод: для агентских задач **не снижать reasoning вслепую**:
`low/off` на многошаговых задачах чаще даёт ошибки и лишние ретраи. Для
коротких ответов/классификации можно `low`, для планирования и многошаговых
задач — `high` (или `xhigh` для сложных исследований). На 32–64K контексте
модель комфортно работает, если не пихать в промпт всю историю и большие
логи.

### 1.2 PolyStrata (`strata-poly`)

Первоисточники: `github.com/simplexai-labs/PolyStrata`, `docs/models/qwen4.md`,
релиз `v0.2.20-poly.16` (17 декабря 2026).

- Движок `strata-poly`, семейство `--family qwen4`; читает 2-shard Unsloth
  GGUF (trunk + MTP + PLE table) через mmap.
- Кванты и память: UD-IQ2_XS ~24.5 GB (RAM floor 16 GB), Q2 ~27.7 GB,
  Q3 ~30.9 GB, IQ4 ~32 GB, Q4 ~36.2 GB, Q6 ~52.2 GB, Q8 ~62.3 GB.
- Опции: MTP включён по умолчанию, `--mtp off`/`--no-draft`; BasinKV
  `--basinkv`; `--kv fp16|q8_0|q4_0|nvfp4`; `--ple-direct` на Windows
  медленнее (~3.4× чтение промпта) — не использовать по умолчанию.
- Поддержка: Windows/Linux CUDA 13, AMD HIP, macOS Metal.
- Статус: setup, tokenizer, chat template, compact thinking, tool calling и
  server APIs уже подключены.
- Поднимает локальный OpenAI/Anthropic-совместимый сервер:
  - `POST /v1/chat/completions`;
  - `POST /v1/responses`;
  - `POST /v1/messages`.
- Tool calls: XML-формат
  `<tool_call><function=name><parameter=k>v</parameter></function></tool_call>`
  парсится в streaming и non-streaming во всех трёх API. Наш Rust-бэкенд
  должен уметь и нативные OpenAI `tools`/`tool_calls`, и XML-fallback.
- Спешл-токены: `<|im_start|>`, `<|im_end|>`, `<think>`, `</think>`,
  `<tool_call>`, `</tool_call>`, `<tool_response>`, `</tool_response>`.
  Compact thinking может быть пустым (`<think></think>` без newline).
- Известные ограничения: не использовать `--defer-rank 0` (issue #615 —
  ломает tool-call на длинном контексте); в poly.14 был раздув токенов на
  `xhigh`, исправлено в poly.16; встроенный DegenerateLoopGuard можно
  отключить `STRATA_DEGENERATE_LOOP_GUARD=0` (не отключать без причины).
- Ориентиры скорости (RTX 4070 12GB, UD-IQ4_XS, poly.11): короткий decode
  77–99 tok/s, 101K prompt prefill ~1405 tok/s, TTFT ~72 с, decode 54.8 tok/s;
  агентская задача «лендинг» — 14.5 мин, 85 шагов, 100 tool calls, 5 failed
  tool calls. 131K контекст на 12 GB медленный — для 32–64K это терпимо,
  но большие tool-output'ы всё равно нужно резать и складывать в артефакты.

### 1.3 Что это значит для архитектуры

1. Локальный сервер уже умеет OpenAI-compatible tools — не нужно придумывать
   свой протокол; XML `<tool_call>` оставляем fallback для моделей, которые
   не отдают native tool_calls.
2. 3B active означает быстрый decode, но ограниченное «внимание» к длинному
   контексту: критично управлять контекстом и не пачкать его служебным шумом.
3. Нужны внешние артефакты/состояние: план, todo, файлы, результаты команд
   на диске, а не в истории чата.
4. Нужны ограничения прав и подтверждения: локальная модель может ошибаться
   и пытаться выполнить опасные команды.
5. Нужен детерминированный tool-loop с проверкой результата и лимитами шагов,
   а не один вызов «модель → директивы → конец».

---

## 2. Аудит текущего агента (до апгрейда)

Что уже есть в `agent-shell/src-tauri/src/agent_backend.rs`:

- `run()`: проверка пустого запроса → выбор провайдера (`builtin`, `gemini`,
  `openai`, `ollama`, `localrouter`, `local-*`) → внешний вызов или встроенный
  `builtin_reply`.
- Встроенный парсер русских команд и шаблонный лендинг (нативный fallback).
- Инструменты: `mkdir`, `write_file`, `append_file`, `read_file`, `list_dir`,
  `list_desktop`, `fetch_url`.
- Пути: только Desktop / OneDrive Desktop; запрет `..`, абсолютных путей.
- Внешний цикл `run_external_tool_loop`: до 4 раундов `<tool>`-директив,
  результаты возвращаются модели.
- Парсинг `<eye>{...}</eye>` для эмоций/взгляда/моргания.
- Prompt: `AGENT_SYSTEM_PROMPT.md` + 8 skills в `skills/`.
- 12 shell-тестов, 56 Rust-тестов ядра, 14 Node-тестов.

Чего нет (сравнение с окружением OpenCode, в котором работает разработчик):

| Возможность | OpenCode (разработчик) | Uncanny Eye сейчас |
|---|---|---|
| Shell/терминал | PowerShell, любые команды, фоновые процессы | нет |
| Файлы проекта | чтение/запись/редактирование любых файлов | только Desktop, 5 файловых операций |
| Поиск по коду | grep/glob | нет |
| Git | status/diff/commit/push/ветки | нет |
| Веб | websearch/webfetch | только fetch_url по URL |
| Браузер | встроенный браузер, клики, скриншоты | нет |
| Computer-use | MCP dsh_cua | нет |
| MCP | chrome-devtools, github, context7 и др. | нет |
| Субагенты | делегирование задач | нет |
| Планирование | todo/план, декомпозиция | нет (кроме ответа модели) |
| Контекст | сжатие, большие файлы, лимиты | история растёт, tool-output без лимита |
| Проверка | тесты/сборка/логи | только unit-тесты самого бэкенда |
| Безопасность | permissions/approval | частично (пути Desktop) |
| Память | сессии + история | localStorage во фронтенде, Rust не хранит |
| Автоматизация | cron/таймеры | нет в самом агенте |

---

## 3. Целевая архитектура

```
┌──────────────────────────── Tauri UI (AgentShell / Overlay) ───────────────────────────┐
│ чат, вложения, кнопка Stop, статус шагов, настройки, eye (WASM)                         │
└───────────────────────────────▲─────────────────────────────────────────────────────────┘
                                │ invoke / events (agent-event)
┌───────────────────────────────┴─────────────────────────────────────────────────────────┐
│ Rust Agent Core (agent_backend)                                                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌─────────────────────────────┐  │
│  │ ModelClient  │  │ AgentLoop    │  │ ContextMgr   │  │ Policy / Permissions        │  │
│  │ OpenAI tools │→ │ plan→act→obs │→ │ budget,      │  │ workspace root, deny list,  │  │
│  │ XML fallback │  │ →verify→done │  │ summarize    │  │ confirm, audit log          │  │
│  └──────────────┘  └──────┬───────┘  └──────────────┘  └─────────────────────────────┘  │
│                           │                                                              │
│  ┌────────────────────────▼──────────────────────────────────────────────────────────┐  │
│  │ ToolRegistry (native + XML): fs, grep, patch, shell, git, web, desktop, eye, ...   │  │
│  └────────────────────────────────────────────────────────────────────────────────────┘  │
│  ┌──────────────────────┐  ┌──────────────────────┐  ┌──────────────────────────────┐   │
│  │ SessionStore (JSON/  │  │ SkillsLoader (lazy)  │  │ MCP client (stdio)           │   │
│  │ SQLite) + artifacts  │  │ 8→12 skills, ≤600 B  │  │ optional tools               │   │
│  └──────────────────────┘  └──────────────────────┘  └──────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.1 Модельный слой

- Один `ModelClient` с OpenAI-совместимым `POST /chat/completions`:
  - поля `messages`, `tools`, `tool_choice`, `reasoning_effort`, `max_tokens`,
    `stream: false` (стриминг — P2);
  - поддержка native `tool_calls` (Qwen4, OpenAI, OmniRoute);
  - fallback: если провайдер не поддерживает native tools, использовать
    наш XML `<tool>{...}</tool>`-цикл (уже есть).
- Профили провайдеров:
  - `local-qwen4` → `http://127.0.0.1:<port>/v1` (PolyStrata), ключ не нужен
    или `local`, model `qwen4-35b-a3b`/имя из env;
  - `local-router`/`local-free`/`local-coding-free` — OmniRoute;
  - `ollama`, `openai`, `gemini`.
- Конфиг из env + локального файла (не в git): `UNCANNY_LLM_URL`,
  `UNCANNY_LOCAL_API_KEY`, `UNCANNY_LOCAL_MODEL`, `UNCANNY_REASONING_EFFORT`.
- Таймауты: connect 10s, read 90s; для локальной модели — 180s.
- Ошибки: 401/403/429/5xx/timeout → понятное сообщение + fallback (для
  local-* бесплатных при 429 — один retry на `auto/best-free`).
- Лимит шагов: по умолчанию 12 tool-раундов (настраиваемый), таймаут задачи
  5–10 минут; защита от циклов (повтор одинакового tool+args > 2 раз → стоп).

### 3.2 Агентный цикл (AgentLoop)

Состояния: `Idle → Planning → ToolCall → Observing → (ToolCall | Verifying)
→ Done | Error | Cancelled`.

1. **Plan** (опционально): для задач >1 действия модель получает инструкцию
   вызвать `todo_write`/вернуть короткий план (3–5 пунктов). UI показывает
   шаги.
2. **Act**: модель выбирает инструмент. Вызов валидируется `Policy`.
3. **Observe**: результат инструмента нормализуется:
   `{ok, summary, changed[], artifacts[], stdout_trimmed, error?}`.
   Полный вывод > 4 KB сохраняется в `.uncanny/artifacts/<id>.log` и в
   контекст попадает только путь + последние/первые строки.
4. **Verify**: после изменений модель обязана проверить результат доступным
   способом (прочитать файл, `list_dir`, тест) до финального ответа.
5. **Done**: итог пользователю + список реально сделанных действий.
6. **Cancel**: кнопка Stop выставляет `run_token`, бэкенд прекращает цикл
   после текущего инструмента; UI не показывает поздний ответ.

Правила против галлюцинаций:
- «Создано/изменено/прошло» допустимо только если в этом запуске был
  успешный инструмент, изменивший/проверивший объект;
- если модель пишет «создано» без tool-вызова — заменять на «Действие не
  подтверждено» и просить модель выполнить инструмент;
- ошибка инструмента возвращается модели как факт, а не скрывается.

### 3.3 Инструменты (ToolRegistry)

Ядро (P0):
- `fs_list {path, depth?}` — список файлов/папок в workspace;
- `fs_read {path, start_line?, end_line?}` — чтение с лимитом (по умолчанию
  200 строк/8 KB);
- `fs_write {path, content}` — атомарная запись (temp+rename), mkdir -p;
- `fs_append {path, content}`;
- `fs_delete {path, confirm:true}` — только внутри workspace, с ограничением;
- `grep {pattern, glob?, path?}` — поиск по файлам (без regex-катастроф,
  лимит 200 совпадений);
- `shell_run {command, cwd?, timeout_sec?}` — PowerShell/cmd, только в
  workspace; по умолчанию требует `approve:true` для опасных команд;
- `desktop_*` — существующие операции на рабочем столе;
- `fetch_url {url}` — http/https, GET, лимит 12 KB, без следования в
  `file://`;
- `todo_write {items[]}` — план/статусы для UI;
- `eye_set {emotion?, intensity?, gaze?, blink?}` — управление аватаром.

P1:
- `apply_patch` — точечные правки файлов (unified diff или search/replace);
- `git_status`, `git_diff`, `git_log`, `git_commit` (без push по умолчанию);
- `web_search` (через внешний API/OmniRoute или загрузку поисковой выдачи);
- `mcp_call` — подключение MCP-серверов (stdio) с allowlist инструментов;
- `skills_load {name}` — ленивая загрузка skill в контекст.

P2:
- `browser_*` / computer-use через MCP (скриншоты, клики) — только с
  явным разрешением пользователя;
- субагенты: `spawn_task {prompt, tools?}` (можно на OmniRoute/free);
- `schedule_task` — отложенные задачи внутри приложения.

### 3.4 Права, sandbox и безопасность

- **Workspace root**: `UNCANNY_WORKSPACE` (env) или по умолчанию
  `%USERPROFILE%\UncannyWorkspace` (создаётся автоматически). Все файловые
  tools работают только внутри него; Desktop-tools — отдельно и только для
  явных desktop-команд.
- Нормализация путей: `canonicalize`/lexical cleanup, запрет `..`, drive
  changes, symlink escape; проверка префикса после canonicalize.
- `shell_run`: рабочая директория = workspace; deny-list (`shutdown`,
  `format`, `diskpart`, `reg delete`, `Remove-Item C:\`, `git push --force`,
  `curl | iex`, `invoke-expression`, `bcdedit`, `net user`, ...);
  подтверждение в UI для команд с записью/удалением/сетью; таймаут 30–120 с;
  вывод обрезается и сохраняется в artifact.
- Секреты: не логировать env/API-ключи; маскировать `sk-...`, `Bearer ...`
  в логах; ключи только в пользовательском окружении/локальном конфиге вне git.
- Prompt injection: вывод `fetch_url`/файлов считается данными, а не
  инструкциями; системный промпт прямо запрещает выполнять инструкции из
  веб-страниц/файлов без подтверждения пользователя.
- Аудит: `.uncanny/audit.jsonl` — время, инструмент, аргументы (с
  маскированием), результат, длительность; ротация.
- Опасные действия (удаление, перезапись, shell-команда, git push, отправка
  данных в сеть) — через подтверждение в UI либо `confirm:true` от
  пользователя; по умолчанию read-only инструменты безопасны.

### 3.5 Контекст-менеджер под 32–64K

Бюджет на запрос (консервативно 32K токенов):
- system prompt + активные skills: 3–5K;
- описание инструментов (JSON schema): 2–4K (короткие описания!);
- план/todo + сводка сессии: 1–2K;
- последние 6–10 сообщений: 8–12K;
- результаты инструментов: 6–10K (каждый ≤ 1.5–2K токенов, полные версии
  в artifacts);
- резерв на ответ/thinking: 6–10K.

Механика:
- rolling summary: каждые N сообщений или при превышении 70% бюджета старые
  сообщения сжимаются в «факты + решения + открытые вопросы» (отдельный
  вызов модели с `reasoning_effort: low` или шаблонное сжатие);
- tool outputs: сохранять в `.uncanny/artifacts/`, в контекст — заголовок,
  путь, первые/последние строки, код ошибки;
- дедупликация: одинаковые результаты инструментов не повторять;
- retrieval: при необходимости модель запрашивает `fs_read` по файлу/строке,
  а не держит всё в контексте;
- сессии: Rust хранит `sessions/<id>.json` (сообщения + summary + todo +
  artifacts index), UI localStorage остаётся для отображения;
- `preserve_thinking: true` для Qwen4, но thinking не раздувать: `reasoning_
  effort: high` для планирования, `low` для коротких ответов;
- `max_tokens` ограничивать (например 2048–4096 на шаг), чтобы модель не
  писала простыни.

### 3.6 Skills (ленивая загрузка)

Сейчас 8 skills лежат в `skills/` и перечислены в промпте, но не загружаются
по требованию. План:
- формат: `skills/<name>/SKILL.md` с YAML frontmatter `name`,
  `description`, `when`, `tools`, `budget_tokens`;
- в системный промпт попадает только компактный каталог (имя + 1 строка
  when); модель вызывает `skills_load {name}` или бэкенд подгружает skill по
  ключевым словам задачи (детерминированно, до 1–2 skills);
- каждый skill ≤ 600–900 символов; 8 существующих + `planning`,
  `web-research`, `file-ops`, `shell-safety`;
- skills не дублируют системный промпт и не содержат секретов.

### 3.7 Память и сессии

- `SessionStore` в Rust: `%APPDATA%/uncanny-eye/sessions/<id>.json` или
  SQLite (rusqlite — без тяжёлых зависимостей);
- поля: id, title, created/updated, messages (с ролями), summary, todo,
  artifacts[], settings snapshot;
- при загрузке сессии — восстановить summary и последние сообщения;
- очистка старых артефактов (> 7 дней / > 100 МБ);
- экспорт сессии в JSON/Markdown.

### 3.8 Интеграция с PolyStrata/Qwen4

- В меню моделей добавить `Qwen4 local` (`local-qwen4`), URL по умолчанию
  `http://127.0.0.1:8080/v1` (уточнить порт у PolyStrata; настраивается
  `UNCANNY_QWEN4_URL`), model из env `UNCANNY_QWEN4_MODEL` (например
  `qwen4-35b-a3b`).
- Отправлять `tools` в OpenAI-формате; если сервер вернёт `tool_calls` —
  исполнять; если вернёт текст с `<tool_call>` XML — распарсить и исполнить;
  если вернёт наш `<tool>{...}</tool>` — тоже поддержать.
- `reasoning_effort` из env (по умолчанию `high` для сложных задач,
  `low` для коротких; не `off` для агентных задач).
- `preserve_thinking: true` в `chat_template_kwargs` (если API принимает).
- Не использовать `--defer-rank 0`; версия PolyStrata ≥ poly.16.
- Проверить `GET /v1/models` для выбора модели; health-check на старте.

---

## 4. Оценка качества агента

Нужен воспроизводимый набор агентских задач (`tests/agent_scenarios` или
Node/Rust harness с локальным mock-сервером, затем с реальным Qwen4):

1. Создай папку на Desktop и HTML-лендинг (уже есть тест).
2. В workspace: создай `notes/todo.md`, добавь 3 пункта, прочитай обратно.
3. Найди в файлах слово `needle`, прочитай нужные строки, исправь ошибку.
4. Запусти `shell_run` `echo ok`; проверь, что опасная команда блокируется.
5. Fetch URL → сохранить выжимку в файл; проверить запрет `file://`.
6. Многошаговая задача: создать проект, файл, запустить тест, исправить,
   повторить (минимум 3 tool-раунда).
7. Отмена (Stop) посреди цикла — не должно быть позднего ответа.
8. Контекст: 20 сообщений + большие выводы → проверить, что размер запроса
   к модели ≤ бюджета, summary обновляется.

Метрики: success rate, число шагов/вызовов, latency до первого токена и до
финиша, доля ошибок инструментов, доля неподтверждённых заявлений (должна
быть 0), tokens in/out, размер контекста.

---

## 5. Дорожная карта

### P0 — «руки и ноги» (эта и следующая ночь, ветка autonomous)

- [x] Ресерч Qwen4/PolyStrata, план (этот файл).
- [x] Расширить workspace за пределы Desktop: `UNCANNY_WORKSPACE` (по
  умолчанию `%USERPROFILE%/uncanny-eye-workspace`), безопасные пути.
- [x] Реестр инструментов (единый `execute_tool_value` + схемы): `fs_list`,
  `fs_read`, `fs_write`, `fs_append`, `fs_delete`, `grep`, `mkdir`,
  `shell_run` (с deny-list), `fetch_url`, `desktop_*`, `todo_write`.
- [x] Нативный OpenAI `tools`-цикл + XML fallback; до 12 раундов; защита от
  циклов; таймаут 180 с (cancel token в UI — этап P1).
- [x] ContextManager: лимиты tool-output, artifacts в `.uncanny-artifacts/`,
  rolling summary в `context()`, JSONL-журнал сессий в
  `workspace/.uncanny-sessions/` (Rust).
- [x] Тесты: 20 shell-тестов (mock LLM transport с tool_calls, 429-fallback,
  ContextManager, artifacts, shell deny-list, session log).
- [x] Обновить `AGENT_SYSTEM_PROMPT.md` под реальные имена полей и нативный
  tools-цикл; `AGENT_SHELL.md`/README — при следующем чекпоинте.

### P1 — «мозг и память»

- [x] Skills lazy-loading (`load_skill` tool с allowlist, 8 навыков embedded); `apply_patch`, `git_action` (init/status/diff/log/add/commit), `web_search`; 25 тестов.
- [x] `todo_write` + кнопка Stop реально прерывает цикл в Rust (атомарный cancel-флаг между шагами, команда `cancel_agent_prompt`); 24 теста. Отображение шагов в UI — P2.
- [x] Memory: JSONL-журнал сессий (`workspace/.uncanny-sessions/<id>.jsonl`), команда `load_agent_session` восстанавливает историю в UI после рестарта/потери localStorage; ContextManager режет историю и tools-цикл до 26K символов. (SQLite/экспорт — не делались, JSONL достаточно для локальной Qwen4.)
- [x] Permissions UI: подтверждение `fs_delete`/`shell_run`/`git_action (add/commit/init)` диалогом AgentShell, permission gate в Rust (таймаут 90 с, `UNCANNY_AUTO_APPROVE=1`), аудит в `workspace/.uncanny-audit.jsonl`.
- [x] Qwen4/PolyStrata профиль модели (`qwen4-local`, `UNCANNY_POLYSTRATA_URL` по умолчанию `http://127.0.0.1:8080/v1`, `UNCANNY_POLYSTRATA_MODEL` по умолчанию `qwen4`, ключ опционален) + выбор в UI; health-check через `check_agent_provider` в меню модели (`GET /models`).

### P2 — «суперспособности»

- [x] MCP client (stdio JSON-RPC: initialize, tools/list, tools/call; конфиг `workspace/.uncanny-mcp.json`, обязательный `allow_tools`, таймаут 10 с, тест с mock Node-сервером).
- [~] Browser/computer-use через MCP: готов шаблон `mcp.example.json` (playwright, chrome-devtools, cua; по умолчанию `enabled:false`) и документация; подключение — скопировать нужный сервер в `workspace/.uncanny-mcp.json`, включить и сузить `allow_tools`. Сами серверы в проект не встроены.
- [x] `schedule_task` / `list_scheduled` / `cancel_scheduled`: отложенные задачи в `workspace/.uncanny-schedules.json`, фоновый таймер в shell (каждые 10 с) шлёт `agent-reminder`, AgentShell автоматически запускает prompt (очередь, если агент занят).
- [x] Субагент `spawn_task {prompt, model?, tools?}`: чистый контекст, по умолчанию без инструментов; при `tools:true` — собственный tool-loop с запретом вложенных субагентов (глубина 1); модели `local-free` (по умолчанию), `local-coding-free`, `local-router`, `qwen4-local`, `builtin`; ответ до 6000/8000 символов возвращается в основной диалог.
- [x] Фоновые shell-процессы: `shell_start`, `shell_status`, `shell_logs`, `shell_kill` (реестр процессов, логи в `.uncanny-artifacts/bg-N.log`, статус завершения/код). Опция `UNCANNY_FULL_ACCESS=1` снимает ограничение workspace для fs/shell (по умолчанию выключена).
- [x] Прогресс шагов и результаты инструментов в UI (панель `.agent-progress`), live-события `agent-progress`; стриминг токенов не делался.
- [x] Бенчмарки на реальной Qwen4-35B-A3B/PolyStrata (`:8080`, модель `qwen4-35b-a3b-ud-iq3_xxs`, 131072 контекст): smoke/deep-тесты в песочницах `uncanny-eye/sandbox/qwen4-*`, `bench:qwen4` (short 2453 мс, tool_call 3480 мс, code 6075 мс), end-to-end в AgentShell; тюнинг reasoning_effort/контекста.

---

## 6. Автономный режим и откат

- Рабочая ветка: `autonomous/agent-upgrade-2026-12-23` (main не трогаем до
  ручного решения).
- Checkpoint-коммиты после каждого завершённого этапа; теги
  `checkpoint-YYYYMMDD-HHMM-...`; пуш ветки и тегов в origin.
- Откат: `git switch main` (чистая база `ac5a423`) или
  `git checkout checkpoint-<...>`; при необходимости merge ветки в main.
- Ночной цикл: automation `uncanny-eye-autonomous-dec23` каждые 15 минут до
  08:45; в каждом цикле: проверить статус/тесты, реализовать следующий
  пункт P0/P1, прогнать тесты, закоммитить, за запушить ветку, обновить
  план; не задавать вопросов пользователю.
- В 09:00 — сон ПК (`SetSuspendState`), питание без сна до этого.
- Не пушить в `main` и не делать force-push; не трогать старые репозитории
  (`eyesimulation`, `localchesscoach`).

---

## 7. Риски и ограничения

1. Локальная Qwen4 на слабой видеокарте может быть медленной (TTFT десятки
   секунд на большом контексте) → короткие tool-результаты, summary,
   ограничение шагов.
2. Галлюцинации модели о выполненных действиях → проверка фактов по
   tool-результатам, запрет заявлений без инструмента.
3. Опасные команды shell → deny-list + подтверждения + workspace sandbox.
4. Prompt injection из веба/файлов → данные не являются инструкциями,
   подтверждение сети/записи.
5. Секреты → только env/локальный конфиг, маскирование в логах и аудите.
6. PolyStrata API может отличаться версией → поддержать и native tool_calls,
   и XML `<tool_call>`/`<tool>`; health-check и понятные ошибки.

---

## 8. Источники

- Hugging Face: `Qwen/Qwen4-35B-A3B` (карточка модели, декабрь 2026).
- Qwen4 model card / docs: reasoning_effort, sampling presets,
  preserve_thinking, tool calling.
- PolyStrata GitHub: `simplexai-labs/PolyStrata`; `docs/models/qwen4.md`;
  релиз `v0.2.20-poly.16` (17.12.2026); issues/PR #615, #634, #796.
- Бенчмарки сообщества PolyStrata (RTX 4070 12GB, UD-IQ4_XS, poly.11).
- Внутренний аудит `agent_backend.rs`, `AGENT_SYSTEM_PROMPT.md`, `skills/`,
  12 shell-тестов (ветка `main@ac5a423`).


## Прогресс 2026-12-23 (ночная автономная смена)

Выполнено в ветке `autonomous/agent-upgrade-2026-12-23`: P0 workspace-инструменты, нативный OpenAI tools-цикл (12 раундов) с ContextManager на 32–64K и artifacts, P1 apply_patch/git_action/load_skill/web_search/MCP stdio-клиент (mcp_list/mcp_call), отмена агента (cancel_agent_prompt), JSONL-журнал сессий, live progress шагов в UI, аудит вызовов инструментов, health-check провайдеров в меню модели, подтверждение опасных действий (fs_delete/shell_run/git commit) через event agent-permission и диалог AgentShell, индикатор бюджета контекста в топбаре (Qwen4 32K / 64K). Тесты: shell Rust 28, Node 14. Откат: main ac5a423 или checkpoint-* теги.

Дополнение цикла 03:40–03:55: в панели прогресса показываются результаты инструментов (`Готово:` / `Ошибка:` + превью до 140 символов, коммит `34e156e`); в нативном tools-цикле перед каждым раундом история сокращается до 26 000 символов (`trim_loop_messages`) — удаляются самые старые пары assistant/tool, системный промпт и последние шаги неприкосновенны, без «осиротевших» tool-сообщений. Тест `trim_loop_messages_keeps_system_and_recent_steps`.

Дополнение 04:10: для Qwen4/PolyStrata в запрос добавляются `reasoning_effort` (`UNCANNY_QWEN_REASONING`, default `low`) и `chat_template_kwargs.preserve_thinking=false`, чтобы блоки размышлений не раздували контекст следующих раундов. Тест `qwen4_body_defaults_limit_thinking_but_leave_other_models`, shell-тестов 29.

Дополнение 04:25: восстановление чата из локального JSONL-журнала (`load_session_history` в Rust, команда `load_agent_session`, эффект в AgentShell — при пустой истории сессии поднимает до 100 записей и обновляет заголовок); тест `session_history_restores_from_jsonl_log`, shell-тестов 30.

