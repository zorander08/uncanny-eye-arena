import { useState } from 'react';
import type { ExportKind, EyeController } from '../eye';
import { IconCheck, IconCopy, IconDownload } from './Icons';
import { AccessibleModal, ActionButton } from './ui';

export function ApiModal({
  controller,
  onExport,
  onClose,
}: {
  controller: EyeController;
  onExport: (kind: ExportKind) => void;
  onClose: () => void;
}) {
  const [copied, setCopied] = useState<string | null>(null);
  const meta = controller.getWasmMeta();

  const copySnippet = (id: string, text: string) => {
    void navigator.clipboard?.writeText(text).then(() => {
      setCopied(id);
      window.setTimeout(() => setCopied(null), 1500);
    });
  };

  const jsSnippet = `// Глобальный агентский API (v${meta.version})
window.__UNCANNY_EYE__.setMotion({life: 0.85, duration: 380, stagger: 18});
window.__UNCANNY_EYE__.setAnatomy('feminine');
window.__UNCANNY_EYE__.setEmotion('strongly-in-love', 0.95);
window.__UNCANNY_EYE__.setHeartPupil({ enabled: true, color: '#ff4c94', glow: 1.2 });
window.__UNCANNY_EYE__.setRenderMode('pixel');
window.__UNCANNY_EYE__.lookAt(0.25, -0.1, 2.0, true);
const bench = window.__UNCANNY_EYE__.runLiveBenchmark(60);`;

  const postMsgSnippet = `// Управление через iframe postMessage
iframe.contentWindow.postMessage({
  source: 'uncanny-eye-agent',
  id: 'req-1',
  method: 'setEmotion',
  args: ['rage', 0.95]
}, '*');`;

  const cliSnippet = `# Rust CLI (1..240 FPS, настоящий JSONL, P6 PPM, raw RGBA, p50/p95 bench)
./uncanny-eye --anatomy feminine --emotion strongly-in-love --motion life=0.85 --style pixel --once
./uncanny-eye --anatomy masculine --style ascii --cols 160 --rows 52 --fps 180 --bench 40
./uncanny-eye --anatomy entity --cols 320 --rows 90 --dump-ppm eye.ppm
echo '{"anatomy":"feminine","emotion":"rage","intensity":0.95,"blink":true}' | ./uncanny-eye --stdin-json`;

  return (
    <AccessibleModal
      title="Агентский API, CLI и экспорт"
      subtitle={`Rust/WASM v${meta.version} · ${(meta.byteLength / 1024).toFixed(1)} KB · ${meta.exportCount} экспортов · SHA-256 ${meta.sha256.slice(0, 12)}`}
      onClose={onClose}
    >
      <div className="space-y-5">
        <div className="space-y-2">
          <div className="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-neutral-400">Экспорт текущего кадра</div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
            <ActionButton onClick={() => onExport('png')}>
              <IconDownload className="h-3.5 w-3.5" /> PNG кадр
            </ActionButton>
            <ActionButton onClick={() => onExport('ansi')}>
              <IconDownload className="h-3.5 w-3.5" /> ANSI TrueColor
            </ActionButton>
            <ActionButton onClick={() => onExport('ansi256')}>
              <IconDownload className="h-3.5 w-3.5" /> ANSI 256
            </ActionButton>
            <ActionButton onClick={() => onExport('text')}>
              <IconDownload className="h-3.5 w-3.5" /> UTF-8 текст
            </ActionButton>
            <ActionButton onClick={() => onExport('json')}>
              <IconDownload className="h-3.5 w-3.5" /> JSON конфиг
            </ActionButton>
            <ActionButton onClick={() => onExport('copy')}>
              <IconCopy className="h-3.5 w-3.5" /> В буфер
            </ActionButton>
          </div>
        </div>

        {[
          { id: 'js', label: 'window.__UNCANNY_EYE__', code: jsSnippet },
          { id: 'pm', label: 'postMessage протокол', code: postMsgSnippet },
          { id: 'cli', label: 'Rust Terminal CLI (uncanny-eye)', code: cliSnippet },
        ].map((block) => (
          <div key={block.id} className="space-y-1.5">
            <div className="flex items-center justify-between">
              <span className="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-neutral-400">
                {block.label}
              </span>
              <button
                type="button"
                onClick={() => copySnippet(block.id, block.code)}
                className="inline-flex items-center gap-1 rounded border border-white/[0.08] bg-white/[0.03] px-2 py-0.5 text-[10px] text-neutral-300 transition hover:bg-white/[0.1]"
              >
                {copied === block.id ? <IconCheck className="h-3 w-3 text-emerald-400" /> : <IconCopy className="h-3 w-3" />}
                {copied === block.id ? 'Скопировано' : 'Копировать'}
              </button>
            </div>
            <pre className="overflow-x-auto rounded-xl border border-white/[0.08] bg-black/60 p-3 font-mono text-[10.5px] leading-relaxed text-neutral-200">
              {block.code}
            </pre>
          </div>
        ))}
      </div>
    </AccessibleModal>
  );
}
