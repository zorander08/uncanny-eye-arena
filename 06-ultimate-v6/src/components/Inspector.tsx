/// <reference types="vite/client" />
import BenchmarkWorker from '../eye/benchmark.worker?worker&inline';
import { loadWasmModule } from '../eye/wasmBridge';
import { SlidersHorizontal, RotateCcw, PanelRightClose, ChevronDown } from 'lucide-react';
import { Emotions } from './Emotions';
import { memo, useState, useRef, useEffect } from 'react';
import {
  ANATOMY_LIST,
  ANATOMIES,
  BACKDROP_LIST,
  BEHAVIOR_MODES,
  BUILTIN_PRESETS,
  CELL_FILLS,
  COLOR_MODE_LIST,
  CUSTOM_GLYPH_PRESETS,
  HEART_COLOR_SWATCHES,
  IRIS_LIST,
  LASH_COLOR_LIST,
  ORGANISM_LIST,
  RENDER_MODE_LIST,
  SKIN_LIST,
  type AnatomyId,
  type BenchmarkScenarioResult,
  type ExportKind,
  type EyeConfig,
  type EyeController,
  type EyeTelemetry,
  type InspectorTab,
  type PupilShapeMode,
} from '../eye';

const PUPIL_SHAPES: Array<{ id: PupilShapeMode; label: string }> = [
  { id: 'auto', label: 'Авто' },
  { id: 'round', label: 'Круг' },
  { id: 'ovoid', label: 'Овал' },
  { id: 'slit', label: 'Щель' },
  { id: 'w-bar', label: 'W-бар' },
  { id: 'diamond', label: 'Ромб' },
  { id: 'heart', label: 'Сердце' },
  { id: 'expressive', label: 'Экспрессивный' },
];
import { EyeThumbnail } from './EyeThumbnail';
import { IconCopy, IconDownload, IconSpark, IconTrash, IconZap } from './Icons';
import { ActionButton, Section, Segmented, SliderRow, ToggleRow } from './ui';

const TABS: Array<{ id: InspectorTab; label: string }> = [
  { id: 'emotions', label: 'Эмоции' },
  { id: 'anatomy', label: 'Анатомия' },
  { id: 'appearance', label: 'Облик' },
  { id: 'rendering', label: 'Рендер' },
  { id: 'animation', label: 'Поведение' },
  { id: 'customization', label: 'Пресеты' },
  { id: 'overview', label: 'Метрики' },
];

