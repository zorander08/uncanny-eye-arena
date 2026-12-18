import { useState } from 'react';
import { Check, Code2, Copy, Download, FileCode, Image, Play, X } from 'lucide-react';
import type { EyeController } from '../eye';

export type ExportKind = 'png' | 'ansi' | 'ansi256' | 'text' | 'copy' | 'json';

interface ApiModalProps {
  controller: EyeController;
  onExport: (kind: ExportKind) => void;
  onClose: () => void;
}

const SNIPPET = `const eye = window.__UNCANNY_EYE__;
// Профили: 'entity' | 'masculine' (v2) | 'feminine' (v3)
eye.setAnatomy('feminine');
// 12 эмоций, включая новую 'strongly-in-love'
eye.setEmotion('strongly-in-love', 1.0);
eye.setHeartPupil({ size: 0.58, color: '#ff2a7a', glowIntensity: 1.35, pulseSpeed: 1.4 });
// Расширение в Love / Affection и щелевой зрачок в Rage
eye.setLoveDilation({ maxSize: 0.85, intensity: 1.0 });
eye.setRageSlit({ humanEnabled: true, intensity: 1.0 });
// Кожа (только веки/орбита, не затрагивает склеру и радужку)
eye.setSkin('porcelain-white');
eye.setSkinAdjust({ hueShift: 0, brightness: 1.0, saturation: 1.0, temperature: -0.1 });
// Детерминизм, взгляд и экспорт
eye.setSeed(2026);
eye.lookAt(0.35, -0.12, 2.0);
const ansi = eye.exportANSI('truecolor');`;

const POSTMSG_SNIPPET = `iframe.contentWindow.postMessage({
  source: 'uncanny-eye-agent',
  id: 'req-1',
  method: 'setEmotion',
  args: ['rage', 0.95],
}, '*');`;

export function ApiModal({ controller, onExport, onClose }: ApiModalProps) {
  const [copied, setCopied] = useState(false);

  const copySnippet = () => {
    navigator.clipboard?.writeText(SNIPPET).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    });
  };

  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      onClick={onClose}
    >
      <div
        className="modal-in flex max-h-[86dvh] w-full max-w-xl flex-col overflow-hidden rounded-2xl border border-white/[0.12] bg-[#0b0d12]/96 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
          <div className="flex items-center gap-2.5">
            <Code2 className="h-4 w-4 text-[#d8b87c]" />
            <div>
              <h3 className="text-[14px] font-semibold text-[#f3efe8]">API v4.0 · Экспорт</h3>
              <p className="font-mono-raw text-[10px] text-white/45">
                window.__UNCANNY_EYE__ · Rust/WASM engine · postMessage bridge
              </p>
            </div>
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

        <div className="ui-scroll space-y-4 overflow-y-auto p-5">
          <div>
            <div className="mb-2 text-[10.5px] font-medium uppercase tracking-[0.14em] text-white/45">
              Экспорт текущего кадра и конфигурации
            </div>
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
              {(
                [
                  ['png', 'Снимок PNG', Image],
                  ['ansi', 'ANSI 24-bit', Download],
                  ['ansi256', 'ANSI-256', Download],
                  ['text', 'Текст UTF-8', FileCode],
                  ['copy', 'Копировать ANSI', Copy],
                  ['json', 'Конфиг JSON', Code2],
                ] as const
              ).map(([kind, label, Icon]) => (
                <button
                  key={kind}
                  type="button"
                  onClick={() => onExport(kind)}
                  className="flex items-center gap-2 rounded-xl border border-white/[0.08] bg-white/[0.03] px-3 py-2 text-[11.5px] text-[#e6e2da] transition-colors hover:border-[#d8b87c]/55 hover:bg-[#d8b87c]/10 hover:text-white"
                >
                  <Icon className="h-3.5 w-3.5 text-[#d8b87c]" />
                  <span className="truncate">{label}</span>
                </button>
              ))}
            </div>
          </div>

          <div>
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[10.5px] font-medium uppercase tracking-[0.14em] text-white/45">
                JavaScript API (обратно совместим с v3.0)
              </span>
              <button
                type="button"
                onClick={copySnippet}
                className="flex items-center gap-1 rounded-md border border-white/[0.08] px-2 py-0.5 text-[10.5px] text-white/60 hover:text-white"
              >
                {copied ? <Check className="h-3 w-3 text-[#d8b87c]" /> : <Copy className="h-3 w-3" />}
                {copied ? 'Скопировано' : 'Копировать'}
              </button>
            </div>
            <pre className="ui-scroll overflow-x-auto rounded-xl border border-white/[0.07] bg-[#06080c] p-3.5 font-mono-raw text-[10.5px] leading-relaxed text-[#d9d5cd]">
              {SNIPPET}
            </pre>
            <div className="mt-2 flex flex-wrap gap-1.5">
              <button
                type="button"
                onClick={() => {
                  controller.setAnatomy('feminine');
                  controller.setEmotion('strongly-in-love', { intensity: 1.0 });
                }}
                className="flex items-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-1 font-mono-raw text-[10px] text-[#f0d5a0] hover:border-[#d8b87c]/50"
              >
                <Play className="h-2.5 w-2.5" /> Тест: Feminine + Heart
              </button>
              <button
                type="button"
                onClick={() => {
                  controller.setAnatomy('masculine');
                  controller.setEmotion('rage', { intensity: 1.0 });
                }}
                className="flex items-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-1 font-mono-raw text-[10px] text-[#f0d5a0] hover:border-[#d8b87c]/50"
              >
                <Play className="h-2.5 w-2.5" /> Тест: Masculine + Rage Slit
              </button>
              <button
                type="button"
                onClick={() => {
                  controller.setEmotion('love', { intensity: 1.0 });
                  controller.setLoveDilation({ maxSize: 0.86, intensity: 1.0 });
                }}
                className="flex items-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-1 font-mono-raw text-[10px] text-[#f0d5a0] hover:border-[#d8b87c]/50"
              >
                <Play className="h-2.5 w-2.5" /> Тест: Love 86%
              </button>
            </div>
          </div>

          <div>
            <div className="mb-2 text-[10.5px] font-medium uppercase tracking-[0.14em] text-white/45">
              Удалённое управление через postMessage
            </div>
            <pre className="ui-scroll overflow-x-auto rounded-xl border border-white/[0.07] bg-[#06080c] p-3 font-mono-raw text-[10.5px] leading-relaxed text-[#b9c2d0]">
              {POSTMSG_SNIPPET}
            </pre>
          </div>
        </div>
      </div>
    </div>
  );
}
