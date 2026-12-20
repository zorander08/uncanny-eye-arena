import {keys,type Motion} from './motion';
import { measure } from './benchmark';
import {
  ANATOMIES,
  ANATOMY_INDEX,
  BACKDROP_INDEX,
  BACKDROPS,
  BEHAVIOR_INDEX,
  BUILTIN_PRESETS,
  COLOR_INDEX,
  COLOR_MODES,
  DEFAULT_ANATOMY_PARAMS,
  DEFAULT_CONFIG,
  DEFAULT_HEART_CONFIG,
  DEFAULT_SKIN_ADJUST,
  EMOTION_INDEX,
  EMOTIONS,
  FILL_INDEX,
  IRISES,
  LASH_COLORS,
  ORGANISMS,
  PUPIL_INDEX,
  RENDER_INDEX,
  RENDER_MODES,
  SKINS,
} from './catalog';
import { PresetApiClient, loadSavedApiBaseUrl } from './presetApi';
import {
  cloneAnatomyParams,
  loadCustomSkins,
  loadUserPresets,
  sanitizeConfig,
  saveConfig,
  saveCustomSkins,
  saveUserPresets,
} from './storage';
import type {
  AnatomyId,
  AnatomyParams,
  BackdropId,
  BehaviorModeId,
  CellFillMode,
  ColorModeId,
  CustomSkinPreset,
  EmotionId,
  EyeConfig,
  EyePreset,
  EyeTelemetry,
  HeartPupilConfig,
  LogEntry,
  LogKind,
  PixelSubMode,
  RenderModeId,
  SkinAdjust,
} from './types';
import { WASM_BASE64, WASM_BYTE_LENGTH, WASM_EXPORT_COUNT, WASM_SHA256 } from './wasmBytes';

export interface WasmExports {
  memory: WebAssembly.Memory;
  wasm_alloc(len: number): number;
  wasm_dealloc(ptr: number, len: number): void;
  engine_new(seed: number): number;
  engine_free(ptr: number): void;
  engine_apply_config(ptr: number, data: number, len: number): void;
  engine_apply_anatomy_params(ptr: number, anatomy: number, data: number, len: number): void;
  engine_set_custom_glyphs(ptr: number, utf8: number, len: number): void;
  engine_set_emotion(ptr: number, emotion: number, intensity: number): void;
  engine_pulse_emotion(ptr: number, emotion: number, strength: number, decay: number): void;
  engine_notice_pointer(ptr: number, nx: number, ny: number): void;
  engine_notice_typing(ptr: number, len: number): void;
  engine_look_at(ptr: number, yaw: number, pitch: number, duration: number, pin: number): void;
  engine_clear_gaze(ptr: number): void;
  engine_blink(ptr: number, depth: number, slow: number, dbl: number): void;
  engine_dilate(ptr: number, amount: number): void;
  engine_startle(ptr: number, intensity: number): void;
  engine_poke(ptr: number): void;
  engine_trigger_tear(ptr: number): void;
  engine_reboot(ptr: number): void;
  engine_skip_boot(ptr: number): void;
  engine_step(ptr: number, dt: number): void;
  engine_shade(ptr: number, cols: number, rows: number, w: number, h: number, cw: number, ch: number, zoom: number): void;
  engine_render_preview(ptr: number, anat: number, em: number, iris: number, org: number, skin: number, cm: number, ps: number, w: number, h: number, zoom: number): void;
  engine_exec_command(ptr: number, utf8: number, len: number): number;
  engine_export_ansi(ptr: number, cm: number): number;
  engine_export_diff_ansi(ptr: number, cm: number): number;
  engine_diff_ansi_ptr(ptr: number): number;
  engine_export_text(ptr: number): number;
  engine_pix_w(ptr: number): number;
  engine_pix_h(ptr: number): number;
  engine_pix_rgba_ptr(ptr: number): number;
  engine_pix_ox(ptr: number): number;
  engine_pix_oy(ptr: number): number;
  engine_pix_step_x(ptr: number): number;
  engine_pix_step_y(ptr: number): number;
  engine_cols(ptr: number): number;
  engine_rows(ptr: number): number;
  engine_ox(ptr: number): number;
  engine_oy(ptr: number): number;
  engine_chars_ptr(ptr: number): number;
  engine_fg_ptr(ptr: number): number;
  engine_bg_rgba_ptr(ptr: number): number;
  engine_has_bg_ptr(ptr: number): number;
  engine_preview_w(ptr: number): number;
  engine_preview_h(ptr: number): number;
  engine_preview_rgba_ptr(ptr: number): number;
  engine_telemetry_ptr(ptr: number): number;
  engine_activity_ptr(ptr: number): number;
  engine_activity_len(ptr: number): number;
  engine_ansi_ptr(ptr: number): number;
  engine_text_ptr(ptr: number): number;
  engine_cmd_msg_ptr(ptr: number): number;
  engine_cmd_msg_len(ptr: number): number;
  engine_cmd_action_ptr(ptr: number): number;
  engine_cmd_action_len(ptr: number): number;
  engine_atlas_cp_ptr(ptr: number, count: number): number;
  engine_atlas_alloc_alpha(ptr: number, cellW: number, cellH: number, count: number): number;
  engine_composite_ascii(ptr: number, showBg: number): number;
  engine_ascii_rgba_ptr(ptr: number): number;
  engine_ascii_rgba_w(ptr: number): number;
  engine_ascii_rgba_h(ptr: number): number;
  engine_set_quality_scale(ptr: number, scale: number): void;
  engine_set_preview_emotion(ptr: number, emotion: number, intensity: number): void;
  engine_clear_preview_emotion(ptr: number): void;
  engine_render_static(ptr: number, cols: number, rows: number, w: number, h: number, cw: number, ch: number, zoom: number, time: number): void;
  engine_version_ptr(): number;
  engine_version_len(): number;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8');
const INITIAL_STR_SCRATCH = 4096;
const MAX_COMMAND_BYTES = 8192;

function decodeBase64(b64: string): Uint8Array<ArrayBuffer> {
  if (typeof atob === 'function') {
    const bin = atob(b64);
    const bytes = new Uint8Array(new ArrayBuffer(bin.length));
    for (let i = 0; i < bin.length; i++) {
      bytes[i] = bin.charCodeAt(i);
    }
    return bytes;
  }
  const nodeBuf = Buffer.from(b64, 'base64');
  const bytes = new Uint8Array(new ArrayBuffer(nodeBuf.length));
  bytes.set(nodeBuf);
  return bytes;
}

/**
 * Encodes UTF-8 without exceeding `maxBytes` and never slicing mid-codepoint.
 */
export function encodeUtf8Bounded(text: string, maxBytes: number): Uint8Array {
  const full = encoder.encode(text);
  if (full.length <= maxBytes) return full;
  let end = maxBytes;
  while (end > 0 && (full[end] & 0xc0) === 0x80) {
    end--;
  }
  return full.subarray(0, end);
}

function hexToRgb(hex: string): [number, number, number] {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  if (!m) return [255, 76, 148];
  return [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)];
}

