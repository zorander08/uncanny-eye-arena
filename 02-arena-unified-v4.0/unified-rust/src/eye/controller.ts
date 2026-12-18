import {
  ANATOMIES,
  BACKDROPS,
  BEHAVIOR_MODES,
  BUILTIN_PRESETS,
  CELL_FILLS,
  COLOR_MODES,
  DEFAULT_ANATOMY_PARAMS,
  DEFAULT_CONFIG,
  EMOTIONS,
  IRISES,
  LASH_COLORS,
  ORGANISMS,
  PUPIL_SHAPES,
  RENDER_MODES,
  SKINS,
} from './catalog';
import type {
  AnatomyId,
  AnatomyParams,
  BackdropId,
  BehaviorModeId,
  CellFillMode,
  ColorModeId,
  CommandResult,
  CustomSkinPreset,
  EmotionId,
  EyeConfig,
  EyeEvent,
  EyeListener,
  EyeLogEntry,
  EyeLogKind,
  EyePreset,
  EyeTelemetry,
  HeartPupilConfig,
  LoveDilationConfig,
  PixelSubMode,
  PupilShapeMode,
  RageSlitConfig,
  RenderModeId,
  SkinAdjust,
} from './types';

const STORAGE_CFG = 'uncanny-eye:v4:config';
const STORAGE_PRESETS = 'uncanny-eye:v4:presets';
const STORAGE_SKINS = 'uncanny-eye:v4:skins';

export interface EngineActionHooks {
  blink(depth: number, slow: number, double: boolean): void;
  nictitate(strength: number, speed: number, dir: number): void;
  reboot(): void;
  triggerTear(): void;
  flinch(amount: number, arousal: number): void;
  pulseEmotion(emotionIdx: number, strength: number, decaySec: number): void;
  noticeCursor(yaw: number, pitch: number): void;
  noticeTyping(len: number): void;
  lookAt(yaw: number, pitch: number, duration: number, pin: boolean): void;
  clearGaze(): void;
  setPaused(paused: boolean): void;
  reseed(seed: number): void;
  exportANSI(mode: ColorModeId): string;
  exportText(): string;
}

function mergeConfig(base: EyeConfig, patch?: Partial<EyeConfig> | null): EyeConfig {
  if (!patch) return structuredClone(base);
  const next: EyeConfig = {
    ...base,
    ...patch,
    anatomyParams: {
      entity: { ...base.anatomyParams.entity, ...(patch.anatomyParams?.entity ?? {}) },
      masculine: { ...base.anatomyParams.masculine, ...(patch.anatomyParams?.masculine ?? {}) },
      feminine: { ...base.anatomyParams.feminine, ...(patch.anatomyParams?.feminine ?? {}) },
    },
    skinAdjust: { ...base.skinAdjust, ...(patch.skinAdjust ?? {}) },
    loveDilation: { ...base.loveDilation, ...(patch.loveDilation ?? {}) },
    heartPupil: { ...base.heartPupil, ...(patch.heartPupil ?? {}) },
    rageSlit: { ...base.rageSlit, ...(patch.rageSlit ?? {}) },
  };
  if (!(next.anatomy in ANATOMIES)) next.anatomy = base.anatomy;
  if (!(next.emotion in EMOTIONS)) next.emotion = base.emotion;
  if (!(next.renderMode in RENDER_MODES)) next.renderMode = base.renderMode;
  if (!(next.colorMode in COLOR_MODES)) next.colorMode = base.colorMode;
  if (!(next.backdrop in BACKDROPS)) next.backdrop = base.backdrop;
  if (!(next.iris in IRISES)) next.iris = ANATOMIES[next.anatomy].defaultIris;
  if (!(next.organism in ORGANISMS)) next.organism = base.organism;
  if (!(next.skin in SKINS)) next.skin = base.skin;
  if (!(next.lashColor in LASH_COLORS)) next.lashColor = base.lashColor;
  return next;
}

export function loadSavedConfig(): Partial<EyeConfig> | null {
  try {
    const raw = localStorage.getItem(STORAGE_CFG);
    return raw ? (JSON.parse(raw) as Partial<EyeConfig>) : null;
  } catch {
    return null;
  }
}

export function saveConfig(cfg: EyeConfig) {
  try {
    localStorage.setItem(STORAGE_CFG, JSON.stringify(cfg));
  } catch {
    // ignore quota errors
  }
}

