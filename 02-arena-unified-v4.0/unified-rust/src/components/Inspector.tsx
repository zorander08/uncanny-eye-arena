import { useMemo, useRef, useState } from 'react';
import {
  Activity,
  ArrowRight,
  BookmarkPlus,
  Code2,
  Dices,
  Download,
  Droplets,
  Eye,
  Flame,
  Grid3x3,
  Heart,
  LayoutGrid,
  Palette,
  Pause,
  Play,
  RotateCcw,
  SlidersHorizontal,
  Sparkles,
  Trash2,
  Upload,
  X,
  Zap,
} from 'lucide-react';
import {
  ANATOMIES,
  ANATOMY_LIST,
  BACKDROP_LIST,
  BEHAVIOR_MODES,
  BUILTIN_PRESETS,
  CELL_FILLS,
  COLOR_MODE_LIST,
  compileCustomRamp,
  CUSTOM_GLYPH_PRESETS,
  DEFAULT_ANATOMY_PARAMS,
  DEFAULT_CONFIG,
  EMOTION_LIST,
  EMOTIONS,
  HEART_COLOR_SWATCHES,
  IRIS_LIST,
  LASH_COLOR_LIST,
  ORGANISM_LIST,
  PUPIL_SHAPES,
  RENDER_MODE_LIST,
  SKIN_LIST,
  type AnatomyId,
  type CustomSkinPreset,
  type EyeConfig,
  type EyeController,
  type EyePreset,
  type EyeTelemetry,
  type InspectorTab,
  type PupilShapeMode,
} from '../eye';
import type { ExportKind } from './ApiModal';
import { EyeThumbnail } from './EyeThumbnail';
import { GazePad } from './GazePad';
import { Accordion, SectionLabel, Segmented, SliderRow, ToggleRow } from './ui';

interface InspectorProps {
  controller: EyeController;
  config: EyeConfig;
  telemetry: EyeTelemetry;
  tab: InspectorTab;
  onTabChange: (tab: InspectorTab) => void;
  userPresets: EyePreset[];
  onPresetsChange: (presets: EyePreset[]) => void;
  customSkins: CustomSkinPreset[];
  onCustomSkinsChange: (skins: CustomSkinPreset[]) => void;
  paused: boolean;
  onTogglePause: () => void;
  onOpenApi: () => void;
  onExport: (kind: ExportKind) => void;
  onCloseMobile?: () => void;
  onNotify: (msg: string) => void;
}

const NAV_ITEMS: { id: InspectorTab; label: string; short: string; en: string; icon: typeof Eye }[] = [
  { id: 'overview', label: 'Обзор', short: 'Обзор', en: 'OVERVIEW', icon: LayoutGrid },
  { id: 'anatomy', label: 'Анатомия', short: 'Модель', en: 'ANATOMY', icon: Eye },
  { id: 'rendering', label: 'Рендеринг', short: 'Рендер', en: 'RENDERING', icon: Grid3x3 },
  { id: 'emotions', label: 'Эмоции', short: 'Эмоции', en: 'EMOTIONS', icon: Sparkles },
  { id: 'appearance', label: 'Внешний вид', short: 'Вид', en: 'APPEARANCE', icon: Palette },
  { id: 'animation', label: 'Анимация', short: 'Движ.', en: 'ANIMATION', icon: Activity },
  { id: 'customization', label: 'Кастомизация', short: 'Тюнинг', en: 'CUSTOMIZATION', icon: SlidersHorizontal },
];

function makePreviewConfig(id: AnatomyId, base: EyeConfig): EyeConfig {
  const meta = ANATOMIES[id];
  const isCurrent = base.anatomy === id;
  return {
    ...DEFAULT_CONFIG,
    anatomy: id,
    anatomyParams: base.anatomyParams,
    emotion: 'neutral',
    renderMode: 'pixel',
    pixelMode: 'halfblock',
    pixelAA: true,
    pixelDither: false,
    pixelGrid: false,
    colorMode: 'truecolor',
    backdrop: 'studio-halo',
    iris: isCurrent ? base.iris : meta.defaultIris,
    organism: isCurrent ? base.organism : meta.defaultOrganism,
    skin: base.skin,
    skinAdjust: base.skinAdjust,
    lashColor: base.lashColor,
    useCustomLash: base.useCustomLash,
    customLash: base.customLash,
    showFilaments: true,
    showSpores: false,
    light: 0.62,
  };
}

function makePresetPreviewConfig(patch: Partial<EyeConfig>): EyeConfig {
  return {
    ...DEFAULT_CONFIG,
    ...patch,
    renderMode: 'pixel',
    pixelMode: 'halfblock',
    pixelAA: true,
    pixelDither: false,
    backdrop: 'studio-halo',
    showSpores: false,
    anatomyParams: DEFAULT_CONFIG.anatomyParams,
    skinAdjust: { ...DEFAULT_CONFIG.skinAdjust, ...(patch.skinAdjust ?? {}) },
    loveDilation: { ...DEFAULT_CONFIG.loveDilation, ...(patch.loveDilation ?? {}) },
    heartPupil: { ...DEFAULT_CONFIG.heartPupil, ...(patch.heartPupil ?? {}) },
    rageSlit: { ...DEFAULT_CONFIG.rageSlit, ...(patch.rageSlit ?? {}) },
  };
}

