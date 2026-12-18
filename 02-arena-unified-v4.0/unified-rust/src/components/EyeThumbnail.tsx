import { useEffect, useState } from 'react';
import { getSharedThumbnailHandle, type EyeConfig } from '../eye';

const THUMB_CACHE = new Map<string, string>();
let offCanvas: HTMLCanvasElement | null = null;
let offCtx: CanvasRenderingContext2D | null = null;

async function renderThumb(config: EyeConfig, w: number, h: number, zoom: number): Promise<string> {
  const handle = await getSharedThumbnailHandle();
  const cols = w;
  const rows = Math.max(12, Math.floor(h / 2));
  const pixH = rows * 2;
  handle.syncConfig(
    {
      ...config,
      behavior: 'manual',
      renderMode: 'pixel',
      pixelMode: 'halfblock',
      pixelAA: true,
      pixelDither: false,
      pixelGrid: false,
      showSpores: false,
      organicity: 0,
    },
    true,
  );
  handle.forceOpen();
  handle.stepAndRender(0.001, cols, rows, cols * 2, pixH * 2, 2, 4, zoom);

  if (!offCanvas) {
    offCanvas = document.createElement('canvas');
    offCtx = offCanvas.getContext('2d');
  }
  offCanvas.width = cols;
  offCanvas.height = pixH;
  const img = offCtx!.createImageData(cols, pixH);
  img.data.set(handle.rgbaView());
  offCtx!.putImageData(img, 0, 0);
  return offCanvas.toDataURL('image/png');
}

interface EyeThumbnailProps {
  config: EyeConfig;
  cacheKey: string;
  width?: number;
  height?: number;
  zoom?: number;
  className?: string;
  alt: string;
}

export function EyeThumbnail({
  config,
  cacheKey,
  width = 160,
  height = 88,
  zoom = 1.06,
  className = '',
  alt,
}: EyeThumbnailProps) {
  const [src, setSrc] = useState<string | null>(() => THUMB_CACHE.get(cacheKey) ?? null);

  useEffect(() => {
    const cached = THUMB_CACHE.get(cacheKey);
    if (cached) {
      setSrc(cached);
      return;
    }
    let alive = true;
    renderThumb(config, width, height, zoom).then((url) => {
      if (THUMB_CACHE.size > 96) {
        const first = THUMB_CACHE.keys().next().value;
        if (first) THUMB_CACHE.delete(first);
      }
      THUMB_CACHE.set(cacheKey, url);
      if (alive) setSrc(url);
    });
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cacheKey]);

  return (
    <div className={`overflow-hidden bg-[#07090d] ${className}`}>
      {src ? (
        <img src={src} alt={alt} className="h-full w-full object-cover" draggable={false} />
      ) : (
        <div className="h-full w-full animate-pulse bg-white/[0.03]" />
      )}
    </div>
  );
}
