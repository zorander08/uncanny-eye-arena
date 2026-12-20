import { useEffect, useRef, useState, memo } from 'react';
import {
  Camera,
  Orbit,
  Mars,
  Venus,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  CodeXml,
  Crosshair,
  Download,
  Keyboard,
  Layers3,
  Maximize,
  Minus,
  PanelRightOpen,
  Pause,
  Play,
  Plus,
  RotateCcw,
  Shuffle,
  Terminal,
  Check,
  Grid2x2,
  Scan,
  TextCursorInput,
} from 'lucide-react';
import {
  EMOTIONS,
  BUILTIN_PRESETS,
  type EyeConfig,
  type EyeController,
  type ExportKind,
  type EyeTelemetry,
} from '../eye';
import { EyeThumbnail } from './EyeThumbnail';

const formats: [ExportKind, string][] = [
  ['png', 'Изображение PNG'],
  ['ansi', 'ANSI TrueColor'],
  ['ansi256', 'ANSI 256'],
  ['text', 'Текст UTF-8'],
  ['json', 'Настройки JSON'],
];
const models = [
  ['entity', 'Сущность', Orbit],
  ['masculine', 'Мужской', Mars],
  ['feminine', 'Женский', Venus],
] as const;
export function Header({
  anatomy,
  onAnatomy,
  onExport,
  consoleOpen,
  toggleConsole,
  openApi,
  openHelp,
  openInspector,
  onBack,
}: {
  anatomy: EyeConfig['anatomy'];
  onAnatomy: (id: EyeConfig['anatomy']) => void;
  onExport: (kind: ExportKind) => void;
  consoleOpen: boolean;
  toggleConsole: () => void;
  openApi: () => void;
  openHelp: () => void;
  openInspector?: () => void;
  onBack?: () => void;
}) {
  const [show, setShow] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!show) return;
    const dismiss = (e: PointerEvent) => {
      if (!menu.current?.contains(e.target as Node)) setShow(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setShow(false);
        menu.current?.querySelector('button')?.focus();
      }
    };
    window.addEventListener('pointerdown', dismiss);
    window.addEventListener('keydown', key);
    return () => {
      window.removeEventListener('pointerdown', dismiss);
      window.removeEventListener('keydown', key);
    };
  }, [show]);
  return (
    <header className="studioHeader">
      <h1>
        <svg
          viewBox="0 0 44 34"
          aria-hidden="true"
          fill="none"
          stroke="currentColor"
          strokeWidth="2.6"
          strokeLinecap="round"
        >
          <path d="M2 17Q22 -7 42 17Q22 41 2 17Z" />
          <circle cx="22" cy="17" r="8" />
          <circle cx="22" cy="17" r="3.8" stroke="none" fill="currentColor" />
          <path d="M22 0V3 M11 2L13 5 M33 2L31 5 M11 32L13 29 M33 32L31 29 M22 31V34" />
        </svg>
        UNCANNY EYE <small>V8</small>
      </h1>
      <div className="models" role="group" aria-label="Анатомия глаза">
        {models.map(([id, title, Icon], i) => (
          <button
            key={id}
            aria-pressed={id === anatomy}
            aria-keyshortcuts={String(i + 1)}
            title={`${title} (${i + 1})`}
            onClick={() => onAnatomy(id)}
          >
            <Icon />
            {title}
          </button>
        ))}
      </div>
      <nav aria-label="Инструменты">
        {onBack && (
          <button className="backToAgent" title="Вернуться в агентскую среду (Esc)" onClick={onBack}>
            <ChevronLeft />
            <span>Агент</span>
          </button>
        )}
        {openInspector && (
          <button title="Открыть инспектор" onClick={openInspector}>
            <PanelRightOpen />
          </button>
        )}
        <button title="Консоль" aria-pressed={consoleOpen} onClick={toggleConsole}>
          <Terminal />
          <span>Консоль</span>
        </button>
        <button title="Агентский API" onClick={openApi}>
          <CodeXml />
          <span>API</span>
        </button>
        <button title="Горячие клавиши" onClick={openHelp}>
          <Keyboard />
        </button>
        <b className="rule" />
        <div
          ref={menu}
          className="exportMenu"
          onBlur={(e) => {
            if (!e.currentTarget.contains(e.relatedTarget)) setShow(false);
          }}
        >
          <button className="export" aria-label="Экспорт" aria-expanded={show} onClick={() => setShow(!show)}>
            <Download />
            <span>Экспорт</span>
            <ChevronDown />
          </button>
          {show && (
            <div className="formats">
              {formats.map(([kind, label]) => (
                <button
                  key={kind}
                  onClick={() => {
                    setShow(false);
                    onExport(kind);
                  }}
                >
                  {label}
                </button>
              ))}
            </div>
          )}
        </div>
      </nav>
    </header>
  );
}

