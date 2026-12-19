import { useEffect, useState } from 'react';
import type { AnatomyId, ColorModeId, EmotionId, EyeController, PupilShapeMode } from '../eye';

const THUMB_CACHE = new Map<string, string>();
let offCanvas: HTMLCanvasElement | null = null;
let offCtx: CanvasRenderingContext2D | null = null;

/**
 * Renders preview thumbnails directly via the single shared `EyeController`
 * Rust `preview_renderer` — zero extra WASM handles allocated, zero leaks.
 */
function renderThumbDataUrl(
  controller: EyeController,
  opts: {
    anatomy: AnatomyId;
    emotion?: EmotionId;
    iris?: string;
    organism?: string;
    skin?: string;
    colorMode?: ColorModeId;
    pupilShape?: PupilShapeMode;
    width: number;
    height: number;
    zoom?: number;
  },
): string {
  const { w, h, rgba } = controller.renderPreviewRGBA(opts);
  if (w <= 0 || h <= 0) return '';
  if (!offCanvas) {
    offCanvas = document.createElement('canvas');
    offCtx = offCanvas.getContext('2d');
  }
  if (!offCtx) return '';
  offCanvas.width = w;
  offCanvas.height = h;
  const img = new ImageData(rgba, w, h);
  offCtx.putImageData(img, 0, 0);
  return offCanvas.toDataURL('image/png');
}

export function EyeThumbnail({
  controller,
  cacheKey,
  anatomy,
  emotion = 'neutral',
  iris,
  organism,
  skin,
  colorMode = 'truecolor',
  pupilShape,
  width = 144,
  height = 80,
  zoom = 1.08,
  alt,
  className = '',
}: {
  controller: EyeController;
  cacheKey: string;
  anatomy: AnatomyId;
  emotion?: EmotionId;
  iris?: string;
  organism?: string;
  skin?: string;
  colorMode?: ColorModeId;
  pupilShape?: PupilShapeMode;
  width?: number;
  height?: number;
  zoom?: number;
  alt: string;
  className?: string;
}) {
  const [src, setSrc] = useState<string>(() => THUMB_CACHE.get(cacheKey) ?? '');

  useEffect(() => {
    const cached = THUMB_CACHE.get(cacheKey);
    if (cached) {
      setSrc(cached);
      return;
    }
    let alive = true;
    const raf = requestAnimationFrame(() => {
      if (!alive) return;
      const url = renderThumbDataUrl(controller, {
        anatomy,
        emotion,
        iris,
        organism,
        skin,
        colorMode,
        pupilShape,
        width,
        height,
        zoom,
      });
      if (THUMB_CACHE.size > 96) {
        const first = THUMB_CACHE.keys().next().value;
        if (first) THUMB_CACHE.delete(first);
      }
      if (url) {
        THUMB_CACHE.set(cacheKey, url);
        if (alive) setSrc(url);
      }
    });
    return () => {
      alive = false;
      cancelAnimationFrame(raf);
    };
  }, [controller, cacheKey, anatomy, emotion, iris, organism, skin, colorMode, pupilShape, width, height, zoom]);

  return (
    <div className={`overflow-hidden bg-[#07090d] ${className}`}>
      {src ? (
        <img src={src} alt={alt} className="h-full w-full object-cover" draggable={false} />
      ) : (
        <div className="h-full w-full bg-white/[0.03]" />
      )}
    </div>
  );
}
