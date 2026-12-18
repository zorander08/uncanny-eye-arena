import {
  ANATOMIES,
  BACKDROPS,
  BEHAVIOR_MODES,
  CELL_FILLS,
  COLOR_MODES,
  compileCustomRamp,
  EMOTIONS,
  hexToRgb,
  IRISES,
  LASH_COLORS,
  ORGANISMS,
  PUPIL_SHAPES,
  RENDER_MODES,
  SKINS,
} from './catalog';
import type { AnatomyId, ColorModeId, EyeConfig } from './types';
import { WASM_BASE64 } from './wasmBytes';

export interface WasmExports {
  memory: WebAssembly.Memory;
  eye_create(seed: number): number;
  eye_destroy(ptr: number): void;
  eye_cfg_ptr(ptr: number): number;
  eye_glyph_ptr(ptr: number): number;
  eye_telem_ptr(ptr: number): number;
  eye_commit_custom_glyphs(ptr: number, len: number): void;
  eye_commit_config(ptr: number, immediateEmotion: number): void;
  eye_commit_anatomy_params(ptr: number, anatomyId: number): void;
  eye_reseed(ptr: number, seed: number): void;
  eye_force_open(ptr: number): void;
  eye_set_paused(ptr: number, paused: number): void;
  eye_set_near_focus(ptr: number, v: number): void;
  eye_blink(ptr: number, depth: number, slow: number, double: number): void;
  eye_nictitate(ptr: number, strength: number, speed: number, dir: number): void;
  eye_reboot(ptr: number): void;
  eye_trigger_tear(ptr: number): void;
  eye_flinch(ptr: number, amount: number, arousal: number): void;
  eye_pulse_emotion(ptr: number, emotion: number, strength: number, decaySec: number): void;
  eye_notice_cursor(ptr: number, yaw: number, pitch: number): void;
  eye_notice_typing(ptr: number, len: number): void;
  eye_look_at(ptr: number, yaw: number, pitch: number, duration: number, pin: number): void;
  eye_clear_gaze(ptr: number): void;
  eye_step_and_render(
    ptr: number,
    dt: number,
    cols: number,
    rows: number,
    wPx: number,
    hPx: number,
    cellW: number,
    cellH: number,
    zoom: number,
  ): void;
  eye_rgba_ptr(ptr: number): number;
  eye_rgba_len(ptr: number): number;
  eye_chars_ptr(ptr: number): number;
  eye_fg_ptr(ptr: number): number;
  eye_bg_ptr(ptr: number): number;
  eye_has_bg_ptr(ptr: number): number;
  eye_export_ansi(ptr: number, colorMode: number): number;
  eye_export_text(ptr: number): number;
  eye_export_ptr(ptr: number): number;
}

function decodeBase64(b64: string): Uint8Array<ArrayBuffer> {
  const bin = atob(b64);
  const bytes = new Uint8Array(new ArrayBuffer(bin.length));
  for (let i = 0; i < bin.length; i++) {
    bytes[i] = bin.charCodeAt(i);
  }
  return bytes;
}

let cachedExports: WasmExports | null = null;
let loadingPromise: Promise<WasmExports> | null = null;
const decoder = new TextDecoder('utf-8');

export function loadWasmExports(): Promise<WasmExports> {
  if (cachedExports) return Promise.resolve(cachedExports);
  if (!loadingPromise) {
    const bytes = decodeBase64(WASM_BASE64);
    loadingPromise = WebAssembly.instantiate(bytes).then(({ instance }) => {
      cachedExports = instance.exports as unknown as WasmExports;
      return cachedExports;
    });
  }
  return loadingPromise;
}

const BEHAVIOR_IDX = Object.fromEntries(BEHAVIOR_MODES.map((b) => [b.id, b.idx]));
const FILL_IDX = Object.fromEntries(CELL_FILLS.map((f) => [f.id, f.idx]));
const PUPIL_IDX = Object.fromEntries(PUPIL_SHAPES.map((p) => [p.id, p.idx]));

