import { Keyboard, X } from 'lucide-react';

export function HelpModal({ onClose }: { onClose: () => void }) {
  const keys: [string, string][] = [
    ['1 / 2 / 3', 'Переключить профиль: Entity / Masculine / Feminine'],
    ['Space', 'Моргнуть'],
    ['P', 'Переключить ASCII ⇄ Pixel RGB'],
    ['/', 'Открыть или скрыть встроенную CLI-консоль'],
    ['H', 'Чистый экран (Zen-режим)'],
    ['Стрелки', 'Направить взгляд'],
    ['Колесо мыши', 'Приближение / отдаление'],
    ['2× клик по глазу', 'Лёгкое касание (реакция)'],
    ['Esc', 'Закрыть окно или выйти из Zen-режима'],
  ];

  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      onClick={onClose}
    >
      <div
        className="modal-in w-full max-w-md overflow-hidden rounded-2xl border border-white/[0.12] bg-[#0b0d12]/96 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
          <div className="flex items-center gap-2">
            <Keyboard className="h-4 w-4 text-[#d8b87c]" />
            <h3 className="text-[14px] font-semibold text-[#f3efe8]">Справка · UNCANNY EYE v4</h3>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Закрыть"
            className="rounded-lg p-1.5 text-white/45 hover:bg-white/[0.06] hover:text-white"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="space-y-4 p-5">
          <div className="space-y-1.5">
            {keys.map(([k, desc]) => (
              <div key={k} className="flex items-center justify-between gap-3 rounded-lg bg-white/[0.025] px-3 py-1.5 text-[11.5px]">
                <span className="text-white/70">{desc}</span>
                <kbd className="font-mono-raw shrink-0 rounded border border-white/15 bg-black/50 px-1.5 py-0.5 text-[10px] text-[#f0d5a0]">
                  {k}
                </kbd>
              </div>
            ))}
          </div>

          <div className="rounded-xl border border-white/[0.07] bg-white/[0.02] p-3 text-[11px] leading-relaxed text-white/55">
            <div className="mb-1 font-medium text-[#ece8e1]">Источники объединённого релиза</div>
            <div>· <span className="text-[#7cb5e2]">Masculine</span> — геометрия и шейдер <span className="font-mono-raw">second-best-eye/</span> (v2)</div>
            <div>· <span className="text-[#c89be8]">Feminine</span> — геометрия и ресницы <span className="font-mono-raw">3d-best-eye/</span> (v3)</div>
            <div>· <span className="text-[#d8b87c]">Dashboard &amp; Skin</span> — стиль и система кожи <span className="font-mono-raw">best-eye/</span> (v1)</div>
            <div>· <span className="text-white/80">Ядро</span> — Rust → WebAssembly (офлайн, один файл <span className="font-mono-raw">dist/index.html</span>)</div>
          </div>
        </div>
      </div>
    </div>
  );
}