type SceneProps = {
  controller: EyeController;
  config: EyeConfig;
  telemetry: EyeTelemetry;
  gaze: boolean;
  onGaze: () => void;
  onZen: () => void;
  onShot: () => void;
};
export function SceneTools({ controller, config, telemetry, gaze, onGaze, onZen, onShot }: SceneProps) {
  const pixel = config.renderMode === 'pixel';
  const paused = controller.isPaused();
  const zoom = (amount: number) =>
    controller.setConfig({
      zoom: Math.min(2, Math.max(0.55, Math.round((config.zoom + amount) * 100) / 100)),
    });
  return (
    <>
      <div className="displayChoice" role="group" aria-label="Режим рендера">
        <button aria-pressed={!pixel} onClick={() => controller.setRenderMode('ascii')}>
          <TextCursorInput />
          ASCII
        </button>
        <button
          aria-pressed={pixel && config.pixelMode === 'halfblock'}
          onClick={() => controller.setConfig({ renderMode: 'pixel', pixelMode: 'halfblock' })}
        >
          <Grid2x2 />
          Pixel
        </button>
        <button
          aria-pressed={pixel && config.pixelMode === 'hd'}
          onClick={() => controller.setConfig({ renderMode: 'pixel', pixelMode: 'hd' })}
        >
          <Scan />
          HD
        </button>
      </div>
      <div className="hud" title="Частота кадров и время рендера">
        <svg viewBox="0 0 75 24" width="75" height="24">
          <polyline
            stroke="#63e1af"
            fill="none"
            strokeWidth="1.4"
            points={telemetry.samples
              ?.map(
                (v, i) =>
                  `${75 - ((telemetry.samples?.length || 1) - 1 - i) * 1.5},${22 - Math.min(20, v * 0.42)}`,
              )
              .join(' ')}
          />
        </svg>
        <i className={paused ? 'stopped' : ''} />
        {paused ? 'ПАУЗА' : `${telemetry.fps} FPS`}
        <b />
        {telemetry.frameMs.toFixed(1)} ms
      </div>
      <div className="stateTag">
        <span /> {EMOTIONS[config.emotion].label}
      </div>
      <div className="playbar">
        <button title={paused ? 'Продолжить' : 'Пауза'} onClick={() => controller.setPaused(!paused)}>
          {paused ? <Play fill="currentColor" /> : <Pause fill="currentColor" />}
        </button>
        <button
          title="Перезапустить анимацию (R)"
          onClick={() => {
            controller.setPaused(false);
            controller.reboot();
          }}
        >
          <RotateCcw />
        </button>
        <b className="rule" />
        <button title="Уменьшить" onClick={() => zoom(-0.1)}>
          <Minus />
        </button>
        <button className="zoomVal" title="Сбросить масштаб" onClick={() => controller.setConfig({ zoom: 1 })}>
          {Math.round(config.zoom * 100)}%
        </button>
        <button title="Увеличить" onClick={() => zoom(0.1)}>
          <Plus />
        </button>
        <b className="rule" />
        <button aria-pressed={gaze} title="Направление взгляда (G)" onClick={onGaze}>
          <Crosshair />
        </button>
      </div>
      <div className="sceneRight">
        <button title="Снимок PNG" onClick={onShot}>
          <Camera />
        </button>
        <button title="На весь экран (Z)" onClick={onZen}>
          <Maximize />
        </button>
      </div>
    </>
  );
}