export class WasmEyeHandle {
  readonly ex: WasmExports;
  private ptr: number;
  private lastGlyphKey = '';

  constructor(ex: WasmExports, seed = 2026) {
    this.ex = ex;
    this.ptr = ex.eye_create(seed >>> 0);
  }

  get alive(): boolean {
    return this.ptr !== 0;
  }

  destroy() {
    if (this.ptr !== 0) {
      this.ex.eye_destroy(this.ptr);
      this.ptr = 0;
    }
  }

  private cfgView(): Float32Array {
    return new Float32Array(this.ex.memory.buffer, this.ex.eye_cfg_ptr(this.ptr), 66);
  }

  syncConfig(cfg: EyeConfig, immediateEmotion = false) {
    if (!this.ptr) return;

    // 1. Sync per-anatomy parameter blocks first (uses cfg_buf[0..19])
    const anatomies: AnatomyId[] = ['entity', 'masculine', 'feminine'];
    for (const a of anatomies) {
      const p = cfg.anatomyParams[a];
      const f = this.cfgView();
      f[0] = p.eyeWidth;
      f[1] = p.eyeHeight;
      f[2] = p.canthalTilt;
      f[3] = p.hoodDepth;
      f[4] = p.creaseHeight;
      f[5] = p.irisSize;
      f[6] = p.irisOval;
      f[7] = p.irisGlow;
      f[8] = p.limbusStrength;
      f[9] = p.lashLength;
      f[10] = p.lashDensity;
      f[11] = p.lashCurl;
      f[12] = p.eyelinerWeight;
      f[13] = p.browVisible ? 1 : 0;
      f[14] = p.browArch;
      f[15] = p.browThickness;
      f[16] = p.browStrength;
      f[17] = p.capillaries;
      f[18] = PUPIL_IDX[p.pupilShape] ?? 0;
      this.ex.eye_commit_anatomy_params(this.ptr, ANATOMIES[a].idx);
    }

    // 2. Sync custom glyph codepoints if changed
    const glyphKey = `${cfg.customGlyphs}\0${cfg.customGlyphsAutoSort ? 1 : 0}`;
    if (glyphKey !== this.lastGlyphKey) {
      this.lastGlyphKey = glyphKey;
      const ramp = compileCustomRamp(cfg.customGlyphs, cfg.customGlyphsAutoSort);
      const n = Math.min(256, ramp.length);
      const gView = new Uint32Array(this.ex.memory.buffer, this.ex.eye_glyph_ptr(this.ptr), n);
      for (let i = 0; i < n; i++) {
        gView[i] = ramp[i].codePointAt(0) ?? 32;
      }
      this.ex.eye_commit_custom_glyphs(this.ptr, n);
    }

    // 3. Pack flat 64-slot config buffer (layout matches crates/uncanny-eye-wasm/src/lib.rs)
    const f = this.cfgView();
    const bgRgb = hexToRgb(cfg.customBg, [6, 7, 9]);
    const skinRgb = hexToRgb(cfg.skinAdjust.customBase, [218, 180, 166]);
    const lashRgb = hexToRgb(cfg.customLash, [20, 16, 20]);
    const heartRgb = hexToRgb(cfg.heartPupil.color, [255, 42, 122]);

    f[0] = ANATOMIES[cfg.anatomy]?.idx ?? 2;
    f[1] = EMOTIONS[cfg.emotion]?.idx ?? 0;
    f[2] = cfg.intensity;
    f[3] = cfg.autoReturn ? 1 : 0;
    f[4] = BEHAVIOR_IDX[cfg.behavior] ?? 0;
    f[5] = RENDER_MODES[cfg.renderMode]?.idx ?? 8;
    f[6] = cfg.customGlyphsInvert ? 1 : 0;
    f[7] = cfg.customGlyphsContours ? 1 : 0;
    f[8] = cfg.pixelMode === 'hd' ? 1 : 0;
    f[9] = cfg.pixelAA ? 1 : 0;
    f[10] = cfg.pixelDither ? 1 : 0;
    f[11] = cfg.pixelGrid ? 1 : 0;
    f[12] = COLOR_MODES[cfg.colorMode]?.idx ?? 0;
    f[13] = FILL_IDX[cfg.cellFill] ?? 1;
    f[14] = BACKDROPS[cfg.backdrop]?.idx ?? 0;
    f[15] = cfg.backdrop === 'custom' ? 1 : 0;
    f[16] = bgRgb[0];
    f[17] = bgRgb[1];
    f[18] = bgRgb[2];

    f[19] = IRISES[cfg.iris]?.idx ?? 12;
    f[20] = ORGANISMS[cfg.organism]?.idx ?? 0;
    f[21] = SKINS[cfg.skin]?.idx ?? 1;
    f[22] = cfg.skinAdjust.hueShift;
    f[23] = cfg.skinAdjust.brightness;
    f[24] = cfg.skinAdjust.saturation;
    f[25] = cfg.skinAdjust.temperature;
    f[26] = cfg.skinAdjust.useCustom ? 1 : 0;
    f[27] = skinRgb[0];
    f[28] = skinRgb[1];
    f[29] = skinRgb[2];

    f[30] = LASH_COLORS[cfg.lashColor]?.idx ?? 0;
    f[31] = cfg.useCustomLash ? 1 : 0;
    f[32] = lashRgb[0];
    f[33] = lashRgb[1];
    f[34] = lashRgb[2];

    f[35] = cfg.brightness;
    f[36] = cfg.contrast;
    f[37] = cfg.saturation;
    f[38] = cfg.reflections;
    f[39] = cfg.detail;
    f[40] = cfg.light;
    f[41] = cfg.pupilScale;
    f[42] = cfg.speed;
    f[43] = cfg.blinkRate;
    f[44] = cfg.organicity;
    f[45] = cfg.smoothness;
    f[46] = cfg.showFilaments ? 1 : 0;
    f[47] = cfg.showSpores ? 1 : 0;
    f[48] = cfg.zoom;
    f[49] = cfg.density;

    f[50] = cfg.loveDilation.maxSize;
    f[51] = cfg.loveDilation.intensity;

    f[52] = cfg.heartPupil.enabled ? 1 : 0;
    f[53] = cfg.heartPupil.size;
    f[54] = heartRgb[0];
    f[55] = heartRgb[1];
    f[56] = heartRgb[2];
    f[57] = cfg.heartPupil.intensity;
    f[58] = cfg.heartPupil.glowIntensity;
    f[59] = cfg.heartPupil.pulseSpeed;
    f[60] = cfg.heartPupil.pulseAmount;

    f[61] = cfg.rageSlit.humanEnabled ? 1 : 0;
    f[62] = cfg.rageSlit.intensity;
    f[63] = cfg.showMembrane ? 1 : 0;
    f[64] = cfg.microTremor ? 1 : 0;
    f[65] = cfg.microRestless ? 1 : 0;

    this.ex.eye_commit_config(this.ptr, immediateEmotion ? 1 : 0);
  }

