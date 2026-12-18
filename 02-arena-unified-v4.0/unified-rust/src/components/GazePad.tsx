import { useRef } from 'react';
import type { EyeController } from '../eye';

interface GazePadProps {
  controller: EyeController;
  yaw: number;
  pitch: number;
  isManual: boolean;
}

export function GazePad({ controller, yaw, pitch, isManual }: GazePadProps) {
  const padRef = useRef<HTMLDivElement>(null);
  const draggingRef = useRef(false);

  const aimFromEvent = (clientX: number, clientY: number) => {
    const rect = padRef.current?.getBoundingClientRect();
    if (!rect) return;
    const nx = Math.max(-1, Math.min(1, ((clientX - rect.left) / rect.width) * 2 - 1));
    const ny = Math.max(-1, Math.min(1, ((clientY - rect.top) / rect.height) * 2 - 1));
    if (!isManual) controller.setBehavior('manual');
    controller.setTarget(nx, ny, { pin: true });
  };

  const dotX = Math.max(6, Math.min(94, 50 + (yaw / 0.68) * 44));
  const dotY = Math.max(10, Math.min(90, 50 + (pitch / 0.44) * 42));

  return (
    <div className="space-y-1.5">
      <div
        ref={padRef}
        onPointerDown={(e) => {
          draggingRef.current = true;
          e.currentTarget.setPointerCapture(e.pointerId);
          aimFromEvent(e.clientX, e.clientY);
        }}
        onPointerMove={(e) => {
          if (draggingRef.current) aimFromEvent(e.clientX, e.clientY);
        }}
        onPointerUp={() => {
          draggingRef.current = false;
        }}
        onDoubleClick={() => controller.lookAt(0, 0, { pin: true })}
        className="relative h-28 w-full cursor-crosshair touch-none overflow-hidden rounded-xl border border-white/[0.08] bg-[#07090d]"
      >
        <div className="pointer-events-none absolute inset-x-0 top-1/2 h-px bg-white/[0.06]" />
        <div className="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-white/[0.06]" />
        <div className="pointer-events-none absolute left-1/2 top-1/2 h-16 w-28 -translate-x-1/2 -translate-y-1/2 rounded-full border border-white/[0.06]" />

        <div
          className="pointer-events-none absolute h-3.5 w-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border border-[#141009] bg-[#d8b87c] shadow-[0_0_12px_rgba(216,184,124,0.75)]"
          style={{ left: `${dotX}%`, top: `${dotY}%` }}
        />

        <div className="pointer-events-none absolute bottom-1.5 left-2 font-mono-raw text-[9.5px] text-white/35">
          {yaw.toFixed(2)}, {pitch.toFixed(2)}
        </div>
        <div className="pointer-events-none absolute bottom-1.5 right-2 text-[9.5px] text-white/30">
          {isManual ? '2× клик — центр' : 'потяните для цели'}
        </div>
      </div>
    </div>
  );
}