const order = [4, 10, 5, 0, 14, 2, 1, 6, 7, 3, 8, 9, 11, 12, 13, 15];
const names = [
  'Лазурная ария',
  'Глициния',
  'Сакура',
  'Оникс и топаз',
  'Стальной охотник',
  'Янтарный волк',
  'Изумруд',
  'Ярость',
  'Образец 1977',
  'Каракатица',
  'Биосвечение',
  'Офорт',
  'Опал',
  'Серебро',
  'Хищник',
  'Янтарный CRT',
];
export const Presets = memo(
  function Presets({
    controller,
    config,
    openAll,
  }: {
    controller: EyeController;
    config: EyeConfig;
    openAll: () => void;
  }) {
    const track = useRef<HTMLDivElement>(null);
    const current = order.findIndex((i) => {
      const p = BUILTIN_PRESETS[i];
      return (
        p.anatomy === config.anatomy &&
        p.iris === config.iris &&
        (!p.skin || p.skin === config.skin) &&
        (!p.organism || p.organism === config.organism) &&
        p.colorMode === config.colorMode
      );
    });
    const scroll = (dir: number) => {
      const el = track.current;
      if (!el) return;
      const max = el.scrollWidth - el.clientWidth;
      const left =
        dir > 0 && el.scrollLeft >= max - 1
          ? 0
          : dir < 0 && el.scrollLeft < 1
            ? max
            : el.scrollLeft + dir * (el.clientWidth + 10);
      el.scrollTo({ left });
    };
    const apply = (index: number) => {
      controller.applyPreset(BUILTIN_PRESETS[order[index]].id);
      track.current?.children[index]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    };
    return (
      <section className="presets">
        <div className="stripHead">
          <Layers3 />
          <button onClick={openAll} title="Управление пресетами">
            Пресеты <small>{order.length}</small>
          </button>
          <button
            className="shuffle"
            title="Случайный пресет"
            onClick={() => apply((current + 1 + Math.floor(Math.random() * (order.length - 1))) % order.length)}
          >
            <Shuffle />
            <span>Случайный</span>
          </button>
          <button title="Предыдущие пресеты" onClick={() => scroll(-1)}>
            <ChevronLeft />
          </button>
          <button title="Следующие пресеты" onClick={() => scroll(1)}>
            <ChevronRight />
          </button>
        </div>
        <div ref={track} className="track">
          {order.map((i, k) => {
            const p = BUILTIN_PRESETS[i];
            return (
              <button key={p.id} aria-pressed={current === k} title={p.name} onClick={() => apply(k)}>
                <EyeThumbnail
                  controller={controller}
                  cacheKey={`strip:${p.id}`}
                  anatomy={p.anatomy}
                  emotion={p.emotion}
                  iris={p.iris}
                  skin={p.skin}
                  organism={p.organism}
                  pupilShape={p.pupilShape}
                  colorMode={p.colorMode}
                  width={176}
                  height={100}
                  zoom={p.anatomy === 'entity' ? 1.17 : 1.32}
                  alt=""
                />
                {current === k && (
                  <i>
                    <Check />
                  </i>
                )}
                <span>{names[i]}</span>
              </button>
            );
          })}
        </div>
      </section>
    );
  },
  (a, b) =>
    a.controller === b.controller &&
    a.openAll === b.openAll &&
    a.config.anatomy === b.config.anatomy &&
    a.config.iris === b.config.iris &&
    a.config.skin === b.config.skin &&
    a.config.organism === b.config.organism &&
    a.config.colorMode === b.config.colorMode,
);