  reseed(seed: number) {
    if (this.ptr) this.ex.eye_reseed(this.ptr, seed >>> 0);
  }

  forceOpen() {
    if (this.ptr) this.ex.eye_force_open(this.ptr);
  }

  setPaused(paused: boolean) {
    if (this.ptr) this.ex.eye_set_paused(this.ptr, paused ? 1 : 0);
  }

  setNearFocus(v: number) {
    if (this.ptr) this.ex.eye_set_near_focus(this.ptr, v);
  }

  blink(depth = 1, slow = 1, double = false) {
    if (this.ptr) this.ex.eye_blink(this.ptr, depth, slow, double ? 1 : 0);
  }

  /** Restored third-eyelid sweep (original Interactive Terminal Eye `nictitate`). */
  nictitate(strength = 0.85, speed = 1.0, dir = -1) {
    if (this.ptr) this.ex.eye_nictitate(this.ptr, strength, speed, dir);
  }

  reboot() {
    if (this.ptr) this.ex.eye_reboot(this.ptr);
  }

  triggerTear() {
    if (this.ptr) this.ex.eye_trigger_tear(this.ptr);
  }

  flinch(amount = 1, arousal = 0.8) {
    if (this.ptr) this.ex.eye_flinch(this.ptr, amount, arousal);
  }

