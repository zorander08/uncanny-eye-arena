import { AccessibleModal } from './ui';

const SHORTCUTS = [
  ['Space', 'Моргнуть'],
  ['Shift + Space', 'Двойное моргание'],
  ['P', 'Переключить ASCII / Pixel'],
  ['Z', 'Режим Zen (только глаз)'],
  ['I', 'Показать / скрыть инспектор'],
  ['G', 'Показать / скрыть GazePad'],
  ['` / ~', 'Открыть / закрыть консоль'],
  ['1 / 2 / 3', 'Существо / Мужской / Женский'],
  ['T', 'Вызвать слезу'],
  ['S', 'Испуг (startle)'],
  ['R', 'Перезагрузить анимацию (reboot)'],
  ['Esc', 'Закрыть диалог / выйти из Zen'],
];

export function HelpModal({ onClose }: { onClose: () => void }) {
  return (
    <AccessibleModal
      title="Справка — UNCANNY EYE Ultimate"
      subtitle="Единый процедурный глаз на Rust/WASM (0 unsafe в ядре, 0 внешних зависимостей)"
      onClose={onClose}
    >
      <div className="space-y-5 text-[12px] leading-relaxed text-neutral-300">
        <div className="space-y-1.5">
          <h3 className="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-neutral-400">Управление на сцене</h3>
          <p className="text-neutral-400">
            Двигайте курсор для слежения взглядом. Клик по центру зрачка — реакция отдёргивания (poke); клик в сторону — перевод взгляда. Колесо мыши масштабирует сцену (0.6×–2.0×), двойной клик сбрасывает масштаб. GazePad поддерживает управление стрелками, Home (центр) и Пробел (моргание).
          </p>
        </div>

        <div className="space-y-2">
          <h3 className="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-neutral-400">Горячие клавиши</h3>
          <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
            {SHORTCUTS.map(([key, desc]) => (
              <div
                key={key}
                className="flex items-center justify-between gap-2 rounded-lg border border-white/[0.06] bg-white/[0.02] px-2.5 py-1.5"
              >
                <span className="text-[11px] text-neutral-300">{desc}</span>
                <kbd className="rounded border border-white/[0.12] bg-black/50 px-1.5 py-0.5 font-mono text-[10px] text-neutral-200">
                  {key}
                </kbd>
              </div>
            ))}
          </div>
        </div>

        <p>Частота кадров зависит от монитора и сложности сцены. Для ускорения ASCII включите атлас глифов в разделе «Ещё → Рендер». В разделе «Метрики» доступны подробные замеры.</p>
      </div>
    </AccessibleModal>
  );
}
