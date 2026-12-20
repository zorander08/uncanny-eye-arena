import {motion} from './motion';
import {
  ANATOMIES,
  BACKDROPS,
  BEHAVIOR_MODES,
  CELL_FILLS,
  COLOR_MODES,
  DEFAULT_ANATOMY_PARAMS,
  DEFAULT_CONFIG,
  DEFAULT_HEART_CONFIG,
  DEFAULT_SKIN_ADJUST,
  EMOTIONS,
  IRISES,
  LASH_COLORS,
  ORGANISMS,
  PUPIL_INDEX,
  RENDER_MODES,
  SKINS,
} from './catalog';
import type {
  AnatomyId,
  AnatomyParams,
  CustomSkinPreset,
  EyeConfig,
  EyePreset,
  PupilShapeMode,
} from './types';

const CONFIG_KEY = 'uncanny-eye:config:v5';
const PRESETS_KEY = 'uncanny-eye:presets:v4';
const SKINS_KEY = 'uncanny-eye:custom-skins:v4';

const clamp = (v: number, lo: number, hi: number) => (v < lo ? lo : v > hi ? hi : v);
const num = (v: unknown, def: number, lo: number, hi: number) =>
  typeof v === 'number' && Number.isFinite(v) ? clamp(v, lo, hi) : def;
const bool = (v: unknown, def: boolean) => (typeof v === 'boolean' ? v : def);

const VALID_PUPILS = new Set(Object.keys(PUPIL_INDEX) as PupilShapeMode[]);
const VALID_BEHAVIORS = new Set(BEHAVIOR_MODES.map((b) => b.id));
const VALID_FILLS = new Set(CELL_FILLS.map((f) => f.id));

export function cloneAnatomyParams(src = DEFAULT_ANATOMY_PARAMS): Record<AnatomyId, AnatomyParams> {
  return {
    entity: { ...src.entity },
    masculine: { ...src.masculine },
    feminine: { ...src.feminine },
  };
}

export function sanitizeParams(id: AnatomyId, raw: unknown): AnatomyParams {
  const b = { ...DEFAULT_ANATOMY_PARAMS[id] };
  if (!raw || typeof raw !== 'object') return b;
  const r = raw as Partial<AnatomyParams>;
  return {
    eyeWidth: num(r.eyeWidth, b.eyeWidth, 0.76, 1.28),
    eyeHeight: num(r.eyeHeight, b.eyeHeight, 0.62, 1.38),
    canthalTilt: num(r.canthalTilt, b.canthalTilt, -0.22, 0.28),
    hoodDepth: num(r.hoodDepth, b.hoodDepth, 0, 1.45),
    creaseHeight: num(r.creaseHeight, b.creaseHeight, 0.4, 1.6),
    irisSize: num(r.irisSize, b.irisSize, 0.72, 1.28),
    irisOval: num(r.irisOval, b.irisOval, 0.9, 1.18),
    irisGlow: num(r.irisGlow, b.irisGlow, 0, 1.85),
    limbusStrength: num(r.limbusStrength, b.limbusStrength, 0.2, 1.8),
    lashLength: num(r.lashLength, b.lashLength, 0, 1.8),
    lashDensity: num(r.lashDensity, b.lashDensity, 0, 1.6),
    lashCurl: num(r.lashCurl, b.lashCurl, 0, 1.7),
    eyelinerWeight: num(r.eyelinerWeight, b.eyelinerWeight, 0, 1.6),
    browVisible: bool(r.browVisible, b.browVisible),
    browStrength: num(r.browStrength, b.browStrength, 0, 1.5),
    browArch: num(r.browArch, b.browArch, -0.45, 0.65),
    browThickness: num(r.browThickness, b.browThickness, 0.35, 1.65),
    capillaries: num(r.capillaries, b.capillaries, 0, 1.6),
    filamentLength: num(r.filamentLength, b.filamentLength, 0.2, 1.7),
    mantlePleats: num(r.mantlePleats, b.mantlePleats, 0.15, 1.7),
    pupilShape: typeof r.pupilShape === 'string' && VALID_PUPILS.has(r.pupilShape) ? r.pupilShape : b.pupilShape,
  };
}