  pulseEmotion(emotionIdx: number, strength = 0.9, decaySec = 1.6) {
    if (this.ptr) this.ex.eye_pulse_emotion(this.ptr, emotionIdx, strength, decaySec);
  }

  noticeCursor(yaw: number, pitch: number) {
    if (this.ptr) this.ex.eye_notice_cursor(this.ptr, yaw, pitch);
  }

  noticeTyping(len: number) {
    if (this.ptr) this.ex.eye_notice_typing(this.ptr, len);
  }

  lookAt(yaw: number, pitch: number, duration = 2.4, pin = false) {
    if (this.ptr) this.ex.eye_look_at(this.ptr, yaw, pitch, duration, pin ? 1 : 0);
  }

  clearGaze() {
    if (this.ptr) this.ex.eye_clear_gaze(this.ptr);
  }

  stepAndRender(
    dt: number,
    cols: number,
    rows: number,
    wPx: number,
    hPx: number,
    cellW: number,
    cellH: number,
    zoom: number,
  ) {
    if (!this.ptr) return;
    this.ex.eye_step_and_render(this.ptr, dt, cols, rows, wPx, hPx, cellW, cellH, zoom);
  }

  rgbaView(): Uint8ClampedArray {
    const ptr = this.ex.eye_rgba_ptr(this.ptr);
    const len = this.ex.eye_rgba_len(this.ptr);
    return new Uint8ClampedArray(this.ex.memory.buffer, ptr, len);
  }

  charsView(n: number): Uint32Array {
    return new Uint32Array(this.ex.memory.buffer, this.ex.eye_chars_ptr(this.ptr), n);
  }

  fgView(n: number): Uint8Array {
    return new Uint8Array(this.ex.memory.buffer, this.ex.eye_fg_ptr(this.ptr), n * 3);
  }

  bgView(n: number): Uint8Array {
    return new Uint8Array(this.ex.memory.buffer, this.ex.eye_bg_ptr(this.ptr), n * 3);
  }

  hasBgView(n: number): Uint8Array {
    return new Uint8Array(this.ex.memory.buffer, this.ex.eye_has_bg_ptr(this.ptr), n);
  }

  telemetryView(): Float32Array {
    return new Float32Array(this.ex.memory.buffer, this.ex.eye_telem_ptr(this.ptr), 12);
  }

  exportANSI(mode: ColorModeId): string {
    if (!this.ptr) return '';
    const len = this.ex.eye_export_ansi(this.ptr, COLOR_MODES[mode]?.idx ?? 0);
    const ptr = this.ex.eye_export_ptr(this.ptr);
    return decoder.decode(new Uint8Array(this.ex.memory.buffer, ptr, len));
  }

  exportText(): string {
    if (!this.ptr) return '';
    const len = this.ex.eye_export_text(this.ptr);
    const ptr = this.ex.eye_export_ptr(this.ptr);
    return decoder.decode(new Uint8Array(this.ex.memory.buffer, ptr, len));
  }
}

let sharedThumbHandle: Promise<WasmEyeHandle> | null = null;
export function getSharedThumbnailHandle(): Promise<WasmEyeHandle> {
  if (!sharedThumbHandle) {
    sharedThumbHandle = loadWasmExports().then((ex) => new WasmEyeHandle(ex, 1337));
  }
  return sharedThumbHandle;
}
