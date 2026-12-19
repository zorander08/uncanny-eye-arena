import { useRef, useState } from 'react';
import type { EyeController } from '../eye';
import { IconClose, IconCrosshair } from './Icons';

/**
 * Keyboard- and pointer-accessible GazePad.
 * Arrow keys steer gaze, Home/0 resets to center, Space triggers blink.
 */
export function GazePad({
  controller,
  onClose,
}: {
  controller: EyeController;
  onClose: () => void;
}) {
  const padRef = useRef<HTMLDivElement>(null);
  const [dot, setDot] = useState({ x: 0, y: 0 });
  const [dragging, setDragging] = useState(false);

  const steer = (nx: number, ny: number, pin = true) => {
    const cx = Math.max(-1, Math.min(1, nx));
    const cy = Math.max(-1, Math.min(1, ny));
    setDot({ x: cx, y: cy });
    controller.setTarget(cx, cy, { duration: 3.5, pin });
  };

  const applyPointer = (clientX: number, clientY: number) => {
    const el = padRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const nx = ((clientX - r.left) / r.width) * 2 - 1;
    const ny = ((clientY - r.top) / r.height) * 2 - 1;
    steer(nx, ny, true);
  };

  const onKeyDown = (e: React.KeyboardEvent) => {
    const step = e.shiftKey ? 0.28 : 0.14;
    if (e.key === 'ArrowLeft') {
      e.preventDefault();
      steer(dot.x - step, dot.y);
    } else if (e.key === 'ArrowRight') {
      e.preventDefault();
      steer(dot.x + step, dot.y);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      steer(dot.x, dot.y - step);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      steer(dot.x, dot.y + step);
    } else if (e.key === 'Home' || e.key === '0') {
      e.preventDefault();
      steer(0, 0, false);
      controller.clearGaze();
    } else if (e.key === ' ') {
      e.preventDefault();
      controller.blink();
    }
  };

  return (
    <div className="w-[184px] rounded-xl border border-white/[0.1] bg-[#0b0d13]/92 p-2.5 text-neutral-200 shadow-2xl backdrop-blur-md">
      <div className="mb-2 flex items-center justify-between">
        <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.12em] text-neutral-400">
          <IconCrosshair className="h-3 w-3" />
          Взгляд
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Скрыть контроллер взгляда"
          className="rounded p-0.5 text-neutral-500 transition hover:bg-white/[0.08] hover:text-neutral-200"
        >
          <IconClose className="h-3 w-3" />
        </button>
      </div>

      <div
        ref={padRef}
        role="application"
        tabIndex={0}
        aria-label="Контроллер направления взгляда. Используйте стрелки для поворота, Home для центра, Пробел для моргания."
        onKeyDown={onKeyDown}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          setDragging(true);
          applyPointer(e.clientX, e.clientY);
        }}
        onPointerMove={(e) => {
          if (dragging) applyPointer(e.clientX, e.clientY);
        }}
        onPointerUp={() => setDragging(false)}
        onDoubleClick={() => {
          setDot({ x: 0, y: 0 });
          controller.clearGaze();
        }}
        className="relative aspect-[16/10] w-full cursor-crosshair overflow-hidden rounded-lg border border-white/[0.08] bg-black/50 outline-none focus-visible:ring-2 focus-visible:ring-neutral-300/60"
      >
        <div className="pointer-events-none absolute inset-x-0 top-1/2 h-px bg-white/[0.06]" />
        <div className="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-white/[0.06]" />
        <div
          className="pointer-events-none absolute h-3.5 w-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border border-white/70 bg-neutral-100/90 shadow"
          style={{
            left: `${(dot.x * 0.5 + 0.5) * 100}%`,
            top: `${(dot.y * 0.5 + 0.5) * 100}%`,
          }}
        />
      </div>

      <div className="mt-2 flex items-center justify-between gap-1 text-[9.5px] font-mono text-neutral-500">
        <span>
          {dot.x >= 0 ? '+' : ''}
          {dot.x.toFixed(2)}, {dot.y >= 0 ? '+' : ''}
          {dot.y.toFixed(2)}
        </span>
        <button
          type="button"
          onClick={() => {
            setDot({ x: 0, y: 0 });
            controller.clearGaze();
          }}
          className="rounded px-1 py-0.5 text-[9.5px] text-neutral-400 transition hover:bg-white/[0.07] hover:text-neutral-200"
        >
          Сброс
        </button>
      </div>
    </div>
  );
}