export function Inspector({
  controller,
  config,
  telemetry,
  tab,
  onTabChange,
  userPresets,
  onPresetsChange,
  customSkins,
  onCustomSkinsChange,
  paused,
  onTogglePause,
  onOpenApi,
  onExport,
  onCloseMobile,
  onNotify,
}: InspectorProps) {
  const [hoverPreview, setHoverPreview] = useState(true);
  const [presetName, setPresetName] = useState('');
  const [skinName, setSkinName] = useState('');
  const [confirmReset, setConfirmReset] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const activeNav = NAV_ITEMS.find((n) => n.id === tab) ?? NAV_ITEMS[0];
  const activeEmotion = EMOTIONS[config.emotion];
  const isEntity = config.anatomy === 'entity';
  const isMasc = config.anatomy === 'masculine';
  const isFem = config.anatomy === 'feminine';
  const params = config.anatomyParams[config.anatomy];
  const defParams = DEFAULT_ANATOMY_PARAMS[config.anatomy];

  const primaryIrises = useMemo(() => {
    return IRIS_LIST.filter((ir) => ir.group === config.anatomy);
  }, [config.anatomy]);

  const otherIrises = useMemo(() => {
    return IRIS_LIST.filter((ir) => ir.group !== config.anatomy);
  }, [config.anatomy]);

  const compiledRamp = useMemo(
    () => compileCustomRamp(config.customGlyphs, config.customGlyphsAutoSort).join(''),
    [config.customGlyphs, config.customGlyphsAutoSort],
  );

  const selectTab = (next: InspectorTab) => {
    controller.setPreview(null);
    setConfirmReset(false);
    onTabChange(next);
  };

  const resetSection = () => {
    if (tab === 'anatomy' || tab === 'customization') {
      controller.resetAnatomy();
      onNotify(`Геометрия ${ANATOMIES[config.anatomy].label} сброшена`);
    } else if (tab === 'rendering') {
      controller.setConfig({
        renderMode: 'pixel',
        pixelMode: 'halfblock',
        pixelAA: true,
        pixelDither: true,
        pixelGrid: false,
        cellFill: 'veil',
        density: 1.0,
        zoom: 1.0,
        customGlyphs: DEFAULT_CONFIG.customGlyphs,
        customGlyphsAutoSort: true,
        customGlyphsInvert: false,
        customGlyphsContours: true,
      });
      onNotify('Рендеринг сброшен');
    } else if (tab === 'emotions') {
      controller.setConfig({
        emotion: 'neutral',
        intensity: 0.9,
        autoReturn: false,
        loveDilation: { ...DEFAULT_CONFIG.loveDilation },
        heartPupil: { ...DEFAULT_CONFIG.heartPupil },
        rageSlit: { ...DEFAULT_CONFIG.rageSlit },
      });
      onNotify('Эмоции и параметры зрачка сброшены');
    } else if (tab === 'appearance') {
      controller.setConfig({
        iris: ANATOMIES[config.anatomy].defaultIris,
        organism: ANATOMIES[config.anatomy].defaultOrganism,
        skin: 'porcelain',
        skinAdjust: { ...DEFAULT_CONFIG.skinAdjust },
        lashColor: 'obsidian',
        useCustomLash: false,
        colorMode: 'truecolor',
        backdrop: 'auto',
        brightness: 1.0,
        contrast: 1.0,
        saturation: 1.0,
        reflections: 1.0,
        detail: 1.0,
        light: 0.58,
      });
      onNotify('Внешний вид сброшен');
    } else if (tab === 'animation') {
      controller.setConfig({
        behavior: 'follow',
        speed: 1.0,
        blinkRate: 1.0,
        organicity: 0.78,
        smoothness: 1.0,
        pupilScale: 1.0,
        showFilaments: true,
        showSpores: true,
      });
      onNotify('Параметры анимации сброшены');
    }
  };

  const handleImportJson = (file: File) => {
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result)) as Partial<EyeConfig>;
        controller.setConfig(parsed);
        onNotify('Конфигурация JSON импортирована');
      } catch {
        onNotify('Ошибка чтения JSON-файла');
      }
    };
    reader.readAsText(file);
  };

  const pct = (v: number) => `${Math.round(v * 100)}%`;
  const mul = (v: number) => `${v.toFixed(2)}×`;
  const deg = (v: number) => `${v > 0 ? '+' : ''}${Math.round(v)}°`;
  const sgn = (v: number) => `${v > 0 ? '+' : ''}${Math.round(v * 100)}%`;

  const skinKey = `${config.skin}-${config.skinAdjust.useCustom ? config.skinAdjust.customBase : ''}-${config.skinAdjust.brightness.toFixed(2)}-${config.skinAdjust.hueShift}`;

  return (
    <aside
      className="flex h-full w-full flex-col border-white/[0.075] bg-[#0a0c10]/94 backdrop-blur-xl lg:w-[404px] lg:flex-row lg:border-l"
      onMouseLeave={() => controller.setPreview(null)}
    >
      {/* Mobile / tablet horizontal tab strip */}
      <nav
        aria-label="Разделы настроек"
        className="no-scrollbar flex shrink-0 items-center gap-1 overflow-x-auto border-b border-white/[0.07] bg-[#080a0d] px-2.5 py-2 lg:hidden"
      >
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = item.id === tab;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => selectTab(item.id)}
              className={`flex shrink-0 items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[11.5px] font-medium transition-colors ${
                active
                  ? 'bg-[#d8b87c]/16 text-[#f0d5a0] ring-1 ring-[#d8b87c]/40'
                  : 'text-white/55 hover:bg-white/[0.05] hover:text-white/85'
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span>{item.short}</span>
            </button>
          );
        })}
      </nav>

      {/* Main scrollable inspector column */}
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <header className="flex shrink-0 items-center justify-between gap-2 border-b border-white/[0.07] px-4 py-3">
          <div className="min-w-0">
            <div className="font-mono-raw text-[9.5px] tracking-[0.18em] text-[#d8b87c]/80">
              {activeNav.en}
            </div>
            <h2 className="truncate text-[15px] font-semibold tracking-[-0.01em] text-[#f2eee7]">
              {activeNav.label}
            </h2>
          </div>
          <div className="flex items-center gap-1.5">
            {tab !== 'overview' && (
              <button
                type="button"
                onClick={resetSection}
                title="Сбросить этот раздел"
                className="flex items-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-1.5 text-[11px] text-white/60 transition-colors hover:border-white/20 hover:text-white"
              >
                <RotateCcw className="h-3 w-3" />
                <span>Сброс</span>
              </button>
            )}
            {onCloseMobile && (
              <button
                type="button"
                onClick={onCloseMobile}
                aria-label="Скрыть панель"
                className="flex h-7 w-7 items-center justify-center rounded-lg border border-white/[0.08] text-white/55 transition-colors hover:border-white/20 hover:text-white lg:hidden"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </header>

        <div key={tab} className="ui-scroll panel-in min-h-0 flex-1 space-y-5 overflow-y-auto px-4 py-4">
          {/* ===================================================== OVERVIEW */}
          {tab === 'overview' && (
            <>
              <div className="space-y-2">
                <SectionLabel
                  action={
                    <button
                      type="button"
                      onClick={() => selectTab('anatomy')}
                      className="flex items-center gap-0.5 text-[11px] text-[#d8b87c]/85 hover:text-[#f0d5a0]"
                    >
                      Подробнее <ArrowRight className="h-3 w-3" />
                    </button>
                  }
                >
                  Анатомический профиль
                </SectionLabel>
                <div className="grid grid-cols-3 gap-2">
                  {ANATOMY_LIST.map((m) => {
                    const active = config.anatomy === m.id;
                    const pCfg = makePreviewConfig(m.id, config);
                    return (
                      <button
                        key={m.id}
                        type="button"
                        onClick={() => controller.setAnatomy(m.id)}
                        className={`group overflow-hidden rounded-xl border text-left transition-all ${
                          active
                            ? 'border-[#d8b87c]/80 bg-[#d8b87c]/[0.08] shadow-[0_0_0_1px_rgba(216,184,124,0.2)]'
                            : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20 hover:bg-white/[0.04]'
                        }`}
                      >
                        <EyeThumbnail
                          config={pCfg}
                          cacheKey={`ov-${m.id}-${pCfg.iris}-${pCfg.organism}-${skinKey}-${pCfg.lashColor}`}
                          width={140}
                          height={76}
                          zoom={1.08}
                          className="h-14 w-full"
                          alt={m.label}
                        />
                        <div className="px-2 py-1.5">
                          <div className={`truncate text-[11.5px] font-medium ${active ? 'text-[#f3d9a4]' : 'text-[#e2ded6]'}`}>
                            {m.label}
                          </div>
                          <div className="truncate text-[9.5px] text-white/40">{m.short}</div>
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <div className="text-[10px] uppercase tracking-[0.14em] text-white/40">Активная эмоция</div>
                    <div className="mt-1 flex items-center gap-2">
                      <span
                        className="h-2 w-2 rounded-full"
                        style={{ backgroundColor: activeEmotion.accent, boxShadow: `0 0 8px ${activeEmotion.accent}` }}
                      />
                      <span className="text-[14px] font-semibold text-[#f3efe8]">{activeEmotion.label}</span>
                      <span className="text-[11px] text-white/40">{activeEmotion.en}</span>
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => selectTab('emotions')}
                    className="rounded-md border border-white/[0.08] px-2 py-1 text-[10.5px] text-white/60 hover:border-white/20 hover:text-white"
                  >
                    Все 12
                  </button>
                </div>
                <p className="mt-1.5 text-[11.5px] leading-snug text-white/50">{activeEmotion.cue}</p>
                <div className="mt-3">
                  <SliderRow
                    label="Интенсивность"
                    value={config.intensity}
                    min={0}
                    max={1}
                    step={0.01}
                    defaultValue={0.9}
                    accent={activeEmotion.accent}
                    format={pct}
                    onChange={(v) => controller.setIntensity(v)}
                  />
                </div>
                <div className="mt-2.5 flex flex-wrap gap-1.5">
                  {EMOTION_LIST.map((em) => {
                    const active = config.emotion === em.id;
                    return (
                      <button
                        key={em.id}
                        type="button"
                        onClick={() => controller.setEmotion(em.id)}
                        className={`flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] transition-all ${
                          active
                            ? 'border-[#d8b87c]/75 bg-[#d8b87c]/16 font-medium text-[#f6e2b8]'
                            : 'border-white/[0.07] bg-black/25 text-white/60 hover:border-white/20 hover:text-white'
                        }`}
                      >
                        <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: em.accent }} />
                        <span>{em.label}</span>
                        {em.badge && <span className="text-[10px] text-[#ff6fa7]">{em.badge}</span>}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="space-y-2">
                <SectionLabel
                  action={
                    <button
                      type="button"
                      onClick={() => selectTab('rendering')}
                      className="flex items-center gap-0.5 text-[11px] text-[#d8b87c]/85 hover:text-[#f0d5a0]"
                    >
                      Все 9 <ArrowRight className="h-3 w-3" />
                    </button>
                  }
                >
                  Режим отображения
                </SectionLabel>
                <Segmented
                  value={
                    config.renderMode === 'pixel'
                      ? 'pixel'
                      : config.renderMode === 'extended'
                        ? 'extended'
                        : config.renderMode === 'fullcolor-ascii'
                          ? 'fullcolor-ascii'
                          : 'ascii'
                  }
                  options={[
                    { value: 'pixel', label: 'Pixel RGB' },
                    { value: 'ascii', label: 'ASCII' },
                    { value: 'extended', label: 'Unicode' },
                    { value: 'fullcolor-ascii', label: 'Color' },
                  ]}
                  onChange={(v) => controller.setRenderMode(v)}
                />
              </div>

              <div className="space-y-2">
                <SectionLabel
                  action={
                    <button
                      type="button"
                      onClick={() => selectTab('customization')}
                      className="flex items-center gap-0.5 text-[11px] text-[#d8b87c]/85 hover:text-[#f0d5a0]"
                    >
                      Пресеты <ArrowRight className="h-3 w-3" />
                    </button>
                  }
                >
                  Быстрые образы
                </SectionLabel>
                <div className="grid grid-cols-2 gap-2">
                  {BUILTIN_PRESETS.slice(0, 6).map((pr) => (
                    <button
                      key={pr.id}
                      type="button"
                      onClick={() => {
                        controller.applyPreset(pr.id);
                        onNotify(`Применён «${pr.label}»`);
                      }}
                      className="flex items-center gap-2.5 overflow-hidden rounded-xl border border-white/[0.07] bg-white/[0.02] p-1.5 text-left transition-all hover:border-[#d8b87c]/55 hover:bg-white/[0.045]"
                    >
                      <EyeThumbnail
                        config={makePresetPreviewConfig(pr.patch)}
                        cacheKey={`pr-${pr.id}`}
                        width={84}
                        height={52}
                        zoom={1.12}
                        className="h-10 w-14 shrink-0 rounded-lg"
                        alt={pr.label}
                      />
                      <div className="min-w-0">
                        <div className="truncate text-[11px] font-medium text-[#ece8e1]">{pr.label}</div>
                        <div className="truncate text-[9.5px] text-white/40">{pr.en}</div>
                      </div>
                    </button>
                  ))}
                </div>
              </div>

              <div className="grid grid-cols-4 gap-1.5 rounded-xl border border-white/[0.06] bg-black/30 p-2.5 font-mono-raw text-[10px]">
                <div>
                  <div className="text-[8.5px] uppercase text-white/35">Ядро</div>
                  <div className="text-[#d8b87c]">WASM</div>
                </div>
                <div>
                  <div className="text-[8.5px] uppercase text-white/35">FPS</div>
                  <div className="tabular-nums text-white/80">{Math.round(telemetry.fps)}</div>
                </div>
                <div>
                  <div className="text-[8.5px] uppercase text-white/35">Кадр</div>
                  <div className="tabular-nums text-white/80">{telemetry.frameMs.toFixed(1)}ms</div>
                </div>
                <div>
                  <div className="text-[8.5px] uppercase text-white/35">Зрачок</div>
                  <div className="tabular-nums text-white/80">{Math.round(telemetry.pupil * 100)}%</div>
                </div>
              </div>
            </>
          )}

          {/* ===================================================== ANATOMY */}
          {tab === 'anatomy' && (
            <>
              <div className="space-y-2.5">
                <SectionLabel>Три независимые модели</SectionLabel>
                {ANATOMY_LIST.map((m) => {
                  const active = config.anatomy === m.id;
                  const pCfg = makePreviewConfig(m.id, config);
                  return (
                    <button
                      key={m.id}
                      type="button"
                      onClick={() => controller.setAnatomy(m.id)}
                      className={`flex w-full items-stretch gap-3 overflow-hidden rounded-xl border p-2.5 text-left transition-all ${
                        active
                          ? 'border-[#d8b87c]/80 bg-[#d8b87c]/[0.08]'
                          : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20'
                      }`}
                    >
                      <EyeThumbnail
                        config={pCfg}
                        cacheKey={`an-${m.id}-${pCfg.iris}-${pCfg.organism}-${skinKey}-${pCfg.lashColor}`}
                        width={160}
                        height={96}
                        zoom={1.06}
                        className="h-20 w-28 shrink-0 rounded-lg"
                        alt={m.label}
                      />
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center justify-between gap-2">
                          <span className="text-[13px] font-semibold text-[#f3efe8]">{m.label}</span>
                          <span className="rounded bg-white/[0.06] px-1.5 py-0.5 font-mono-raw text-[9px] text-[#e5ca94]">
                            {m.source}
                          </span>
                        </div>
                        <p className="mt-1 line-clamp-2 text-[10.5px] leading-snug text-white/50">{m.desc}</p>
                        <div className="mt-1.5 flex flex-wrap gap-1">
                          {m.traits.map((tr) => (
                            <span key={tr} className="rounded bg-black/35 px-1.5 py-0.5 text-[9.5px] text-white/55">
                              {tr}
                            </span>
                          ))}
                        </div>
                      </div>
                    </button>
                  );
                })}
              </div>

              <ToggleRow
                label="Подбирать радужку при смене профиля"
                hint="Автоматически ставит steel для Masculine и cerulean-aria для Feminine"
                checked={config.syncAnatomyLook}
                onChange={(v) => controller.setConfig({ syncAnatomyLook: v })}
              />

              <div className="space-y-2">
                <SectionLabel>Форма зрачка ({ANATOMIES[config.anatomy].label})</SectionLabel>
                <div className="grid grid-cols-3 gap-1.5">
                  {PUPIL_SHAPES.map((ps) => {
                    const active = params.pupilShape === ps.id;
                    return (
                      <button
                        key={ps.id}
                        type="button"
                        onClick={() => controller.setAnatomyParams({ pupilShape: ps.id as PupilShapeMode })}
                        className={`rounded-lg border px-2 py-1.5 text-[11px] font-medium transition-colors ${
                          active
                            ? 'border-[#d8b87c]/80 bg-[#d8b87c]/16 text-[#f4dfb6]'
                            : 'border-white/[0.07] bg-white/[0.02] text-white/60 hover:border-white/20 hover:text-white'
                        }`}
                      >
                        {ps.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              <Accordion title="Пропорции и веки" subtitle="Ширина, высота, наклон, складка" defaultOpen>
                <SliderRow label="Ширина глаза" value={params.eyeWidth} min={0.75} max={1.25} defaultValue={defParams.eyeWidth} format={mul} onChange={(v) => controller.setAnatomyParams({ eyeWidth: v })} />
                <SliderRow label="Высота раскрытия" value={params.eyeHeight} min={0.7} max={1.3} defaultValue={defParams.eyeHeight} format={mul} onChange={(v) => controller.setAnatomyParams({ eyeHeight: v })} />
                <SliderRow label="Наклон уголков (canthal tilt)" value={params.canthalTilt} min={-0.18} max={0.32} defaultValue={defParams.canthalTilt} format={sgn} onChange={(v) => controller.setAnatomyParams({ canthalTilt: v })} />
                <SliderRow label="Глубина нависания века" value={params.hoodDepth} min={0} max={1.5} defaultValue={defParams.hoodDepth} format={pct} onChange={(v) => controller.setAnatomyParams({ hoodDepth: v })} />
                <SliderRow label="Высота складки века" value={params.creaseHeight} min={0.5} max={1.6} defaultValue={defParams.creaseHeight} format={pct} onChange={(v) => controller.setAnatomyParams({ creaseHeight: v })} />
              </Accordion>

              <Accordion title="Радужка и капилляры" subtitle="Размер, овал, сияние, лимб" defaultOpen>
                <SliderRow label="Размер радужки" value={params.irisSize} min={0.75} max={1.28} defaultValue={defParams.irisSize} format={mul} onChange={(v) => controller.setAnatomyParams({ irisSize: v })} />
                <SliderRow label="Вытянутость по вертикали" value={params.irisOval} min={0.85} max={1.22} defaultValue={defParams.irisOval} format={mul} onChange={(v) => controller.setAnatomyParams({ irisOval: v })} />
                <SliderRow label="Свечение / каустика" value={params.irisGlow} min={0.2} max={1.8} defaultValue={defParams.irisGlow} format={pct} onChange={(v) => controller.setAnatomyParams({ irisGlow: v })} />
                <SliderRow label="Контраст лимба" value={params.limbusStrength} min={0.3} max={1.5} defaultValue={defParams.limbusStrength} format={pct} onChange={(v) => controller.setAnatomyParams({ limbusStrength: v })} />
                {!isEntity && (
                  <SliderRow label="Капилляры склеры" value={params.capillaries} min={0} max={1.5} defaultValue={defParams.capillaries} format={pct} onChange={(v) => controller.setAnatomyParams({ capillaries: v })} />
                )}
              </Accordion>

              {!isEntity ? (
                <Accordion title="Ресницы, подводка и бровь" subtitle={isFem ? '11×5 пучки ресниц и стрелка v3' : 'Скульптурная бровь и ресницы v2'} defaultOpen={isFem || isMasc}>
                  <SliderRow label="Длина ресниц" value={params.lashLength} min={0} max={1.8} defaultValue={defParams.lashLength} format={pct} onChange={(v) => controller.setAnatomyParams({ lashLength: v })} />
                  <SliderRow label="Густота ресниц" value={params.lashDensity} min={0} max={1.6} defaultValue={defParams.lashDensity} format={pct} onChange={(v) => controller.setAnatomyParams({ lashDensity: v })} />
                  {isFem && (
                    <SliderRow label="Изгиб ресниц (curl)" value={params.lashCurl} min={0} max={1.6} defaultValue={defParams.lashCurl} format={pct} onChange={(v) => controller.setAnatomyParams({ lashCurl: v })} />
                  )}
                  <SliderRow label="Толщина подводки / стрелки" value={params.eyelinerWeight} min={0} max={1.6} defaultValue={defParams.eyelinerWeight} format={pct} onChange={(v) => controller.setAnatomyParams({ eyelinerWeight: v })} />
                  <ToggleRow label="Показывать бровь" checked={params.browVisible} onChange={(v) => controller.setAnatomyParams({ browVisible: v })} />
                  {params.browVisible && (
                    <>
                      <SliderRow label="Изгиб брови" value={params.browArch} min={-0.3} max={0.6} defaultValue={defParams.browArch} format={sgn} onChange={(v) => controller.setAnatomyParams({ browArch: v })} />
                      <SliderRow label="Толщина брови" value={params.browThickness} min={0.45} max={1.6} defaultValue={defParams.browThickness} format={pct} onChange={(v) => controller.setAnatomyParams({ browThickness: v })} />
                      <SliderRow label="Выраженность брови" value={params.browStrength} min={0.05} max={1.2} defaultValue={defParams.browStrength} format={pct} onChange={(v) => controller.setAnatomyParams({ browStrength: v })} />
                    </>
                  )}
                </Accordion>
              ) : (
                <Accordion title="Реснички и био-нити (Entity)" defaultOpen>
                  <SliderRow label="Длина ворсинок и нитей" value={params.lashLength} min={0} max={1.8} defaultValue={defParams.lashLength} format={pct} onChange={(v) => controller.setAnatomyParams({ lashLength: v })} />
                  <SliderRow label="Плотность ворсинок" value={params.lashDensity} min={0} max={1.5} defaultValue={defParams.lashDensity} format={pct} onChange={(v) => controller.setAnatomyParams({ lashDensity: v })} />
                </Accordion>
              )}
            </>
          )}

          {/* ===================================================== RENDERING */}
          {tab === 'rendering' && (
            <>
              <div className="space-y-2">
                <SectionLabel
                  action={
                    <label className="flex cursor-pointer items-center gap-1.5 text-[10.5px] text-white/45">
                      <input type="checkbox" checked={hoverPreview} onChange={(e) => setHoverPreview(e.target.checked)} className="accent-[#d8b87c]" />
                      Превью при наведении
                    </label>
                  }
                >
                  Метод рендеринга (единая сцена)
                </SectionLabel>
                <div className="space-y-1.5">
                  {RENDER_MODE_LIST.map((rm) => {
                    const active = config.renderMode === rm.id;
                    return (
                      <button
                        key={rm.id}
                        type="button"
                        onClick={() => controller.setRenderMode(rm.id)}
                        onMouseEnter={() => hoverPreview && controller.setPreview({ renderMode: rm.id })}
                        onMouseLeave={() => controller.setPreview(null)}
                        className={`flex w-full items-center justify-between gap-2 rounded-xl border px-3 py-2 text-left transition-all ${
                          active
                            ? 'border-[#d8b87c]/80 bg-[#d8b87c]/[0.1]'
                            : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20'
                        }`}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className={`text-[12px] font-medium ${active ? 'text-[#f4dfb6]' : 'text-[#eae6de]'}`}>{rm.label}</span>
                            {rm.badge && (
                              <span className="rounded bg-white/[0.08] px-1.5 py-0.5 font-mono-raw text-[8.5px] text-[#d8b87c]">
                                {rm.badge}
                              </span>
                            )}
                          </div>
                          <div className="truncate text-[10px] text-white/45">{rm.desc}</div>
                        </div>
                        <span className="font-mono-raw shrink-0 rounded bg-black/40 px-2 py-1 text-[10px] text-white/60">
                          {rm.sample}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              {config.renderMode === 'pixel' ? (
                <div className="space-y-3 rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                  <SectionLabel>Настройки Pixel RGB</SectionLabel>
                  <Segmented
                    value={config.pixelMode}
                    options={[
                      { value: 'halfblock', label: 'Half-Block ▀▄ 2×Y' },
                      { value: 'hd', label: 'HD Square Pixel' },
                    ]}
                    onChange={(v) => controller.setPixelOptions({ mode: v })}
                  />
                  <ToggleRow label="Сглаживание краёв (AA)" hint="Сохраняет резкость бликов и слёз" checked={config.pixelAA} onChange={(v) => controller.setPixelOptions({ aa: v })} />
                  <ToggleRow label="Дизеринг Байера 4×4" hint="Убирает ступеньки на мягких градиентах" checked={config.pixelDither} onChange={(v) => controller.setPixelOptions({ dither: v })} />
                  <ToggleRow label="Сетка ячеек" checked={config.pixelGrid} onChange={(v) => controller.setPixelOptions({ grid: v })} />
                </div>
              ) : (
                <div className="space-y-2">
                  <SectionLabel>Заливка фона ячеек (FG / BG)</SectionLabel>
                  <Segmented
                    value={config.renderMode === 'fullcolor-ascii' ? 'solid' : config.cellFill}
                    options={CELL_FILLS.map((f) => ({ value: f.id, label: f.label, hint: f.desc }))}
                    onChange={(v) => controller.setCellFill(v)}
                  />
                </div>
              )}

              {config.renderMode === 'custom' && (
                <div className="space-y-3 rounded-xl border border-[#d8b87c]/25 bg-[#d8b87c]/[0.04] p-3.5">
                  <SectionLabel>Пользовательский набор глифов</SectionLabel>
                  <input
                    type="text"
                    value={config.customGlyphs}
                    onChange={(e) => controller.setCustomGlyphs(e.target.value)}
                    placeholder=" .,:;-~=+*#%@"
                    className="font-mono-raw w-full rounded-lg border border-white/12 bg-black/45 px-3 py-2 text-[12px] text-[#f2eee7] outline-none focus:border-[#d8b87c]"
                  />
                  <div className="flex flex-wrap gap-1">
                    {CUSTOM_GLYPH_PRESETS.map((gp) => (
                      <button
                        key={gp.label}
                        type="button"
                        onClick={() => controller.setCustomGlyphs(gp.glyphs, { activate: true })}
                        className="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-0.5 text-[10px] text-white/65 hover:border-[#d8b87c]/50 hover:text-white"
                      >
                        {gp.label}
                      </button>
                    ))}
                  </div>
                  <ToggleRow label="Автосортировка по плотности" checked={config.customGlyphsAutoSort} onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { autoSort: v })} />
                  <ToggleRow label="Инвертировать шкалу" checked={config.customGlyphsInvert} onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { invert: v })} />
                  <ToggleRow label="Сохранять направленные контуры" checked={config.customGlyphsContours} onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { contours: v })} />
                  <div className="rounded-lg bg-black/40 px-2.5 py-1.5 font-mono-raw text-[10px] tracking-widest text-white/55">
                    {compiledRamp}
                  </div>
                </div>
              )}

              <div className="space-y-3 rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                <SectionLabel>Плотность и масштаб</SectionLabel>
                <SliderRow label="Плотность сетки" value={config.density} min={0.55} max={1.65} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ density: v })} />
                <SliderRow label="Масштаб (zoom)" value={config.zoom} min={0.55} max={2.0} defaultValue={1.0} format={mul} onChange={(v) => controller.setConfig({ zoom: v })} />
                <div className="flex items-center justify-between pt-1 font-mono-raw text-[10px] text-white/40">
                  <span>Сетка: {telemetry.cols}×{telemetry.rows}</span>
                  <span>Буфер: {telemetry.pixW}×{telemetry.pixH}</span>
                </div>
              </div>
            </>
          )}

          {/* ===================================================== EMOTIONS */}
          {tab === 'emotions' && (
            <>
              <div className="space-y-3 rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                <SliderRow
                  label="Интенсивность эмоции"
                  value={config.intensity}
                  min={0}
                  max={1}
                  step={0.01}
                  defaultValue={0.9}
                  accent={activeEmotion.accent}
                  format={pct}
                  onChange={(v) => controller.setIntensity(v)}
                />
                <ToggleRow label="Автовозврат в нейтраль" hint="Плавно успокаивается через 14 секунд" checked={config.autoReturn} onChange={(v) => controller.setConfig({ autoReturn: v })} />
                <div className="grid grid-cols-4 gap-1.5 pt-0.5">
                  <button type="button" onClick={() => controller.blink()} className="flex items-center justify-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] py-1.5 text-[10.5px] text-white/75 hover:border-white/25 hover:text-white">
                    <Eye className="h-3 w-3" /> Морг.
                  </button>
                  <button type="button" onClick={() => controller.blink({ double: true })} className="rounded-lg border border-white/[0.08] bg-white/[0.03] py-1.5 text-[10.5px] text-white/75 hover:border-white/25 hover:text-white">
                    2× Морг.
                  </button>
                  <button type="button" onClick={() => controller.triggerTear()} className="flex items-center justify-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] py-1.5 text-[10.5px] text-white/75 hover:border-white/25 hover:text-white">
                    <Droplets className="h-3 w-3 text-[#7ea2cc]" /> Слеза
                  </button>
                  <button type="button" onClick={() => controller.startle()} className="flex items-center justify-center gap-1 rounded-lg border border-white/[0.08] bg-white/[0.03] py-1.5 text-[10.5px] text-white/75 hover:border-white/25 hover:text-white">
                    <Zap className="h-3 w-3 text-[#e6c992]" /> Шок
                  </button>
                </div>
              </div>

              <div className="space-y-1.5">
                <SectionLabel>Все 12 состояний</SectionLabel>
                <div className="grid grid-cols-2 gap-1.5">
                  {EMOTION_LIST.map((em) => {
                    const active = config.emotion === em.id;
                    return (
                      <button
                        key={em.id}
                        type="button"
                        onClick={() => controller.setEmotion(em.id)}
                        onMouseEnter={() => hoverPreview && controller.setPreview({ emotion: em.id })}
                        onMouseLeave={() => controller.setPreview(null)}
                        className={`rounded-xl border p-2.5 text-left transition-all ${
                          active
                            ? 'border-[#d8b87c]/80 bg-[#d8b87c]/[0.1]'
                            : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20'
                        }`}
                      >
                        <div className="flex items-center justify-between gap-1.5">
                          <div className="flex min-w-0 items-center gap-1.5">
                            <span className="h-2 w-2 shrink-0 rounded-full" style={{ backgroundColor: em.accent }} />
                            <span className={`truncate text-[11.5px] font-medium ${active ? 'text-[#f5e1ba]' : 'text-[#eae6de]'}`}>
                              {em.label}
                            </span>
                          </div>
                          {em.badge && <span className="text-[11px] text-[#ff5a9a]">{em.badge}</span>}
                        </div>
                        <div className="mt-0.5 truncate text-[9.5px] text-white/40">{em.en}</div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Dedicated controls for Strongly in Love (Heart Pupil) */}
              <Accordion
                title="Strongly in Love — Сердце ♥"
                subtitle="Геометрический SDF-зрачок внутри радужки"
                badge="NEW"
                defaultOpen={config.emotion === 'strongly-in-love' || params.pupilShape === 'heart'}
              >
                <div className="flex items-center gap-1.5 text-[10.5px] text-[#ff88b8]">
                  <Heart className="h-3.5 w-3.5" />
                  <span>Работает в Pixel RGB и во всех режимах ASCII</span>
                </div>
                <ToggleRow
                  label="Включить сердцевидный зрачок"
                  checked={config.heartPupil.enabled}
                  onChange={(v) => controller.setHeartPupil({ enabled: v })}
                />
                <SliderRow label="Размер сердца" value={config.heartPupil.size} min={0.24} max={0.86} defaultValue={0.56} accent="#ff4f93" format={pct} onChange={(v) => controller.setHeartPupil({ size: v })} />
                <div className="space-y-1.5">
                  <div className="flex items-center justify-between text-[11.5px]">
                    <span className="text-[#d7d3cb]">Цвет сердца</span>
                    <span className="font-mono-raw text-[10.5px] text-white/45">{config.heartPupil.color}</span>
                  </div>
                  <div className="flex items-center gap-1.5">
                    {HEART_COLOR_SWATCHES.map((hex) => (
                      <button
                        key={hex}
                        type="button"
                        onClick={() => controller.setHeartPupil({ color: hex })}
                        className={`h-6 w-6 rounded-full transition-transform hover:scale-110 ${
                          config.heartPupil.color.toLowerCase() === hex ? 'ring-2 ring-[#f4efe6] ring-offset-1 ring-offset-[#0a0c10]' : 'ring-1 ring-white/15'
                        }`}
                        style={{ backgroundColor: hex }}
                      />
                    ))}
                    <input
                      type="color"
                      value={config.heartPupil.color}
                      onChange={(e) => controller.setHeartPupil({ color: e.target.value })}
                      className="eye-swatch ml-auto h-6 w-7"
                      title="Выбрать свой цвет"
                    />
                  </div>
                </div>
                <SliderRow label="Насыщенность / сила" value={config.heartPupil.intensity} min={0} max={1.5} defaultValue={1.0} accent="#ff4f93" format={pct} onChange={(v) => controller.setHeartPupil({ intensity: v })} />
                <SliderRow label="Интенсивность свечения" value={config.heartPupil.glowIntensity} min={0} max={2.0} defaultValue={1.2} accent="#ff4f93" format={pct} onChange={(v) => controller.setHeartPupil({ glowIntensity: v })} />
                <SliderRow label="Скорость пульсации" value={config.heartPupil.pulseSpeed} min={0.2} max={3.5} defaultValue={1.35} accent="#ff4f93" format={(v) => `${v.toFixed(1)} Гц`} onChange={(v) => controller.setHeartPupil({ pulseSpeed: v })} />
                <SliderRow label="Выраженность пульсации" value={config.heartPupil.pulseAmount} min={0} max={0.32} defaultValue={0.12} accent="#ff4f93" format={pct} onChange={(v) => controller.setHeartPupil({ pulseAmount: v })} />
              </Accordion>

              {/* Dedicated controls for Love / Affection dilation */}
              <Accordion
                title="Love / Affection — Расширение"
                subtitle="Почти полное заполнение радужки без выхода за лимб"
                defaultOpen={config.emotion === 'love'}
              >
                <SliderRow label="Максимальный размер зрачка" value={config.loveDilation.maxSize} min={0.48} max={0.89} defaultValue={0.82} accent="#f0b88a" format={pct} onChange={(v) => controller.setLoveDilation({ maxSize: v })} />
                <SliderRow label="Интенсивность расширения" value={config.loveDilation.intensity} min={0} max={1.5} defaultValue={1.0} accent="#f0b88a" format={pct} onChange={(v) => controller.setLoveDilation({ intensity: v })} />
              </Accordion>

              {/* Dedicated controls for Rage vertical cat-slit */}
              <Accordion
                title="Rage — Кошачья щель зрачка"
                subtitle="Плавное сужение реальной геометрии на всех профилях"
                defaultOpen={config.emotion === 'rage'}
              >
                <div className="flex items-center gap-1.5 text-[10.5px] text-[#e8796c]">
                  <Flame className="h-3.5 w-3.5" />
                  <span>Текущее сужение: {Math.round(telemetry.rageSlit * 100)}%</span>
                </div>
                <ToggleRow
                  label="Включить щель для Masculine и Feminine"
                  hint="У Entity активна всегда; здесь управляется человеческая анатомия"
                  checked={config.rageSlit.humanEnabled}
                  onChange={(v) => controller.setRageSlit({ humanEnabled: v })}
                />
                <SliderRow label="Сила сужения в Ярости" value={config.rageSlit.intensity} min={0} max={1.5} defaultValue={1.0} accent="#e05344" format={pct} onChange={(v) => controller.setRageSlit({ intensity: v })} />
              </Accordion>
            </>
          )}

          {/* ===================================================== APPEARANCE */}
          {tab === 'appearance' && (
            <>
              <div className="space-y-2.5">
                <SectionLabel action={<span className="text-[11px] text-white/55">{IRIS_LIST.find((i) => i.id === config.iris)?.label}</span>}>
                  Радужка · для {ANATOMIES[config.anatomy].label}
                </SectionLabel>
                <div className="grid grid-cols-6 gap-2">
                  {primaryIrises.map((ir) => {
                    const active = config.iris === ir.id;
                    return (
                      <button
                        key={ir.id}
                        type="button"
                        title={ir.label}
                        onClick={() => controller.setIris(ir.id)}
                        className={`aspect-square rounded-full transition-transform hover:scale-105 ${
                          active ? 'ring-2 ring-[#d8b87c] ring-offset-2 ring-offset-[#0a0c10]' : 'ring-1 ring-white/15'
                        }`}
                        style={{ background: `radial-gradient(circle at 50% 50%, #090b10 0 22%, ${ir.swatch} 28% 68%, ${ir.swatchAlt} 100%)` }}
                      />
                    );
                  })}
                </div>
                <Accordion title="Все остальные радужки (24 всего)" subtitle="Объединённые палитры v1, v2 и v3">
                  <div className="grid grid-cols-6 gap-2">
                    {otherIrises.map((ir) => {
                      const active = config.iris === ir.id;
                      return (
                        <button
                          key={ir.id}
                          type="button"
                          title={ir.label}
                          onClick={() => controller.setIris(ir.id)}
                          className={`aspect-square rounded-full transition-transform hover:scale-105 ${
                            active ? 'ring-2 ring-[#d8b87c] ring-offset-2 ring-offset-[#0a0c10]' : 'ring-1 ring-white/15'
                          }`}
                          style={{ background: `radial-gradient(circle at 50% 50%, #090b10 0 22%, ${ir.swatch} 28% 68%, ${ir.swatchAlt} 100%)` }}
                        />
                      );
                    })}
                  </div>
                </Accordion>
              </div>

              {isEntity ? (
                <div className="space-y-2">
                  <SectionLabel>Оболочка организма (Entity)</SectionLabel>
                  <div className="grid grid-cols-2 gap-1.5">
                    {ORGANISM_LIST.map((o) => {
                      const active = config.organism === o.id;
                      return (
                        <button
                          key={o.id}
                          type="button"
                          onClick={() => controller.setOrganism(o.id)}
                          className={`flex items-center gap-2 rounded-lg border px-2.5 py-2 text-[11px] transition-colors ${
                            active
                              ? 'border-[#d8b87c]/75 bg-[#d8b87c]/12 text-[#f4dfb6]'
                              : 'border-white/[0.07] bg-white/[0.02] text-white/65 hover:border-white/20'
                          }`}
                        >
                          <span className="h-3.5 w-3.5 shrink-0 rounded-full border border-white/20" style={{ backgroundColor: o.swatch }} />
                          <span className="truncate">{o.label}</span>
                        </button>
                      );
                    })}
                  </div>
                </div>
              ) : (
                <div className="space-y-3">
                  <div className="space-y-2 rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                    <SectionLabel
                      action={
                        <span className="text-[10.5px] text-white/55">
                          {config.skinAdjust.useCustom
                            ? config.skinAdjust.customBase
                            : SKIN_LIST.find((s) => s.id === config.skin)?.label}
                        </span>
                      }
                    >
                      Оттенок кожи век (best-eye + v3)
                    </SectionLabel>
                    <div className="grid grid-cols-5 gap-2">
                      {SKIN_LIST.map((sk) => {
                        const active = !config.skinAdjust.useCustom && config.skin === sk.id;
                        return (
                          <button
                            key={sk.id}
                            type="button"
                            title={`${sk.label} (${sk.en})`}
                            onClick={() => controller.setSkin(sk.id)}
                            className={`flex flex-col items-center gap-1 rounded-lg p-1 transition-colors ${
                              active ? 'bg-white/[0.08]' : 'hover:bg-white/[0.03]'
                            }`}
                          >
                            <span
                              className={`h-7 w-7 rounded-full transition-transform ${
                                active ? 'scale-105 ring-2 ring-[#d8b87c] ring-offset-2 ring-offset-[#0a0c10]' : 'ring-1 ring-white/20'
                              }`}
                              style={{ backgroundColor: sk.swatch }}
                            />
                            <span className="w-full truncate text-center text-[8.5px] text-white/45">
                              {sk.label.split(' ')[0]}
                            </span>
                          </button>
                        );
                      })}
                    </div>

                    <div className="flex items-center justify-between gap-2 border-t border-white/[0.06] pt-2.5">
                      <label className="flex items-center gap-2 text-[11px] text-white/65">
                        <input
                          type="color"
                          value={config.skinAdjust.customBase}
                          onChange={(e) => controller.setSkinAdjust({ useCustom: true, customBase: e.target.value })}
                          className="eye-swatch h-6 w-8"
                        />
                        <span>Свой базовый тон кожи</span>
                      </label>
                      <button
                        type="button"
                        onClick={() => controller.resetSkinAdjust()}
                        className="text-[10px] text-white/45 hover:text-[#d8b87c]"
                      >
                        Сброс тона
                      </button>
                    </div>

                    <div className="space-y-2 pt-1">
                      <SliderRow label="Оттенок (Hue)" value={config.skinAdjust.hueShift} min={-180} max={180} step={1} defaultValue={0} format={deg} onChange={(v) => controller.setSkinAdjust({ hueShift: v })} />
                      <SliderRow label="Яркость кожи" value={config.skinAdjust.brightness} min={0.25} max={1.75} defaultValue={1.0} format={pct} onChange={(v) => controller.setSkinAdjust({ brightness: v })} />
                      <SliderRow label="Насыщенность кожи" value={config.skinAdjust.saturation} min={0} max={2.0} defaultValue={1.0} format={pct} onChange={(v) => controller.setSkinAdjust({ saturation: v })} />
                      <SliderRow label="Температура (холод ↔ тепло)" value={config.skinAdjust.temperature} min={-1} max={1} defaultValue={0} format={sgn} onChange={(v) => controller.setSkinAdjust({ temperature: v })} />
                    </div>

                    <div className="space-y-1.5 border-t border-white/[0.06] pt-2.5">
                      <div className="flex gap-1.5">
                        <input
                          type="text"
                          value={skinName}
                          onChange={(e) => setSkinName(e.target.value)}
                          placeholder="Название своего оттенка…"
                          className="min-w-0 flex-1 rounded-lg border border-white/10 bg-black/40 px-2.5 py-1 text-[11px] text-[#ece8e1] placeholder:text-white/30 outline-none focus:border-[#d8b87c]"
                        />
                        <button
                          type="button"
                          onClick={() => {
                            const next = controller.saveCustomSkin(skinName);
                            onCustomSkinsChange(next);
                            setSkinName('');
                            onNotify('Оттенок кожи сохранён');
                          }}
                          className="flex items-center gap-1 rounded-lg border border-[#d8b87c]/50 bg-[#d8b87c]/14 px-2.5 py-1 text-[10.5px] text-[#f4dfb6] hover:bg-[#d8b87c]/24"
                        >
                          <BookmarkPlus className="h-3 w-3" /> Сохранить
                        </button>
                      </div>
                      {customSkins.length > 0 && (
                        <div className="flex flex-wrap gap-1.5 pt-1">
                          {customSkins.map((cs) => (
                            <div key={cs.id} className="flex items-center gap-1 rounded-full border border-white/10 bg-black/35 py-0.5 pl-1 pr-1.5">
                              <button
                                type="button"
                                onClick={() => controller.applyCustomSkin(cs)}
                                className="flex items-center gap-1.5 text-[10px] text-white/75 hover:text-white"
                              >
                                <span className="h-3.5 w-3.5 rounded-full border border-white/20" style={{ backgroundColor: cs.swatch }} />
                                <span>{cs.label}</span>
                              </button>
                              <button
                                type="button"
                                onClick={() => onCustomSkinsChange(controller.deleteCustomSkin(cs.id))}
                                className="text-white/30 hover:text-red-300"
                              >
                                <X className="h-2.5 w-2.5" />
                              </button>
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  </div>

                  <div className="space-y-2">
                    <SectionLabel
                      action={
                        <span className="text-[11px] text-white/55">
                          {config.useCustomLash ? config.customLash : LASH_COLOR_LIST.find((l) => l.id === config.lashColor)?.label}
                        </span>
                      }
                    >
                      Цвет ресниц и подводки
                    </SectionLabel>
                    <div className="flex items-center gap-1.5">
                      {LASH_COLOR_LIST.map((lc) => {
                        const active = !config.useCustomLash && config.lashColor === lc.id;
                        return (
                          <button
                            key={lc.id}
                            type="button"
                            title={lc.label}
                            onClick={() => controller.setLashColor(lc.id)}
                            className={`h-7 flex-1 rounded-lg border transition-all ${
                              active ? 'border-[#d8b87c] ring-1 ring-[#d8b87c]/60' : 'border-white/15 hover:border-white/35'
                            }`}
                            style={{ backgroundColor: lc.swatch }}
                          />
                        );
                      })}
                      <input
                        type="color"
                        value={config.customLash}
                        onChange={(e) => controller.setConfig({ useCustomLash: true, customLash: e.target.value })}
                        className="eye-swatch h-7 w-8 shrink-0"
                        title="Свой цвет ресниц"
                      />
                    </div>
                  </div>
                </div>
              )}

              <div className="space-y-2">
                <SectionLabel>Цветовая палитра (10 режимов)</SectionLabel>
                <div className="grid grid-cols-2 gap-1.5">
                  {COLOR_MODE_LIST.map((cm) => {
                    const active = config.colorMode === cm.id;
                    return (
                      <button
                        key={cm.id}
                        type="button"
                        onClick={() => controller.setColorMode(cm.id)}
                        onMouseEnter={() => hoverPreview && controller.setPreview({ colorMode: cm.id })}
                        onMouseLeave={() => controller.setPreview(null)}
                        className={`rounded-xl border p-2 text-left transition-all ${
                          active ? 'border-[#d8b87c]/80 bg-[#d8b87c]/10' : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20'
                        }`}
                      >
                        <div className="truncate text-[11px] font-medium text-[#eae6de]">{cm.label}</div>
                        <div
                          className="mt-1.5 h-1.5 w-full rounded-full"
                          style={{ background: `linear-gradient(90deg, ${cm.stops.join(',')})` }}
                        />
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="space-y-2">
                <SectionLabel>Фон сцены</SectionLabel>
                <div className="grid grid-cols-4 gap-1.5">
                  {BACKDROP_LIST.map((bd) => {
                    const active = config.backdrop === bd.id;
                    return (
                      <button
                        key={bd.id}
                        type="button"
                        onClick={() => controller.setBackdrop(bd.id)}
                        className={`flex items-center gap-1.5 rounded-lg border px-2 py-1.5 text-[10.5px] transition-colors ${
                          active ? 'border-[#d8b87c]/75 bg-[#d8b87c]/12 text-[#f4dfb6]' : 'border-white/[0.07] bg-white/[0.02] text-white/60 hover:border-white/20'
                        }`}
                      >
                        <span className="h-3 w-3 shrink-0 rounded-full border border-white/20" style={{ background: bd.swatch }} />
                        <span className="truncate">{bd.label}</span>
                      </button>
                    );
                  })}
                </div>
                {config.backdrop === 'custom' && (
                  <label className="flex items-center gap-2 pt-1 text-[11px] text-white/60">
                    <input type="color" value={config.customBg} onChange={(e) => controller.setConfig({ customBg: e.target.value })} className="eye-swatch h-6 w-8" />
                    <span className="font-mono-raw">{config.customBg}</span>
                  </label>
                )}
              </div>

              <Accordion title="Освещение и цветокоррекция" defaultOpen>
                <SliderRow label="Освещение (влияет на зрачок)" value={config.light} min={0} max={1} defaultValue={0.58} format={pct} onChange={(v) => controller.setConfig({ light: v })} />
                <SliderRow label="Блики и отражения" value={config.reflections} min={0} max={1.8} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ reflections: v })} />
                <SliderRow label="Детализация текстур" value={config.detail} min={0.3} max={1.6} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ detail: v })} />
                <SliderRow label="Яркость" value={config.brightness} min={0.6} max={1.45} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ brightness: v })} />
                <SliderRow label="Контраст" value={config.contrast} min={0.65} max={1.45} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ contrast: v })} />
                <SliderRow label="Насыщенность" value={config.saturation} min={0} max={1.7} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ saturation: v })} />
              </Accordion>
            </>
          )}

          {/* ===================================================== ANIMATION */}
          {tab === 'animation' && (
            <>
              <div className="space-y-2">
                <SectionLabel>Режим поведения</SectionLabel>
                <div className="grid grid-cols-2 gap-1.5">
                  {BEHAVIOR_MODES.map((bm) => {
                    const active = config.behavior === bm.id;
                    return (
                      <button
                        key={bm.id}
                        type="button"
                        onClick={() => controller.setBehavior(bm.id)}
                        className={`rounded-xl border p-2.5 text-left transition-all ${
                          active ? 'border-[#d8b87c]/80 bg-[#d8b87c]/10' : 'border-white/[0.07] bg-white/[0.02] hover:border-white/20'
                        }`}
                      >
                        <div className={`text-[11.5px] font-medium ${active ? 'text-[#f4dfb6]' : 'text-[#eae6de]'}`}>{bm.label}</div>
                        <div className="mt-0.5 line-clamp-1 text-[9.5px] text-white/40">{bm.desc}</div>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="space-y-2">
                <SectionLabel
                  action={
                    config.behavior === 'manual' && (
                      <button type="button" onClick={() => controller.lookAt(0, 0, { pin: true })} className="text-[10.5px] text-[#d8b87c] hover:underline">
                        В центр
                      </button>
                    )
                  }
                >
                  Трекпад взгляда
                </SectionLabel>
                <GazePad controller={controller} yaw={telemetry.yaw} pitch={telemetry.pitch} isManual={config.behavior === 'manual'} />
              </div>

              <div className="grid grid-cols-3 gap-1.5">
                <button
                  type="button"
                  onClick={onTogglePause}
                  className="flex items-center justify-center gap-1.5 rounded-xl border border-white/[0.08] bg-white/[0.03] py-2 text-[11px] text-white/80 hover:border-[#d8b87c]/50"
                >
                  {paused ? <Play className="h-3.5 w-3.5 text-[#d8b87c]" /> : <Pause className="h-3.5 w-3.5" />}
                  {paused ? 'Пуск' : 'Пауза'}
                </button>
                <button type="button" onClick={() => controller.blink({ double: true })} className="rounded-xl border border-white/[0.08] bg-white/[0.03] py-2 text-[11px] text-white/80 hover:border-white/25">
                  2× Моргнуть
                </button>
                <button type="button" onClick={() => controller.reboot()} className="rounded-xl border border-white/[0.08] bg-white/[0.03] py-2 text-[11px] text-white/80 hover:border-white/25">
                  Пробудить
                </button>
              </div>

              <div className="space-y-3 rounded-xl border border-white/[0.075] bg-white/[0.025] p-3.5">
                <SliderRow label="Скорость симуляции" value={config.speed} min={0.2} max={2.5} defaultValue={1.0} format={mul} onChange={(v) => controller.setConfig({ speed: v })} />
                <SliderRow label="Частота моргания" value={config.blinkRate} min={0} max={2.5} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ blinkRate: v })} />
                <SliderRow label="Органика и микродвижения" value={config.organicity} min={0} max={1.35} defaultValue={0.78} format={pct} onChange={(v) => controller.setConfig({ organicity: v })} />
                <SliderRow label="Плавность переходов" value={config.smoothness} min={0.4} max={2.0} defaultValue={1.0} format={mul} onChange={(v) => controller.setConfig({ smoothness: v })} />
                <SliderRow label="Общий масштаб зрачка" value={config.pupilScale} min={0.5} max={1.7} defaultValue={1.0} format={pct} onChange={(v) => controller.setConfig({ pupilScale: v })} />
                <ToggleRow label="Био-нити и реснички Entity" checked={config.showFilaments} onChange={(v) => controller.setConfig({ showFilaments: v })} />
                <ToggleRow label="Дрейфующие частицы / споры" checked={config.showSpores} onChange={(v) => controller.setConfig({ showSpores: v })} />
              </div>

              <div className="flex items-center gap-2 rounded-xl border border-white/[0.075] bg-white/[0.02] px-3 py-2">
                <span className="font-mono-raw text-[10.5px] text-white/45">SEED</span>
                <input
                  type="number"
                  value={config.seed}
                  onChange={(e) => controller.setSeed(parseInt(e.target.value || '0', 10))}
                  className="font-mono-raw min-w-0 flex-1 bg-transparent text-[11.5px] text-[#f2eee7] outline-none"
                />
                <button
                  type="button"
                  onClick={() => controller.setSeed(Math.floor(Math.random() * 999999))}
                  title="Случайный seed"
                  className="rounded-md border border-white/10 p-1 text-white/55 hover:border-[#d8b87c]/50 hover:text-[#d8b87c]"
                >
                  <Dices className="h-3.5 w-3.5" />
                </button>
              </div>
            </>
          )}

          {/* ===================================================== CUSTOMIZATION */}
          {tab === 'customization' && (
            <>
              <div className="space-y-2">
                <SectionLabel>Сохранить текущий пресет</SectionLabel>
                <div className="flex gap-1.5">
                  <input
                    type="text"
                    value={presetName}
                    onChange={(e) => setPresetName(e.target.value)}
                    placeholder="Название пресета…"
                    className="min-w-0 flex-1 rounded-xl border border-white/10 bg-black/40 px-3 py-2 text-[11.5px] text-[#f2eee7] placeholder:text-white/30 outline-none focus:border-[#d8b87c]"
                  />
                  <button
                    type="button"
                    onClick={() => {
                      const next = controller.savePreset(presetName);
                      onPresetsChange(next);
                      setPresetName('');
                      onNotify('Пресет сохранён');
                    }}
                    className="flex items-center gap-1.5 rounded-xl bg-[#d8b87c] px-3 py-2 text-[11.5px] font-medium text-[#141009] transition-colors hover:bg-[#e5c88f]"
                  >
                    <BookmarkPlus className="h-3.5 w-3.5" /> Сохранить
                  </button>
                </div>
              </div>

              {userPresets.length > 0 && (
                <div className="space-y-2">
                  <SectionLabel>Мои пресеты ({userPresets.length})</SectionLabel>
                  <div className="space-y-1.5">
                    {userPresets.map((up) => (
                      <div key={up.id} className="flex items-center gap-2 rounded-xl border border-white/[0.08] bg-white/[0.025] p-2">
                        <button
                          type="button"
                          onClick={() => {
                            controller.applyPreset(up.id);
                            onNotify(`Применён «${up.label}»`);
                          }}
                          className="min-w-0 flex-1 text-left text-[12px] text-[#ece8e1] hover:text-[#f4dfb6]"
                        >
                          {up.label}
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            onPresetsChange(controller.deletePreset(up.id));
                            onNotify('Пресет удалён');
                          }}
                          className="rounded p-1 text-white/35 hover:text-red-300"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              <div className="space-y-2">
                <SectionLabel>Галерея встроенных пресетов (12)</SectionLabel>
                <div className="grid grid-cols-2 gap-2">
                  {BUILTIN_PRESETS.map((pr) => (
                    <button
                      key={pr.id}
                      type="button"
                      onClick={() => {
                        controller.applyPreset(pr.id);
                        onNotify(`Применён «${pr.label}»`);
                      }}
                      className="overflow-hidden rounded-xl border border-white/[0.07] bg-white/[0.02] text-left transition-all hover:border-[#d8b87c]/60"
                    >
                      <EyeThumbnail
                        config={makePresetPreviewConfig(pr.patch)}
                        cacheKey={`gal-${pr.id}`}
                        width={140}
                        height={74}
                        zoom={1.08}
                        className="h-14 w-full"
                        alt={pr.label}
                      />
                      <div className="px-2 py-1.5">
                        <div className="truncate text-[11px] font-medium text-[#ece8e1]">{pr.label}</div>
                        <div className="truncate text-[9.5px] text-white/40">{pr.en}</div>
                      </div>
                    </button>
                  ))}
                </div>
              </div>

              <div className="space-y-2">
                <SectionLabel>Импорт и экспорт</SectionLabel>
                <div className="grid grid-cols-2 gap-1.5">
                  <button type="button" onClick={() => onExport('json')} className="flex items-center justify-center gap-1.5 rounded-xl border border-white/[0.08] bg-white/[0.03] py-2 text-[11px] text-white/75 hover:border-white/25 hover:text-white">
                    <Download className="h-3.5 w-3.5 text-[#d8b87c]" /> Экспорт JSON
                  </button>
                  <button type="button" onClick={() => fileRef.current?.click()} className="flex items-center justify-center gap-1.5 rounded-xl border border-white/[0.08] bg-white/[0.03] py-2 text-[11px] text-white/75 hover:border-white/25 hover:text-white">
                    <Upload className="h-3.5 w-3.5 text-[#d8b87c]" /> Импорт JSON
                  </button>
                  <button type="button" onClick={() => onExport('png')} className="rounded-xl border border-white/[0.08] bg-white/[0.03] py-1.5 text-[11px] text-white/65 hover:text-white">
                    Снимок PNG
                  </button>
                  <button type="button" onClick={() => onExport('ansi')} className="rounded-xl border border-white/[0.08] bg-white/[0.03] py-1.5 text-[11px] text-white/65 hover:text-white">
                    ANSI 24-bit
                  </button>
                </div>
                <input
                  ref={fileRef}
                  type="file"
                  accept="application/json"
                  className="hidden"
                  onChange={(e) => {
                    const f = e.target.files?.[0];
                    if (f) handleImportJson(f);
                    e.target.value = '';
                  }}
                />
              </div>

              <div className="pt-1">
                {!confirmReset ? (
                  <button
                    type="button"
                    onClick={() => setConfirmReset(true)}
                    className="flex w-full items-center justify-center gap-1.5 rounded-xl border border-white/[0.08] py-2 text-[11.5px] text-white/50 transition-colors hover:border-red-400/40 hover:text-red-300"
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                    Сбросить все настройки проекта
                  </button>
                ) : (
                  <div className="flex items-center gap-2 rounded-xl border border-red-400/35 bg-red-500/10 p-2">
                    <span className="flex-1 pl-1 text-[11px] text-red-200">Сбросить всё?</span>
                    <button type="button" onClick={() => setConfirmReset(false)} className="rounded-md px-2.5 py-1 text-[11px] text-white/70 hover:bg-white/10">
                      Отмена
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        controller.reset();
                        setConfirmReset(false);
                        onNotify('Все настройки сброшены');
                      }}
                      className="rounded-md bg-red-500/85 px-2.5 py-1 text-[11px] font-medium text-white hover:bg-red-500"
                    >
                      Сбросить
                    </button>
                  </div>
                )}
              </div>
            </>
          )}
        </div>

        <footer className="flex shrink-0 items-center justify-between border-t border-white/[0.06] px-4 py-2 text-[10.5px] text-white/40">
          <span className="truncate font-mono-raw text-[9.5px]">RUST/WASM · Автосохранение</span>
          <button
            type="button"
            onClick={onOpenApi}
            className="flex items-center gap-1 font-mono-raw text-[10px] text-white/55 transition-colors hover:text-[#d8b87c]"
          >
            <Code2 className="h-3 w-3" /> API v4.0
          </button>
        </footer>
      </div>

      {/* Desktop sleek vertical icon rail pinned on outer right edge (from best-eye/) */}
      <nav
        aria-label="Навигация панели"
        className="hidden w-[62px] shrink-0 flex-col items-center gap-1 border-l border-white/[0.07] bg-[#07090c] py-3 lg:flex"
      >
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = item.id === tab;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => selectTab(item.id)}
              title={`${item.label} (${item.en})`}
              className={`group relative flex w-[50px] flex-col items-center gap-1 rounded-xl py-2 transition-all ${
                active ? 'bg-[#d8b87c]/14 text-[#f0d5a0]' : 'text-white/42 hover:bg-white/[0.045] hover:text-white/80'
              }`}
            >
              {active && (
                <span className="absolute -left-[6px] top-1/2 h-5 w-[2px] -translate-y-1/2 rounded-r bg-[#d8b87c]" />
              )}
              <Icon className="h-[17px] w-[17px]" strokeWidth={active ? 2 : 1.7} />
              <span className="text-[9px] font-medium leading-none tracking-[-0.01em]">{item.short}</span>
            </button>
          );
        })}
      </nav>
    </aside>
  );
}
