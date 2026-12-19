import { useEffect, useRef, type ReactNode } from 'react';
import { IconClose } from './Icons';

export function Section({
  title,
  hint,
  action,
  children,
}: {
  title: string;
  hint?: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="space-y-2.5 border-b border-white/[0.06] pb-4 last:border-b-0 last:pb-0">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h3 className="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-neutral-300">{title}</h3>
          {hint && <p className="mt-0.5 text-[10.5px] leading-snug text-neutral-500">{hint}</p>}
        </div>
        {action}
      </div>
      {children}
    </section>
  );
}

export function SliderRow({
  label,
  value,
  min,
  max,
  step = 0.01,
  format,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  format?: (v: number) => string;
  onChange: (v: number) => void;
}) {
  const pct = Math.max(0, Math.min(100, ((value - min) / Math.max(1e-6, max - min)) * 100));
  const display = format ? format(value) : value.toFixed(2);
  return (
    <label className="block space-y-1.5">
      <div className="flex items-center justify-between gap-2 text-[11px]">
        <span className="text-neutral-300">{label}</span>
        <span className="font-mono text-[10.5px] tabular-nums text-neutral-400">{display}</span>
      </div>
      <div className="relative flex h-4 items-center">
        <div className="h-[3px] w-full overflow-hidden rounded-full bg-white/[0.1]">
          <div className="h-full rounded-full bg-neutral-200" style={{ width: `${pct}%` }} />
        </div>
        <input
          type="range"
          min={min}
          max={max}
          step={step}
          value={value}
          onChange={(e) => onChange(parseFloat(e.target.value))}
          className="eye-slider absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
        <span
          aria-hidden="true"
          className="pointer-events-none absolute h-3 w-3 -translate-x-1/2 rounded-full border border-white/40 bg-neutral-100 shadow-sm"
          style={{ left: `${pct}%` }}
        />
      </div>
    </label>
  );
}

export function ToggleRow({
  label,
  description,
  checked,
  onChange,
}: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="flex w-full items-center justify-between gap-3 rounded-lg border border-white/[0.06] bg-white/[0.02] px-2.5 py-2 text-left transition hover:border-white/[0.12] hover:bg-white/[0.04]"
    >
      <div className="min-w-0">
        <div className="text-[11px] font-medium text-neutral-200">{label}</div>
        {description && <div className="mt-0.5 text-[10px] leading-snug text-neutral-500">{description}</div>}
      </div>
      <span
        className={`relative h-4.5 w-8 shrink-0 rounded-full transition ${
          checked ? 'bg-neutral-200' : 'bg-white/[0.12]'
        }`}
      >
        <span
          className={`absolute top-0.5 h-3.5 w-3.5 rounded-full transition-transform ${
            checked ? 'translate-x-[15px] bg-neutral-950' : 'translate-x-0.5 bg-neutral-400'
          }`}
        />
      </span>
    </button>
  );
}

export function Segmented<T extends string>({
  options,
  value,
  onChange,
  size = 'sm',
}: {
  options: Array<{ id: T; label: string; title?: string }>;
  value: T;
  onChange: (id: T) => void;
  size?: 'xs' | 'sm';
}) {
  return (
    <div className="grid auto-cols-fr grid-flow-col gap-1 rounded-lg border border-white/[0.07] bg-black/40 p-1">
      {options.map((opt) => {
        const active = opt.id === value;
        return (
          <button
            key={opt.id}
            type="button"
            title={opt.title}
            aria-pressed={active}
            onClick={() => onChange(opt.id)}
            className={`rounded-md font-medium transition ${
              size === 'xs' ? 'px-1.5 py-1 text-[10px]' : 'px-2 py-1.5 text-[11px]'
            } ${
              active
                ? 'bg-neutral-100 text-neutral-950 shadow-sm'
                : 'text-neutral-400 hover:bg-white/[0.05] hover:text-neutral-200'
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export function ActionButton({
  children,
  onClick,
  active = false,
  danger = false,
  title,
  className = '',
}: {
  children: ReactNode;
  onClick: () => void;
  active?: boolean;
  danger?: boolean;
  title?: string;
  className?: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      title={title}
      className={`inline-flex items-center justify-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium transition ${
        danger
          ? 'border-rose-500/25 bg-rose-500/10 text-rose-300 hover:border-rose-400/40 hover:bg-rose-500/15'
          : active
            ? 'border-neutral-200/40 bg-neutral-100 text-neutral-950'
            : 'border-white/[0.08] bg-white/[0.03] text-neutral-200 hover:border-white/[0.16] hover:bg-white/[0.07]'
      } ${className}`}
    >
      {children}
    </button>
  );
}

/**
 * Accessible modal dialog with `role="dialog"`, `aria-modal`, Escape close,
 * focus trap, and previous-focus restoration.
 */
export function AccessibleModal({
  title,
  subtitle,
  onClose,
  children,
  maxWidth = 'max-w-2xl',
}: {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children: ReactNode;
  maxWidth?: string;
}) {
  const panelRef = useRef<HTMLDivElement>(null);
  const close = useRef(onClose);
  close.current = onClose;

  useEffect(() => {
    const prev = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const panel = panelRef.current;
    const focusables = () =>
      panel
        ? Array.from(
            panel.querySelectorAll<HTMLElement>(
              'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
            ),
          ).filter((el) => !el.hasAttribute('disabled'))
        : [];
    focusables()[0]?.focus();

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        close.current();
        return;
      }
      if (e.key === 'Tab') {
        const list = focusables();
        if (!list.length) return;
        const first = list[0];
        const last = list[list.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      prev?.focus();
    };
  }, []);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        className={`flex max-h-[86vh] w-full ${maxWidth} flex-col overflow-hidden rounded-2xl border border-white/[0.12] bg-[#0b0d13] text-neutral-100 shadow-2xl`}
      >
        <div className="flex items-center justify-between gap-3 border-b border-white/[0.08] px-5 py-3.5">
          <div>
            <h2 className="text-[14px] font-semibold tracking-tight text-neutral-100">{title}</h2>
            {subtitle && <p className="mt-0.5 text-[11px] text-neutral-500">{subtitle}</p>}
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Закрыть окно"
            className="rounded-lg border border-white/[0.08] bg-white/[0.03] p-1.5 text-neutral-400 transition hover:bg-white/[0.08] hover:text-neutral-100"
          >
            <IconClose />
          </button>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">{children}</div>
      </div>
    </div>
  );
}
