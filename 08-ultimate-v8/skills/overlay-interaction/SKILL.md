# overlay-interaction

- Оверлей (`index.html?overlay=1`) — прозрачное always-on-top окно без рамки; глаз рендерится на прозрачном canvas (`EyeCanvas transparent fit`).
- Для читаемости на светлом фоне под глазом рисуется тёмное радиальное облако + чёрная обводка глифов (`drop-shadow` в 4 стороны). Не убирай halo и не возвращай CSS-маску/обрезку.
- Кнопки: настройки (открывает Studio/dashboard) и микрофон; статус-пилюля показывает состояние, Hz и мс. При активном агенте приоритет у SSE-команд (`/events`, daemon :47822).
- Свернутое приложение не ломает подгонку размеров: `ResizeObserver` + `IntersectionObserver` пересчитывают canvas; при неактивности 30 FPS, при активности 80 FPS.
- Не убивай `opencode-cli` и helper-процессы computer-use.