export class EyeController {
  private config: EyeConfig;
  private preview: Partial<EyeConfig> | null = null;
  private lastAsciiMode: RenderModeId = 'ascii';
  private listeners = new Set<EyeListener>();
  private hooks: EngineActionHooks | null = null;
  private logs: EyeLogEntry[] = [];
  private nextLogId = 1;
  private telemetry: EyeTelemetry = {
    fps: 60,
    frameMs: 0,
    cols: 0,
    rows: 0,
    pixW: 0,
    pixH: 0,
    yaw: 0,
    pitch: 0,
    pupil: 0.38,
    lid: 1,
    time: 0,
    blinkCount: 0,
    saccadeCount: 0,
    activity: 'пробуждается',
    rageSlit: 0,
    heartWeight: 0,
  };

  constructor(initial?: Partial<EyeConfig>) {
    this.config = mergeConfig(DEFAULT_CONFIG, initial);
    if (this.config.renderMode !== 'pixel') {
      this.lastAsciiMode = this.config.renderMode;
    }
    this.log('Rust/WASM ядро UNCANNY EYE v4.0 инициализировано (seed ' + this.config.seed + ')', 'info');
  }

  attachHooks(hooks: EngineActionHooks | null) {
    this.hooks = hooks;
  }

  subscribe(fn: EyeListener): () => void {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  private emit(ev: EyeEvent) {
    for (const fn of this.listeners) fn(ev);
  }

  log(text: string, kind: EyeLogKind = 'info') {
    const entry: EyeLogEntry = { id: this.nextLogId++, kind, text };
    this.logs.push(entry);
    if (this.logs.length > 80) this.logs.shift();
    this.emit({ type: 'log', entry });
  }

  getLogs(): EyeLogEntry[] {
    return [...this.logs];
  }

  clearLogs() {
    this.logs = [];
    this.log('Консоль очищена', 'info');
  }

  getConfig(): EyeConfig {
    return this.config;
  }

  getEffectiveConfig(): EyeConfig {
    return this.preview ? mergeConfig(this.config, this.preview) : this.config;
  }

  setPreview(patch: Partial<EyeConfig> | null) {
    this.preview = patch;
  }

  updateTelemetry(t: EyeTelemetry) {
    this.telemetry = t;
  }

  getTelemetry(): EyeTelemetry {
    return { ...this.telemetry };
  }

  setConfig(patch: Partial<EyeConfig>, notify = true) {
    const prevSeed = this.config.seed;
    this.config = mergeConfig(this.config, patch);
    if (this.config.renderMode !== 'pixel') {
      this.lastAsciiMode = this.config.renderMode;
    }
    if (this.config.seed !== prevSeed) {
      this.hooks?.reseed(this.config.seed);
    }
    if (notify) this.emit({ type: 'configChange', config: this.config });
  }

  setAnatomy(anatomy: AnatomyId, opts?: { applyLook?: boolean; silent?: boolean }) {
    if (!(anatomy in ANATOMIES)) return;
    const apply = opts?.applyLook ?? this.config.syncAnatomyLook;
    const meta = ANATOMIES[anatomy];
    const patch: Partial<EyeConfig> = { anatomy };
    if (apply) {
      patch.iris = meta.defaultIris;
      patch.organism = meta.defaultOrganism;
    }
    this.setConfig(patch);
    if (!opts?.silent) this.log(`Профиль: ${meta.label} (${meta.source})`, 'eye');
  }

  setAnatomyParams(partial: Partial<AnatomyParams>, anatomy?: AnatomyId) {
    const id = anatomy ?? this.config.anatomy;
    this.setConfig({
      anatomyParams: {
        ...this.config.anatomyParams,
        [id]: { ...this.config.anatomyParams[id], ...partial },
      },
    });
  }

  resetAnatomy(anatomy?: AnatomyId) {
    const id = anatomy ?? this.config.anatomy;
    this.setConfig({
      anatomyParams: {
        ...this.config.anatomyParams,
        [id]: { ...DEFAULT_ANATOMY_PARAMS[id] },
      },
    });
    this.log(`Геометрия ${ANATOMIES[id].label} сброшена`, 'info');
  }

  setEmotion(emotion: EmotionId, opts?: { intensity?: number; silent?: boolean }) {
    if (!(emotion in EMOTIONS)) return;
    const patch: Partial<EyeConfig> = { emotion };
    if (opts?.intensity !== undefined) patch.intensity = Math.max(0, Math.min(1, opts.intensity));
    this.setConfig(patch);
    if (!opts?.silent) this.log(`Эмоция: ${EMOTIONS[emotion].label} (${Math.round((patch.intensity ?? this.config.intensity) * 100)}%)`, 'eye');
  }

  setIntensity(intensity: number) {
    this.setConfig({ intensity: Math.max(0, Math.min(1, intensity)) });
  }

  pulseEmotion(emotion: EmotionId, strength = 0.9, decaySec = 1.6) {
    if (!(emotion in EMOTIONS)) return;
    this.hooks?.pulseEmotion(EMOTIONS[emotion].idx, strength, decaySec);
    this.log(`Импульс: ${EMOTIONS[emotion].label}`, 'eye');
  }

  setBehavior(behavior: BehaviorModeId) {
    if (!BEHAVIOR_MODES.some((b) => b.id === behavior)) return;
    this.setConfig({ behavior });
  }

  setRenderMode(renderMode: RenderModeId) {
    if (!(renderMode in RENDER_MODES)) return;
    if (renderMode !== 'pixel') this.lastAsciiMode = renderMode;
    this.setConfig({ renderMode });
  }

  togglePixelMode(force?: boolean) {
    const toPixel = force ?? this.config.renderMode !== 'pixel';
    this.setRenderMode(toPixel ? 'pixel' : this.lastAsciiMode);
  }

  setPixelOptions(opts: { mode?: PixelSubMode; smoothing?: boolean; aa?: boolean; dither?: boolean; grid?: boolean }) {
    this.setConfig({
      ...(opts.mode !== undefined ? { pixelMode: opts.mode } : {}),
      ...(opts.smoothing !== undefined ? { pixelAA: opts.smoothing } : {}),
      ...(opts.aa !== undefined ? { pixelAA: opts.aa } : {}),
      ...(opts.dither !== undefined ? { pixelDither: opts.dither } : {}),
      ...(opts.grid !== undefined ? { pixelGrid: opts.grid } : {}),
    });
  }

  setCustomGlyphs(glyphs: string, opts?: { autoSort?: boolean; invert?: boolean; contours?: boolean; activate?: boolean }) {
    this.setConfig({
      customGlyphs: glyphs,
      ...(opts?.autoSort !== undefined ? { customGlyphsAutoSort: opts.autoSort } : {}),
      ...(opts?.invert !== undefined ? { customGlyphsInvert: opts.invert } : {}),
      ...(opts?.contours !== undefined ? { customGlyphsContours: opts.contours } : {}),
      ...(opts?.activate ? { renderMode: 'custom' as const } : {}),
    });
  }

  setCellFill(cellFill: CellFillMode) {
    if (!CELL_FILLS.some((f) => f.id === cellFill)) return;
    this.setConfig({ cellFill });
  }

  setColorMode(colorMode: ColorModeId) {
    if (!(colorMode in COLOR_MODES)) return;
    this.setConfig({ colorMode });
  }

  setBackdrop(backdrop: BackdropId) {
    if (!(backdrop in BACKDROPS)) return;
    this.setConfig({ backdrop });
  }

  setIris(iris: string) {
    if (!(iris in IRISES)) return;
    this.setConfig({ iris });
  }

  setOrganism(organism: string) {
    if (!(organism in ORGANISMS)) return;
    this.setConfig({ organism });
  }

  setSkin(skin: string) {
    if (!(skin in SKINS)) return;
    this.setConfig({
      skin,
      skinAdjust: { ...this.config.skinAdjust, useCustom: false },
    });
  }

  setSkinAdjust(partial: Partial<SkinAdjust>) {
    this.setConfig({ skinAdjust: { ...this.config.skinAdjust, ...partial } });
  }

  resetSkinAdjust() {
    this.setConfig({ skinAdjust: { ...DEFAULT_CONFIG.skinAdjust } });
  }

  setLashColor(lashColor: string) {
    if (!(lashColor in LASH_COLORS)) return;
    this.setConfig({ lashColor, useCustomLash: false });
  }

  setLoveDilation(partial: Partial<LoveDilationConfig>) {
    this.setConfig({ loveDilation: { ...this.config.loveDilation, ...partial } });
  }

  setHeartPupil(partial: Partial<HeartPupilConfig>) {
    this.setConfig({ heartPupil: { ...this.config.heartPupil, ...partial } });
  }

  setRageSlit(partial: Partial<RageSlitConfig>) {
    this.setConfig({ rageSlit: { ...this.config.rageSlit, ...partial } });
  }

  setSeed(seed: number) {
    const s = Math.max(0, Math.floor(seed)) >>> 0;
    this.setConfig({ seed: s });
    this.log(`Seed: ${s}`, 'info');
  }

  setPaused(paused: boolean) {
    this.hooks?.setPaused(paused);
  }

  blink(opts?: { depth?: number; slow?: number; double?: boolean }) {
    this.hooks?.blink(opts?.depth ?? 1, opts?.slow ?? 1, Boolean(opts?.double));
  }

  triggerTear() {
    this.hooks?.triggerTear();
    this.log('Выпущена слеза', 'eye');
  }

  /** Restored third-eyelid sweep (original Interactive Terminal Eye `nictitate`). */
  nictitate(strength = 0.85, speed = 1.0, dir = -1) {
    this.hooks?.nictitate(strength, speed, dir);
    this.log('Мигание третьим веком', 'eye');
  }

  /** Restored global light control (original Interactive Terminal Eye `+`/`-`). */
  setLight(value: number) {
    const v = Math.max(0, Math.min(1, value));
    this.setConfig({ light: v }, true);
    this.log(`Свет: ${Math.round(v * 100)}%`, 'info');
  }

  /** Restored global light control step (`+` brightens, `-` dims). */
  adjustLight(delta: number) {
    this.setLight(this.config.light + delta);
  }

  /** Restored third-eyelid visibility toggle (`config.showMembrane`). */
  setShowMembrane(on: boolean) {
    this.setConfig({ showMembrane: on }, true);
    this.log(`Третье веко: ${on ? 'вкл' : 'выкл'}`, 'info');
  }

  /** Restored micro-behavior flags (restlessness / tremor). */
  setMicroFlags(opts: { tremor?: boolean; restless?: boolean }) {
    const patch: Partial<EyeConfig> = {};
    if (opts.tremor !== undefined) patch.microTremor = opts.tremor;
    if (opts.restless !== undefined) patch.microRestless = opts.restless;
    this.setConfig(patch, true);
  }

  /** 1st-v4 API parity convenience. */
  loveDilationMax(v: number) {
    this.setLoveDilation({ maxSize: v });
  }

  /** 1st-v4 API parity convenience. */
  loveDilationStrength(v: number) {
    this.setLoveDilation({ intensity: v });
  }

  startle(intensity = 1) {
    this.hooks?.flinch(intensity, intensity);
    this.pulseEmotion('shock', Math.min(1, intensity), 1.4);
  }

  poke() {
    this.hooks?.flinch(1, 0.9);
    this.blink({ depth: 1, slow: 0.7 });
    this.pulseEmotion('shock', 0.85, 1.1);
  }

  reboot() {
    this.hooks?.reboot();
    this.log('Пробуждение глаза…', 'eye');
  }

  noticeCursor(yaw: number, pitch: number) {
    this.hooks?.noticeCursor(yaw, pitch);
  }

  noticeTyping(len: number) {
    this.hooks?.noticeTyping(len);
  }

  lookAt(yaw: number, pitch: number, opts?: { duration?: number; pin?: boolean; label?: string }) {
    this.hooks?.lookAt(yaw, pitch, opts?.duration ?? 2.4, Boolean(opts?.pin));
  }

  setTarget(nx: number, ny: number, opts?: { pin?: boolean }) {
    this.lookAt(nx * 0.68, ny * 0.44, { duration: 4, pin: opts?.pin ?? true });
  }

  clearGaze() {
    this.hooks?.clearGaze();
  }

  reset() {
    this.config = structuredClone(DEFAULT_CONFIG);
    this.hooks?.reseed(this.config.seed);
    this.emit({ type: 'configChange', config: this.config });
    this.log('Все настройки сброшены к умолчанию', 'info');
  }

  // ---- User presets ----
  getUserPresets(): EyePreset[] {
    try {
      const raw = localStorage.getItem(STORAGE_PRESETS);
      return raw ? (JSON.parse(raw) as EyePreset[]) : [];
    } catch {
      return [];
    }
  }

  listPresets(): EyePreset[] {
    return [...BUILTIN_PRESETS, ...this.getUserPresets()];
  }

  savePreset(name: string): EyePreset[] {
    const clean = name.trim() || `Пресет ${new Date().toLocaleTimeString('ru-RU')}`;
    const preset: EyePreset = {
      id: `user-${Date.now()}`,
      label: clean,
      patch: structuredClone(this.config),
    };
    const next = [...this.getUserPresets(), preset];
    try {
      localStorage.setItem(STORAGE_PRESETS, JSON.stringify(next));
    } catch {
      // ignore
    }
    this.log(`Сохранён пресет «${clean}»`, 'info');
    return next;
  }

  deletePreset(id: string): EyePreset[] {
    const next = this.getUserPresets().filter((p) => p.id !== id);
    try {
      localStorage.setItem(STORAGE_PRESETS, JSON.stringify(next));
    } catch {
      // ignore
    }
    return next;
  }

  applyPreset(id: string): boolean {
    const found = this.listPresets().find((p) => p.id === id);
    if (!found) return false;
    this.setConfig({ ...found.patch, skinAdjust: found.patch.skinAdjust ?? { ...DEFAULT_CONFIG.skinAdjust } });
    this.log(`Применён пресет «${found.label}»`, 'eye');
    return true;
  }

  // ---- Custom skin presets ----
  getCustomSkins(): CustomSkinPreset[] {
    try {
      const raw = localStorage.getItem(STORAGE_SKINS);
      return raw ? (JSON.parse(raw) as CustomSkinPreset[]) : [];
    } catch {
      return [];
    }
  }

  saveCustomSkin(label: string): CustomSkinPreset[] {
    const clean = label.trim() || `Оттенок ${this.getCustomSkins().length + 1}`;
    const swatch = this.config.skinAdjust.useCustom
      ? this.config.skinAdjust.customBase
      : SKINS[this.config.skin]?.swatch ?? '#e6c4b4';
    const item: CustomSkinPreset = {
      id: `skin-${Date.now()}`,
      label: clean,
      skin: this.config.skin,
      adjust: { ...this.config.skinAdjust },
      swatch,
    };
    const next = [...this.getCustomSkins(), item];
    try {
      localStorage.setItem(STORAGE_SKINS, JSON.stringify(next));
    } catch {
      // ignore
    }
    this.log(`Сохранён оттенок кожи «${clean}»`, 'info');
    return next;
  }

  deleteCustomSkin(id: string): CustomSkinPreset[] {
    const next = this.getCustomSkins().filter((s) => s.id !== id);
    try {
      localStorage.setItem(STORAGE_SKINS, JSON.stringify(next));
    } catch {
      // ignore
    }
    return next;
  }

  applyCustomSkin(item: CustomSkinPreset) {
    this.setConfig({ skin: item.skin, skinAdjust: { ...item.adjust } });
  }

  // ---- CLI command execution ----
  executeCommand(raw: string): CommandResult {
    const trimmed = raw.trim();
    if (!trimmed) return { ok: false, message: '' };
    this.log(trimmed, 'input');
    const parts = trimmed.split(/\s+/);
    const cmd = parts[0].toLowerCase();
    const arg = (parts[1] ?? '').toLowerCase();
    const rest = parts.slice(1).join(' ');

    const reply = (ok: boolean, message: string, extra?: Partial<CommandResult>): CommandResult => {
      if (message) this.log(message, ok ? 'eye' : 'error');
      return { ok, message, ...extra };
    };

    if (cmd === 'help' || cmd === '?') {
      return reply(true, 'Команды: anatomy, emotion, intensity, render, color, fill, skin, iris, pupil, behavior, look, blink, double-blink, tear, nictitate, light, startle, seed, snapshot, export, status, reset, api, clear');
    }
    if (cmd === 'clear') return { ok: true, message: '', action: 'clear' };
    if (cmd === 'api') return reply(true, 'Открываю API v4.0', { action: 'api' });
    if (cmd === 'snapshot' || cmd === 'png') return reply(true, 'Сохраняю PNG…', { action: 'snapshot' });
    if (cmd === 'fullscreen') return reply(true, 'Полноэкранный режим', { action: 'fullscreen' });
    if (cmd === 'reset') {
      this.reset();
      return { ok: true, message: 'Сброшено к умолчанию' };
    }
    if (cmd === 'status') {
      const c = this.config;
      const t = this.telemetry;
      return reply(
        true,
        `${ANATOMIES[c.anatomy].label} · ${EMOTIONS[c.emotion].label} ${Math.round(c.intensity * 100)}% · ${RENDER_MODES[c.renderMode].label} · ${c.colorMode} · ${t.fps.toFixed(0)} FPS (${t.frameMs.toFixed(1)} ms) · pupil ${Math.round(t.pupil * 100)}% · seed ${c.seed}`,
      );
    }
    if (cmd === 'blink') {
      this.blink();
      return reply(true, 'Моргнул');
    }
    if (cmd === 'double-blink') {
      this.blink({ double: true });
      return reply(true, 'Двойное моргание');
    }
    if (cmd === 'nictitate' || cmd === 'membrane' || cmd === 'плёнка' || cmd === 'пленка') {
      this.nictitate();
      return reply(true, 'Третье веко');
    }
    if (cmd === 'light' || cmd === 'свет') {
      if (arg === 'up' || arg === '+' || arg === 'ярче') {
        this.adjustLight(0.05);
      } else if (arg === 'down' || arg === '-' || arg === 'темнее') {
        this.adjustLight(-0.05);
      } else if (arg === 'toggle' || arg === 'микро') {
        this.setMicroFlags({ tremor: !this.config.microTremor, restless: !this.config.microRestless });
        return reply(true, `Микро-поведение: ${this.config.microTremor ? 'вкл' : 'выкл'}`);
      } else {
        const v = parseFloat(arg);
        if (!Number.isNaN(v)) this.setLight(v > 1 ? v / 100 : v);
        else return reply(true, `Свет: ${Math.round(this.config.light * 100)}% (light up|down|0..100)`);
      }
      return reply(true, `Свет: ${Math.round(this.config.light * 100)}%`);
    }
    if (cmd === 'tear') {
      this.triggerTear();
      return { ok: true, message: 'Выпущена слеза' };
    }
    if (cmd === 'startle') {
      this.startle();
      return { ok: true, message: 'Вздрогнул' };
    }
    if (cmd === 'poke') {
      this.poke();
      return { ok: true, message: 'Реакция на касание' };
    }
    if (cmd === 'reboot') {
      this.reboot();
      return { ok: true, message: 'Перезапуск пробуждения' };
    }
    if (cmd === 'anatomy' || cmd === 'model') {
      const map: Record<string, AnatomyId> = { entity: 'entity', masculine: 'masculine', masc: 'masculine', male: 'masculine', feminine: 'feminine', fem: 'feminine', female: 'feminine' };
      if (map[arg]) {
        this.setAnatomy(map[arg]);
        return { ok: true, message: `Профиль: ${map[arg]}` };
      }
      return reply(false, 'Доступно: entity, masculine, feminine');
    }
    if (cmd === 'emotion' || cmd === 'mood') {
      const key = parts.slice(1).join('-').toLowerCase();
      if (key in EMOTIONS) {
        this.setEmotion(key as EmotionId);
        return { ok: true, message: `Эмоция: ${EMOTIONS[key as EmotionId].label}` };
      }
      return reply(false, `Неизвестная эмоция. Доступно: ${Object.keys(EMOTIONS).join(', ')}`);
    }
    if (cmd === 'intensity') {
      const v = parseFloat(arg);
      if (!Number.isNaN(v)) {
        const norm = v > 1 ? v / 100 : v;
        this.setIntensity(norm);
        return reply(true, `Интенсивность: ${Math.round(this.config.intensity * 100)}%`);
      }
      return reply(false, 'Укажите число 0..1 (или 0..100)');
    }
    if (cmd === 'render' || cmd === 'style') {
      if (arg in RENDER_MODES) {
        this.setRenderMode(arg as RenderModeId);
        return reply(true, `Рендер: ${RENDER_MODES[arg as RenderModeId].label}`);
      }
      return reply(false, `Доступно: ${Object.keys(RENDER_MODES).join(', ')}`);
    }
    if (cmd === 'color' || cmd === 'palette') {
      if (arg in COLOR_MODES) {
        this.setColorMode(arg as ColorModeId);
        return reply(true, `Палитра: ${COLOR_MODES[arg as ColorModeId].label}`);
      }
      return reply(false, `Доступно: ${Object.keys(COLOR_MODES).join(', ')}`);
    }
    if (cmd === 'fill') {
      if (CELL_FILLS.some((f) => f.id === arg)) {
        this.setCellFill(arg as CellFillMode);
        return reply(true, `Заливка ячеек: ${arg}`);
      }
      return reply(false, 'Доступно: void, veil, solid');
    }
    if (cmd === 'skin') {
      if (arg in SKINS) {
        this.setSkin(arg);
        return reply(true, `Кожа: ${SKINS[arg].label}`);
      }
      if (arg.startsWith('#')) {
        this.setSkinAdjust({ useCustom: true, customBase: arg });
        return reply(true, `Свой цвет кожи: ${arg}`);
      }
      return reply(false, `Доступно: ${Object.keys(SKINS).join(', ')} или #hex`);
    }
    if (cmd === 'iris') {
      if (arg in IRISES) {
        this.setIris(arg);
        return reply(true, `Радужка: ${IRISES[arg].label}`);
      }
      return reply(false, `Доступно: ${Object.keys(IRISES).join(', ')}`);
    }
    if (cmd === 'pupil') {
      if (PUPIL_SHAPES.some((p) => p.id === arg)) {
        this.setAnatomyParams({ pupilShape: arg as PupilShapeMode });
        return reply(true, `Форма зрачка: ${arg}`);
      }
      return reply(false, `Доступно: ${PUPIL_SHAPES.map((p) => p.id).join(', ')}`);
    }
    if (cmd === 'behavior' || cmd === 'mode') {
      if (BEHAVIOR_MODES.some((b) => b.id === arg)) {
        this.setBehavior(arg as BehaviorModeId);
        return reply(true, `Поведение: ${arg}`);
      }
      return reply(false, `Доступно: ${BEHAVIOR_MODES.map((b) => b.id).join(', ')}`);
    }
    if (cmd === 'look') {
      if (arg === 'left') this.lookAt(-0.62, 0);
      else if (arg === 'right') this.lookAt(0.62, 0);
      else if (arg === 'up') this.lookAt(0, -0.38);
      else if (arg === 'down') this.lookAt(0, 0.38);
      else if (arg === 'center') this.lookAt(0, 0);
      else {
        const y = parseFloat(arg);
        const p = parseFloat(parts[2] ?? '0');
        if (!Number.isNaN(y)) this.lookAt(y, Number.isNaN(p) ? 0 : p);
        else return reply(false, 'look left|right|up|down|center|<yaw> <pitch>');
      }
      return reply(true, `Взгляд: ${rest}`);
    }
    if (cmd === 'seed') {
      const s = parseInt(arg, 10);
      if (!Number.isNaN(s)) {
        this.setSeed(s);
        return { ok: true, message: `Seed установлен: ${s}` };
      }
      return reply(false, 'Укажите целое число');
    }
    if (cmd === 'export') {
      if (arg === 'ansi' || arg === 'ansi256' || arg === 'text' || arg === 'json' || arg === 'copy') {
        return reply(true, `Экспорт ${arg}…`, { action: arg });
      }
      return reply(false, 'export ansi|ansi256|text|json|copy');
    }
    if (cmd === 'tab' && ['overview', 'anatomy', 'rendering', 'emotions', 'appearance', 'animation', 'customization'].includes(arg)) {
      return reply(true, `Раздел: ${arg}`, { action: 'tab', tab: arg as CommandResult['tab'] });
    }
    return reply(false, `Неизвестная команда «${trimmed}». Введите help.`);
  }

  // ---- External AI-agent API (window.__UNCANNY_EYE__ v4.0, backwards-compatible with v3.0) ----
  attachAgentBridge(): () => void {
    const api = {
      version: '4.0',
      engine: 'rust-wasm',
      // Anatomy & presets
      setAnatomy: (anatomy: AnatomyId, opts?: { applyLook?: boolean }) => this.setAnatomy(anatomy, { ...opts, silent: true }),
      setAnatomyParams: (partial: Partial<AnatomyParams>, anatomy?: AnatomyId) => this.setAnatomyParams(partial, anatomy),
      resetAnatomy: (anatomy?: AnatomyId) => this.resetAnatomy(anatomy),
      applyPreset: (id: string) => this.applyPreset(id),
      savePreset: (name: string) => this.savePreset(name),
      deletePreset: (id: string) => this.deletePreset(id),
      listPresets: () => this.listPresets(),
      // Emotions & intensity
      setEmotion: (emotion: EmotionId, intensity?: number) => this.setEmotion(emotion, { intensity, silent: true }),
      setIntensity: (intensity: number) => this.setIntensity(intensity),
      pulseEmotion: (emotion: EmotionId, strength?: number, decaySec?: number) => this.pulseEmotion(emotion, strength, decaySec),
      triggerTear: () => this.triggerTear(),
      // Restored from the original Interactive Terminal Eye
      nictitate: (strength?: number, speed?: number, dir?: number) => this.nictitate(strength, speed, dir),
      setLight: (value: number) => this.setLight(value),
      adjustLight: (delta: number) => this.adjustLight(delta),
      setShowMembrane: (on: boolean) => this.setShowMembrane(on),
      setMicroFlags: (opts: { tremor?: boolean; restless?: boolean }) => this.setMicroFlags(opts),
      // 1st-v4 API parity conveniences
      loveDilationMax: (v: number) => this.loveDilationMax(v),
      loveDilationStrength: (v: number) => this.loveDilationStrength(v),
      // New v4 pupil & skin controls
      setLoveDilation: (opts: Partial<LoveDilationConfig>) => this.setLoveDilation(opts),
      setHeartPupil: (opts: Partial<HeartPupilConfig>) => this.setHeartPupil(opts),
      setRageSlit: (opts: Partial<RageSlitConfig>) => this.setRageSlit(opts),
      setSkinAdjust: (opts: Partial<SkinAdjust>) => this.setSkinAdjust(opts),
      saveCustomSkin: (label: string) => this.saveCustomSkin(label),
      listCustomSkins: () => this.getCustomSkins(),
      setSeed: (seed: number) => this.setSeed(seed),
      // Gaze & behavior
      setBehavior: (mode: BehaviorModeId) => this.setBehavior(mode),
      lookAt: (yaw: number, pitch: number, duration?: number, pin?: boolean) => this.lookAt(yaw, pitch, { duration, pin }),
      setTarget: (nx: number, ny: number, pin?: boolean) => this.setTarget(nx, ny, { pin }),
      clearGaze: () => this.clearGaze(),
      // Rendering
      setRenderMode: (mode: RenderModeId) => this.setRenderMode(mode),
      setStyle: (mode: RenderModeId) => this.setRenderMode(mode),
      togglePixelMode: (force?: boolean) => this.togglePixelMode(force),
      setCustomGlyphs: (glyphs: string, opts?: { autoSort?: boolean; invert?: boolean; contours?: boolean; activate?: boolean }) =>
        this.setCustomGlyphs(glyphs, opts),
      setPixelOptions: (opts: { mode?: PixelSubMode; smoothing?: boolean; aa?: boolean; dither?: boolean; grid?: boolean }) =>
        this.setPixelOptions(opts),
      setCellFill: (fill: CellFillMode) => this.setCellFill(fill),
      // Palette & appearance
      setColorMode: (mode: ColorModeId) => this.setColorMode(mode),
      setBackdrop: (backdrop: BackdropId) => this.setBackdrop(backdrop),
      setIris: (iris: string) => this.setIris(iris),
      setOrganism: (organism: string) => this.setOrganism(organism),
      setSkin: (skin: string) => this.setSkin(skin),
      setLashColor: (color: string) => this.setLashColor(color),
      // Animation
      setPaused: (paused: boolean) => this.setPaused(paused),
      blink: (opts?: number | { depth?: number; slow?: number; double?: boolean }) =>
        this.blink(typeof opts === 'number' ? { slow: opts } : opts),
      startle: (intensity?: number) => this.startle(intensity),
      poke: () => this.poke(),
      reboot: () => this.reboot(),
      // State & export
      setConfig: (partial: Partial<EyeConfig>) => this.setConfig(partial, true),
      getConfig: () => structuredClone(this.config),
      getTelemetry: () => this.getTelemetry(),
      getState: () => ({ config: structuredClone(this.config), telemetry: this.getTelemetry() }),
      exportANSI: (mode?: ColorModeId) => this.hooks?.exportANSI(mode ?? this.config.colorMode) ?? '',
      exportText: () => this.hooks?.exportText() ?? '',
      command: (text: string) => this.executeCommand(text),
      subscribe: (fn: EyeListener) => this.subscribe(fn),
      reset: () => this.reset(),
      // Metadata catalogs
      anatomies: Object.keys(ANATOMIES),
      emotions: Object.keys(EMOTIONS),
      renderModes: Object.keys(RENDER_MODES),
      colorModes: Object.keys(COLOR_MODES),
      backdrops: Object.keys(BACKDROPS),
      irises: Object.keys(IRISES),
      organisms: Object.keys(ORGANISMS),
      skins: Object.keys(SKINS),
    };

    const win = window as unknown as Record<string, unknown>;
    win.__UNCANNY_EYE__ = api;

    const onMessage = (ev: MessageEvent) => {
      const data = ev.data;
      if (!data || typeof data !== 'object' || data.source !== 'uncanny-eye-agent') return;
      const method = data.method as keyof typeof api;
      const args = Array.isArray(data.args) ? data.args : [];
      const fn = api[method];
      if (typeof fn === 'function') {
        try {
          const result = (fn as (...a: unknown[]) => unknown)(...args);
          if (data.id && ev.source && 'postMessage' in ev.source) {
            (ev.source as Window).postMessage({ source: 'uncanny-eye', id: data.id, result }, '*');
          }
          this.log(`[api] ${String(method)}(${args.map((a: unknown) => JSON.stringify(a)).join(', ')})`, 'api');
        } catch (err) {
          this.log(`[api] error in ${String(method)}: ${String(err)}`, 'error');
        }
      }
    };
    window.addEventListener('message', onMessage);
    return () => {
      window.removeEventListener('message', onMessage);
      delete win.__UNCANNY_EYE__;
    };
  }
}