function InspectorPanel({
  controller,
  config,
  telemetry,
  tab,
  onTab,
  useAtlas,
  onUseAtlas,
  auto180Hz,
  onAuto180Hz,
  onExport,
  onClose,
}: {
  controller: EyeController;
  config: EyeConfig;
  telemetry: EyeTelemetry;
  tab: InspectorTab;
  onTab: (t: InspectorTab) => void;
  useAtlas: boolean;
  onUseAtlas: (v: boolean) => void;
  auto180Hz: boolean;
  onAuto180Hz: (v: boolean) => void;
  onExport: (kind: ExportKind) => void;
  onClose: () => void;
}) {
  const resetDialog = useRef<HTMLDialogElement>(null);
  const [presetName, setPresetName] = useState('');
  const [skinName, setSkinName] = useState('');
  const [presetFilter, setPresetFilter] = useState<'all' | AnatomyId>('all');
  const [importText, setImportText] = useState('');
  const [importMsg, setImportMsg] = useState('');
  const [apiUrl, setApiUrl] = useState(() => controller.apiClient.getBaseUrl());
  const [syncMsg, setSyncMsg] = useState('');
  const [benchRows, setBenchRows] = useState<BenchmarkScenarioResult[] | null>(null);
  const [benching, setBenching] = useState(false);

  const p = config.anatomyParams[config.anatomy];
  const userPresets = controller.getUserPresets();
  const customSkins = controller.getCustomSkins();
  const wasmMeta = controller.getWasmMeta();

  const filteredBuiltins = BUILTIN_PRESETS.filter(
    (pr) => presetFilter === 'all' || pr.anatomy === presetFilter,
  );
  const filteredUser = userPresets.filter((pr) => presetFilter === 'all' || pr.anatomy === presetFilter);

  const worker = useRef<Worker | null>(null);
  const [benchError, setBenchError] = useState(false);
  useEffect(
    () => () => {
      worker.current?.terminate();
      worker.current = null;
    },
    [],
  );
  const runBenchmark = async () => {
    if (worker.current) return;
    setBenching(true);
    setBenchError(false);
    const done = (rows?: BenchmarkScenarioResult[]) => {
      worker.current?.terminate();
      worker.current = null;
      if (rows) setBenchRows(rows);
      else setBenchError(true);
      setBenching(false);
    };
    try {
      const task = new BenchmarkWorker();
      worker.current = task;
      task.onmessage = (event: MessageEvent<BenchmarkScenarioResult[]>) => done(event.data);
      task.onerror = () => done();
      const module = await loadWasmModule();
      if (task === worker.current) task.postMessage({ module, hz: telemetry.fps });
    } catch {
      done();
    }
  };

  return (
    <aside aria-label="Инспектор" className="inspector">
      <div className="panelHead">
        <SlidersHorizontal />
        <h2>Инспектор</h2>
        <button title="Сбросить настройки" aria-label="Сбросить настройки" onClick={() => resetDialog.current?.showModal()}>
          <RotateCcw />
        </button>
        <button title="Свернуть инспектор" onClick={onClose}>
          <PanelRightClose />
        </button>
      </div>
      <dialog className="resetDialog" ref={resetDialog} aria-labelledby="resetTitle">
        <form method="dialog">
          <h3 id="resetTitle">Сбросить настройки сцены?</h3>
          <p>Текущие изменения будут потеряны. Сохранённые пресеты останутся в библиотеке.</p>
          <button value="cancel">Отмена</button>
          <button value="reset" onClick={() => controller.reset()}>Сбросить</button>
        </form>
      </dialog>
      <div className="panelTabs">
        {TABS.slice(0, 3).map((t) => (
          <button key={t.id} aria-pressed={tab === t.id} onClick={() => onTab(t.id)}>
            {t.label}
          </button>
        ))}
        <label className={TABS.slice(3).some((t) => t.id === tab) ? 'selected' : ''}>
          {TABS.slice(3).find((t) => t.id === tab)?.label ?? 'Ещё'}
          <ChevronDown />
          <select
            aria-label="Другие настройки"
            value={tab}
            onChange={(e) => onTab(e.target.value as InspectorTab)}
          >
            {TABS.map((t) => (
              <option key={t.id} value={t.id}>
                {t.label}
              </option>
            ))}
          </select>
        </label>
      </div>
      <div key={tab} className="panelBody min-h-0 flex-1 space-y-4 overflow-y-auto">
        {tab === 'anatomy' && (
          <>
            <Section title="Анатомический профиль" hint="Единое Rust/WASM ядро · 3 модели">
              <div className="grid grid-cols-3 gap-2">
                {ANATOMY_LIST.map((a) => {
                  const active = config.anatomy === a.id;
                  return (
                    <button
                      key={a.id}
                      type="button"
                      onClick={() => controller.setAnatomy(a.id)}
                      className={`group overflow-hidden rounded-xl border text-left transition ${
                        active
                          ? 'border-neutral-200/70 bg-white/[0.07]'
                          : 'border-white/[0.07] bg-white/[0.02] hover:border-white/[0.16]'
                      }`}
                    >
                      <EyeThumbnail
                        controller={controller}
                        cacheKey={`anat:${a.id}:${a.defaultIris}:${a.defaultSkin}`}
                        anatomy={a.id}
                        iris={a.defaultIris}
                        skin={a.defaultSkin}
                        organism={a.defaultOrganism}
                        width={108}
                        height={62}
                        alt={`Превью профиля ${a.label}`}
                        className="aspect-[16/10] w-full"
                      />
                      <div className="px-2 py-1.5">
                        <div className="text-[10.5px] font-semibold text-neutral-100">{a.label}</div>
                      </div>
                    </button>
                  );
                })}
              </div>
              <ToggleRow
                label="Синхронизировать образ профиля"
                description="Менять радужку и кожу при смене модели"
                checked={config.syncAnatomyLook}
                onChange={(v) => controller.setConfig({ syncAnatomyLook: v })}
              />
            </Section>

            <Section
              title={`Форма зрачка (${ANATOMIES[config.anatomy].label})`}
              action={
                <ActionButton onClick={() => controller.resetAnatomy()} className="px-2 py-1 text-[10px]">
                  Сброс
                </ActionButton>
              }
            >
              <div className="grid grid-cols-2 gap-1.5">
                {PUPIL_SHAPES.map((ps) => {
                  const active = p.pupilShape === ps.id;
                  return (
                    <button
                      key={ps.id}
                      aria-pressed={active}
                      type="button"
                      onClick={() => controller.setAnatomyParams({ pupilShape: ps.id })}
                      className={`rounded-lg border px-1.5 py-1.5 text-[10.5px] font-medium transition ${
                        active
                          ? 'border-neutral-200/60 bg-neutral-100 text-neutral-950'
                          : 'border-white/[0.07] bg-white/[0.02] text-neutral-400 hover:bg-white/[0.06] hover:text-neutral-200'
                      }`}
                    >
                      {ps.label}
                    </button>
                  );
                })}
              </div>
            </Section>

            <Section title="Геометрия века и радужки">
              <div className="space-y-2.5">
                <SliderRow
                  label="Ширина разреза"
                  value={p.eyeWidth}
                  min={0.76}
                  max={1.28}
                  onChange={(v) => controller.setAnatomyParams({ eyeWidth: v })}
                />
                <SliderRow
                  label="Высота раскрытия"
                  value={p.eyeHeight}
                  min={0.62}
                  max={1.38}
                  onChange={(v) => controller.setAnatomyParams({ eyeHeight: v })}
                />
                <SliderRow
                  label="Кантальный наклон"
                  value={p.canthalTilt}
                  min={-0.22}
                  max={0.28}
                  onChange={(v) => controller.setAnatomyParams({ canthalTilt: v })}
                />
                <SliderRow
                  label="Нависание века"
                  value={p.hoodDepth}
                  min={0}
                  max={1.45}
                  onChange={(v) => controller.setAnatomyParams({ hoodDepth: v })}
                />
                <SliderRow
                  label="Высота складки"
                  value={p.creaseHeight}
                  min={0.4}
                  max={1.6}
                  onChange={(v) => controller.setAnatomyParams({ creaseHeight: v })}
                />
                <SliderRow
                  label="Размер радужки"
                  value={p.irisSize}
                  min={0.72}
                  max={1.28}
                  onChange={(v) => controller.setAnatomyParams({ irisSize: v })}
                />
                <SliderRow
                  label="Овал радужки"
                  value={p.irisOval}
                  min={0.9}
                  max={1.18}
                  onChange={(v) => controller.setAnatomyParams({ irisOval: v })}
                />
                <SliderRow
                  label="Свечение радужки"
                  value={p.irisGlow}
                  min={0}
                  max={1.85}
                  onChange={(v) => controller.setAnatomyParams({ irisGlow: v })}
                />
                <SliderRow
                  label="Лимбальное кольцо"
                  value={p.limbusStrength}
                  min={0.2}
                  max={1.8}
                  onChange={(v) => controller.setAnatomyParams({ limbusStrength: v })}
                />
                <SliderRow
                  label="Капилляры склеры"
                  value={p.capillaries}
                  min={0}
                  max={1.6}
                  onChange={(v) => controller.setAnatomyParams({ capillaries: v })}
                />
              </div>
            </Section>

            {config.anatomy === 'entity' ? (
              <Section title="Органика Entity">
                <div className="space-y-2.5">
                  <SliderRow
                    label="Длина био-нитей"
                    value={p.filamentLength}
                    min={0.2}
                    max={1.7}
                    onChange={(v) => controller.setAnatomyParams({ filamentLength: v })}
                  />
                  <SliderRow
                    label="Складки мантии"
                    value={p.mantlePleats}
                    min={0.15}
                    max={1.7}
                    onChange={(v) => controller.setAnatomyParams({ mantlePleats: v })}
                  />
                </div>
              </Section>
            ) : (
              <Section title="Ресницы, стрелка и бровь">
                <div className="space-y-2.5">
                  <SliderRow
                    label="Длина ресниц"
                    value={p.lashLength}
                    min={0}
                    max={1.8}
                    onChange={(v) => controller.setAnatomyParams({ lashLength: v })}
                  />
                  <SliderRow
                    label="Густота ресниц"
                    value={p.lashDensity}
                    min={0}
                    max={1.6}
                    onChange={(v) => controller.setAnatomyParams({ lashDensity: v })}
                  />
                  <SliderRow
                    label="Изгиб ресниц"
                    value={p.lashCurl}
                    min={0}
                    max={1.7}
                    onChange={(v) => controller.setAnatomyParams({ lashCurl: v })}
                  />
                  <SliderRow
                    label="Толщина подводки"
                    value={p.eyelinerWeight}
                    min={0}
                    max={1.6}
                    onChange={(v) => controller.setAnatomyParams({ eyelinerWeight: v })}
                  />
                  <ToggleRow
                    label="Показывать бровь"
                    checked={p.browVisible}
                    onChange={(v) => controller.setAnatomyParams({ browVisible: v })}
                  />
                  {p.browVisible && (
                    <>
                      <SliderRow
                        label="Насыщенность брови"
                        value={p.browStrength}
                        min={0}
                        max={1.5}
                        onChange={(v) => controller.setAnatomyParams({ browStrength: v })}
                      />
                      <SliderRow
                        label="Излом арки"
                        value={p.browArch}
                        min={-0.45}
                        max={0.65}
                        onChange={(v) => controller.setAnatomyParams({ browArch: v })}
                      />
                      <SliderRow
                        label="Толщина брови"
                        value={p.browThickness}
                        min={0.35}
                        max={1.65}
                        onChange={(v) => controller.setAnatomyParams({ browThickness: v })}
                      />
                    </>
                  )}
                </div>
              </Section>
            )}
          </>
        )}

        {tab === 'emotions' && (
          <>
            <Emotions controller={controller} config={config} />
            <details className="moodDetails">
              <summary>Реакции зрачка</summary>
              <Section title="Ярость и расширение любви">
                <div className="space-y-2.5">
                  <SliderRow
                    label="Сила щели (Rage Slit)"
                    value={config.rageSlitStrength}
                    min={0}
                    max={1.5}
                    onChange={(v) => controller.setConfig({ rageSlitStrength: v })}
                  />
                  <SliderRow
                    label="Макс. зрачок (Love)"
                    value={config.loveDilationMax}
                    min={0.58}
                    max={0.94}
                    onChange={(v) => controller.setConfig({ loveDilationMax: v })}
                  />
                  <SliderRow
                    label="Усиление расширения (Love)"
                    value={config.loveDilationStrength}
                    min={0.2}
                    max={1.5}
                    onChange={(v) => controller.setConfig({ loveDilationStrength: v })}
                  />
                </div>
              </Section>

              <Section
                title="Зрачок-сердце (Strongly in Love)"
                action={
                  <ActionButton
                    onClick={() => controller.resetHeartPupil()}
                    className="px-2 py-1 text-[10px]"
                  >
                    Сброс
                  </ActionButton>
                }
              >
                <ToggleRow
                  label="Включить сердце в зрачке"
                  description="SDF Иниго Килеза + бархатный край"
                  checked={config.heart.enabled}
                  onChange={(v) => controller.setHeartPupil({ enabled: v })}
                />
                <div className="space-y-2.5">
                  <div className="flex flex-wrap items-center gap-1.5">
                    {HEART_COLOR_SWATCHES.map((hex) => (
                      <button
                        key={hex}
                        type="button"
                        aria-label={`Цвет сердца ${hex}`}
                        onClick={() => controller.setHeartPupil({ color: hex })}
                        className={`h-5 w-5 rounded-full border transition ${
                          config.heart.color.toLowerCase() === hex
                            ? 'scale-110 border-white'
                            : 'border-white/20'
                        }`}
                        style={{ backgroundColor: hex }}
                      />
                    ))}
                    <input
                      type="color"
                      aria-label="Свой цвет сердца"
                      value={config.heart.color}
                      onChange={(e) => controller.setHeartPupil({ color: e.target.value })}
                      className="h-6 w-8 cursor-pointer rounded border border-white/15 bg-transparent"
                    />
                  </div>
                  <SliderRow
                    label="Размер сердца"
                    value={config.heart.size}
                    min={0.22}
                    max={0.84}
                    onChange={(v) => controller.setHeartPupil({ size: v })}
                  />
                  <SliderRow
                    label="Насыщенность"
                    value={config.heart.intensity}
                    min={0}
                    max={1.5}
                    onChange={(v) => controller.setHeartPupil({ intensity: v })}
                  />
                  <SliderRow
                    label="Свечение контура"
                    value={config.heart.glow}
                    min={0}
                    max={2.0}
                    onChange={(v) => controller.setHeartPupil({ glow: v })}
                  />
                  <SliderRow
                    label="Частота пульса"
                    value={config.heart.pulseSpeed}
                    min={0.2}
                    max={4.0}
                    onChange={(v) => controller.setHeartPupil({ pulseSpeed: v })}
                  />
                  <SliderRow
                    label="Амплитуда пульса"
                    value={config.heart.pulseAmount}
                    min={0}
                    max={1.5}
                    onChange={(v) => controller.setHeartPupil({ pulseAmount: v })}
                  />
                </div>
              </Section>
            </details>
          </>
        )}

        {tab === 'appearance' && (
          <>
            <Section title={`Радужка (${IRIS_LIST.length} палитр)`}>
              <div className="grid grid-cols-2 gap-1.5">
                {IRIS_LIST.map((ir) => {
                  const active = config.iris === ir.id;
                  return (
                    <button
                      key={ir.id}
                      type="button"
                      onClick={() => controller.setIris(ir.id)}
                      className={`flex items-center gap-2 rounded-lg border px-2 py-1.5 text-left transition ${
                        active
                          ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                          : 'border-white/[0.06] bg-white/[0.02] text-neutral-300 hover:border-white/[0.15]'
                      }`}
                    >
                      <span
                        className="h-3.5 w-3.5 shrink-0 rounded-full border border-white/25"
                        style={{ backgroundColor: ir.swatch }}
                      />
                      <span className="truncate text-[10.5px]">{ir.label}</span>
                    </button>
                  );
                })}
              </div>
            </Section>

            {config.anatomy === 'entity' ? (
              <Section title={`Организм Entity (${ORGANISM_LIST.length})`}>
                <div className="grid grid-cols-2 gap-1.5">
                  {ORGANISM_LIST.map((org) => {
                    const active = config.organism === org.id;
                    return (
                      <button
                        key={org.id}
                        type="button"
                        onClick={() => controller.setOrganism(org.id)}
                        className={`flex items-center gap-2 rounded-lg border px-2 py-1.5 text-left transition ${
                          active
                            ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                            : 'border-white/[0.06] bg-white/[0.02] text-neutral-300 hover:border-white/[0.15]'
                        }`}
                      >
                        <span
                          className="h-3.5 w-3.5 shrink-0 rounded-full border border-white/20"
                          style={{ backgroundColor: org.swatch }}
                        />
                        <span className="truncate text-[10.5px]">{org.label}</span>
                      </button>
                    );
                  })}
                </div>
              </Section>
            ) : (
              <>
                <Section title={`Тон кожи (${SKIN_LIST.length})`} hint="Не окрашивает белок (склеру) глаза">
                  <div className="grid grid-cols-3 gap-1.5">
                    {SKIN_LIST.map((sk) => {
                      const active = config.skin === sk.id;
                      return (
                        <button
                          key={sk.id}
                          type="button"
                          onClick={() => controller.setSkin(sk.id)}
                          className={`flex items-center gap-1.5 rounded-lg border px-1.5 py-1.5 text-left transition ${
                            active
                              ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                              : 'border-white/[0.06] bg-white/[0.02] text-neutral-300 hover:border-white/[0.15]'
                          }`}
                        >
                          <span
                            className="h-3.5 w-3.5 shrink-0 rounded-full border border-white/25"
                            style={{ backgroundColor: sk.swatch }}
                          />
                          <span className="truncate text-[9.5px]">{sk.label}</span>
                        </button>
                      );
                    })}
                  </div>
                </Section>

                <Section
                  title="Тонкая настройка кожи (HSL)"
                  action={
                    <ActionButton
                      onClick={() => controller.resetSkinAdjust()}
                      className="px-2 py-1 text-[10px]"
                    >
                      Сброс
                    </ActionButton>
                  }
                >
                  <div className="space-y-2.5">
                    <SliderRow
                      label="Оттенок (Hue)"
                      value={config.skinAdjust.hue}
                      min={-180}
                      max={180}
                      step={1}
                      format={(v) => `${Math.round(v)}°`}
                      onChange={(v) => controller.setSkinAdjust({ hue: v })}
                    />
                    <SliderRow
                      label="Яркость"
                      value={config.skinAdjust.brightness}
                      min={-0.45}
                      max={0.45}
                      onChange={(v) => controller.setSkinAdjust({ brightness: v })}
                    />
                    <SliderRow
                      label="Насыщенность"
                      value={config.skinAdjust.saturation}
                      min={-0.85}
                      max={0.85}
                      onChange={(v) => controller.setSkinAdjust({ saturation: v })}
                    />
                    <SliderRow
                      label="Температура"
                      value={config.skinAdjust.temperature}
                      min={-1}
                      max={1}
                      onChange={(v) => controller.setSkinAdjust({ temperature: v })}
                    />
                  </div>
                  <div className="flex gap-1.5 pt-1">
                    <input
                      type="text"
                      value={skinName}
                      onChange={(e) => setSkinName(e.target.value)}
                      placeholder="Название оттенка..."
                      className="min-w-0 flex-1 rounded-lg border border-white/[0.08] bg-black/40 px-2.5 py-1.5 text-[11px] text-neutral-100 placeholder-neutral-600 outline-none focus:border-white/25"
                    />
                    <ActionButton
                      onClick={() => {
                        controller.saveCustomSkin(skinName);
                        setSkinName('');
                      }}
                    >
                      Сохранить
                    </ActionButton>
                  </div>
                  {customSkins.length > 0 && (
                    <div className="space-y-1 pt-1">
                      {customSkins.map((cs) => (
                        <div
                          key={cs.id}
                          className="flex items-center justify-between gap-2 rounded-lg border border-white/[0.06] bg-white/[0.02] px-2 py-1"
                        >
                          <button
                            type="button"
                            onClick={() => controller.applyCustomSkin(cs)}
                            className="flex min-w-0 flex-1 items-center gap-2 text-left text-[10.5px] text-neutral-200 hover:text-white"
                          >
                            <span
                              className="h-3 w-3 shrink-0 rounded-full border border-white/20"
                              style={{ backgroundColor: cs.swatch }}
                            />
                            <span className="truncate">{cs.name}</span>
                          </button>
                          <button
                            type="button"
                            aria-label={`Удалить скин ${cs.name}`}
                            onClick={() => controller.deleteCustomSkin(cs.id)}
                            className="text-neutral-500 hover:text-rose-300"
                          >
                            <IconTrash className="h-3 w-3" />
                          </button>
                        </div>
                      ))}
                    </div>
                  )}
                </Section>

                <Section title="Цвет ресниц">
                  <ToggleRow
                    label="Пользовательский цвет ресниц"
                    checked={config.useCustomLashColor}
                    onChange={(v) => controller.setConfig({ useCustomLashColor: v })}
                  />
                  {config.useCustomLashColor && (
                    <div className="grid grid-cols-2 gap-1.5">
                      {LASH_COLOR_LIST.map((lc) => (
                        <button
                          key={lc.id}
                          type="button"
                          onClick={() => controller.setConfig({ lashColor: lc.id })}
                          className={`flex items-center gap-2 rounded-lg border px-2 py-1.5 text-left text-[10.5px] transition ${
                            config.lashColor === lc.id
                              ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                              : 'border-white/[0.06] bg-white/[0.02] text-neutral-300'
                          }`}
                        >
                          <span
                            className="h-3 w-3 shrink-0 rounded-full border border-white/25"
                            style={{ backgroundColor: lc.swatch }}
                          />
                          <span className="truncate">{lc.label}</span>
                        </button>
                      ))}
                    </div>
                  )}
                </Section>
              </>
            )}

            <Section title={`Фон сцены (${BACKDROP_LIST.length})`}>
              <div className="grid grid-cols-2 gap-1.5">
                {BACKDROP_LIST.map((bg) => (
                  <button
                    key={bg.id}
                    type="button"
                    onClick={() => controller.setBackdrop(bg.id)}
                    className={`flex items-center gap-2 rounded-lg border px-2 py-1.5 text-left text-[10.5px] transition ${
                      config.backdrop === bg.id
                        ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                        : 'border-white/[0.06] bg-white/[0.02] text-neutral-300'
                    }`}
                  >
                    <span
                      className="h-3 w-3 shrink-0 rounded-sm border border-white/20"
                      style={{ backgroundColor: bg.swatch }}
                    />
                    <span className="truncate">{bg.label}</span>
                  </button>
                ))}
              </div>
            </Section>
          </>
        )}

        {tab === 'rendering' && (
          <>
            <Section title="Стиль рендеринга (9 режимов)">
              <div className="grid grid-cols-3 gap-1.5">
                {RENDER_MODE_LIST.map((rm) => (
                  <button
                    key={rm.id}
                    type="button"
                    onClick={() => controller.setRenderMode(rm.id)}
                    className={`rounded-lg border px-2 py-1.5 text-[10.5px] font-medium transition ${
                      config.renderMode === rm.id
                        ? 'border-neutral-200/70 bg-neutral-100 text-neutral-950'
                        : 'border-white/[0.07] bg-white/[0.02] text-neutral-300 hover:bg-white/[0.06]'
                    }`}
                  >
                    {rm.label}
                  </button>
                ))}
              </div>
            </Section>

            {config.renderMode === 'pixel' && (
              <Section title="Параметры Pixel-режима">
                <Segmented
                  options={[
                    { id: 'halfblock', label: 'Half-Block' },
                    { id: 'hd', label: 'HD' },
                  ]}
                  value={config.pixelMode}
                  onChange={(m) => controller.setPixelOptions({ mode: m })}
                />
                <ToggleRow
                  label="Сглаживание (HD AA)"
                  description="Билинейное только в режиме HD (исправлен дубль тернарника)"
                  checked={config.pixelSmoothing}
                  onChange={(v) => controller.setPixelOptions({ smoothing: v })}
                />
                <ToggleRow
                  label="Сетка пикселей"
                  checked={config.pixelGrid}
                  onChange={(v) => controller.setPixelOptions({ grid: v })}
                />
              </Section>
            )}

            {config.renderMode === 'custom' && (
              <Section title="Свои символы ASCII">
                <input
                  type="text"
                  value={config.customGlyphs}
                  onChange={(e) => controller.setCustomGlyphs(e.target.value)}
                  className="w-full rounded-lg border border-white/[0.1] bg-black/50 px-2.5 py-1.5 font-mono text-[11px] text-neutral-100 outline-none focus:border-white/25"
                />
                <div className="flex flex-wrap gap-1">
                  {CUSTOM_GLYPH_PRESETS.map((gp) => (
                    <button
                      key={gp.label}
                      type="button"
                      onClick={() => controller.setCustomGlyphs(gp.glyphs, { activate: true })}
                      className="rounded border border-white/[0.07] bg-white/[0.03] px-1.5 py-0.5 text-[9.5px] text-neutral-300 hover:bg-white/[0.09]"
                    >
                      {gp.label}
                    </button>
                  ))}
                </div>
                <ToggleRow
                  label="Авто-сортировка по плотности"
                  checked={config.customAutoSort}
                  onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { autoSort: v })}
                />
                <ToggleRow
                  label="Инвертировать градиент"
                  checked={config.customInvert}
                  onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { invert: v })}
                />
                <ToggleRow
                  label="Выделять контуры"
                  checked={config.customContours}
                  onChange={(v) => controller.setCustomGlyphs(config.customGlyphs, { contours: v })}
                />
              </Section>
            )}

            <Section title="Цветовая система (10 режимов)">
              <div className="grid grid-cols-2 gap-1.5">
                {COLOR_MODE_LIST.map((cm) => (
                  <button
                    key={cm.id}
                    type="button"
                    onClick={() => controller.setColorMode(cm.id)}
                    className={`flex items-center gap-2 rounded-lg border px-2 py-1.5 text-left text-[10.5px] transition ${
                      config.colorMode === cm.id
                        ? 'border-neutral-200/70 bg-white/[0.1] text-white'
                        : 'border-white/[0.06] bg-white/[0.02] text-neutral-300'
                    }`}
                  >
                    <span
                      className="h-2.5 w-2.5 shrink-0 rounded-full border border-white/15"
                      style={{ background: `linear-gradient(135deg, ${cm.stops[1]}, ${cm.stops[3]})` }}
                    />
                    <span className="truncate">{cm.label}</span>
                  </button>
                ))}
              </div>
              <Segmented
                options={CELL_FILLS.map((f) => ({ id: f.id, label: f.label, title: f.desc }))}
                value={config.cellFill}
                onChange={(v) => controller.setCellFill(v)}
                size="xs"
              />
            </Section>

            <Section title="Оптика и композитор">
              <div className="space-y-2.5">
                <SliderRow
                  label="Яркость"
                  value={config.brightness}
                  min={0.5}
                  max={1.6}
                  onChange={(v) => controller.setConfig({ brightness: v })}
                />
                <SliderRow
                  label="Контраст"
                  value={config.contrast}
                  min={0.55}
                  max={1.65}
                  onChange={(v) => controller.setConfig({ contrast: v })}
                />
                <SliderRow
                  label="Насыщенность"
                  value={config.saturation}
                  min={0}
                  max={1.85}
                  onChange={(v) => controller.setConfig({ saturation: v })}
                />
                <SliderRow
                  label="Блики и отражения"
                  value={config.reflections}
                  min={0}
                  max={1.85}
                  onChange={(v) => controller.setConfig({ reflections: v })}
                />
                <SliderRow
                  label="Детализация волокон"
                  value={config.detail}
                  min={0.25}
                  max={1.6}
                  onChange={(v) => controller.setConfig({ detail: v })}
                />
                <SliderRow
                  label="Освещённость"
                  value={config.light}
                  min={0}
                  max={1}
                  onChange={(v) => controller.setConfig({ light: v })}
                />
                <SliderRow
                  label="Базовый зрачок"
                  value={config.pupilScale}
                  min={0.4}
                  max={2.0}
                  onChange={(v) => controller.setConfig({ pupilScale: v })}
                />
                <SliderRow
                  label="Масштаб (Zoom)"
                  value={config.zoom}
                  min={0.6}
                  max={2.0}
                  format={(v) => `${v.toFixed(2)}×`}
                  onChange={(v) => controller.setConfig({ zoom: v })}
                />
                <SliderRow
                  label="Плотность сетки"
                  value={config.density}
                  min={0.55}
                  max={1.6}
                  format={(v) => `${v.toFixed(2)}×`}
                  onChange={(v) => controller.setConfig({ density: v })}
                />
                <ToggleRow
                  label="GlyphAtlas (composite_ascii)"
                  description="Один putImageData вместо тысяч fillText"
                  checked={useAtlas}
                  onChange={onUseAtlas}
                />
                <ToggleRow
                  label="Авто-масштаб под 180 Гц"
                  description="Опционально снижает разрешение при p95 > 5.2 мс"
                  checked={auto180Hz}
                  onChange={onAuto180Hz}
                />
              </div>
            </Section>
          </>
        )}

        {tab === 'animation' && (
          <>
            <Section title="Режим поведения (6)">
              <div className="grid grid-cols-2 gap-1.5">
                {BEHAVIOR_MODES.map((bm) => (
                  <button
                    key={bm.id}
                    type="button"
                    title={bm.desc}
                    onClick={() => controller.setBehavior(bm.id)}
                    className={`rounded-lg border px-2 py-1.5 text-left text-[10.5px] font-medium transition ${
                      config.behavior === bm.id
                        ? 'border-neutral-200/70 bg-neutral-100 text-neutral-950'
                        : 'border-white/[0.07] bg-white/[0.02] text-neutral-300 hover:bg-white/[0.06]'
                    }`}
                  >
                    {bm.label}
                  </button>
                ))}
              </div>
            </Section>

            <Section title="Динамика и биомеханика">
              <div className="space-y-2.5">
                <SliderRow
                  label="Скорость времени"
                  value={config.speed}
                  min={0.15}
                  max={3.0}
                  format={(v) => `${v.toFixed(2)}×`}
                  onChange={(v) => controller.setConfig({ speed: v })}
                />
                <SliderRow
                  label="Частота моргания"
                  value={config.blinkRate}
                  min={0}
                  max={3.0}
                  format={(v) => `${v.toFixed(2)}×`}
                  onChange={(v) => controller.setConfig({ blinkRate: v })}
                />
                <SliderRow
                  label="Живость (organicity)"
                  value={config.organicity}
                  min={0}
                  max={1.4}
                  onChange={(v) => controller.setConfig({ organicity: v })}
                />
                <SliderRow
                  label="Плавность движений"
                  value={config.smoothness}
                  min={0.3}
                  max={2.2}
                  onChange={(v) => controller.setConfig({ smoothness: v })}
                />
                <ToggleRow
                  label="Автономные микро-реакции"
                  checked={config.autonomous}
                  onChange={(v) => controller.setConfig({ autonomous: v })}
                />
                <ToggleRow
                  label="Био-нити (Entity)"
                  checked={config.showFilaments}
                  onChange={(v) => controller.setConfig({ showFilaments: v })}
                />
                <ToggleRow
                  label="Плавающие споры"
                  checked={config.showSpores}
                  onChange={(v) => controller.setConfig({ showSpores: v })}
                />
                <ToggleRow
                  label="Микродрожание глаза"
                  checked={config.microTremor}
                  onChange={(v) => controller.setConfig({ microTremor: v })}
                />
                <ToggleRow
                  label="Беспокойный взгляд"
                  checked={config.microRestless}
                  onChange={(v) => controller.setConfig({ microRestless: v })}
                />
              </div>
            </Section>

            <Section title="Импульсы и события">
              <div className="grid grid-cols-2 gap-1.5">
                <ActionButton onClick={() => controller.blink()}>Моргнуть</ActionButton>
                <ActionButton onClick={() => controller.blink({ double: true })}>Двойное</ActionButton>
                <ActionButton onClick={() => controller.triggerTear()}>Слеза</ActionButton>
                <ActionButton onClick={() => controller.startle(0.95)}>Испуг</ActionButton>
                <ActionButton onClick={() => controller.poke()}>Отдёргивание</ActionButton>
                <ActionButton onClick={() => controller.reboot()}>Reboot</ActionButton>
              </div>
            </Section>

            <Section title="Детерминированный Seed">
              <div className="flex items-center gap-1.5">
                <input
                  type="number"
                  value={config.seed}
                  onChange={(e) => {
                    const n = parseInt(e.target.value, 10);
                    if (Number.isFinite(n) && n >= 0) controller.setConfig({ seed: n });
                  }}
                  className="min-w-0 flex-1 rounded-lg border border-white/[0.1] bg-black/50 px-2.5 py-1.5 font-mono text-[11px] text-neutral-100 outline-none"
                />
                <ActionButton
                  onClick={() => controller.setConfig({ seed: Math.floor(Math.random() * 999999) })}
                >
                  <IconSpark className="h-3.5 w-3.5" /> Новый
                </ActionButton>
              </div>
            </Section>
          </>
        )}

        {tab === 'customization' && (
          <>
            <Section title={`Сохранить пресет (${userPresets.length})`}>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  value={presetName}
                  onChange={(e) => setPresetName(e.target.value)}
                  placeholder="Название образа..."
                  className="min-w-0 flex-1 rounded-lg border border-white/[0.1] bg-black/40 px-2.5 py-1.5 text-[11px] text-neutral-100 placeholder-neutral-600 outline-none focus:border-white/25"
                />
                <ActionButton
                  onClick={() => {
                    controller.savePreset(presetName);
                    setPresetName('');
                  }}
                >
                  Сохранить
                </ActionButton>
              </div>
              <div className="space-y-1.5 pt-1">
                <div className="text-[10px] text-neutral-500">
                  Опциональный REST API (`POST /api/presets`, пусто = офлайн localStorage):
                </div>
                <div className="flex gap-1.5">
                  <input
                    type="text"
                    value={apiUrl}
                    onChange={(e) => setApiUrl(e.target.value)}
                    placeholder="https://example.com"
                    className="min-w-0 flex-1 rounded-lg border border-white/[0.08] bg-black/40 px-2 py-1 font-mono text-[10px] text-neutral-200 placeholder-neutral-600 outline-none"
                  />
                  <ActionButton
                    onClick={async () => {
                      controller.setApiBaseUrl(apiUrl);
                      if (apiUrl.trim()) {
                        const r = await controller.syncFromServer();
                        setSyncMsg(r ? `Синхр.: ${r.presets} прес., ${r.skins} скин.` : 'Сервер недоступен');
                      } else {
                        setSyncMsg('Режим localStorage');
                      }
                    }}
                    className="px-2 py-1 text-[10px]"
                  >
                    OK
                  </ActionButton>
                </div>
                {syncMsg && <div className="text-[10px] text-neutral-400">{syncMsg}</div>}
              </div>
            </Section>

            <Section title={`Галерея (${BUILTIN_PRESETS.length} встроенных)`}>
              <Segmented
                options={[
                  { id: 'all', label: 'Все' },
                  { id: 'feminine', label: 'Женский' },
                  { id: 'masculine', label: 'Мужской' },
                  { id: 'entity', label: 'Существо' },
                ]}
                value={presetFilter}
                onChange={(v) => setPresetFilter(v)}
                size="xs"
              />
              {filteredUser.length > 0 && (
                <div className="space-y-1.5">
                  {filteredUser.map((pr) => (
                    <div
                      key={pr.id}
                      className="flex items-center justify-between gap-2 rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-2"
                    >
                      <button
                        type="button"
                        onClick={() => controller.applyPreset(pr.id)}
                        className="flex min-w-0 flex-1 items-center gap-2 text-left"
                      >
                        <span className="flex -space-x-1">
                          <span
                            className="h-3.5 w-3.5 rounded-full border border-black"
                            style={{ backgroundColor: pr.swatch[0] }}
                          />
                          <span
                            className="h-3.5 w-3.5 rounded-full border border-black"
                            style={{ backgroundColor: pr.swatch[1] }}
                          />
                        </span>
                        <div className="min-w-0">
                          <div className="truncate text-[11px] font-medium text-neutral-100">{pr.name}</div>
                          <div className="truncate text-[9.5px] text-neutral-500">{pr.subtitle}</div>
                        </div>
                      </button>
                      <button
                        type="button"
                        aria-label={`Удалить пресет ${pr.name}`}
                        onClick={() => controller.deletePreset(pr.id)}
                        className="text-neutral-500 hover:text-rose-300"
                      >
                        <IconTrash className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  ))}
                </div>
              )}

              <div className="grid grid-cols-2 gap-2">
                {filteredBuiltins.map((pr) => (
                  <button
                    key={pr.id}
                    type="button"
                    onClick={() => controller.applyPreset(pr.id)}
                    className="overflow-hidden rounded-xl border border-white/[0.07] bg-white/[0.02] text-left transition hover:border-white/[0.2]"
                  >
                    <EyeThumbnail
                      controller={controller}
                      cacheKey={`preset:${pr.id}`}
                      anatomy={pr.anatomy}
                      emotion={pr.emotion}
                      iris={pr.iris}
                      skin={pr.skin}
                      organism={pr.organism}
                      colorMode={pr.colorMode}
                      pupilShape={pr.pupilShape}
                      width={120}
                      height={66}
                      alt={pr.name}
                      className="aspect-[16/9] w-full"
                    />
                    <div className="px-2 py-1.5">
                      <div className="truncate text-[10.5px] font-medium text-neutral-100">{pr.name}</div>
                      <div className="truncate text-[9.5px] text-neutral-500">{pr.subtitle}</div>
                    </div>
                  </button>
                ))}
              </div>
            </Section>

            <Section title="Импорт JSON">
              <textarea
                rows={3}
                value={importText}
                onChange={(e) => setImportText(e.target.value)}
                placeholder='{"anatomy":"feminine","emotion":"strongly-in-love",...}'
                className="w-full rounded-lg border border-white/[0.08] bg-black/50 p-2 font-mono text-[10px] text-neutral-200 placeholder-neutral-600 outline-none"
              />
              <div className="flex items-center justify-between gap-2">
                <ActionButton
                  onClick={() => {
                    const ok = controller.importPreset(importText);
                    setImportMsg(ok ? `Импортировано: ${ok.name}` : 'Некорректный JSON');
                    if (ok) setImportText('');
                  }}
                >
                  Импортировать
                </ActionButton>
                {importMsg && <span className="text-[10px] text-neutral-400">{importMsg}</span>}
              </div>
            </Section>
          </>
        )}

        {tab === 'overview' && (
          <>
            <Section title="Сцена в реальном времени">
              <dl className="grid grid-cols-2 gap-2 text-xs">
                <dt>Состояние</dt>
                <dd>{telemetry.activity}</dd>
                <dt>Кадр</dt>
                <dd>
                  {telemetry.cols} × {telemetry.rows}
                </dd>
                <dt>Частота</dt>
                <dd>{telemetry.fps} FPS</dd>
                <dt>Рендер / p95</dt>
                <dd>
                  {telemetry.frameMs.toFixed(2)} / {telemetry.p95Ms?.toFixed(2)} мс
                </dd>
                <dt>Зрачок / веко</dt>
                <dd>
                  {telemetry.pupil.toFixed(2)} / {telemetry.lid.toFixed(2)}
                </dd>
                <dt>Поворот / наклон</dt>
                <dd>
                  {telemetry.yaw.toFixed(3)} / {telemetry.pitch.toFixed(3)}
                </dd>
                <dt>Моргания / саккады</dt>
                <dd>
                  {telemetry.blinkCount} / {telemetry.saccadeCount}
                </dd>
                <dt>Слёзы</dt>
                <dd>{telemetry.tearCount}</dd>
                <dt>Атлас глифов</dt>
                <dd>{telemetry.usedAtlas ? 'Активен' : 'Не используется'}</dd>
              </dl>
            </Section>
            <Section title="Сборка Rust/WASM">
              <div className="grid grid-cols-2 gap-1.5 font-mono text-[10.5px]">
                <div className="rounded-lg border border-white/[0.06] bg-white/[0.02] p-2">
                  <div className="text-[9.5px] text-neutral-500">Версия ядра</div>
                  <div className="text-neutral-100">v{wasmMeta.version}</div>
                </div>
                <div className="rounded-lg border border-white/[0.06] bg-white/[0.02] p-2">
                  <div className="text-[9.5px] text-neutral-500">Размер WASM</div>
                  <div className="text-neutral-100">{(wasmMeta.byteLength / 1024).toFixed(1)} KB</div>
                </div>
                <div className="rounded-lg border border-white/[0.06] bg-white/[0.02] p-2">
                  <div className="text-[9.5px] text-neutral-500">Экспорты / Импорты</div>
                  <div className="text-neutral-100">{wasmMeta.exportCount} / 0</div>
                </div>
                <div className="rounded-lg border border-white/[0.06] bg-white/[0.02] p-2">
                  <div className="text-[9.5px] text-neutral-500">Память WASM</div>
                  <div className="text-neutral-100">{wasmMeta.memoryMb.toFixed(1)} MB</div>
                </div>
              </div>
              <div className="rounded-lg border border-white/[0.06] bg-black/40 px-2.5 py-1.5 font-mono text-[9.5px] text-neutral-400">
                SHA-256: {wasmMeta.sha256.slice(0, 32)}…
              </div>
            </Section>

            <Section
              title="Живой бенчмарк в браузере"
              hint="10 сценариев в отдельном потоке"
              action={
                <ActionButton onClick={runBenchmark} active={benching} className="px-2.5 py-1 text-[10px]">
                  <IconZap className="h-3 w-3" /> {benching ? 'Замер…' : 'Запустить'}
                </ActionButton>
              }
            >
              {benchError && <p role="alert">Не удалось запустить фоновое измерение.</p>}
              {!benchRows ? (
                <p className="text-[11px] leading-relaxed text-neutral-500">
                  Нажмите «Запустить», чтобы измерить реальные avg / p50 / p95 (мс), вычислительный FPS
                  движка, ns/px и попадание в бюджет 180 Гц (≤ 5.56 мс) прямо на этом устройстве.
                </p>
              ) : (
                <div className="overflow-x-auto rounded-xl border border-white/[0.08]">
                  <table className="w-full text-left font-mono text-[9.5px]">
                    <thead className="border-b border-white/[0.08] bg-white/[0.03] text-neutral-400">
                      <tr>
                        <th className="px-2 py-1.5">Сценарий</th>
                        <th className="px-1.5 py-1.5 text-right">avg</th>
                        <th className="px-1.5 py-1.5 text-right">p95</th>
                        <th className="px-1.5 py-1.5 text-right">FPS</th>
                        <th className="px-1.5 py-1.5 text-right">≤5.56</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-white/[0.05]">
                      {benchRows.map((row) => (
                        <tr key={row.scenario} className="text-neutral-200">
                          <td className="px-2 py-1.5">
                            <div className="truncate font-sans text-[10px] font-medium">{row.scenario}</div>
                            <div className="text-[9px] text-neutral-500">
                              {row.resolution} · {row.nsPerPx.toFixed(0)} ns/px
                            </div>
                          </td>
                          <td className="px-1.5 py-1.5 text-right tabular-nums">{row.avgMs.toFixed(2)}</td>
                          <td className="px-1.5 py-1.5 text-right tabular-nums text-neutral-400">
                            {row.p95Ms.toFixed(2)}
                          </td>
                          <td className="px-1.5 py-1.5 text-right tabular-nums text-emerald-300">
                            {Math.round(row.rendererFps)}
                          </td>
                          <td className="px-1.5 py-1.5 text-right tabular-nums">{row.hit180Pct}%</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </Section>

            <Section title="Быстрый экспорт">
              <div className="grid grid-cols-2 gap-1.5">
                <ActionButton onClick={() => onExport('png')}>
                  <IconDownload className="h-3.5 w-3.5" /> PNG
                </ActionButton>
                <ActionButton onClick={() => onExport('ansi')}>
                  <IconDownload className="h-3.5 w-3.5" /> ANSI
                </ActionButton>
                <ActionButton onClick={() => onExport('ansi256')}>
                  <IconDownload className="h-3.5 w-3.5" /> ANSI-256
                </ActionButton>
                <ActionButton onClick={() => onExport('text')}>
                  <IconDownload className="h-3.5 w-3.5" /> Text
                </ActionButton>
                <ActionButton onClick={() => onExport('json')}>
                  <IconDownload className="h-3.5 w-3.5" /> JSON
                </ActionButton>
                <ActionButton onClick={() => onExport('copy')}>
                  <IconCopy className="h-3.5 w-3.5" /> Копировать
                </ActionButton>
              </div>
            </Section>
          </>
        )}
      </div>
    </aside>
  );
}

// Changes in frame telemetry must not reconcile every control in the editor.
export const Inspector = memo(
  InspectorPanel,
  (a, b) =>
    a.controller === b.controller &&
    (a.telemetry.fps === 0) === (b.telemetry.fps === 0) &&
    a.config === b.config &&
    a.tab === b.tab &&
    a.onTab === b.onTab &&
    a.useAtlas === b.useAtlas &&
    a.onUseAtlas === b.onUseAtlas &&
    a.auto180Hz === b.auto180Hz &&
    a.onAuto180Hz === b.onAuto180Hz &&
    a.onExport === b.onExport &&
    a.onClose === b.onClose &&
    (b.tab !== 'overview' || a.telemetry === b.telemetry),
);
