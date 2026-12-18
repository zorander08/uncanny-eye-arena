export type RGB = readonly [number, number, number];

export type AnatomyId = 'entity' | 'masculine' | 'feminine';

export type EmotionId =
  | 'neutral'
  | 'shock'
  | 'love'
  | 'strongly-in-love'
  | 'rage'
  | 'fear'
  | 'focus'
  | 'disgust'
  | 'sadness'
  | 'sleepy'
  | 'hunt'
  | 'dream'
  // Restored from the original Interactive Terminal Eye (root `src/eye/emotions.ts`).
  | 'curiosity'
  | 'suspicion'
  | 'awe';

export type BehaviorModeId = 'follow' | 'auto' | 'stare' | 'reading' | 'scan' | 'manual';

export type RenderModeId =
  | 'ascii'
  | 'dense'
  | 'punctuation'
  | 'extended'
  | 'alphanumeric'
  | 'etching'
  | 'custom'
  | 'fullcolor-ascii'
  | 'pixel';

export type PixelSubMode = 'halfblock' | 'hd';

export type ColorModeId =
  | 'truecolor'
  | 'ansi256'
  | 'ansi16'
  | 'mono'
  | 'amber'
  | 'cold-organic'
  | 'biolum'
  | 'thermal'
  | 'sanguine'
  | 'mycelium';

export type CellFillMode = 'void' | 'veil' | 'solid';

export type BackdropId =
  | 'auto'
  | 'obsidian'
  | 'carbon'
  | 'midnight'
  | 'espresso'
  | 'slate'
  | 'studio-halo'
  // Restored from `180-frames-best-eye`.
  | 'void'
  | 'warm'
  | 'custom';

export type PupilShapeMode =
  | 'auto'
  | 'round'
  | 'slit'
  | 'diamond'
  | 'w-bar'
  | 'heart'
  // Restored from `180-frames-best-eye`.
  | 'ovoid'
  | 'expressive';

export type InspectorTab =
  | 'overview'
  | 'anatomy'
  | 'rendering'
  | 'emotions'
  | 'appearance'
  | 'animation'
  | 'customization';

export interface AnatomyParams {
  eyeWidth: number;
  eyeHeight: number;
  canthalTilt: number;
  hoodDepth: number;
  creaseHeight: number;
  irisSize: number;
  irisOval: number;
  irisGlow: number;
  limbusStrength: number;
  lashLength: number;
  lashDensity: number;
  lashCurl: number;
  eyelinerWeight: number;
  browVisible: boolean;
  browArch: number;
  browThickness: number;
  browStrength: number;
  capillaries: number;
  pupilShape: PupilShapeMode;
}

export interface SkinAdjust {
  hueShift: number;
  brightness: number;
  saturation: number;
  temperature: number;
  useCustom: boolean;
  customBase: string;
}

export interface LoveDilationConfig {
  maxSize: number;
  intensity: number;
}

export interface HeartPupilConfig {
  enabled: boolean;
  size: number;
  color: string;
  intensity: number;
  glowIntensity: number;
  pulseSpeed: number;
  pulseAmount: number;
}

export interface RageSlitConfig {
  humanEnabled: boolean;
  intensity: number;
}

export interface EyeConfig {
  anatomy: AnatomyId;
  anatomyParams: Record<AnatomyId, AnatomyParams>;
  syncAnatomyLook: boolean;

  emotion: EmotionId;
  intensity: number;
  autoReturn: boolean;

  behavior: BehaviorModeId;
  renderMode: RenderModeId;
  customGlyphs: string;
  customGlyphsAutoSort: boolean;
  customGlyphsInvert: boolean;
  customGlyphsContours: boolean;

  pixelMode: PixelSubMode;
  pixelAA: boolean;
  pixelDither: boolean;
  pixelGrid: boolean;

  colorMode: ColorModeId;
  cellFill: CellFillMode;
  backdrop: BackdropId;
  customBg: string;

  iris: string;
  organism: string;
  skin: string;
  skinAdjust: SkinAdjust;
  lashColor: string;
  useCustomLash: boolean;
  customLash: string;

  brightness: number;
  contrast: number;
  saturation: number;
  reflections: number;
  detail: number;
  light: number;
  pupilScale: number;

  speed: number;
  blinkRate: number;
  organicity: number;
  smoothness: number;

  showFilaments: boolean;
  showSpores: boolean;
  /** Restored from the original Interactive Terminal Eye (`config.showMembrane`). */
  showMembrane: boolean;
  /** Micro-behavior flag: fine high-frequency tremor. */
  microTremor: boolean;
  /** Micro-behavior flag: restless fixational scanning. */
  microRestless: boolean;

  zoom: number;
  density: number;
  seed: number;

  loveDilation: LoveDilationConfig;
  heartPupil: HeartPupilConfig;
  rageSlit: RageSlitConfig;
}

export interface EyePreset {
  id: string;
  label: string;
  en?: string;
  builtin?: boolean;
  patch: Partial<EyeConfig>;
}

export interface CustomSkinPreset {
  id: string;
  label: string;
  skin: string;
  adjust: SkinAdjust;
  swatch: string;
}

export interface EyeTelemetry {
  fps: number;
  frameMs: number;
  cols: number;
  rows: number;
  pixW: number;
  pixH: number;
  yaw: number;
  pitch: number;
  pupil: number;
  lid: number;
  time: number;
  blinkCount: number;
  saccadeCount: number;
  activity: string;
  rageSlit: number;
  heartWeight: number;
}

export type EyeLogKind = 'info' | 'input' | 'eye' | 'api' | 'error';

export interface EyeLogEntry {
  id: number;
  kind: EyeLogKind;
  text: string;
}

export interface CommandResult {
  ok: boolean;
  message: string;
  action?: 'api' | 'help' | 'snapshot' | 'ansi' | 'ansi256' | 'text' | 'copy' | 'json' | 'fullscreen' | 'tab' | 'clear';
  tab?: InspectorTab;
}

export type EyeEvent =
  | { type: 'configChange'; config: EyeConfig }
  | { type: 'log'; entry: EyeLogEntry }
  | { type: 'action'; name: string; payload?: unknown };

export type EyeListener = (ev: EyeEvent) => void;