let cachedModulePromise: Promise<WebAssembly.Module> | null = null;
export function loadWasmModule(): Promise<WebAssembly.Module> {
  if (!cachedModulePromise) {
    const bytes = decodeBase64(WASM_BASE64);
    cachedModulePromise = WebAssembly.compile(bytes);
  }
  return cachedModulePromise;
}

export interface WasmMetadata {
  version: string;
  byteLength: number;
  sha256: string;
  exportCount: number;
  memoryMb: number;
}

export interface BenchmarkScenarioResult {
  scenario: string;
  resolution: string;
  avgMs: number;
  p50Ms: number;
  p95Ms: number;
  rendererFps: number;
  displayFps: number;
  nsPerPx: number;
  hit180Pct: number;
  memoryMb: number;
}

export type EyeListener = (ev: { type: 'config'; config: EyeConfig } | { type: 'log'; logs: LogEntry[] }) => void;

export interface CommandOutcome {
  ok: boolean;
  message: string;
  action: string;
}

/**
 * Thin, strict TypeScript bridge around `uncanny-eye-wasm` (v4.2.0-final).
 * Zero simulation, geometry, or shading logic runs in JS/TS.
 *
 * Fixes integrated:
 * - Embedded verified single-file WASM binary (zero missing `/wasm/*.wasm` 404).
 * - Growable bounds-checked `strScratch` buffer (4096B+) for UTF-8 Cyrillic commands & custom glyphs.
 * - Optional REST client (`POST /api/presets`, `POST /api/skins`) with offline `localStorage` fallback.
 * - Cached typed-array views keyed on `memory.buffer` (zero per-frame `Float32Array` allocations).
 * - Single shared engine preview renderer (zero leaked thumbnail WASM handles).
 */
export class EyeController {
  private w: WasmExports;
  private ptr: number;
  private cfgScratch: number;
  private paramScratch: number;
  private strScratch: number;
  private strScratchCap = INITIAL_STR_SCRATCH;
  private lastMemBuf: ArrayBufferLike | null = null;
  private cfgViewCache: Float32Array | null = null;
  private paramViewCache: Float32Array | null = null;
  private telemViewCache: Float32Array | null = null;

  private config: EyeConfig;
  private preview: Partial<EyeConfig> | null = null;
  private restoreBiolum = false;
  private lastRenderModeBeforePixel: RenderModeId = 'ascii';
  private paused = false;
  private nearFocus = 0;
  private lastGlyphs = '';
  private lastAtlasKey = '';
  private dirty = true;
  private listeners = new Set<EyeListener>();
  private logs: LogEntry[] = [];
  private logSeq = 1;
  private userPresets: EyePreset[];
  private customSkins: CustomSkinPreset[];
  private saveTimer: number | null = null;
  readonly apiClient: PresetApiClient;

  private telemetry: EyeTelemetry = {
    fps: 0,
    frameMs: 0,
    cols: 0,
    rows: 0,
    yaw: 0,
    pitch: 0,
    lid: 0,
    pupil: 0.4,
    time: 0,
    blinkCount: 0,
    saccadeCount: 0,
    tearCount: 0,
    slitWeight: 0,
    heartWeight: 0,
    loveWeight: 0,
    activity: 'инициализация Rust/WASM',
  };

  constructor(exports: WasmExports, initial?: EyeConfig, apiClient?: PresetApiClient) {
    this.w = exports;
    this.apiClient = apiClient ?? new PresetApiClient({ baseUrl: loadSavedApiBaseUrl() });
    this.config = initial ? sanitizeConfig(initial) : sanitizeConfig(DEFAULT_CONFIG);
    if (this.config.renderMode !== 'pixel') this.lastRenderModeBeforePixel = this.config.renderMode;
    this.userPresets = loadUserPresets();
    this.customSkins = loadCustomSkins();
    this.ptr = this.w.engine_new(this.config.seed);
    this.cfgScratch = this.w.wasm_alloc(128 * 4);
    this.paramScratch = this.w.wasm_alloc(24 * 4);
    this.strScratch = this.w.wasm_alloc(this.strScratchCap);
    this.pushConfigToWasm(true);
    this.log(
      `Rust/WASM uncanny-eye-core v${this.getEngineVersion()} (${(WASM_BYTE_LENGTH / 1024).toFixed(1)} KB, ${WASM_EXPORT_COUNT} exports). Введите help.`,
      'system',
    );
  }

  static async create(initial?: EyeConfig, apiClient?: PresetApiClient): Promise<EyeController> {
    const mod = await loadWasmModule();
    const inst = await WebAssembly.instantiate(mod);
    return new EyeController(inst.exports as unknown as WasmExports, initial, apiClient);
  }

  dispose() {
    if (this.saveTimer !== null && typeof window !== 'undefined') window.clearTimeout(this.saveTimer);
    this.w.wasm_dealloc(this.cfgScratch, 128 * 4);
    this.w.wasm_dealloc(this.paramScratch, 24 * 4);
    this.w.wasm_dealloc(this.strScratch, this.strScratchCap);
    this.w.engine_free(this.ptr);
    this.cfgViewCache = null;
    this.paramViewCache = null;
    this.telemViewCache = null;
    this.views.length = 0;
    this.lastMemBuf = null;
  }

  private ensureViews() {
    if (this.lastMemBuf !== this.w.memory.buffer) {
      this.lastMemBuf = this.w.memory.buffer;
      this.cfgViewCache = new Float32Array(this.lastMemBuf, this.cfgScratch, 128);
      this.paramViewCache = new Float32Array(this.lastMemBuf, this.paramScratch, 24);
      this.telemViewCache = new Float32Array(this.lastMemBuf, this.w.engine_telemetry_ptr(this.ptr), 16);
    }
  }

  private ensureStrScratch(minBytes: number): number {
    if (minBytes > this.strScratchCap) {
      const nextCap = Math.max(minBytes, this.strScratchCap * 2);
      const nextPtr = this.w.wasm_alloc(nextCap);
      if (nextPtr !== 0) {
        this.w.wasm_dealloc(this.strScratch, this.strScratchCap);
        this.strScratch = nextPtr;
        this.strScratchCap = nextCap;
        this.views.length = 0;
    this.lastMemBuf = null;
      }
    }
    return this.strScratch;
  }

  private writeStrToScratch(bytes: Uint8Array): number {
    const safeBytes = bytes.length > this.strScratchCap ? bytes.subarray(0, this.strScratchCap) : bytes;
    const ptr = this.ensureStrScratch(safeBytes.length);
    const len = Math.min(safeBytes.length, this.strScratchCap);
    new Uint8Array(this.w.memory.buffer, ptr, len).set(safeBytes.subarray(0, len));
    return len;
  }

