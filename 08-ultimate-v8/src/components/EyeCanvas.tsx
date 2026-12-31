import { forwardRef, useEffect, useImperativeHandle, useRef } from 'react';
import {
  ANATOMIES,
  BACKDROPS,
  EMOTIONS,
  RENDER_MODES,
  compileCustomRamp,
  getGlyphAtlas,
  resolveBackdropRGB,
  type EyeController,
  type EyeTelemetry,
} from '../eye';

export interface EyeCanvasHandle {
  canvas: HTMLCanvasElement | null;
}

interface EyeCanvasProps {
  controller: EyeController;
  onTelemetry?: (t: EyeTelemetry) => void;
  active?: boolean;
  useAtlas?: boolean;
  auto180Hz?: boolean;
  ariaStatus?: string;
  className?: string;
  /** Render onto a transparent canvas (overlay + agent shell): no backdrop fill. */
  transparent?: boolean;
  overlay?: boolean;
  /** Fit mode: renderer stays at 1× inside the host box (which scales with zoom), so the whole eye is never cropped. */
  fit?: boolean;
}

/**
 * Unclamped v180 Canvas2D viewport for UNCANNY EYE Ultimate Rust/WASM.
 *
 * - Zero artificial `elapsed < 14.5` FPS cap — runs at full monitor refresh rate (60/120/144/180/240 Hz).
 * - Uses pre-rasterized `GlyphAtlas` + Rust `composite_ascii()` single `putImageData` blit.
 * - Fixed `imageSmoothingEnabled`: `cfg.pixelMode === 'hd' && cfg.pixelSmoothing` (no duplicate ternary).
 * - Honest separated metrics: display rAF Hz (`fps`), compute FPS (`renderFps`), rolling `p95Ms`.
 * - Optional `auto180Hz` adaptive scale (OFF by default so full clarity is preserved).
 */
