import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from 'react';
import {
  ACTIVITY_LABELS,
  loadWasmExports,
  resolveVoidBgRGB,
  WasmEyeHandle,
  type ColorModeId,
  type EyeController,
  type EyeTelemetry,
} from '../eye';

export interface EyeCanvasHandle {
  canvas: HTMLCanvasElement | null;
  exportANSI(mode?: ColorModeId): string;
  exportText(): string;
}

interface EyeCanvasProps {
  controller: EyeController;
  powered?: boolean;
  interactive?: boolean;
  onTelemetry?: (t: EyeTelemetry) => void;
  className?: string;
}

const CHAR_CACHE = new Map<number, string>();
function codePointToChar(cp: number): string {
  if (cp < 128) return String.fromCharCode(cp);
  let s = CHAR_CACHE.get(cp);
  if (!s) {
    s = String.fromCodePoint(cp);
    CHAR_CACHE.set(cp, s);
  }
  return s;
}

export const EyeCanvas = forwardRef<EyeCanvasHandle, EyeCanvasProps>(function EyeCanvas(
  { controller, powered = true, interactive = true, onTelemetry, className = '' },
  ref,
) {
  const hostRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const handleRef = useRef<WasmEyeHandle | null>(null);
  const sizeRef = useRef({ w: 960, h: 600 });
  const zoomSmoothRef = useRef(controller.getConfig().zoom);
  const poweredRef = useRef(powered);
  poweredRef.current = powered;
  const telemetryCbRef = useRef(onTelemetry);
  telemetryCbRef.current = onTelemetry;
  const [ready, setReady] = useState(false);

  useImperativeHandle(ref, () => ({
    get canvas() {
      return canvasRef.current;
    },
    exportANSI: (mode) => handleRef.current?.exportANSI(mode ?? controller.getConfig().colorMode) ?? '',
    exportText: () => handleRef.current?.exportText() ?? '',
  }));

  useEffect(() => {
    let cancelled = false;
    let raf = 0;
    const host = hostRef.current!;
    const canvas = canvasRef.current!;
    const ctx = canvas.getContext('2d', { alpha: false })!;

    const rect = host.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      sizeRef.current = { w: rect.width, h: rect.height };
    }

    let autoQuality = 1;
    let lastModeKey = '';
    let accMs = 0;
    let accFrames = 0;
    let lastStatAt = 0;
    let fps = 60;
    let offCanvas: HTMLCanvasElement | null = null;
    let offCtx: CanvasRenderingContext2D | null = null;
    let offImg: ImageData | null = null;

    const ro = new ResizeObserver(([entry]) => {
      sizeRef.current = { w: entry.contentRect.width, h: entry.contentRect.height };
      autoQuality = 1;
      accMs = 0;
      accFrames = 0;
    });
    ro.observe(host);

    loadWasmExports().then((ex) => {
      if (cancelled) return;
      const wasm = new WasmEyeHandle(ex, controller.getConfig().seed);
      handleRef.current = wasm;
      wasm.syncConfig(controller.getEffectiveConfig(), false);

      controller.attachHooks({
        blink: (d, s, dbl) => wasm.blink(d, s, dbl),
        nictitate: (strength, speed, dir) => wasm.nictitate(strength, speed, dir),
        reboot: () => wasm.reboot(),
        triggerTear: () => wasm.triggerTear(),
        flinch: (a, ar) => wasm.flinch(a, ar),
        pulseEmotion: (em, st, dec) => wasm.pulseEmotion(em, st, dec),
        noticeCursor: (y, p) => wasm.noticeCursor(y, p),
        noticeTyping: (len) => wasm.noticeTyping(len),
        lookAt: (y, p, dur, pin) => wasm.lookAt(y, p, dur, pin),
        clearGaze: () => wasm.clearGaze(),
        setPaused: (paused) => wasm.setPaused(paused),
        reseed: (seed) => wasm.reseed(seed),
        exportANSI: (mode) => wasm.exportANSI(mode),
        exportText: () => wasm.exportText(),
      });
      setReady(true);

      let lastRender = performance.now();

      const loop = (now: number) => {
        if (cancelled) return;
        raf = requestAnimationFrame(loop);
        if (!poweredRef.current) {
          lastRender = now;
          return;
        }
        const elapsed = now - lastRender;
        // Frame pacing: 5.4 ms cap (~185 FPS) instead of the old 14.5 ms gate.
        // The old gate skipped frames on 120/144/240 Hz displays and inflated dt in
        // bursts (port of the `180-frames-best-eye` 120/144Hz dt fix).
        if (elapsed < 5.4) return;
        const dt = Math.min(0.1, elapsed / 1000);
        lastRender = now;

        const { w, h } = sizeRef.current;
        if (w < 40 || h < 40) return;

        const tStart = performance.now();
        const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
        const cw = Math.round(w * dpr);
        const ch = Math.round(h * dpr);
        if (canvas.width !== cw || canvas.height !== ch) {
          canvas.width = cw;
          canvas.height = ch;
        }
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

        const cfg = controller.getEffectiveConfig();
        zoomSmoothRef.current += (cfg.zoom - zoomSmoothRef.current) * (1 - Math.exp(-Math.min(0.05, dt) / 0.14));
        wasm.setNearFocus(Math.min(1, Math.max(0, (zoomSmoothRef.current - 1) * 1.4)));
        wasm.syncConfig(cfg, false);

        const isPixel = cfg.renderMode === 'pixel';
        const modeKey = `${cfg.renderMode}:${cfg.pixelMode}`;
        if (modeKey !== lastModeKey) {
          lastModeKey = modeKey;
          autoQuality = 1;
          accMs = 0;
          accFrames = 0;
        }

        const invDensity = 1 / Math.max(0.5, Math.min(2.0, cfg.density));
        let cellW: number;
        let cellH: number;
        if (isPixel && cfg.pixelMode === 'hd') {
          const base = Math.max(2.6, Math.min(4.2, w / 290));
          cellW = base * invDensity * autoQuality;
          cellH = cellW;
        } else if (isPixel) {
          const base = Math.max(3.4, Math.min(5.2, w / 245));
          cellW = base * invDensity * autoQuality;
          cellH = cellW * 1.92;
        } else {
          const base = Math.max(5.0, Math.min(7.6, w / 165));
          cellW = base * invDensity * autoQuality;
          cellH = cellW * 1.66;
        }

        const cols = Math.max(24, Math.min(460, Math.floor(w / cellW)));
        const rows = Math.max(12, Math.min(300, Math.floor(h / cellH)));
        const ox = (w - cols * cellW) * 0.5;
        const oy = (h - rows * cellH) * 0.5;

        wasm.stepAndRender(dt, cols, rows, w, h, cellW, cellH, zoomSmoothRef.current);

        const vbg = resolveVoidBgRGB(cfg);
        ctx.fillStyle = `rgb(${vbg[0]},${vbg[1]},${vbg[2]})`;
        ctx.fillRect(0, 0, w, h);

        const telem = wasm.telemetryView();
        const pixW = telem[10] | 0;
        const pixH = telem[11] | 0;

        if (isPixel && pixW > 0 && pixH > 0) {
          if (!offCanvas) {
            offCanvas = document.createElement('canvas');
            offCtx = offCanvas.getContext('2d');
          }
          if (offCanvas.width !== pixW || offCanvas.height !== pixH) {
            offCanvas.width = pixW;
            offCanvas.height = pixH;
            offImg = offCtx!.createImageData(pixW, pixH);
          }
          const rgba = wasm.rgbaView();
          offImg!.data.set(rgba);
          offCtx!.putImageData(offImg!, 0, 0);

          ctx.imageSmoothingEnabled = cfg.pixelMode === 'hd' ? cfg.pixelAA : cfg.pixelAA;
          ctx.drawImage(offCanvas, ox, oy, cols * cellW, rows * cellH);

          if (cfg.pixelGrid) {
            ctx.save();
            ctx.strokeStyle = 'rgba(0,0,0,0.22)';
            ctx.lineWidth = 0.6;
            ctx.beginPath();
            const tw = cols * cellW;
            const th = rows * cellH;
            for (let c = 0; c <= cols; c++) {
              const x = ox + c * cellW;
              ctx.moveTo(x, oy);
              ctx.lineTo(x, oy + th);
            }
            for (let r = 0; r <= rows; r++) {
              const y = oy + r * cellH;
              ctx.moveTo(ox, y);
              ctx.lineTo(ox + tw, y);
            }
            ctx.stroke();
            ctx.restore();
          }
        } else {
          // ASCII / Symbolic batched render pass (with horizontal RLE background rects)
          const n = cols * rows;
          const chars = wasm.charsView(n);
          const fg = wasm.fgView(n);
          const bg = wasm.bgView(n);
          const hasBg = wasm.hasBgView(n);
          const showBg = cfg.renderMode === 'fullcolor-ascii' || cfg.cellFill !== 'void';

          if (showBg) {
            let lastKey = -1;
            for (let r = 0; r < rows; r++) {
              const y = oy + r * cellH - 0.3;
              const rowOff = r * cols;
              let c = 0;
              while (c < cols) {
                const i = rowOff + c;
                if (!hasBg[i]) {
                  c++;
                  continue;
                }
                const o = i * 3;
                const br = bg[o];
                const bgc = bg[o + 1];
                const bb = bg[o + 2];
                const key = (br << 16) | (bgc << 8) | bb;
                let end = c + 1;
                while (end < cols) {
                  const j = rowOff + end;
                  if (!hasBg[j]) break;
                  const jo = j * 3;
                  if (bg[jo] !== br || bg[jo + 1] !== bgc || bg[jo + 2] !== bb) break;
                  end++;
                }
                if (key !== lastKey) {
                  ctx.fillStyle = `rgb(${br},${bgc},${bb})`;
                  lastKey = key;
                }
                ctx.fillRect(ox + c * cellW - 0.3, y, (end - c) * cellW + 0.6, cellH + 0.6);
                c = end;
              }
            }
          }

          const fontSize = Math.max(6.5, cellH * 0.96);
          ctx.font = `500 ${fontSize.toFixed(1)}px "JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`;
          ctx.textAlign = 'center';
          ctx.textBaseline = 'middle';
          let lastKey = -1;
          for (let r = 0; r < rows; r++) {
            const cy = oy + (r + 0.54) * cellH;
            const rowOff = r * cols;
            for (let c = 0; c < cols; c++) {
              const i = rowOff + c;
              const cp = chars[i];
              if (cp === 32) continue;
              const o = i * 3;
              const fr = fg[o];
              const fgc = fg[o + 1];
              const fb = fg[o + 2];
              const key = (fr << 16) | (fgc << 8) | fb;
              if (key !== lastKey) {
                ctx.fillStyle = `rgb(${fr},${fgc},${fb})`;
                lastKey = key;
              }
              ctx.fillText(codePointToChar(cp), ox + (c + 0.5) * cellW, cy);
            }
          }
        }

        const frameMs = performance.now() - tStart;
        fps += ((dt > 0 ? 1 / dt : 60) - fps) * 0.1;
        accMs += frameMs;
        accFrames++;

        if (accFrames >= 40) {
          const avg = accMs / accFrames;
          if (avg > 26 && autoQuality < 1.75) autoQuality *= 1.1;
          else if (avg < 10 && autoQuality > 1.0) autoQuality = Math.max(1.0, autoQuality / 1.08);
          accMs = 0;
          accFrames = 0;
        }

        if (now - lastStatAt > 140) {
          lastStatAt = now;
          const actIdx = telem[7] | 0;
          const snapshot: EyeTelemetry = {
            fps,
            frameMs,
            cols,
            rows,
            pixW,
            pixH,
            yaw: telem[0],
            pitch: telem[1],
            pupil: telem[2],
            lid: telem[3],
            time: telem[4],
            blinkCount: telem[5] | 0,
            saccadeCount: telem[6] | 0,
            activity: ACTIVITY_LABELS[actIdx] ?? 'наблюдает',
            rageSlit: telem[8],
            heartWeight: telem[9],
          };
          controller.updateTelemetry(snapshot);
          telemetryCbRef.current?.(snapshot);
        }
      };

      raf = requestAnimationFrame(loop);
    });

    return () => {
      cancelled = true;
      cancelAnimationFrame(raf);
      ro.disconnect();
      controller.attachHooks(null);
      handleRef.current?.destroy();
      handleRef.current = null;
    };
  }, [controller]);

  // Global gentle cursor tracking when interactive
  useEffect(() => {
    if (!interactive) return;
    const onMove = (e: PointerEvent) => {
      const rect = hostRef.current?.getBoundingClientRect();
      if (!rect || rect.width < 10) return;
      const nx = ((e.clientX - (rect.left + rect.width * 0.5)) / (rect.width * 0.55));
      const ny = ((e.clientY - (rect.top + rect.height * 0.5)) / (rect.height * 0.55));
      controller.noticeCursor(nx * 0.62, ny * 0.38);
    };
    window.addEventListener('pointermove', onMove, { passive: true });
    return () => window.removeEventListener('pointermove', onMove);
  }, [controller, interactive]);

  return (
    <div
      ref={hostRef}
      className={`relative select-none overflow-hidden bg-[#060709] ${className}`}
      onDoubleClick={() => interactive && controller.poke()}
      onWheel={(e) => {
        if (!interactive) return;
        const cur = controller.getConfig().zoom;
        const next = Math.max(0.55, Math.min(2.1, cur - e.deltaY * 0.00085));
        controller.setConfig({ zoom: next });
      }}
    >
      <canvas ref={canvasRef} className="block h-full w-full cursor-pointer" />
      {!ready && (
        <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-[#060709] font-mono-raw text-[11px] tracking-[0.2em] text-white/40">
          LOADING RUST/WASM CORE…
        </div>
      )}
    </div>
  );
});