  getEngineVersion(): string {
    const p = this.w.engine_version_ptr();
    const l = this.w.engine_version_len();
    return decoder.decode(new Uint8Array(this.w.memory.buffer, p, l));
  }

  getWasmMeta(): WasmMetadata {
    return {
      version: this.getEngineVersion(),
      byteLength: WASM_BYTE_LENGTH,
      sha256: WASM_SHA256,
      exportCount: WASM_EXPORT_COUNT,
      memoryMb: this.getWasmMemoryMb(),
    };
  }

  setApiBaseUrl(url: string) {
    this.apiClient.setBaseUrl(url);
    this.log(
      url.trim() ? `Синхронизация пресетов включена: ${this.apiClient.getBaseUrl()}` : 'Режим офлайн: пресеты хранятся только в localStorage.',
      'system',
    );
  }

  async syncFromServer(): Promise<{ presets: number; skins: number } | null> {
    if (!this.apiClient.enabled) return null;
    const [presets, skins] = await Promise.all([this.apiClient.listPresets(), this.apiClient.listSkins()]);
    if (presets) this.hydrateServerPresets(presets);
    if (skins) this.hydrateServerSkins(skins);
    return { presets: presets?.length ?? 0, skins: skins?.length ?? 0 };
  }

  subscribe(fn: EyeListener): () => void {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  private needsPaint=false;
  private emitConfig(flushed=false) {
    this.needsPaint=true;
    if(!flushed)this.dirty = true;
    for (const fn of this.listeners) fn({ type: 'config', config: this.config });
    if (typeof window !== 'undefined') {
      if (this.saveTimer !== null) window.clearTimeout(this.saveTimer);
      this.saveTimer = window.setTimeout(() => saveConfig(this.config), 220);
    }
  }

  log(text: string, kind: LogKind = 'system') {
    if (!text) return;
    this.logs = [...this.logs.slice(-79), { id: this.logSeq++, kind, text }];
    for (const fn of this.listeners) fn({ type: 'log', logs: this.logs });
  }

  getLogs(): LogEntry[] {
    return this.logs;
  }

  getConfig(): EyeConfig {
    return this.config;
  }

  getEffectiveConfig(): EyeConfig {
    return this.preview ? { ...this.config, ...this.preview } : this.config;
  }

  setPreview(partial: Partial<EyeConfig> | null) {
    this.preview = partial;
    this.dirty = true;
  }

  getTelemetry(): EyeTelemetry {
    return this.telemetry;
  }

  hasPendingConfig(): boolean {
    return this.dirty||this.needsPaint;
  }

  isPaused(): boolean {
    return this.paused;
  }

  setPaused(p: boolean) {
    this.paused = p;
    this.dirty = true;
    for (const fn of this.listeners) fn({ type: 'config', config: this.config });
  }

  setNearFocus(v: number) {
    if (Math.abs(this.nearFocus - v) > 0.002 || (v === 0 && this.nearFocus !== 0)) {
      this.nearFocus = v;
      this.dirty = true;
    }
  }

  setConfig(partial: Partial<EyeConfig>, markDirty = true) {
    const next = sanitizeConfig({ ...this.config, ...partial });
    if (partial.renderMode && partial.renderMode !== 'pixel') {
      this.lastRenderModeBeforePixel = partial.renderMode;
    }
    const repeat = partial.emotion !== undefined && next.emotion === this.config.emotion;
    this.config = next;
    if (partial.emotion !== undefined || partial.intensity !== undefined) {
      this.preview = null;
      this.dirty = true;
      this.pushConfigToWasm();
      if (repeat) this.w.engine_set_emotion(this.ptr, EMOTION_INDEX[next.emotion], next.intensity);
    }
    if (markDirty) this.emitConfig(partial.emotion !== undefined || partial.intensity !== undefined);
  }

  setAnatomy(anatomy: AnatomyId, opts?: { applyLook?: boolean }) {
    const applyLook = opts?.applyLook ?? this.config.syncAnatomyLook;
    const patch: Partial<EyeConfig> = { anatomy };
    if (applyLook && anatomy !== this.config.anatomy) {
      if (this.config.anatomy === 'entity') {
        this.restoreBiolum = this.config.colorMode === 'biolum';
        if (this.restoreBiolum) patch.colorMode = 'truecolor';
      } else if (anatomy === 'entity' && this.restoreBiolum && this.config.colorMode === 'truecolor') {
        patch.colorMode = 'biolum';
      }
      patch.iris = this.config.profileIris[anatomy] ?? ANATOMIES[anatomy].defaultIris;
      if (anatomy !== 'entity') {
        patch.skin = this.config.profileSkin[anatomy] ?? ANATOMIES[anatomy].defaultSkin;
      }
      patch.showSpores = anatomy === 'entity';
    }
    this.setConfig(patch);
  }

  setAnatomyParams(partial: Partial<AnatomyParams>, anatomy?: AnatomyId) {
    const id = anatomy ?? this.config.anatomy;
    const nextParams = cloneAnatomyParams(this.config.anatomyParams);
    nextParams[id] = { ...nextParams[id], ...partial };
    this.setConfig({ anatomyParams: nextParams });
  }

  resetAnatomy(anatomy?: AnatomyId) {
    const id = anatomy ?? this.config.anatomy;
    const nextParams = cloneAnatomyParams(this.config.anatomyParams);
    nextParams[id] = { ...DEFAULT_ANATOMY_PARAMS[id] };
    this.setConfig({ anatomyParams: nextParams });
  }

  setEmotion(emotion: EmotionId, opts?: { intensity?: number }) {
    const intensity = opts?.intensity ?? this.config.intensity;
    this.setConfig({ emotion, intensity });

  }

  setIntensity(intensity: number) {
    this.setConfig({ intensity });
  }

  pulseEmotion(emotion: EmotionId, strength = this.config.motion.strength, decaySec = this.config.motion.decay) {
    this.pushConfigToWasm();
    this.dirty = true;
    this.w.engine_pulse_emotion(this.ptr, EMOTION_INDEX[emotion], strength, decaySec);
  }

  setBehavior(behavior: BehaviorModeId) {
    this.setConfig({ behavior });
  }

  setRenderMode(renderMode: RenderModeId) {
    this.setConfig({ renderMode });
  }

  togglePixelMode(force?: boolean) {
    const wantPixel = force !== undefined ? force : this.config.renderMode !== 'pixel';
    this.setConfig({ renderMode: wantPixel ? 'pixel' : this.lastRenderModeBeforePixel });
  }

  setCustomGlyphs(glyphs: string, opts?: { autoSort?: boolean; invert?: boolean; contours?: boolean; activate?: boolean }) {
    this.setConfig({
      customGlyphs: glyphs,
      customAutoSort: opts?.autoSort ?? this.config.customAutoSort,
      customInvert: opts?.invert ?? this.config.customInvert,
      customContours: opts?.contours ?? this.config.customContours,
      renderMode: opts?.activate ? 'custom' : this.config.renderMode,
    });
  }

  setPixelOptions(opts: { mode?: PixelSubMode; smoothing?: boolean; grid?: boolean }) {
    this.setConfig({
      pixelMode: opts.mode ?? this.config.pixelMode,
      pixelSmoothing: opts.smoothing ?? this.config.pixelSmoothing,
      pixelGrid: opts.grid ?? this.config.pixelGrid,
    });
  }

  setCellFill(cellFill: CellFillMode) {
    this.setConfig({ cellFill });
  }

  setColorMode(colorMode: ColorModeId) {
    this.setConfig({ colorMode });
  }

  setBackdrop(backdrop: BackdropId) {
    this.setConfig({ backdrop });
  }

  setIris(iris: string) {
    if (!(iris in IRISES)) return;
    this.setConfig({
      iris,
      profileIris: { ...this.config.profileIris, [this.config.anatomy]: iris },
    });
  }

  setOrganism(organism: string) {
    if (!(organism in ORGANISMS)) return;
    this.setConfig({ organism });
  }

  setSkin(skin: string) {
    if (!(skin in SKINS)) return;
    this.setConfig({
      skin,
      profileSkin: { ...this.config.profileSkin, [this.config.anatomy]: skin },
    });
  }

  setSkinAdjust(partial: Partial<SkinAdjust>) {
    this.setConfig({ skinAdjust: { ...this.config.skinAdjust, ...partial } });
  }

  resetSkinAdjust() {
    this.setConfig({ skinAdjust: { ...DEFAULT_SKIN_ADJUST } });
  }

  setHeartPupil(partial: Partial<HeartPupilConfig>) {
    this.setConfig({ heart: { ...this.config.heart, ...partial } });
  }

  resetHeartPupil() {
    this.setConfig({ heart: { ...DEFAULT_HEART_CONFIG } });
  }

  getUserPresets(): EyePreset[] {
    return this.userPresets;
  }

  listPresets(): EyePreset[] {
    return [...BUILTIN_PRESETS, ...this.userPresets];
  }

  applyPreset(id: string): boolean {
    const pr = this.listPresets().find((p) => p.id === id);
    if (!pr) return false;
    if (pr.patch) {
      const { params, ...rest } = pr.patch;
      this.setConfig({ ...rest, anatomy: pr.anatomy });
      if (params) this.setAnatomyParams(params, pr.anatomy);
      return true;
    }
    const nextParams = cloneAnatomyParams(this.config.anatomyParams);
    const profileIris = { ...this.config.profileIris };
    const profileSkin = { ...this.config.profileSkin };
    if (pr.iris) profileIris[pr.anatomy] = pr.iris;
    if (pr.skin) profileSkin[pr.anatomy] = pr.skin;
    nextParams[pr.anatomy] = {
      ...DEFAULT_ANATOMY_PARAMS[pr.anatomy],
      pupilShape: pr.pupilShape ?? 'auto',
    };
    this.setConfig({
      anatomy: pr.anatomy, profileIris, profileSkin,
      anatomyParams: nextParams,
      emotion: pr.emotion ?? this.config.emotion,
      iris: pr.iris ?? this.config.iris,
      organism: pr.organism ?? this.config.organism,
      skin: pr.skin ?? this.config.skin,
      skinAdjust: { ...DEFAULT_SKIN_ADJUST },
      colorMode: pr.colorMode ?? this.config.colorMode,
      renderMode: pr.renderMode ?? this.config.renderMode,
      showSpores: pr.anatomy === 'entity',
    });

    return true;
  }

  savePreset(name: string): EyePreset {
    const c = this.config;
    const { anatomyParams, ...rest } = c;
    const bodySwatch = c.anatomy === 'entity' ? ORGANISMS[c.organism].swatch : SKINS[c.skin].swatch;
    const created: EyePreset = {
      id: `user-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`,
      name: name.trim().slice(0, 40) || 'Мой пресет',
      subtitle: `${ANATOMIES[c.anatomy].label} · ${RENDER_MODES[c.renderMode].label}`,
      anatomy: c.anatomy,
      builtIn: false,
      swatch: [bodySwatch, IRISES[c.iris].swatch],
      patch: { ...rest, params: { ...anatomyParams[c.anatomy] } },
    };
    this.userPresets = [created, ...this.userPresets].slice(0, 40);
    saveUserPresets(this.userPresets);
    this.emitConfig();
    void this.apiClient.createPreset(created);
    return created;
  }

  deletePreset(id: string): EyePreset[] {
    this.userPresets = this.userPresets.filter((p) => p.id !== id);
    saveUserPresets(this.userPresets);
    this.emitConfig();
    void this.apiClient.deletePreset(id);
    return this.userPresets;
  }

  importPreset(jsonText: string): EyePreset | null {
    try {
      const parsed = JSON.parse(jsonText);
      if (!parsed || typeof parsed !== 'object') return null;
      if (parsed.patch && parsed.anatomy in ANATOMIES) {
        const created: EyePreset = {
          id: `imp-${Date.now().toString(36)}`,
          name: String(parsed.name || 'Импорт').slice(0, 40),
          subtitle: String(parsed.subtitle || ANATOMIES[parsed.anatomy as AnatomyId].label),
          anatomy: parsed.anatomy,
          builtIn: false,
          swatch: Array.isArray(parsed.swatch) && parsed.swatch.length === 2 ? parsed.swatch : ['#888', '#d8b87c'],
          patch: parsed.patch,
        };
        this.userPresets = [created, ...this.userPresets].slice(0, 40);
        saveUserPresets(this.userPresets);
        this.emitConfig();
        void this.apiClient.createPreset(created);
        return created;
      }
      const sanitized = sanitizeConfig(parsed);
      this.config = sanitized;
      this.emitConfig();
      return this.savePreset('Импорт конфигурации');
    } catch {
      return null;
    }
  }

  getCustomSkins(): CustomSkinPreset[] {
    return this.customSkins;
  }

  saveCustomSkin(name: string): CustomSkinPreset[] {
    const base = SKINS[this.config.skin] ?? SKINS['ivory-rose'];
    const item: CustomSkinPreset = {
      id: `skin-${Date.now().toString(36)}`,
      name: name.trim().slice(0, 28) || base.label,
      baseSkin: this.config.skin,
      adjust: { ...this.config.skinAdjust },
      swatch: base.swatch,
    };
    this.customSkins = [item, ...this.customSkins].slice(0, 24);
    saveCustomSkins(this.customSkins);
    this.emitConfig();
    void this.apiClient.createSkin(item);
    return this.customSkins;
  }

  applyCustomSkin(preset: CustomSkinPreset) {
    this.setConfig({
      skin: preset.baseSkin in SKINS ? preset.baseSkin : this.config.skin,
      skinAdjust: { ...preset.adjust },
    });
  }

  deleteCustomSkin(id: string): CustomSkinPreset[] {
    this.customSkins = this.customSkins.filter((s) => s.id !== id);
    saveCustomSkins(this.customSkins);
    this.emitConfig();
    void this.apiClient.deleteSkin(id);
    return this.customSkins;
  }

  noticePointer(nx: number, ny: number) {
    this.w.engine_notice_pointer(this.ptr, nx, ny);
  }
  noticeTyping(len: number) {
    this.w.engine_notice_typing(this.ptr, len);
  }
  lookAt(yaw: number, pitch: number, opts?: { duration?: number; pin?: boolean }) {
    this.w.engine_look_at(this.ptr, yaw, pitch, opts?.duration ?? 2.4, opts?.pin ? 1 : 0);
  }
  setTarget(nx: number, ny: number, opts?: { duration?: number; pin?: boolean }) {
    this.lookAt(nx * 0.84, ny * 0.56, opts);
  }
  clearGaze() {
    this.w.engine_clear_gaze(this.ptr);
  }
  blink(opts?: { depth?: number; slow?: number; double?: boolean }) {
    this.w.engine_blink(this.ptr, opts?.depth ?? 1.0, opts?.slow ?? 1.0, opts?.double ? 1 : 0);
  }
  dilate(amount = 0.25) {
    this.w.engine_dilate(this.ptr, amount);
  }
  startle(intensity = 0.9) {
    this.w.engine_startle(this.ptr, intensity);
  }
  poke() {
    this.w.engine_poke(this.ptr);
  }
  triggerTear() {
    this.w.engine_trigger_tear(this.ptr);
  }
  reboot() {
    this.w.engine_reboot(this.ptr);
  }
  skipBoot() {
    this.w.engine_skip_boot(this.ptr);
  }
  reset() {
    this.config = sanitizeConfig(DEFAULT_CONFIG);
    this.paused = false;
    this.preview = null;
    this.emitConfig();
    this.pushConfigToWasm(true);
    this.w.engine_skip_boot(this.ptr);
  }

  private appliedParams = new Float32Array(63).fill(NaN);
  private pushConfigToWasm(force = false) {
    if (!this.dirty && !force) return;
    this.dirty = false;
    this.ensureViews();
    const f = this.cfgViewCache!;
    const c = this.getEffectiveConfig();
    const [hr, hg, hb] = hexToRgb(c.heart.color);
    f[0] = ANATOMY_INDEX[c.anatomy];
    f[1] = EMOTION_INDEX[c.emotion];
    f[2] = c.intensity;
    f[3] = c.autoReturn ? 1 : 0;
    f[4] = BEHAVIOR_INDEX[c.behavior];
    f[5] = c.autonomous ? 1 : 0;
    f[6] = RENDER_INDEX[c.renderMode];
    f[7] = c.customAutoSort ? 1 : 0;
    f[8] = c.customInvert ? 1 : 0;
    f[9] = c.customContours ? 1 : 0;
    f[10] = c.pixelMode === 'hd' ? 1 : 0;
    f[11] = c.pixelSmoothing ? 1 : 0;
    f[12] = c.pixelGrid ? 1 : 0;
    f[13] = COLOR_INDEX[c.colorMode];
    f[14] = FILL_INDEX[c.cellFill];
    f[15] = BACKDROP_INDEX[c.backdrop];
    f[16] = IRISES[c.iris]?.index ?? 0;
    f[17] = ORGANISMS[c.organism]?.index ?? 0;
    f[18] = SKINS[c.skin]?.index ?? 0;
    f[19] = c.skinAdjust.hue;
    f[20] = c.skinAdjust.brightness;
    f[21] = c.skinAdjust.saturation;
    f[22] = c.skinAdjust.temperature;
    f[23] = LASH_COLORS[c.lashColor]?.index ?? 0;
    f[24] = c.useCustomLashColor ? 1 : 0;
    f[25] = c.brightness;
    f[26] = c.contrast;
    f[27] = c.saturation;
    f[28] = c.reflections;
    f[29] = c.detail;
    f[30] = c.light;
    f[31] = c.pupilScale;
    f[32] = c.rageSlitStrength;
    f[33] = c.loveDilationMax;
    f[34] = c.loveDilationStrength;
    f[35] = c.heart.enabled ? 1 : 0;
    f[36] = c.heart.size;
    f[37] = hr;
    f[38] = hg;
    f[39] = hb;
    f[40] = c.heart.intensity;
    f[41] = c.heart.glow;
    f[42] = c.heart.pulseSpeed;
    f[43] = c.heart.pulseAmount;
    f[44] = c.speed;
    f[45] = c.blinkRate;
    f[46] = c.organicity;
    f[47] = c.smoothness;
    f[48] = c.showFilaments ? 1 : 0;
    f[49] = c.showSpores ? 1 : 0;
    f[50] = c.zoom;
    f[51] = c.density;
    f[52] = c.syncAnatomyLook ? 1 : 0;
    f[53] = c.seed;
    f[54] = this.paused ? 1 : 0;
    f[55] = this.nearFocus;
    f[57] = c.microTremor ? 1 : 0;
    f[58] = c.microRestless ? 1 : 0;
    keys.forEach((k,i)=>{f[64+i]=c.motion[k]});
    this.w.engine_apply_config(this.ptr, this.cfgScratch, 128);

    this.ensureViews();
    const pf = this.paramViewCache!;
    for (const id of ['entity', 'masculine', 'feminine'] as AnatomyId[]) {
      const p = c.anatomyParams[id];
      pf[0] = p.eyeWidth;
      pf[1] = p.eyeHeight;
      pf[2] = p.canthalTilt;
      pf[3] = p.hoodDepth;
      pf[4] = p.creaseHeight;
      pf[5] = p.irisSize;
      pf[6] = p.irisOval;
      pf[7] = p.irisGlow;
      pf[8] = p.limbusStrength;
      pf[9] = p.lashLength;
      pf[10] = p.lashDensity;
      pf[11] = p.lashCurl;
      pf[12] = p.eyelinerWeight;
      pf[13] = p.browVisible ? 1 : 0;
      pf[14] = p.browStrength;
      pf[15] = p.browArch;
      pf[16] = p.browThickness;
      pf[17] = p.capillaries;
      pf[18] = p.filamentLength;
      pf[19] = p.mantlePleats;
      pf[20] = PUPIL_INDEX[p.pupilShape];
      const offset=21*ANATOMY_INDEX[id];
      let changed=force;
      for(let i=0;i<21&&!changed;i++)changed=this.appliedParams[offset+i]!==pf[i];
      if(changed){
        this.appliedParams.set(pf.subarray(0,21),offset);
        this.w.engine_apply_anatomy_params(this.ptr, ANATOMY_INDEX[id], this.paramScratch, 21);
      }
    }

    if (c.customGlyphs !== this.lastGlyphs || force) {
      this.lastGlyphs = c.customGlyphs;
      const bytes = encodeUtf8Bounded(c.customGlyphs.slice(0, 200), MAX_COMMAND_BYTES);
      const written = this.writeStrToScratch(bytes);
      this.w.engine_set_custom_glyphs(this.ptr, this.strScratch, written);
    }
  }

  stepAndShade(cols: number, rows: number, wPx: number, hPx: number, cellW: number, cellH: number, zoom: number, dt: number) {
    this.pushConfigToWasm();
    this.needsPaint=false;
    this.w.engine_step(this.ptr, dt);
    // Read the completed step before another config flush can revive a decayed target.
    if (this.config.autoReturn && this.config.emotion !== 'neutral') {
      this.ensureViews();
      if (this.telemViewCache![9] === 0) {
        this.config = { ...this.config, emotion: 'neutral', intensity: 0.9 };
        this.emitConfig();
      }
    }
    this.w.engine_shade(this.ptr, cols, rows, wPx, hPx, cellW, cellH, zoom);
  }

  // Slots never retain more than one view per channel. Vec may move without
  // memory.grow, and growth invalidates every previous ArrayBuffer.
  private readonly views: Array<Uint8ClampedArray<ArrayBuffer> | Uint8Array<ArrayBuffer> | Uint32Array<ArrayBuffer>> = [];

  private view<T extends (typeof this.views)[number]>(slot: number,
    View: new (buffer: ArrayBuffer, offset: number, length: number) => T, ptr: number, size: number): T {
    const prev = this.views[slot];
    const buffer = this.w.memory.buffer;
    if (prev instanceof View && prev.buffer === buffer && prev.byteOffset === ptr && prev.length === size) return prev;
    const next = new View(buffer, ptr, size);
    this.views[slot] = next;
    return next;
  }

  readPixelFrame() {
    const pw = this.w.engine_pix_w(this.ptr);
    const ph = this.w.engine_pix_h(this.ptr);
    const ptr = this.w.engine_pix_rgba_ptr(this.ptr);
    return {
      pw,
      ph,
      ox: this.w.engine_pix_ox(this.ptr),
      oy: this.w.engine_pix_oy(this.ptr),
      stepX: this.w.engine_pix_step_x(this.ptr),
      stepY: this.w.engine_pix_step_y(this.ptr),
      rgba: this.view(0, Uint8ClampedArray, ptr, pw * ph * 4),
    };
  }

  readAsciiFrame() {
    const cols = this.w.engine_cols(this.ptr);
    const rows = this.w.engine_rows(this.ptr);
    const n = cols * rows;
    return {
      cols,
      rows,
      ox: this.w.engine_ox(this.ptr),
      oy: this.w.engine_oy(this.ptr),
      chars: this.view(1, Uint32Array, this.w.engine_chars_ptr(this.ptr), n),
      fg: this.view(2, Uint8Array, this.w.engine_fg_ptr(this.ptr), n * 3),
      bgRgba: this.view(3, Uint8ClampedArray, this.w.engine_bg_rgba_ptr(this.ptr), n * 4),
    };
  }

  uploadGlyphAtlas(atlas: { cellW: number; cellH: number; codepoints: Uint32Array; alpha: Uint8Array; key: string }) {
    if (this.lastAtlasKey === atlas.key) return;
    const count = atlas.codepoints.length;
    const cpPtr = this.w.engine_atlas_cp_ptr(this.ptr, count);
    new Uint32Array(this.w.memory.buffer, cpPtr, count).set(atlas.codepoints);
    const aPtr = this.w.engine_atlas_alloc_alpha(this.ptr, atlas.cellW, atlas.cellH, count);
    new Uint8Array(this.w.memory.buffer, aPtr, atlas.alpha.length).set(atlas.alpha);
    this.lastAtlasKey = atlas.key;
  }

  compositeAscii(showBg: boolean, transparent = false): { misses: number; w: number; h: number; rgba: Uint8ClampedArray<ArrayBuffer> } {
    const flags = (showBg ? 1 : 0) | (transparent ? 2 : 0);
    const misses = this.w.engine_composite_ascii(this.ptr, flags);
    const w = this.w.engine_ascii_rgba_w(this.ptr);
    const h = this.w.engine_ascii_rgba_h(this.ptr);
    const ptr = this.w.engine_ascii_rgba_ptr(this.ptr);
    return { misses, w, h, rgba: this.view(4, Uint8ClampedArray, ptr, w * h * 4) };
  }

  private lastQuality = -1;

  setQualityScale(scale: number) {
    if (scale === this.lastQuality) return;
    this.lastQuality = scale;
    this.w.engine_set_quality_scale(this.ptr, scale);
  }

  setPreviewEmotion(emotion: EmotionId | null, intensity?: number) {
    if (!emotion) {
      this.w.engine_clear_preview_emotion(this.ptr);
      return;
    }
    this.w.engine_set_preview_emotion(this.ptr, EMOTION_INDEX[emotion], intensity ?? -1);
  }

  getWasmMemoryMb(): number {
    return this.w.memory.buffer.byteLength / (1024 * 1024);
  }

  hydrateServerPresets(presets: EyePreset[]) {
    this.userPresets = presets;
    saveUserPresets(presets);
    for (const fn of this.listeners) fn({ type: 'config', config: this.config });
  }

  hydrateServerSkins(skins: CustomSkinPreset[]) {
    this.customSkins = skins;
    saveCustomSkins(skins);
    for (const fn of this.listeners) fn({ type: 'config', config: this.config });
  }

  runLiveBenchmark(displayHz: number): BenchmarkScenarioResult[] {
    return measure(this.w, displayHz);
  }

  readCenter(): [number, number] {
    this.ensureViews();
    const t = this.telemViewCache!;
    return [t[14], t[15]];
  }

  renderPreviewRGBA(opts: {
    anatomy: AnatomyId;
    emotion?: EmotionId;
    iris?: string;
    organism?: string;
    skin?: string;
    colorMode?: ColorModeId;
    pupilShape?: EyeConfig['anatomyParams']['entity']['pupilShape'];
    width: number;
    height: number;
    zoom?: number;
  }): { w: number; h: number; rgba: Uint8ClampedArray<ArrayBuffer> } {
    this.pushConfigToWasm();
    const meta = ANATOMIES[opts.anatomy];
    this.w.engine_render_preview(
      this.ptr,
      ANATOMY_INDEX[opts.anatomy],
      EMOTION_INDEX[opts.emotion ?? 'neutral'],
      IRISES[opts.iris ?? meta.defaultIris]?.index ?? 0,
      ORGANISMS[opts.organism ?? meta.defaultOrganism]?.index ?? 0,
      SKINS[opts.skin ?? meta.defaultSkin]?.index ?? 0,
      COLOR_INDEX[opts.colorMode ?? 'truecolor'],
      opts.pupilShape ? PUPIL_INDEX[opts.pupilShape] : 255,
      opts.width,
      opts.height,
      opts.zoom ?? 1.08,
    );
    const pw = this.w.engine_preview_w(this.ptr);
    const ph = this.w.engine_preview_h(this.ptr);
    const ptr = this.w.engine_preview_rgba_ptr(this.ptr);
    const view = new Uint8ClampedArray(this.w.memory.buffer, ptr, pw * ph * 4);
    const copy = new Uint8ClampedArray(new ArrayBuffer(view.length));
    copy.set(view);
    return { w: pw, h: ph, rgba: copy };
  }

  refreshTelemetry(
    fps: number,
    frameMs: number,
    cols: number,
    rows: number,
    extra?: { renderFps?: number; p95Ms?: number; qualityScale?: number; usedAtlas?: boolean },
  ): EyeTelemetry {
    this.ensureViews();
    const t = this.telemViewCache!;
    const ap = this.w.engine_activity_ptr(this.ptr);
    const al = this.w.engine_activity_len(this.ptr);
    const activity = decoder.decode(new Uint8Array(this.w.memory.buffer, ap, al));
    this.telemetry = {
      fps,
      renderFps: extra?.renderFps,
      p95Ms: extra?.p95Ms,
      qualityScale: extra?.qualityScale,
      usedAtlas: extra?.usedAtlas,
      frameMs,
      cols,
      rows,
      yaw: t[0],
      pitch: t[1],
      lid: t[2],
      pupil: t[3],
      time: t[4],
      blinkCount: Math.round(t[5]),
      saccadeCount: Math.round(t[6]),
      tearCount: Math.round(t[8]),
      slitWeight: t[11],
      heartWeight: t[12],
      loveWeight: t[13],
      activity,
    };
    return this.telemetry;
  }

  exportANSI(mode?: ColorModeId): string {
    const len = this.w.engine_export_ansi(this.ptr, COLOR_INDEX[mode ?? this.config.colorMode]);
    const ptr = this.w.engine_ansi_ptr(this.ptr);
    return decoder.decode(new Uint8Array(this.w.memory.buffer, ptr, len));
  }

  exportDiffANSI(mode?: ColorModeId): string {
    const len = this.w.engine_export_diff_ansi(this.ptr, COLOR_INDEX[mode ?? this.config.colorMode]);
    const ptr = this.w.engine_diff_ansi_ptr(this.ptr);
    return decoder.decode(new Uint8Array(this.w.memory.buffer, ptr, len));
  }

  exportText(): string {
    const len = this.w.engine_export_text(this.ptr);
    const ptr = this.w.engine_text_ptr(this.ptr);
    return decoder.decode(new Uint8Array(this.w.memory.buffer, ptr, len));
  }

  executeCommand(raw: string): CommandOutcome {
    const trimmed = raw.trim();
    if (!trimmed) return { ok: true, message: '', action: '' };
    this.log(trimmed, 'input');

    if (trimmed.toLowerCase() === 'inspect') {
      const {fps,cols,rows,p95Ms}=this.telemetry;
      const message=`${cols}×${rows} · ${fps} FPS · p95 ${(p95Ms ?? 0).toFixed(2)} мс`;
      this.log(message,'system');
      return {ok:true, message, action:'inspect'};
    }
    const parts = trimmed.split(/\s+/);
    const cmd = parts[0].toLowerCase();
    const arg = parts.slice(1).join(' ').toLowerCase();
    if ((cmd === 'anatomy' || cmd === 'model') && (arg === 'entity' || arg === 'masculine' || arg === 'feminine')) {
      this.setAnatomy(arg);
    } else if (cmd === 'behavior' && arg in BEHAVIOR_INDEX) {
      this.setBehavior(arg as BehaviorModeId);
    } else if ((cmd === 'render' || cmd === 'style') && arg in RENDER_MODES) {
      this.setRenderMode(arg as RenderModeId);
    } else if (cmd === 'pixel') {
      this.setConfig({ renderMode: 'pixel', pixelMode: arg === 'hd' ? 'hd' : arg === 'halfblock' ? 'halfblock' : this.config.pixelMode });
    } else if ((cmd === 'color' || cmd === 'palette') && arg in COLOR_MODES) {
      this.setColorMode(arg as ColorModeId);
    } else if (cmd === 'fill' && (arg === 'void' || arg === 'veil' || arg === 'solid')) {
      this.setCellFill(arg);
    } else if (cmd === 'iris' && arg in IRISES) {
      this.setIris(arg);
    } else if (cmd === 'skin' && arg in SKINS) {
      this.setSkin(arg);
    } else if (cmd === 'skin-reset') {
      this.resetSkinAdjust();
    } else if (cmd === 'organism' && arg in ORGANISMS) {
      this.setOrganism(arg);
    } else if (cmd === 'pupil' && arg in PUPIL_INDEX) {
      this.setAnatomyParams({ pupilShape: arg as EyeConfig['anatomyParams']['entity']['pupilShape'] });
    } else if (cmd === 'heart') {
      if (parts[1] === 'on') this.setHeartPupil({ enabled: true });
      else if (parts[1] === 'off') this.setHeartPupil({ enabled: false });
      else if (parts[1] === 'size' && parts[2]) this.setHeartPupil({ size: parseFloat(parts[2]) });
      else if (parts[1] === 'glow' && parts[2]) this.setHeartPupil({ glow: parseFloat(parts[2]) });
    } else if (cmd === 'preset' && arg) {
      if (this.applyPreset(arg)) {
        const message = `Пресет: ${arg}`;
        this.log(message, 'eye');
        return { ok: true, message, action: '' };
      }
    } else if (cmd === 'seed' && parts[1] && Number.isFinite(parseInt(parts[1], 10))) {
      this.setConfig({ seed: parseInt(parts[1], 10) });
    } else if (cmd === 'reset') {
      this.reset();
    } else if (cmd === 'pause') {
      this.setPaused(true);
    } else if (cmd === 'resume' || cmd === 'play') {
      this.setPaused(false);
    } else if (trimmed.toLowerCase() in ANATOMIES) {
      this.setAnatomy(trimmed.toLowerCase() as AnatomyId);
    }

    this.pushConfigToWasm();
    const bytes = encodeUtf8Bounded(trimmed, MAX_COMMAND_BYTES);
    const written = this.writeStrToScratch(bytes);
    const ok = this.w.engine_exec_command(this.ptr, this.strScratch, written) !== 0;
    const msg = decoder.decode(
      new Uint8Array(this.w.memory.buffer, this.w.engine_cmd_msg_ptr(this.ptr), this.w.engine_cmd_msg_len(this.ptr)),
    );
    const action = decoder.decode(
      new Uint8Array(this.w.memory.buffer, this.w.engine_cmd_action_ptr(this.ptr), this.w.engine_cmd_action_len(this.ptr)),
    );
    // Rust owns console aliases and percentage parsing. Do not dispatch a second time.
    if (ok && (parts.length === 1 || ['emotion', 'feel', 'mood', 'intensity'].includes(cmd))) {
      this.w.engine_step(this.ptr, 0);
      this.ensureViews();
      const t = this.telemViewCache!;
      const emotion = (Object.keys(EMOTION_INDEX) as EmotionId[]).find(id => EMOTION_INDEX[id] === t[9]);
      if (emotion && (emotion !== this.config.emotion || ['emotion', 'feel', 'mood', 'intensity'].includes(cmd))) {
        this.config = { ...this.config, emotion, intensity: t[10] };
      }
      this.emitConfig();
    }
    this.log(msg, ok ? 'eye' : 'error');
    return { ok, message: msg, action };
  }

  /** Attaches `window.__UNCANNY_EYE__` v4.3 + iframe `postMessage` bridge. */
  attachAgentBridge(): () => void {
    const api = {
      version: '8.0.0-ultimate',
      engine: 'uncanny-eye-core (Rust -> wasm32-unknown-unknown)',
      setAnatomy: (anatomy: AnatomyId, opts?: { applyLook?: boolean }) => this.setAnatomy(anatomy, opts),
      setAnatomyParams: (partial: Partial<AnatomyParams>, anatomy?: AnatomyId) => this.setAnatomyParams(partial, anatomy),
      resetAnatomy: (anatomy?: AnatomyId) => this.resetAnatomy(anatomy),
      applyPreset: (id: string) => this.applyPreset(id),
      savePreset: (name: string) => this.savePreset(name),
      deletePreset: (id: string) => this.deletePreset(id),
      listPresets: () => this.listPresets(),
      setApiBaseUrl: (url: string) => this.setApiBaseUrl(url),
      syncFromServer: () => this.syncFromServer(),
      setEmotion: (emotion: EmotionId, intensity?: number) => this.setEmotion(emotion, { intensity }),
      setIntensity: (intensity: number) => this.setIntensity(intensity),
      pulseEmotion: (emotion: EmotionId, strength?: number, decaySec?: number) => this.pulseEmotion(emotion, strength, decaySec),
      setRageSlit: (strength: number) => this.setConfig({ rageSlitStrength: strength }),
      setLoveDilation: (opts: { max?: number; strength?: number }) =>
        this.setConfig({
          loveDilationMax: opts.max ?? this.config.loveDilationMax,
          loveDilationStrength: opts.strength ?? this.config.loveDilationStrength,
        }),
      setHeartPupil: (partial: Partial<HeartPupilConfig>) => this.setHeartPupil(partial),
      triggerTear: () => this.triggerTear(),
      setBehavior: (mode: BehaviorModeId) => this.setBehavior(mode),
      lookAt: (yaw: number, pitch: number, duration?: number, pin?: boolean) => this.lookAt(yaw, pitch, { duration, pin }),
      setTarget: (nx: number, ny: number, pin?: boolean) => this.setTarget(nx, ny, { pin }),
      clearGaze: () => this.clearGaze(),
      setRenderMode: (mode: RenderModeId) => this.setRenderMode(mode),
      setStyle: (mode: RenderModeId) => this.setRenderMode(mode),
      togglePixelMode: (force?: boolean) => this.togglePixelMode(force),
      setCustomGlyphs: (glyphs: string, opts?: { autoSort?: boolean; invert?: boolean; contours?: boolean; activate?: boolean }) =>
        this.setCustomGlyphs(glyphs, opts),
      setPixelOptions: (opts: { mode?: PixelSubMode; smoothing?: boolean; grid?: boolean }) => this.setPixelOptions(opts),
      setCellFill: (fill: CellFillMode) => this.setCellFill(fill),
      setColorMode: (mode: ColorModeId) => this.setColorMode(mode),
      setBackdrop: (backdrop: BackdropId) => this.setBackdrop(backdrop),
      setIris: (iris: string) => this.setIris(iris),
      setOrganism: (organism: string) => this.setOrganism(organism),
      setSkin: (skin: string) => this.setSkin(skin),
      setSkinAdjust: (partial: Partial<SkinAdjust>) => this.setSkinAdjust(partial),
      setSeed: (seed: number) => this.setConfig({ seed }),
      setMotion: (patch:Partial<Motion>)=>this.setConfig({motion:{...this.config.motion,...patch}}),
      setPaused: (paused: boolean) => this.setPaused(paused),
      blink: (opts?: number | { depth?: number; slow?: number; double?: boolean }) =>
        this.blink(typeof opts === 'number' ? { slow: opts } : opts),
      startle: (intensity?: number) => this.startle(intensity),
      poke: () => this.poke(),
      reboot: () => this.reboot(),
      setConfig: (partial: Partial<EyeConfig>) => this.setConfig(partial),
      getConfig: () => this.getConfig(),
      getTelemetry: () => this.getTelemetry(),
      getWasmMeta: () => this.getWasmMeta(),
      runLiveBenchmark: (displayHz?: number) => this.runLiveBenchmark(displayHz ?? 60),
      exportANSI: (mode?: ColorModeId) => this.exportANSI(mode),
      exportDiffANSI: (mode?: ColorModeId) => this.exportDiffANSI(mode),
      exportText: () => this.exportText(),
      command: (text: string) => this.executeCommand(text),
      reset: () => this.reset(),
      anatomies: Object.keys(ANATOMIES),
      emotions: Object.keys(EMOTIONS),
      renderModes: Object.keys(RENDER_MODES),
      colorModes: Object.keys(COLOR_MODES),
      backdrops: Object.keys(BACKDROPS),
      irises: Object.keys(IRISES),
      organisms: Object.keys(ORGANISMS),
      skins: Object.keys(SKINS),
    };

    if (typeof window === 'undefined') {
      return () => {};
    }

    (window as unknown as Record<string, unknown>).__UNCANNY_EYE__ = api;

    const onMessage = async (ev: MessageEvent<unknown>) => {
      if (ev.source !== window && ev.source !== window.parent) return;
      if (!ev.data || typeof ev.data !== 'object') return;
      const data = ev.data as Record<string, unknown>;
      if (data.source !== 'uncanny-eye-agent' || typeof data.method !== 'string') return;
      const method = data.method as keyof typeof api;
      if (!Object.prototype.hasOwnProperty.call(api, method)) return;
      const fn = api[method];
      if (typeof fn !== 'function') return;
      const reply = (body: Record<string, unknown>) => {
        if (data.id == null) return;
        (ev.source as Window).postMessage({source:'uncanny-eye', id:data.id, ...body},
          ev.origin === 'null' ? '*' : ev.origin);
      };
      try {
        const args: unknown[] = Array.isArray(data.args) ? data.args : [];
        const result = await (fn as (...a: unknown[]) => unknown)(...args);
        reply({result});
        this.log(`[api] ${method}()`, 'api');
      } catch (err) {
        reply({error: err instanceof Error ? err.message : String(err)});
      }
    };
    window.addEventListener('message', onMessage);
    return () => {
      window.removeEventListener('message', onMessage);
      delete (window as unknown as Record<string, unknown>).__UNCANNY_EYE__;
    };
  }
}