export function sanitizeHex(raw: unknown, fallback: string): string {
  if (typeof raw === 'string' && /^#[0-9a-fA-F]{6}$/.test(raw.trim())) return raw.trim().toLowerCase();
  return fallback;
}

export function sanitizeConfig(raw: unknown): EyeConfig {
  const d = DEFAULT_CONFIG;
  if (!raw || typeof raw !== 'object') {
    return { ...d, anatomyParams: cloneAnatomyParams(), skinAdjust: { ...DEFAULT_SKIN_ADJUST }, heart: { ...DEFAULT_HEART_CONFIG } };
  }
  const r = raw as Partial<EyeConfig>;
  const rp = (r.anatomyParams ?? {}) as Partial<Record<AnatomyId, unknown>>;
  const rs = (r.skinAdjust ?? {}) as Partial<EyeConfig['skinAdjust']>;
  const rh = (r.heart ?? {}) as Partial<EyeConfig['heart']>;
  const rpi = (r.profileIris ?? {}) as Partial<Record<AnatomyId, string>>;
  const rps = (r.profileSkin ?? {}) as Partial<Record<AnatomyId, string>>;

  return {
    anatomy: r.anatomy && r.anatomy in ANATOMIES ? r.anatomy : d.anatomy,
    anatomyParams: {
      entity: sanitizeParams('entity', rp.entity),
      masculine: sanitizeParams('masculine', rp.masculine),
      feminine: sanitizeParams('feminine', rp.feminine),
    },
    syncAnatomyLook: bool(r.syncAnatomyLook, d.syncAnatomyLook),
    profileIris: {
      entity: rpi.entity && rpi.entity in IRISES ? rpi.entity : d.profileIris.entity,
      masculine: rpi.masculine && rpi.masculine in IRISES ? rpi.masculine : d.profileIris.masculine,
      feminine: rpi.feminine && rpi.feminine in IRISES ? rpi.feminine : d.profileIris.feminine,
    },
    profileSkin: {
      entity: rps.entity && rps.entity in SKINS ? rps.entity : d.profileSkin.entity,
      masculine: rps.masculine && rps.masculine in SKINS ? rps.masculine : d.profileSkin.masculine,
      feminine: rps.feminine && rps.feminine in SKINS ? rps.feminine : d.profileSkin.feminine,
    },
    emotion: r.emotion && r.emotion in EMOTIONS ? r.emotion : d.emotion,
    intensity: num(r.intensity, d.intensity, 0, 1),
    motion: motion(r.motion),
    autoReturn: bool(r.autoReturn, d.autoReturn),
    behavior: r.behavior && VALID_BEHAVIORS.has(r.behavior) ? r.behavior : d.behavior,
    autonomous: bool(r.autonomous, d.autonomous),
    renderMode: r.renderMode && r.renderMode in RENDER_MODES ? r.renderMode : d.renderMode,
    customGlyphs: typeof r.customGlyphs === 'string' && r.customGlyphs.length <= 160 ? r.customGlyphs : d.customGlyphs,
    customAutoSort: bool(r.customAutoSort, d.customAutoSort),
    customInvert: bool(r.customInvert, d.customInvert),
    customContours: bool(r.customContours, d.customContours),
    pixelMode: r.pixelMode === 'hd' ? 'hd' : 'halfblock',
    pixelSmoothing: bool(r.pixelSmoothing, d.pixelSmoothing),
    pixelGrid: bool(r.pixelGrid, d.pixelGrid),
    colorMode: r.colorMode && r.colorMode in COLOR_MODES ? r.colorMode : d.colorMode,
    cellFill: r.cellFill && VALID_FILLS.has(r.cellFill) ? r.cellFill : d.cellFill,
    backdrop: r.backdrop && r.backdrop in BACKDROPS ? r.backdrop : d.backdrop,
    iris: r.iris && r.iris in IRISES ? r.iris : d.iris,
    organism: r.organism && r.organism in ORGANISMS ? r.organism : d.organism,
    skin: r.skin && r.skin in SKINS ? r.skin : d.skin,
    skinAdjust: {
      hue: num(rs.hue, 0, -180, 180),
      brightness: num(rs.brightness, 0, -0.45, 0.45),
      saturation: num(rs.saturation, 0, -0.85, 0.85),
      temperature: num(rs.temperature, 0, -1, 1),
    },
    lashColor: r.lashColor && r.lashColor in LASH_COLORS ? r.lashColor : d.lashColor,
    useCustomLashColor: bool(r.useCustomLashColor, d.useCustomLashColor),
    brightness: num(r.brightness, d.brightness, 0.5, 1.6),
    contrast: num(r.contrast, d.contrast, 0.55, 1.65),
    saturation: num(r.saturation, d.saturation, 0, 1.85),
    reflections: num(r.reflections, d.reflections, 0, 1.85),
    detail: num(r.detail, d.detail, 0.25, 1.6),
    light: num(r.light, d.light, 0, 1),
    pupilScale: num(r.pupilScale, d.pupilScale, 0.4, 2.0),
    rageSlitStrength: num(r.rageSlitStrength, d.rageSlitStrength, 0, 1.5),
    loveDilationMax: num(!r.motion && r.loveDilationMax === 0.86 ? undefined : r.loveDilationMax, d.loveDilationMax, 0.58, 0.94),
    loveDilationStrength: num(r.loveDilationStrength, d.loveDilationStrength, 0.2, 1.5),
    heart: {
      enabled: bool(rh.enabled, DEFAULT_HEART_CONFIG.enabled),
      size: num(rh.size, DEFAULT_HEART_CONFIG.size, 0.22, 0.84),
      color: sanitizeHex(rh.color, DEFAULT_HEART_CONFIG.color),
      intensity: num(rh.intensity, DEFAULT_HEART_CONFIG.intensity, 0, 1.5),
      glow: num(rh.glow, DEFAULT_HEART_CONFIG.glow, 0, 2.0),
      pulseSpeed: num(rh.pulseSpeed, DEFAULT_HEART_CONFIG.pulseSpeed, 0.2, 4.0),
      pulseAmount: num(rh.pulseAmount, DEFAULT_HEART_CONFIG.pulseAmount, 0, 1.5),
    },
    speed: num(r.speed, d.speed, 0.15, 3.0),
    blinkRate: num(r.blinkRate, d.blinkRate, 0, 3.0),
    organicity: num(r.organicity, d.organicity, 0, 1.4),
    smoothness: num(r.smoothness, d.smoothness, 0.3, 2.2),
    showFilaments: bool(r.showFilaments, d.showFilaments),
    showSpores: bool(r.showSpores, d.showSpores),
    microTremor: bool(r.microTremor, d.microTremor),
    microRestless: bool(r.microRestless, d.microRestless),
    zoom: num(r.zoom, d.zoom, 0.6, 2.0),
    density: num(r.density, d.density, 0.55, 1.6),
    seed: Math.floor(num(r.seed, d.seed, 0, 0xffffffff)),
  };
}

export function loadSavedConfig(): EyeConfig | null {
  try {
    const key = 'uncanny-eye:phosphor-v6';
    const migrate = (cfg: EyeConfig) => {
      let fresh = true;
      try {
        fresh = localStorage.getItem(key) !== '1';
        if (fresh) localStorage.setItem(key, '1');
      } catch {
        fresh = true;
      }
      if (!fresh) return cfg;
      const next: EyeConfig = { ...cfg, anatomy: 'feminine', renderMode: 'ascii', colorMode: 'truecolor', pixelMode: 'hd', pixelSmoothing: true, zoom: 1.0 };
      try {
        localStorage.setItem(CONFIG_KEY, JSON.stringify(next));
      } catch {
        // storage may be read-only in tests/SSR
      }
      return next;
    };
    const raw = localStorage.getItem(CONFIG_KEY);
    if (raw) return migrate(sanitizeConfig(JSON.parse(raw)));
    const previous = localStorage.getItem('uncanny-eye:config:v4');
    if (!previous) return null;
    const cfg = sanitizeConfig(JSON.parse(previous));
    const m = cfg.anatomyParams.masculine;
    if (m.lashLength === 0.72 && m.lashDensity === 0.9 && m.lashCurl === 0.36 && m.eyelinerWeight === 1) {
      const { lashLength, lashDensity, lashCurl, eyelinerWeight } = DEFAULT_ANATOMY_PARAMS.masculine;
      Object.assign(m, { lashLength, lashDensity, lashCurl, eyelinerWeight });
    }
    return migrate(cfg);
  } catch {
    return null;
  }
}

export function saveConfig(cfg: EyeConfig) {
  try {
    localStorage.setItem(CONFIG_KEY, JSON.stringify(cfg));
  } catch {
    // ignore storage errors
  }
}

export function loadUserPresets(): EyePreset[] {
  try {
    const raw = localStorage.getItem(PRESETS_KEY);
    if (!raw) return [];
    const arr = JSON.parse(raw);
    return Array.isArray(arr) ? arr.filter((p) => p && typeof p.id === 'string' && typeof p.name === 'string') : [];
  } catch {
    return [];
  }
}

export function saveUserPresets(presets: EyePreset[]) {
  try {
    localStorage.setItem(PRESETS_KEY, JSON.stringify(presets.slice(0, 40)));
  } catch {
    // ignore
  }
}

export function loadCustomSkins(): CustomSkinPreset[] {
  try {
    const raw = localStorage.getItem(SKINS_KEY);
    if (!raw) return [];
    const arr = JSON.parse(raw);
    return Array.isArray(arr) ? arr.filter((s) => s && typeof s.id === 'string' && typeof s.baseSkin === 'string') : [];
  } catch {
    return [];
  }
}

export function saveCustomSkins(list: CustomSkinPreset[]) {
  try {
    localStorage.setItem(SKINS_KEY, JSON.stringify(list.slice(0, 24)));
  } catch {
    // ignore
  }
}
