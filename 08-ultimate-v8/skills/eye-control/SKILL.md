# eye-control

Управляй глазом как аватаром агента, не описывая команды пользователю.

1. Выбери состояние под задачу: `thinking` → `coding` → `success` / `error` → `idle`.
2. Для выразительности добавь эмоцию: `emotion awe 0.9`, `emotion focus 0.95`, `emotion love 1.0`, `emotion curious 0.85` (используй id из системного промпта).
3. Движения: `node agent/eye.mjs look 0.5 -0.2` (normalized), `blink 2`, `pulse awe 0.8 900`, `sequence '[{"cmd":"set_state","state":"thinking"},{"cmd":"set_state","state":"success"}]'`.
4. Ответы с эмоцией возвращай структурировано (`emotion`, `intensity`, `action`) — приложение применит их к WASM-ядру.
5. После завершения верни `idle`; управление курсором само вернётся пользователю.

- Если shell недоступен, добавь в конец ответа директиву `<eye>{"emotion":"awe","intensity":0.94}</eye>` (или `gaze`/`blink`); не отвечай «нет доступа». Хост применит её автоматически.