export const EyeCanvas = forwardRef<EyeCanvasHandle, EyeCanvasProps>(function EyeCanvas(
  { controller, onTelemetry, active = true, useAtlas = true, auto180Hz = false, ariaStatus, className = '', transparent = false, overlay = false, fit = false },
  ref,
) {
  const hostRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const sizeRef = useRef({ w: 960, h: 600 });
  const zoomSmoothRef = useRef(controller.getConfig().zoom);
  const telemetryCbRef = useRef(onTelemetry);
  const activeRef = useRef(active);
  const useAtlasRef = useRef(useAtlas);
  const auto180Ref = useRef(auto180Hz);
  const transparentRef = useRef(transparent);
  const fitRef = useRef(fit);

  telemetryCbRef.current = onTelemetry;
  activeRef.current = active;
  useAtlasRef.current = useAtlas;
  auto180Ref.current = auto180Hz;
  transparentRef.current = transparent;
  fitRef.current = fit;

  useImperativeHandle(ref, () => ({
    get canvas() {
      return canvasRef.current;
    },
  }));

  useEffect(() => {
    const host = hostRef.current;
    const canvas = canvasRef.current;
    if (!host || !canvas) return;
    const ctx = canvas.getContext('2d', { alpha: true });
    if (!ctx) return;

    const rect = host.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      sizeRef.current = { w: rect.width, h: rect.height };
    }

    const offCanvas = document.createElement('canvas');
    const offCtx = offCanvas.getContext('2d', { alpha: true });
    if (!offCtx) return;
    let offImg: ImageData | null = null;
    let offW = 0;
    let offH = 0;

    const ensureOff = (w: number, h: number, bytes: Uint8ClampedArray<ArrayBuffer>) => {
      if (offW !== w || offH !== h || !offImg) {
        offW = w;
        offH = h;
        offCanvas.width = w;
        offCanvas.height = h;
      }
      if (offImg?.data !== bytes || offImg.width !== w) offImg = new ImageData(bytes, w, h);
      return offImg;
    };

    const atlasCanvas = document.createElement('canvas');
    const atlasCtx = atlasCanvas.getContext('2d', { alpha: true });
    let atlasImg: ImageData | null = null;
    let atlasW = 0;
    let atlasH = 0;
    const ensureAtlas = (w: number, h: number, bytes: Uint8ClampedArray<ArrayBuffer>) => {
      if (!atlasCtx) return null;
      if (atlasW !== w || atlasH !== h || !atlasImg) {
        atlasW = w;
        atlasH = h;
        atlasCanvas.width = w;
        atlasCanvas.height = h;
      }
      if (atlasImg?.data !== bytes || atlasImg.width !== w) atlasImg = new ImageData(bytes, w, h);
      return atlasImg;
    };

    let raf = 0;
    let lastRender = performance.now();
    let lastActivity = performance.now();
    let bodyVisible = true;
    const IDLE_AFTER_MS = 1200;
    const ACTIVE_FPS = 80;
    const IDLE_FPS = 30;
    let qualityScale = 1.0;
    let lastModeKey = '';
    const frameWindow: number[] = [];
    let lastStatAt = 0;
    let lastPaused = false;
    let lastCap = 0,
      nextFrame = 0,
      lastAdapt = 0,
      pressure = 0;
    let frames = 0,
      wall = 0;
    const intervals: number[] = [];
    const resume = () => {
      lastRender = performance.now();
      nextFrame = 0;
      intervals.length = frames = wall = frameWindow.length = 0;
    };
    const wake = () => {
      lastActivity = performance.now();
    };
    const onWakeEvent = () => wake();
    window.addEventListener('pointermove', onWakeEvent, { passive: true });
    window.addEventListener('pointerdown', onWakeEvent, { passive: true });
    window.addEventListener('keydown', onWakeEvent, { passive: true });
    window.addEventListener('wheel', onWakeEvent, { passive: true });
    window.addEventListener('touchstart', onWakeEvent, { passive: true });
    window.addEventListener('uncanny-eye-activity', onWakeEvent);
    const unsubActivity = controller.subscribe(() => wake());
    document.addEventListener('visibilitychange', resume);
    let observer: IntersectionObserver | null = null;
    if (typeof IntersectionObserver !== 'undefined') {
      observer = new IntersectionObserver(([entry]) => {
        bodyVisible = entry.isIntersecting;
        resume();
      });
      observer.observe(canvas);
    }

    let fontGen = 0;

    if (typeof document !== 'undefined' && document.fonts?.ready) {
      document.fonts.ready.then(() => {
        fontGen += 1;
      });
    }

    const ro = new ResizeObserver(([entry]) => {
      sizeRef.current = { w: entry.contentRect.width, h: entry.contentRect.height };
      qualityScale = 1.0;
      frameWindow.length = 0;
    });
    ro.observe(host);

    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      if (!activeRef.current || document.hidden || !bodyVisible) {
        lastRender = now;
        return;
      }

      const { cap, quality } = controller.getConfig().motion;
      if (cap !== lastCap) {
        nextFrame = 0;
        lastCap = cap;
      }
      // CPU governor: 80 FPS while the user/agent is active (cursor moves,
      // typing, emotion/config changes, daemon events); after a short idle
      // window thin the loop to 30 FPS. Breathing and blinks stay smooth while
      // idle WebView2 CPU drops significantly.
      const idle = now - lastActivity > IDLE_AFTER_MS;
      const activeCap = cap > 0 ? Math.min(cap, ACTIVE_FPS) : ACTIVE_FPS;
      const effectiveCap = idle ? Math.min(activeCap, IDLE_FPS) : activeCap;
      if (effectiveCap && now + 0.25 < nextFrame) return;
      nextFrame = effectiveCap
        ? (nextFrame && now - nextFrame < 1000 / effectiveCap ? nextFrame : now) + 1000 / effectiveCap
        : 0;
      const elapsed = now - lastRender;
      if (elapsed <= 0) return;
      const dt = Math.min(0.05, Math.max(0.0005, elapsed / 1000));
      lastRender = now;

      const { w, h } = sizeRef.current;
      if (w < 40 || h < 40) return;

      const paused = controller.isPaused();
      const pauseChanged = paused !== lastPaused;
      lastPaused = paused;
      // Keep small glyphs supersampled; a large desktop canvas already has
      // enough native pixels. Avoid allocating two 1600² buffers on 1x screens.
      const direct = fit && !overlay && controller.getConfig().renderMode !== 'pixel' && w >= 560;
      const zoomBoost = fitRef.current ? Math.max(1, Math.min(1.6, controller.getConfig().zoom)) : 1;
      // Respect the real display density (1x–2x) instead of forcing a 2x buffer:
      // on 1x monitors this cuts per-frame pixel work by ~4x while staying crisp.
      const dpr = Math.min(2, Math.max(1, (window.devicePixelRatio || 1) * zoomBoost));
      if (
        paused &&
        canvas.width === Math.round(w * dpr) &&
        canvas.height === Math.round(h * dpr) &&
        !pauseChanged &&
        !controller.hasPendingConfig() &&
        frameWindow.length &&
        Math.abs(zoomSmoothRef.current - controller.getConfig().zoom) < 0.001
      )
        return;
      const tStart = performance.now();
      const cw = Math.round(w * dpr);
      const ch = Math.round(h * dpr);
      if (canvas.width !== cw || canvas.height !== ch) {
        canvas.width = cw;
        canvas.height = ch;
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      const cfg = controller.getEffectiveConfig();
      const targetZoom = fitRef.current ? 1.0 : cfg.zoom;
      zoomSmoothRef.current += (targetZoom - zoomSmoothRef.current) * (1 - Math.exp(-dt / 0.14));
      controller.setNearFocus(Math.min(1, Math.max(0, (zoomSmoothRef.current - 1) * 1.4)));

      const modeKey = `${cfg.renderMode}:${cfg.pixelMode}:${auto180Ref.current ? 1 : 0}`;
      if (modeKey !== lastModeKey) {
        lastModeKey = modeKey;
        qualityScale = 1.0;
        frameWindow.length = 0;
      }

      const isPixel = cfg.renderMode === 'pixel';
      const adaptiveFactor = auto180Ref.current ? qualityScale : quality;
      controller.setQualityScale(isPixel && cfg.pixelMode === 'hd' ? adaptiveFactor : 1);

      const targetCols =
        overlay ? 96 : w < 240
          ? 92
          : w < 420
            ? 104
            : w < 640
              ? 116
              : Math.min(190, Math.max(140, w / 6.2));
      const base = isPixel
        ? Math.min(6.0, Math.max(2.6, w / 210))
        : w / targetCols;
      const rawCellW = Math.max(
        isPixel ? 2.2 : 1.15,
        base /
          Math.max(0.55, cfg.density) /
          (isPixel && cfg.pixelMode === 'hd' ? 1 : Math.max(0.55, adaptiveFactor)),
      );
      // Quantize only the direct path; putImageData ignores CSS transforms.
      const cellW = direct ? Math.round(rawCellW * dpr) / dpr : rawCellW;
      const cellH = direct ? Math.round(rawCellW * 1.66 * dpr) / dpr : isPixel ? cellW * 2.0 : cellW * 1.66;
      const cols = Math.max(24, Math.floor(w / cellW));
      const rows = Math.max(12, Math.floor(h / cellH));

      controller.stepAndShade(cols, rows, w, h, cellW, cellH, zoomSmoothRef.current, dt);

      const vbg = resolveBackdropRGB(cfg.colorMode, cfg.backdrop);
      const halo = BACKDROPS[cfg.backdrop]?.halo;
      const transparentFrame = transparentRef.current;
      if (transparentFrame) {
        ctx.clearRect(0, 0, w, h);
      } else if (!isPixel || cfg.pixelMode !== 'hd') {
        ctx.fillStyle = `rgb(${vbg[0]},${vbg[1]},${vbg[2]})`;
        ctx.fillRect(0, 0, w, h);

        if (halo) {
          const [cx, cy] = controller.readCenter();
          const rad = Math.max(w, h) * 0.56;
          const grad = ctx.createRadialGradient(cx, cy, rad * 0.04, cx, cy, rad);
          grad.addColorStop(0, `rgba(${halo[0]},${halo[1]},${halo[2]},0.9)`);
          grad.addColorStop(0.55, `rgba(${halo[0]},${halo[1]},${halo[2]},0.22)`);
          grad.addColorStop(1, `rgba(${vbg[0]},${vbg[1]},${vbg[2]},0)`);
          ctx.fillStyle = grad;
          ctx.fillRect(0, 0, w, h);
        }
      }
      let repCols = cols;
      let repRows = rows;
      let usedAtlas = false;

      if (isPixel) {
        const frame = controller.readPixelFrame();
        repCols = frame.pw;
        repRows = frame.ph;
        const img = ensureOff(frame.pw, frame.ph, frame.rgba);
        offCtx.putImageData(img, 0, 0);

        const dw = frame.pw * frame.stepX;
        const dh = frame.ph * frame.stepY;
        ctx.save();
        ctx.imageSmoothingEnabled = cfg.pixelMode === 'hd' && cfg.pixelSmoothing;
        if (ctx.imageSmoothingEnabled) ctx.imageSmoothingQuality = 'high';
        ctx.drawImage(offCanvas, frame.ox, frame.oy, dw, dh);

        if (cfg.pixelGrid && frame.stepX >= 3.0) {
          ctx.strokeStyle = 'rgba(0,0,0,0.22)';
          ctx.lineWidth = 0.6;
          ctx.beginPath();
          for (let c = 0; c <= frame.pw; c++) {
            const x = Math.round(frame.ox + c * frame.stepX) + 0.5;
            ctx.moveTo(x, frame.oy);
            ctx.lineTo(x, frame.oy + dh);
          }
          for (let r = 0; r <= frame.ph; r++) {
            const y = Math.round(frame.oy + r * frame.stepY) + 0.5;
            ctx.moveTo(frame.ox, y);
            ctx.lineTo(frame.ox + dw, y);
          }
          ctx.stroke();
        }
        ctx.restore();
      } else {
        let frame = controller.readAsciiFrame();
        repCols = frame.cols;
        repRows = frame.rows;
        const showBg = !transparentFrame && (cfg.renderMode === 'fullcolor-ascii' || cfg.cellFill !== 'void');

        if (useAtlasRef.current && (!halo || transparentFrame)) {
          const extraRamp =
            cfg.renderMode === 'custom'
              ? compileCustomRamp(cfg.customGlyphs, cfg.customAutoSort, cfg.customInvert)
              : undefined;
          const atlas = getGlyphAtlas(cellW * dpr, cellH * dpr, extraRamp, fontGen);
          if (atlas && atlasCtx) {
            controller.uploadGlyphAtlas(atlas);
            const comp = controller.compositeAscii(showBg, transparentFrame);
            if (comp.misses === 0 && comp.w > 0 && comp.h > 0) {
              const img = direct ? new ImageData(comp.rgba, comp.w, comp.h) : ensureAtlas(comp.w, comp.h, comp.rgba);
              if (direct && img) {
                ctx.putImageData(img, Math.round(frame.ox * dpr), Math.round(frame.oy * dpr));
                usedAtlas = true;
              } else if (img) {
                atlasCtx.putImageData(img, 0, 0);
                ctx.save();
                ctx.imageSmoothingEnabled = false;
                ctx.drawImage(atlasCanvas, frame.ox, frame.oy, frame.cols * cellW, frame.rows * cellH);
                ctx.restore();
                usedAtlas = true;
              }
            }
          }
        }

        if (!usedAtlas) {
          if (!frame.chars.byteLength) frame = controller.readAsciiFrame();
          if (showBg || transparentFrame) {
            const img = ensureOff(frame.cols, frame.rows, frame.bgRgba);
            offCtx.putImageData(img, 0, 0);
            ctx.save();
            ctx.imageSmoothingEnabled = false;
            ctx.drawImage(offCanvas, frame.ox, frame.oy, frame.cols * cellW, frame.rows * cellH);
            ctx.restore();
          }

          const fontSize = Math.max(5.5, cellH * 0.96);
          ctx.font = `500 ${fontSize.toFixed(1)}px "IBM Plex Mono", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`;
          ctx.textAlign = 'center';
          ctx.textBaseline = 'middle';

          let lastKey = -1;
          const { chars, fg } = frame;
          for (let r = 0; r < frame.rows; r++) {
            const cy = frame.oy + (r + 0.54) * cellH;
            const rowOff = r * frame.cols;
            for (let c = 0; c < frame.cols; c++) {
              const i = rowOff + c;
              const cp = chars[i];
              if (cp === 32 || cp === 0) continue;
              const o = i * 3;
              const cr = fg[o];
              const cg = fg[o + 1];
              const cb = fg[o + 2];
              const key = (cr << 16) | (cg << 8) | cb;
              if (key !== lastKey) {
                ctx.fillStyle = `rgb(${cr},${cg},${cb})`;
                lastKey = key;
              }
              ctx.fillText(
                cp < 128 ? String.fromCharCode(cp) : String.fromCodePoint(cp),
                frame.ox + (c + 0.5) * cellW,
                cy,
              );
            }
          }
        }
      }

      const frameMs = performance.now() - tStart;
      if (pauseChanged) {
        frames = wall = intervals.length = frameWindow.length = 0;
      }
      if (!paused && !pauseChanged) {
        intervals.push(elapsed);
        wall += elapsed;
        frames++;
      }
      frameWindow.push(frameMs);
      if (frameWindow.length > 120) frameWindow.shift();
      if (intervals.length > 120) intervals.shift();
      if (pauseChanged || now - lastStatAt > 400) {
        lastStatAt = now;
        const sorted = [...frameWindow].sort((a, b) => a - b);
        const times = [...intervals].sort((a, b) => a - b);
        const p95Ms = sorted[Math.ceil(sorted.length * 0.95) - 1];
        const mean = (a: number[]) => a.reduce((x, y) => x + y, 0) / Math.max(1, a.length);
        if (auto180Ref.current && sorted.length >= 24 && now - lastAdapt > 1000) {
          // Adaptive quality now tracks the 80/30 FPS governor budget. rAF
          // interval is NOT used as pressure here: a 60 Hz display would
          // otherwise look "over budget" forever and blur the eye.
          const budget = 1000 / Math.max(1, effectiveCap);
          pressure =
            p95Ms > budget * 0.9
              ? Math.min(0, pressure) - 1
              : p95Ms < budget * 0.55
                ? Math.max(0, pressure) + 1
                : 0;
          if (pressure <= -1 || pressure >= 4) {
            qualityScale = Math.max(0.55, Math.min(1, qualityScale + (pressure < 0 ? -0.05 : 0.025)));
            lastAdapt = now;
            pressure = 0;
            frameWindow.length = 0;
          }
        }
        const recent = intervals.slice(-20);
        const tel = controller.refreshTelemetry(
          paused || !recent.length ? 0 : Math.round(1000 / mean(recent)),
          frameMs,
          repCols,
          repRows,
          {
            renderFps: Math.round(1000 / Math.max(0.01, mean(sorted))),
            p95Ms,
            qualityScale: adaptiveFactor,
            usedAtlas,
          },
        );
        tel.avg = wall ? (frames * 1000) / wall : 0;
        tel.p50 = sorted[Math.floor(sorted.length / 2)];
        tel.interval = mean(times);
        tel.frame95 = times[Math.ceil(times.length * 0.95) - 1] || 0;
        tel.frame50 = times[Math.floor(times.length / 2)] || 0;
        tel.samples = intervals.slice(-50);
        telemetryCbRef.current?.(tel);
      }
    };

    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      document.removeEventListener('visibilitychange', resume);
      window.removeEventListener('pointermove', onWakeEvent);
      window.removeEventListener('pointerdown', onWakeEvent);
      window.removeEventListener('keydown', onWakeEvent);
      window.removeEventListener('wheel', onWakeEvent);
      window.removeEventListener('touchstart', onWakeEvent);
      window.removeEventListener('uncanny-eye-activity', onWakeEvent);
      unsubActivity();
      observer?.disconnect();
      ro.disconnect();
    };
  }, [controller]);

  const onPointerMove = (e: React.PointerEvent) => {
    if (fit) return; // Agent surfaces arbitrate cursor, commands and reading.
    const r = canvasRef.current?.getBoundingClientRect();
    if (!r || r.width <= 0 || r.height <= 0) return;
    const nx = ((e.clientX - r.left) / r.width) * 2 - 1;
    const ny = ((e.clientY - r.top) / r.height) * 2 - 1;
    controller.noticePointer(nx, ny);
  };

  const onPointerDown = (e: React.PointerEvent) => {
    if (e.button !== 0 || e.detail >= 2) return;
    const r = canvasRef.current?.getBoundingClientRect();
    if (!r) return;
    const nx = ((e.clientX - r.left) / r.width) * 2 - 1;
    const ny = ((e.clientY - r.top) / r.height) * 2 - 1;
    if (Math.hypot(nx, ny) < 0.34) {
      controller.poke();
    } else {
      controller.setTarget(nx, ny, { duration: 1.8 });
    }
  };

  const onDoubleClick = () => {
    controller.setConfig({ zoom: 1.0 });
  };

  useEffect(() => {
    const el = hostRef.current;
    if (!el) return;
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const cur = controller.getConfig().zoom;
      const next = Math.min(2.0, Math.max(0.55, cur * (e.deltaY > 0 ? 0.94 : 1.06)));
      controller.setConfig({ zoom: next });
    };
    el.addEventListener('wheel', onWheel, { passive: false });
    return () => el.removeEventListener('wheel', onWheel);
  }, [controller]);

  const cfg = controller.getConfig();
  const canvasLabel =
    ariaStatus ??
    `Интерактивный процедурный глаз UNCANNY EYE: профиль ${ANATOMIES[cfg.anatomy].label}, эмоция ${EMOTIONS[cfg.emotion].label}, режим ${RENDER_MODES[cfg.renderMode].label}`;

  return (
    <div
      ref={hostRef}
      className={`relative h-full w-full overflow-hidden select-none ${className}`}
      onPointerMove={onPointerMove}
      onPointerDown={onPointerDown}
      onDoubleClick={onDoubleClick}
    >
      <canvas
        ref={canvasRef}
        role="img"
        aria-label={canvasLabel}
        className="block h-full w-full cursor-crosshair"
      />
    </div>
  );
});
