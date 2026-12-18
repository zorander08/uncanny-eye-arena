import { useEffect, useMemo, useRef, useState } from 'react';
import { CornerDownLeft, Terminal, Trash2, X } from 'lucide-react';
import { CLI_COMPLETIONS, type EyeLogEntry } from '../eye';

interface ConsoleDrawerProps {
  logs: EyeLogEntry[];
  onRun: (cmd: string) => void;
  onTyping: (len: number) => void;
  onClear: () => void;
  onClose: () => void;
}

export function ConsoleDrawer({ logs, onRun, onTyping, onClear, onClose }: ConsoleDrawerProps) {
  const [command, setCommand] = useState('');
  const logRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const historyRef = useRef<string[]>([]);
  const historyIdxRef = useRef(-1);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  useEffect(() => {
    const el = logRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [logs]);

  const suggestions = useMemo(() => {
    const q = command.trim().toLowerCase();
    if (!q) {
      return [
        'emotion strongly-in-love',
        'emotion rage',
        'emotion love',
        'anatomy masculine',
        'anatomy feminine',
        'render extended',
        'skin porcelain-white',
        'status',
      ];
    }
    return CLI_COMPLETIONS.filter((c) => c.includes(q)).slice(0, 6);
  }, [command]);

  const submit = (raw: string) => {
    const t = raw.trim();
    if (!t) return;
    historyRef.current.unshift(t);
    if (historyRef.current.length > 40) historyRef.current.pop();
    historyIdxRef.current = -1;
    onRun(t);
    setCommand('');
  };

  return (
    <div className="panel-in absolute inset-x-3 bottom-14 z-20 mx-auto max-w-2xl overflow-hidden rounded-2xl border border-white/[0.12] bg-[#0a0c11]/95 shadow-2xl backdrop-blur-xl sm:bottom-16">
      <div className="flex items-center justify-between border-b border-white/[0.07] px-3.5 py-2">
        <div className="flex items-center gap-2 font-mono-raw text-[10.5px] text-white/55">
          <Terminal className="h-3.5 w-3.5 text-[#d8b87c]" />
          <span>CONSOLE · Tab автодополнение · ↑↓ история</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={onClear}
            title="Очистить журнал"
            className="rounded-md p-1 text-white/40 transition-colors hover:bg-white/[0.06] hover:text-white"
          >
            <Trash2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={onClose}
            aria-label="Скрыть консоль"
            className="rounded-md p-1 text-white/40 transition-colors hover:bg-white/[0.06] hover:text-white"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div ref={logRef} className="ui-scroll max-h-32 overflow-y-auto px-3.5 py-2 font-mono-raw text-[11px] leading-[18px]">
        {logs.map((l) => (
          <div
            key={l.id}
            className={
              l.kind === 'input'
                ? 'text-[#f2eee7]'
                : l.kind === 'eye'
                  ? 'text-[#e5ca94]'
                  : l.kind === 'api'
                    ? 'text-[#7ec6b8]'
                    : l.kind === 'error'
                      ? 'text-[#e28378]'
                      : 'text-white/45'
            }
          >
            {l.kind === 'input' && <span className="text-[#d8b87c]">$ </span>}
            {l.text}
          </div>
        ))}
      </div>

      <div className="no-scrollbar flex items-center gap-1.5 overflow-x-auto border-t border-white/[0.06] bg-white/[0.015] px-3 py-1.5">
        {suggestions.map((s) => (
          <button
            key={s}
            type="button"
            onClick={() => submit(s)}
            className="shrink-0 rounded-md border border-white/[0.07] bg-white/[0.03] px-2 py-0.5 font-mono-raw text-[10px] text-white/60 transition-colors hover:border-[#d8b87c]/50 hover:text-[#f4dfb6]"
          >
            {s}
          </button>
        ))}
      </div>

      <form
        className="flex h-10 items-center gap-2 border-t border-white/[0.07] bg-[#06080c] px-3.5"
        onSubmit={(e) => {
          e.preventDefault();
          submit(command);
        }}
      >
        <span className="font-mono-raw text-[12px] text-[#d8b87c]">$</span>
        <input
          ref={inputRef}
          value={command}
          onChange={(e) => {
            setCommand(e.target.value);
            onTyping(e.target.value.length);
          }}
          onKeyDown={(e) => {
            if (e.key === 'Tab' && suggestions[0]) {
              e.preventDefault();
              setCommand(suggestions[0]);
            } else if (e.key === 'ArrowUp') {
              e.preventDefault();
              historyIdxRef.current = Math.min(historyRef.current.length - 1, historyIdxRef.current + 1);
              if (historyRef.current[historyIdxRef.current]) setCommand(historyRef.current[historyIdxRef.current]);
            } else if (e.key === 'ArrowDown') {
              e.preventDefault();
              historyIdxRef.current = Math.max(-1, historyIdxRef.current - 1);
              setCommand(historyIdxRef.current === -1 ? '' : historyRef.current[historyIdxRef.current] ?? '');
            } else if (e.key === 'Escape') {
              onClose();
            }
          }}
          placeholder="Введите команду (help, emotion strongly-in-love, render ascii)…"
          className="font-mono-raw min-w-0 flex-1 bg-transparent text-[11.5px] text-[#f2eee7] placeholder:text-white/28 outline-none"
        />
        <button
          type="submit"
          aria-label="Выполнить"
          className="rounded-md p-1 text-white/45 transition-colors hover:text-[#d8b87c]"
        >
          <CornerDownLeft className="h-3.5 w-3.5" />
        </button>
      </form>
    </div>
  );
}
