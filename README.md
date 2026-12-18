# UNCANNY EYE — Arena Supermerge

Три исходника для Arena AI (GPT Astra 6.3), чтобы собрать **лучшую возможную версию** процедурного глаза UNCANNY EYE и улучшить её по оптимизации, анимации, визуалу, UX и всем остальным параметрам.

> **Задача для модели:** [`TASK_FOR_ASTRA.md`](TASK_FOR_ASTRA.md)  
> **Короткий промпт:** [`PROMPT_FOR_ARENA.md`](PROMPT_FOR_ARENA.md)

## Проекты в репозитории

| Папка | Приоритет | Что это |
|---|---|---|
| `01-final-v4.2/` | **Основной №1** | Финал v4.2.0-final (`2nd-best-eye-v4-3st-try`, «4 hydrogen»). Самый чистый инженерно: модульное zero-dependency Rust-ядро, React/TS UI, 16 пресетов, `GlyphAtlas` + `composite_ascii()`, diff-ANSI, UTF-8-safe буферы, 23 Rust-теста и 5 Node-тестов, скрипты сборки/проверки/бенчмарков. Оценка: **81/100**. |
| `02-arena-unified-v4.0/` | **Основной №2** | Arena unified v4.0 — сборка другого агента. Богаче по возможностям: 15 эмоций, 8 форм зрачка, 27 радужек, физика и рендер третьего века, подробный `AUDIT.md` по 11 реализациям. Оценка: **79/100**. |
| `03-frankenstein-v4.3/` | **Вторичный ориентир** | Наша сборка «Франкенштейн» v4.3.0 на базе финала v4.2 с переносом фич arena: 15 эмоций, 8 форм зрачка, 27 радужек, `microTremor`/`microRestless`; третье веко/мембрана полностью удалены. 25 Rust-тестов + 5 Node-тестов. Использовать как референс/кандидата, но **не считать непогрешимым** — два исходника выше в приоритете. |

## Что уже проверено

- В `01-final-v4.2/` и `03-frankenstein-v4.3/` проходят `cargo test --workspace` и `node --test tests/eye.test.mjs`.
- В `03-frankenstein-v4.3/` собирались WASM и `dist/index.html`, проверялись `verify-wasm.mjs` и бенчмарки.
- Исходники очищены от `node_modules`, `dist`, `target`, временных файлов и старых патчей.

## Важные ограничения

- **Третье веко / мембрана / `nictitate` не нужны.** Пользователь потребовал полностью их убрать; не возвращать ни в каком виде.
- В репозитории только проекты глаза UNCANNY EYE. Не добавлять посторонние проекты (ChessCoach и т.п.) и старые доисторические версии.
- Не ломать без причины 15 эмоций, 8 форм зрачка, 27 радужек, 15 тонов кожи, 6 организмов, 16 пресетов, CLI и WASM/API.
- Итог должен быть рабочим и проверяемым: сборка, тесты, бенчмарки, визуальные сравнения.

## Быстрый запуск исходников

```powershell
# Финал v4.2
cd 01-final-v4.2
npm ci
node scripts/build-wasm.mjs
node scripts/verify-wasm.mjs
npm run dev

# Rust-тесты (в любой из папок 01 / 03)
cd unified-rust
cargo test --workspace
```

```powershell
# Франкенштейн v4.3
cd 03-frankenstein-v4.3
npm ci
node scripts/build-wasm.mjs
node scripts/verify-wasm.mjs
npm run typecheck
npm run build
node --test tests/eye.test.mjs
```
