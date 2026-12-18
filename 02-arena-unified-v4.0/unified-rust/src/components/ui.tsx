import { useState, type CSSProperties, type ReactNode } from 'react';
import { ChevronDown } from 'lucide-react';

export function SectionLabel({
  children,
  action,
  className = '',
}: {
  children: ReactNode;
  action?: ReactNode;
  className?: string;
}) {
  return (
    <div className={`flex items-center justify-between gap-2 ${className}`}>
      <span className="text-[10.5px] font-medium uppercase tracking-[0.14em] text-white/45">
        {children}
      </span>
      {action}
    </div>
  );
}

interface SliderRowProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  defaultValue?: number;
  format?: (v: number) => string;
  accent?: string;
  onChange: (v: number) => void;
}

export function SliderRow({
  label,
  value,
  min,
  max,
  step = 0.01,
  defaultValue,
  format,
  accent = '#d8b87c',
  onChange,
}: SliderRowProps) {
  const pct = Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100));
  const display = format ? format(value) : value.toFixed(2);
  const isModified = defaultValue !== undefined && Math.abs(value - defaultValue) > step * 0.6;

  return (
    <div className="group space-y-0.5">
      <div className="flex items-center justify-between gap-2 text-[12px]">
        <span
          className="text-[#d7d3cb] transition-colors group-hover:text-white"
          title={defaultValue !== undefined ? 'Двойной клик для сброса' : undefined}
          onDoubleClick={() => defaultValue !== undefined && onChange(defaultValue)}
        >
          {label}
        </span>
        <button
          type="button"
          tabIndex={-1}
          onClick={() => defaultValue !== undefined && isModified && onChange(defaultValue)}
          title={isModified ? 'Нажмите, чтобы сбросить' : undefined}
          className={`font-mono-raw text-[11px] tabular-nums transition-colors ${
            isModified ? 'cursor-pointer text-[#e6c992] hover:text-white' : 'cursor-default text-white/45'
          }`}
        >
          {display}
        </button>
      </div>
      <input
        type="range"
        className="eye-slider"
        min={min}
        max={max}
        step={step}
        value={value}
        style={{ '--pct': `${pct}%`, '--slider-accent': accent } as CSSProperties}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        onDoubleClick={() => defaultValue !== undefined && onChange(defaultValue)}
      />
    </div>
  );
}

interface ToggleRowProps {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export function ToggleRow({ label, hint, checked, onChange }: ToggleRowProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="flex w-full items-center justify-between gap-3 rounded-lg py-1 text-left transition-colors hover:text-white"
    >
      <div className="min-w-0">
        <div className="text-[12px] text-[#dcd8d0]">{label}</div>
        {hint && <div className="mt-0.5 text-[10.5px] leading-snug text-white/40">{hint}</div>}
      </div>
      <span
        className={`relative inline-flex h-[18px] w-[32px] shrink-0 items-center rounded-full border transition-colors duration-150 ${
          checked ? 'border-[#d8b87c]/70 bg-[#d8b87c]' : 'border-white/12 bg-white/[0.06]'
        }`}
      >
        <span
          className={`inline-block h-[12px] w-[12px] rounded-full transition-transform duration-150 ${
            checked ? 'translate-x-[16px] bg-[#120e08]' : 'translate-x-[2px] bg-white/60'
          }`}
        />
      </span>
    </button>
  );
}

interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  hint?: string;
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  className = '',
}: {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (v: T) => void;
  className?: string;
}) {
  return (
    <div
      className={`grid gap-1 rounded-lg border border-white/[0.07] bg-black/35 p-1 ${className}`}
      style={{ gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))` }}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            title={opt.hint}
            onClick={() => onChange(opt.value)}
            className={`truncate rounded-md px-2 py-1.5 text-[11.5px] font-medium transition-all ${
              active
                ? 'bg-[#d8b87c] text-[#141009] shadow-sm'
                : 'text-white/60 hover:bg-white/[0.05] hover:text-white/90'
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export function Accordion({
  title,
  subtitle,
  defaultOpen = false,
  badge,
  children,
}: {
  title: string;
  subtitle?: string;
  defaultOpen?: boolean;
  badge?: string;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <div className="overflow-hidden rounded-xl border border-white/[0.07] bg-white/[0.025]">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center justify-between gap-2 px-3.5 py-2.5 text-left transition-colors hover:bg-white/[0.03]"
      >
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-[12.5px] font-medium text-[#ece8e1]">{title}</span>
            {badge && (
              <span className="rounded bg-white/[0.06] px-1.5 py-0.5 font-mono-raw text-[9.5px] text-white/50">
                {badge}
              </span>
            )}
          </div>
          {subtitle && <div className="mt-0.5 truncate text-[10.5px] text-white/40">{subtitle}</div>}
        </div>
        <ChevronDown
          className={`h-4 w-4 shrink-0 text-white/40 transition-transform duration-200 ${
            open ? 'rotate-180 text-[#d8b87c]' : ''
          }`}
        />
      </button>
      {open && <div className="space-y-3 border-t border-white/[0.06] px-3.5 py-3">{children}</div>}
    </div>
  );
}
