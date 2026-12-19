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
  | 'curiosity'
  | 'suspicion'
  | 'awe';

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
  | 'studio-halo';

export type BehaviorModeId = 'follow' | 'auto' | 'stare' | 'reading' | 'scan' | 'manual';

export type PupilShapeMode = 'auto' | 'round' | 'ovoid' | 'slit' | 'w-bar' | 'diamond' | 'heart' | 'expressive';

export type InspectorTab =
  | 'overview'
  | 'anatomy'
  | 'rendering'
  | 'emotions'
  | 'appearance'
  | 'animation'
  | 'customization';

export type ExportKind = 'png' | 'json' | 'ansi' | 'ansi256' | 'text' | 'copy';

export type LogKind = 'system' | 'input' | 'eye' | 'api' | 'error';

export interface LogEntry {
  id: number;
  kind: LogKind;
  text: string;
}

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
  browStrength: number;
  browArch: number;
  browThickness: number;
  capillaries: number;
  filamentLength: number;
  mantlePleats: number;
  pupilShape: PupilShapeMode;
}

export interface SkinAdjust {
  hue: number;
  brightness: number;
  saturation: number;
  temperature: number;
}

export interface HeartPupilConfig {
  enabled: boolean;
  size: number;
  color: string; // #rrggbb
  intensity: number;
  glow: number;
  pulseSpeed: number;
  pulseAmount: number;
}

export interface EyeConfig {
  anatomy: AnatomyId;
  anatomyParams: Record<AnatomyId, AnatomyParams>;
  syncAnatomyLook: boolean;
  profileIris: Record<AnatomyId, string>;
  profileSkin: Record<AnatomyId, string>;

  emotion: EmotionId;
  intensity: number;
  motion: import('./motion').Motion;
  autoReturn: boolean;

  behavior: BehaviorModeId;
  autonomous: boolean;

  renderMode: RenderModeId;
  customGlyphs: string;
  customAutoSort: boolean;
  customInvert: boolean;
  customContours: boolean;

  pixelMode: PixelSubMode;
  pixelSmoothing: boolean;
  pixelGrid: boolean;

  colorMode: ColorModeId;
  cellFill: CellFillMode;
  backdrop: BackdropId;

  iris: string;
  organism: string;
  skin: string;
  skinAdjust: SkinAdjust;
  lashColor: string;
  useCustomLashColor: boolean;

  brightness: number;
  contrast: number;
  saturation: number;
  reflections: number;
  detail: number;
  light: number;
  pupilScale: number;

  rageSlitStrength: number;
  loveDilationMax: number;
  loveDilationStrength: number;
  heart: HeartPupilConfig;

  speed: number;
  blinkRate: number;
  organicity: number;
  smoothness: number;

  showFilaments: boolean;
  showSpores: boolean;
  microTremor: boolean;
  microRestless: boolean;

  zoom: number;
  density: number;
  seed: number;
}

export interface EyeTelemetry {
  samples?:number[];avg?:number;p50?:number;interval?:number;frame95?:number;frame50?:number;
  fps: number;
  renderFps?: number;
  p95Ms?: number;
  qualityScale?: number;
  usedAtlas?: boolean;
  frameMs: number;
  cols: number;
  rows: number;
  yaw: number;
  pitch: number;
  lid: number;
  pupil: number;
  time: number;
  blinkCount: number;
  saccadeCount: number;
  tearCount: number;
  slitWeight: number;
  heartWeight: number;
  loveWeight: number;
  activity: string;
}

export interface CustomSkinPreset {
  id: string;
  name: string;
  baseSkin: string;
  adjust: SkinAdjust;
  swatch: string;
}

export interface EyePreset {
  id: string;
  name: string;
  subtitle: string;
  anatomy: AnatomyId;
  builtIn: boolean;
  swatch: [string, string];
  emotion?: EmotionId;
  iris?: string;
  organism?: string;
  skin?: string;
  colorMode?: ColorModeId;
  renderMode?: RenderModeId;
  pupilShape?: PupilShapeMode;
  patch?: Partial<Omit<EyeConfig, 'anatomyParams'>> & { params?: Partial<AnatomyParams> };
}
