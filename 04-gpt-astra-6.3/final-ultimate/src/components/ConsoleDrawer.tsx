import { useEffect, useRef, useState } from 'react';
import { CLI_COMPLETIONS, type EyeController, type LogEntry } from '../eye';
import { IconClose, IconTerminal } from './Icons';

const QUICK_CMDS = [
  'help',
  'inspect',
  'strongly-in-love',
  'rage',
  'love',
  'pixel hd',
  'render extended',
  'color biolum',
  'blink double',
  'tear',
  'snapshot',
];

export function ConsoleDrawer({
  controller,
  logs,
  onAction,
  onClose,
}: {
  controller: EyeController;
  logs: LogEntry[];
  onAction: (action: string) => void;
  onClose: () => void;
}) {
  const [input, setInput] = useState('');
  const [hist, setHist] = useState<string[]>([]);
  const [histIdx, setHistIdx] = useState(-1);
  const endRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [logs]);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  const run = (raw: string) => {
    const cmd = raw.trim();
    if (!cmd) return;
    setHist((prev) => [cmd, ...prev.filter((x) => x !== cmd)].slice(0, 40));
    setHistIdx(-1);
    setInput('');
    const res = controller.executeCommand(cmd);
    if (res.action) onAction(res.action);
  };

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      run(input);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      const next = Math.min(hist.length - 1, histIdx + 1);
      if (next >= 0 && hist[next]) {
        setHistIdx(next);
        setInput(hist[next]);
      }
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      const next = histIdx - 1;
      if (next < 0) {
        setHistIdx(-1);
        setInput('');
      } else {
        setHistIdx(next);
        setInput(hist[next] ?? '');
      }
    } else if (e.key === 'Tab') {
      e.preventDefault();
      const q = input.trim().toLowerCase();
      if (!q) return;
      const match = CLI_COMPLETIONS.find((c) => c.toLowerCase().startsWith(q));
      if (match) setInput(match);
    } else if (e.key === 'Escape') {
      onClose();
    }
  };

  return (
    <div className="flex h-[220px] shrink-0 flex-col border-t border-white/[0.08] bg-[#080a0f]/95 text-neutral-200 backdrop-blur-md">
      <div className="flex items-center justify-between gap-2 border-b border-white/[0.06] px-3 py-1.5">
        <div className="flex items-center gap-2">
          <IconTerminal className="h-3.5 w-3.5 text-neutral-400" />
          <span className="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-neutral-300">
            Консоль ядра (UTF-8 / Rust)
          </span>
        </div>
        <div className="hidden items-center gap-1 overflow-x-auto md:flex">
          {QUICK_CMDS.map((q) => (
            <button
              key={q}
              type="button"
              onClick={() => run(q)}
              className="rounded border border-white/[0.07] bg-white/[0.03] px-1.5 py-0.5 font-mono text-[9.5px] text-neutral-400 transition hover:border-white/[0.15] hover:text-neutral-100"
            >
              {q}
            </button>
          ))}
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Скрыть консоль"
          className="rounded p-1 text-neutral-500 transition hover:bg-white/[0.08] hover:text-neutral-200"
        >
          <IconClose className="h-3.5 w-3.5" />
        </button>
      </div>

      <div className="min-h-0 flex-1 space-y-1 overflow-y-auto px-3 py-2 font-mono text-[11px] leading-relaxed">
        {logs.map((entry) => (
          <div
            key={entry.id}
            className={
              entry.kind === 'error'
                ? 'text-rose-300'
                : entry.kind === 'input'
                  ? 'text-sky-300'
                  : entry.kind === 'api'
                    ? 'text-amber-300'
                    : entry.kind === 'eye'
                      ? 'text-emerald-300/90'
                      : 'text-neutral-400'
            }
          >
            <span className="mr-2 select-none text-neutral-600">
              {entry.kind === 'input' ? '>' : entry.kind === 'error' ? '!' : entry.kind === 'api' ? '@' : '·'}
            </span>
            {entry.text}
          </div>
        ))}
        <div ref={endRef} />
      </div>

      <div className="flex items-center gap-2 border-t border-white/[0.06] bg-black/40 px-3 py-1.5">
        <span className="font-mono text-[11px] text-neutral-500">eye&gt;</span>
        <input
          ref={inputRef}
          type="text"
          value={input}
          onChange={(e) => {
            setInput(e.target.value);
            controller.noticeTyping(e.target.value.length);
          }}
          onKeyDown={onKeyDown}
          placeholder="Команда (Tab — автодополнение, поддерживает кириллицу UTF-8 > 4 KB)..."
          className="min-w-0 flex-1 bg-transparent font-mono text-[11.5px] text-neutral-100 placeholder-neutral-600 outline-none"
        />
        <button
          type="button"
          onClick={() => run(input)}
          className="rounded-md border border-white/[0.1] bg-white/[0.05] px-2.5 py-1 text-[10.5px] font-medium text-neutral-200 transition hover:bg-white/[0.12]"
        >
          Выполнить
        </button>
      </div>
    </div>
  );
}
