import { AccessibleModal } from './ui';

const SHORTCUTS = [
  ['Space', 'Моргнуть'],
  ['Shift + Space', 'Двойное моргание'],
  ['P', 'Переключить ASCII / Pixel'],
  ['Z', 'Режим Zen (только глаз)'],
  ['I', 'Показать / скрыть инспектор'],
  ['G', 'Показать / скрыть GazePad'],
  ['` / ~', 'Открыть / закрыть консоль'],
  ['1 / 2 / 3', 'Entity / Masculine / Feminine'],
  ['T', 'Вызвать слезу'],
  ['S', 'Испуг (startle)'],
  ['R', 'Перезагрузить анимацию (reboot)'],
  ['Esc', 'Закрыть диалог / выйти из Zen'],
];

export function HelpModal({ onClose }: { onClose: () => void }) {
  return (
    <AccessibleModal
      title="Справка — UNCANNY EYE v4.3"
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

        <div className="space-y-1.5 rounded-xl border border-white/[0.07] bg-white/[0.02] p-3 text-[11px] text-neutral-400">
          <div className="font-semibold text-neutral-200">О частоте кадров («v180» без капа)</div>
          <p>
            В финальной сборке удалено искусственное ограничение <code className="font-mono text-neutral-200">if (elapsed &lt; 14.5)</code>. Браузер рендерит кадры через <code className="font-mono text-neutral-200">requestAnimationFrame</code> с частотой вашего монитора (60/120/144/180/240 Гц). В телеметрии честно разделены частота дисплея (Hz), вычислительный FPS движка и rolling p95 (мс). Быстрый ASCII-путь использует GlyphAtlas и Rust-композитор <code className="font-mono text-neutral-200">composite_ascii()</code>.
          </p>
        </div>

        <div className="space-y-1 text-[11px] text-neutral-500">
          <div className="font-medium text-neutral-300">Происхождение финального слияния</div>
          <p>
            Объединено из <code className="font-mono">2nd-best-eye-v4-3rd-try</code> (Rust-ядро v4.1, 26 радужек, 15 тонов кожи, 16 пресетов, GlyphAtlas), <code className="font-mono">1st-best-eye-v4-3rd-try</code> (каркас продукта, CLI-бенчмарки, PPM-экспорт, 7-вкладочный инспектор) и <code className="font-mono">3rd-best-eye-v4-3rd-try</code> (цикл без капа v180, Zen, клавиатурный GazePad, доступные модалки). Старые движки и legacy исключены.
          </p>
        </div>
      </div>
    </AccessibleModal>
  );
}
