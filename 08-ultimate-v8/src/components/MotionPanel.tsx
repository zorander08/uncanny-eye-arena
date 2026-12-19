import { memo, useState, type ReactNode } from 'react';
import {
  Activity,
  ChevronDown,
  Orbit,
  Wind,
  Shuffle,
  Eye,
  HeartPulse,
  RotateCcw,
  SlidersHorizontal,
  MoveHorizontal,
  Timer,
  AudioLines,
} from 'lucide-react';
import { styles, schema, type Key, type Motion } from '../eye/motion';
import type { EyeController, EyeConfig } from '../eye';

const names = Object.keys(styles) as (keyof typeof styles)[];
const colors = ['#64dfcd', '#b19aff', '#f192ce', '#ffaf72'];
const Signal = memo(function Signal({ i }: { i: number }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 80 36" style={{ color: colors[i] }}>
      {[4, 3, 2, 1, 0].map((j) => (
        <polyline
          key={j}
          fill="none"
          stroke="currentColor"
          strokeWidth={j ? 1.1 : 1.9}
          opacity={j ? 0.36 - j * 0.055 : 1}
          points={Array.from({ length: 81 }, (_, x) => {
            const env = Math.sin((x * Math.PI) / 80);
            const y =
              (8 + i * 2.3) *
              env *
              (1 - 0.09 * j) *
              Math.sin(x * (0.125 + i * 0.094) + j * 0.43 + (i > 1 ? Math.sin(x * 0.25) * 0.9 : 0));
            return `${x},${18 + y}`;
          }).join(' ')}
        />
      ))}
    </svg>
  );
});
function Group({
  title,
  icon,
  children,
  open,
}: {
  title: string;
  icon: ReactNode;
  children: ReactNode;
  open?: boolean;
}) {
  return (
    <details className="fold" open={open}>
      <summary>
        {icon}
        {title}
        <ChevronDown />
      </summary>
      <div>{children}</div>
    </details>
  );
}
export function MotionPanel({
  controller,
  config,
  children,
}: {
  controller: EyeController;
  config: EyeConfig;
  children: ReactNode;
}) {
  const m = config.motion;
  const active = names.find((n) => JSON.stringify(styles[n]) === JSON.stringify(m));
  const [last, setLast] = useState(
    () =>
      active ||
      names.find((n) => {
        try {
          return n === localStorage.getItem('motion-base');
        } catch {
          return false;
        }
      }) ||
      'Natural',
  );
  const set = (patch: Partial<Motion>) => controller.setConfig({ motion: { ...m, ...patch } });
  function preset(n: typeof last) {
    set(styles[n]);
    setLast(n);
    try {
      localStorage.setItem('motion-base', n);
    } catch {
      /* storage unavailable */
    }
  }
  const slider = (k: Key, label: string, unit = '%', off = false) => {
    const [min, max, , step] = schema[k],
      v = m[k];
    return (
      <label className={'motionRange ' + k} key={k}>
        <span>{label}</span>
        <output>
          {k === 'cap' && !v
            ? 'Без лимита'
            : (unit === '%' ? Math.round(v * 100) : Number(v.toFixed(2))) + unit}
        </output>
        <input
          type="range"
          min={min}
          max={max}
          step={step}
          value={v}
          disabled={off}
          onChange={(e) => set({ [k]: +e.target.value })}
          style={{
            background: `linear-gradient(to right,var(--accent) ${((v - min) / (max - min)) * 100}%,#393943 0)`,
          }}
        />
      </label>
    );
  };
  const toggle = (label: string, on: boolean, fn: () => void) => (
    <button className="switcher" role="switch" aria-checked={on} onClick={fn}>
      {label}
      <i />
    </button>
  );
  return (
    <div className="motion">
      <div className="motionTitle">
        Пресет анимации {!active && <small>Custom</small>}
        <button title={'Вернуть ' + last} aria-label={'Вернуть ' + last} onClick={() => preset(last)}>
          <RotateCcw />
        </button>
      </div>
      <div className="signals">
        {names.map((n, i) => (
          <button key={n} aria-pressed={active === n} onClick={() => preset(n)}>
            <Signal i={i} />
            {n}
          </button>
        ))}
      </div>
      <div className="vital">
        <AudioLines />
        {slider('life', 'Живость')}
      </div>
      <Group title="Переходы эмоций" icon={<Shuffle />} open>
        {slider('duration', 'Длительность', ' мс')}
        {slider('rate', 'Скорость', '×')}
        {slider('stagger', 'Задержка элементов', ' мс')}
        <div className="ease">
          Кривая{' '}
          <div>
            {['Linear', 'Smooth', 'Ease out'].map((n, i) => (
              <button key={n} aria-pressed={m.ease === i} onClick={() => set({ ease: i })}>
                {n}
              </button>
            ))}
          </div>
        </div>
        <details className="extra">
          <summary>
            Тонкая настройка <ChevronDown />
          </summary>
          {slider('amount', 'Сила перехода')}
          {slider('overshoot', 'Перелёт · 0 = выкл.')}
          {slider('freeze', 'Фиксация на входе')}
          <p>Порядок движения · шаг задержки</p>
          {(['upper', 'lower', 'brow', 'pupil', 'gaze'] as const).map((k, i) =>
            slider(k, ['Верхнее веко', 'Нижнее веко', 'Бровь', 'Зрачок', 'Взгляд'][i], ''),
          )}
        </details>
      </Group>
      <Group title="Пружинная динамика" icon={<Activity />}>
        {['lid', 'brow', 'pupil', 'gaze'].map((g, i) => (
          <details key={g} className="extra">
            <summary>
              {['Веки', 'Бровь', 'Зрачок', 'Взгляд'][i]}
              <ChevronDown />
            </summary>
            {['K', 'D', 'M'].map((v, j) => slider((g + v) as Key, ['Жёсткость', 'Затухание', 'Масса'][j], ''))}
          </details>
        ))}
      </Group>
      <Group title="Саккады и моргание" icon={<Eye />}>
        {slider('saccadeSpeed', 'Скорость саккад', '×')}
        {slider('amplitude', 'Амплитуда')}
        {slider('frequency', 'Частота', '×')}
        {toggle('Автоморгание', !!m.autoBlink, () => set({ autoBlink: 1 - m.autoBlink }))}
        {slider('blinkDepth', 'Глубина', '%', !m.autoBlink)}
        {slider('double', 'Двойное моргание', '%', !m.autoBlink)}
        <label>
          Частота моргания · {config.blinkRate}×
          <input
            type="range"
            min={0}
            max={3}
            step={0.05}
            value={config.blinkRate}
            onChange={(e) => controller.setConfig({ blinkRate: +e.target.value })}
          />
        </label>
      </Group>
      <Group title="Дыхание и микродвижения" icon={<Wind />}>
        {slider('breathRate', 'Скорость дыхания', '×')}
        {slider('breath', 'Амплитуда дыхания')}
        {slider('tremor', 'MicroTremor', '%', !config.microTremor)}
        {slider('restless', 'MicroRestless', '%', !config.microRestless)}
        {slider('hippusRate', 'Скорость Hippus', '×')}
        {slider('hippus', 'Амплитуда Hippus')}
      </Group>
      <Group title="Импульс и автовозврат" icon={<HeartPulse />}>
        {slider('strength', 'Сила импульса')}
        {slider('decay', 'Затухание', ' с')}
        <button
          className="motionAction"
          disabled={controller.isPaused()}
          onClick={() => controller.pulseEmotion(config.emotion === 'neutral' ? 'shock' : config.emotion)}
        >
          Импульс · {config.emotion === 'neutral' ? 'shock' : config.emotion}
        </button>
        {toggle('Автовозврат', config.autoReturn, () =>
          controller.setConfig({ autoReturn: !config.autoReturn }),
        )}
        {slider('delay', 'Задержка', ' с')}
        {slider('returnRate', 'Скорость возврата', '×')}
      </Group>
      <Group title="Движение и качество" icon={<Timer />}>
        {slider('scale', 'Масштаб движений')}
        {slider('cap', 'Лимит FPS', '')}
        {toggle('Адаптивное качество', !!m.adaptive, () => set({ adaptive: 1 - m.adaptive }))}
        {slider('quality', 'Качество', '%', !!m.adaptive)}
      </Group>
      <Group title="Поведение и события" icon={<Orbit />}>
        {children}
      </Group>
      <button
        className="motionAction"
        onClick={() => {
          preset('Natural');
          controller.setConfig({
            speed: 1,
            organicity: 0.74,
            blinkRate: 1,
            autoReturn: false,
            autonomous: true,
            microTremor: true,
            microRestless: true,
            smoothness: 1,
            behavior: 'follow',
          });
        }}
      >
        <RotateCcw />
        Сбросить анимацию
      </button>
    </div>
  );
}
export function MoreTabs({
  items,
  tab,
  onTab,
}: {
  items: { id: import('../eye').InspectorTab; label: string }[];
  tab: string;
  onTab: (id: import('../eye').InspectorTab) => void;
}) {
  const [show, toggle] = useState(false);
  const current = items.find((i) => i.id === tab);
  return (
    <div
      className="more"
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) toggle(false);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Escape') {
          toggle(false);
          e.currentTarget.querySelector('button')?.focus();
        }
      }}
    >
      <button aria-pressed={!!current} aria-expanded={show} onClick={() => toggle(!show)}>
        {current?.label || 'Ещё'}
        <ChevronDown />
      </button>
      {show && (
        <div>
          {items.map((it, i) => {
            const Icon = [MoveHorizontal, SlidersHorizontal, Orbit, Activity][i];
            return (
              <button
                key={it.id}
                aria-current={tab === it.id}
                onClick={() => {
                  onTab(it.id);
                  toggle(false);
                }}
              >
                <Icon />
                {it.label}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
