import type {
  AnatomyId,
  AnatomyParams,
  BackdropId,
  BehaviorModeId,
  CellFillMode,
  ColorModeId,
  EmotionId,
  EyeConfig,
  EyePreset,
  HeartPupilConfig,
  PupilShapeMode,
  RenderModeId,
  SkinAdjust,
} from './types';

// Enum index maps mirroring `crates/uncanny-eye-core/src/types.rs` exactly
export const ANATOMY_INDEX: Record<AnatomyId, number> = { entity: 0, masculine: 1, feminine: 2 };
export const EMOTION_INDEX: Record<EmotionId, number> = {
  neutral: 0,
  shock: 1,
  love: 2,
  'strongly-in-love': 3,
  rage: 4,
  fear: 5,
  focus: 6,
  disgust: 7,
  sadness: 8,
  sleepy: 9,
  hunt: 10,
  dream: 11,
  curiosity: 12,
  suspicion: 13,
  awe: 14,
};
export const RENDER_INDEX: Record<RenderModeId, number> = {
  ascii: 0,
  dense: 1,
  punctuation: 2,
  extended: 3,
  alphanumeric: 4,
  etching: 5,
  custom: 6,
  'fullcolor-ascii': 7,
  pixel: 8,
};
export const COLOR_INDEX: Record<ColorModeId, number> = {
  truecolor: 0,
  ansi256: 1,
  ansi16: 2,
  mono: 3,
  amber: 4,
  'cold-organic': 5,
  biolum: 6,
  thermal: 7,
  sanguine: 8,
  mycelium: 9,
};
export const FILL_INDEX: Record<CellFillMode, number> = { void: 0, veil: 1, solid: 2 };
export const BEHAVIOR_INDEX: Record<BehaviorModeId, number> = {
  follow: 0,
  auto: 1,
  stare: 2,
  reading: 3,
  scan: 4,
  manual: 5,
};
export const PUPIL_INDEX: Record<PupilShapeMode, number> = {
  auto: 0,
  round: 1,
  ovoid: 2,
  slit: 3,
  'w-bar': 4,
  diamond: 5,
  heart: 6,
  expressive: 7,
};
export const BACKDROP_INDEX: Record<BackdropId, number> = {
  auto: 0,
  obsidian: 1,
  carbon: 2,
  midnight: 3,
  espresso: 4,
  slate: 5,
  'studio-halo': 6,
};

export interface AnatomyMeta {
  id: AnatomyId;
  label: string;
  en: string;
  source: string;
  tagline: string;
  desc: string;
  traits: string[];
  defaultIris: string;
  defaultSkin: string;
  defaultOrganism: string;
}

export const ANATOMIES: Record<AnatomyId, AnatomyMeta> = {
  entity: {
    id: 'entity',
    label: 'Entity',
    en: 'Unknown Organism',
    source: 'best-eye/',
    tagline: 'Неизвестный биологический организм',
    desc: 'Автономная нечеловеческая сущность: скульптурная мышечная мантия, радиальные складки, сенсорные папиллы, био-нити и морфируемый зрачок с тапетумом.',
    traits: ['Органическая мантия', 'Морфинг зрачка', 'Био-нити и папиллы'],
    defaultIris: 'ochre',
    defaultSkin: 'porcelain',
    defaultOrganism: 'abyssal',
  },
  masculine: {
    id: 'masculine',
    label: 'Masculine',
    en: 'Idealized Hunter Eye',
    source: 'second-best-eye/',
    tagline: 'Мужской Hunter Eye · v2',
    desc: 'Точный перенос мужской модели из второй версии: кубический Безье-риг, вытянутый миндаль с положительным наклоном, низкое нависание века, скульптурная бровь и пронзительная волокнистая радужка.',
    traits: ['Риг v2 (Безье)', 'Скульптурная бровь', 'Кристальная радужка'],
    defaultIris: 'steel',
    defaultSkin: 'porcelain',
    defaultOrganism: 'abyssal',
  },
  feminine: {
    id: 'feminine',
    label: 'Feminine',
    en: 'Anime-Inspired Realism',
    source: '3d-best-eye/',
    tagline: 'Женский глаз · v3',
    desc: 'Точный перенос женской модели из третьей версии: парящая плавная арка века, воздушная двойная складка, 5-прядевые пучки ресниц, каллиграфическая стрелка и многослойная сияющая радужка.',
    traits: ['Модель v3', 'Драгоценная радужка', 'Пучки 5× ресниц'],
    defaultIris: 'cerulean-aria',
    defaultSkin: 'ivory-rose',
    defaultOrganism: 'opal',
  },
};
export const ANATOMY_LIST = Object.values(ANATOMIES);

export const DEFAULT_ANATOMY_PARAMS: Record<AnatomyId, AnatomyParams> = {
  entity: {
    eyeWidth: 1.0,
    eyeHeight: 1.0,
    canthalTilt: 0.0,
    hoodDepth: 1.0,
    creaseHeight: 1.0,
    irisSize: 1.0,
    irisOval: 1.0,
    irisGlow: 1.0,
    limbusStrength: 1.0,
    lashLength: 1.0,
    lashDensity: 1.0,
    lashCurl: 0.0,
    eyelinerWeight: 0.0,
    browVisible: false,
    browStrength: 0.0,
    browArch: 0.0,
    browThickness: 1.0,
    capillaries: 1.0,
    filamentLength: 1.0,
    mantlePleats: 1.0,
    pupilShape: 'auto',
  },
  masculine: {
    eyeWidth: 1.0,
    eyeHeight: 1.0,
    canthalTilt: 0.08,
    hoodDepth: 1.05,
    creaseHeight: 0.86,
    irisSize: 0.96,
    irisOval: 1.01,
    irisGlow: 1.05,
    limbusStrength: 1.0,
    lashLength: 0.72,
    lashDensity: 0.9,
    lashCurl: 0.36,
    eyelinerWeight: 1.0,
    browVisible: true,
    browStrength: 1.0,
    browArch: -0.06,
    browThickness: 1.08,
    capillaries: 0.65,
    filamentLength: 0.0,
    mantlePleats: 0.0,
    pupilShape: 'auto',
  },
  feminine: {
    eyeWidth: 1.0,
    eyeHeight: 1.0,
    canthalTilt: 0.13,
    hoodDepth: 0.14,
    creaseHeight: 1.15,
    irisSize: 1.0,
    irisOval: 1.04,
    irisGlow: 1.08,
    limbusStrength: 1.08,
    lashLength: 1.24,
    lashDensity: 1.24,
    lashCurl: 1.18,
    eyelinerWeight: 1.2,
    browVisible: true,
    browStrength: 0.42,
    browArch: 0.18,
    browThickness: 0.78,
    capillaries: 0.3,
    filamentLength: 0.0,
    mantlePleats: 0.0,
    pupilShape: 'auto',
  },
};

export const DEFAULT_SKIN_ADJUST: SkinAdjust = { hue: 0, brightness: 0, saturation: 0, temperature: 0 };

export const DEFAULT_HEART_CONFIG: HeartPupilConfig = {
  enabled: true,
  size: 0.56,
  color: '#ff4c94',
  intensity: 1.0,
  glow: 0.95,
  pulseSpeed: 1.25,
  pulseAmount: 0.65,
};

export const DEFAULT_CONFIG: EyeConfig = {
  anatomy: 'feminine',
  anatomyParams: {
    entity: { ...DEFAULT_ANATOMY_PARAMS.entity },
    masculine: { ...DEFAULT_ANATOMY_PARAMS.masculine },
    feminine: { ...DEFAULT_ANATOMY_PARAMS.feminine },
  },
  syncAnatomyLook: true,
  profileIris: { entity: 'ochre', masculine: 'steel', feminine: 'cerulean-aria' },
  profileSkin: { entity: 'porcelain', masculine: 'porcelain', feminine: 'ivory-rose' },

  emotion: 'neutral',
  intensity: 0.9,
  autoReturn: false,

  behavior: 'follow',
  autonomous: true,

  renderMode: 'pixel',
  customGlyphs: '@ # $ % & * + = - / \\ | ~ ^ < >',
  customAutoSort: true,
  customInvert: false,
  customContours: true,

  pixelMode: 'halfblock',
  pixelSmoothing: true,
  pixelGrid: false,

  colorMode: 'truecolor',
  cellFill: 'veil',
  backdrop: 'auto',

  iris: 'cerulean-aria',
  organism: 'abyssal',
  skin: 'ivory-rose',
  skinAdjust: { ...DEFAULT_SKIN_ADJUST },
  lashColor: 'obsidian',
  useCustomLashColor: false,

  brightness: 1.0,
  contrast: 1.0,
  saturation: 1.0,
  reflections: 1.05,
  detail: 1.0,
  light: 0.6,
  pupilScale: 1.0,

  rageSlitStrength: 1.0,
  loveDilationMax: 0.86,
  loveDilationStrength: 1.0,
  heart: { ...DEFAULT_HEART_CONFIG },

  speed: 1.0,
  blinkRate: 1.0,
  organicity: 0.74,
  smoothness: 1.0,

  showFilaments: true,
  showSpores: true,
  microTremor: true,
  microRestless: true,

  zoom: 1.0,
  density: 1.08,
  seed: 1977,
};

export interface EmotionMeta {
  id: EmotionId;
  label: string;
  en: string;
  cue: string;
  accent: string;
  badge?: string;
}

export const EMOTION_LIST: EmotionMeta[] = [
  { id: 'neutral', label: 'Нейтрально', en: 'Neutral', cue: 'Спокойное присутствие и живые микросаккады', accent: '#b7aa94' },
  { id: 'shock', label: 'Шок', en: 'Shock', cue: 'Расширенный зрачок · раскрытые веки · замирание', accent: '#e6eef5' },
  { id: 'love', label: 'Привязанность', en: 'Love / Affection', cue: 'Сильное расширение зрачка · чистая склера · тёплый блеск', accent: '#f0b89e', badge: 'MAX' },
  { id: 'strongly-in-love', label: 'Влюблённость', en: 'Strongly in Love', cue: 'Геометрический пульсирующий зрачок-сердце со свечением', accent: '#ff5c9e', badge: '♥' },
  { id: 'rage', label: 'Ярость', en: 'Rage', cue: 'Узкая вертикальная щель · капилляры · дрожь · хмурый взгляд', accent: '#d95342', badge: 'SLIT' },
  { id: 'fear', label: 'Страх', en: 'Fear', cue: 'Ровный расширенный зрачок · быстрые тревожные взгляды', accent: '#8cb3c9' },
  { id: 'focus', label: 'Концентрация', en: 'Focus', cue: 'Собранный узкий зрачок · стальная неподвижность', accent: '#d4c392' },
  { id: 'disgust', label: 'Отвращение', en: 'Disgust', cue: 'Асимметричный прищур · отведение взгляда', accent: '#98ad63' },
  { id: 'sadness', label: 'Грусть', en: 'Sadness', cue: 'Накопление слезы и живая капля · опущенный взгляд', accent: '#7ea2cc' },
  { id: 'sleepy', label: 'Сонливость', en: 'Sleepy', cue: 'Тяжёлые веки · медленные долгие моргания', accent: '#91889c' },
  { id: 'hunt', label: 'Охота', en: 'Hunt', cue: 'Захват цели · суженный зрачок · редкое моргание', accent: '#d9b54a' },
  { id: 'dream', label: 'Сон · REM', en: 'Dream / Sleep', cue: 'Сомкнутые веки · движение роговицы в фазе REM', accent: '#7d82a3' },
  { id: 'curiosity', label: '???????????', en: 'Curiosity', cue: '?????? ???????? ????? ????, ?????? ?????? ? ????????? ?????? ????', accent: '#70d6ae' },
  { id: 'suspicion', label: '??????????', en: 'Suspicion', cue: '???????? ??????, ????? ?????? ? ??????????? ?????', accent: '#c9a24e' },
  { id: 'awe', label: '???????', en: 'Awe', cue: '??????????? ?????, ????????? ?????? ? ??????? ???????', accent: '#a48ae8' },
];
export const EMOTIONS = Object.fromEntries(EMOTION_LIST.map((e) => [e.id, e])) as Record<EmotionId, EmotionMeta>;

// Exact order matching `palettes.rs::IRISES` (indices 0..21)
export interface IrisMeta {
  id: string;
  index: number;
  label: string;
  group: 'jewel' | 'idealized' | 'organic';
  swatch: string;
  swatchAlt: string;
}

export const IRIS_LIST: IrisMeta[] = [
  { id: 'sapphire', index: 0, label: 'Сапфир · рассвет', group: 'idealized', swatch: '#3d6fe0', swatchAlt: '#7af2ff' },
  { id: 'steel', index: 1, label: 'Стальной лёд', group: 'idealized', swatch: '#5f87a6', swatchAlt: '#a8e4ff' },
  { id: 'honey', index: 2, label: 'Медовый янтарь', group: 'idealized', swatch: '#c98232', swatchAlt: '#ffe9a8' },
  { id: 'rose-quartz', index: 3, label: 'Розовый кварц', group: 'idealized', swatch: '#d16b92', swatchAlt: '#ffd0c4' },
  { id: 'amethyst-rose', index: 4, label: 'Розовый аметист', group: 'idealized', swatch: '#9b5de5', swatchAlt: '#ffc6e8' },
  { id: 'obsidian-silver', index: 5, label: 'Дымчатое серебро', group: 'idealized', swatch: '#6b707c', swatchAlt: '#e4e8f2' },
  { id: 'ochre', index: 6, label: 'Минеральная охра', group: 'organic', swatch: '#9c8b4e', swatchAlt: '#f2dc98' },
  { id: 'cephalopod', index: 7, label: 'Каракатица', group: 'organic', swatch: '#6b9a95', swatchAlt: '#d4f2d8' },
  { id: 'glaucous', index: 8, label: 'Призрачный лёд', group: 'organic', swatch: '#84a2b8', swatchAlt: '#e0f2ff' },
  { id: 'amber', index: 9, label: 'Янтарный хищник', group: 'organic', swatch: '#d98f2b', swatchAlt: '#ffe08a' },
  { id: 'crimson', index: 10, label: 'Бархатный рубин', group: 'organic', swatch: '#b83242', swatchAlt: '#ff9d8c' },
  { id: 'violet', index: 11, label: 'Абиссальный фиолет', group: 'organic', swatch: '#8264a8', swatchAlt: '#e2d0ff' },
  { id: 'emerald', index: 12, label: 'Серный малахит', group: 'organic', swatch: '#529c72', swatchAlt: '#d4f8b4' },
  { id: 'albino', index: 13, label: 'Жемчуг · альбинос', group: 'organic', swatch: '#d9c0c2', swatchAlt: '#fff4f2' },
  { id: 'cerulean-aria', index: 14, label: 'Лазурная ария', group: 'jewel', swatch: '#4688e6', swatchAlt: '#8cf0ff' },
  { id: 'wisteria-dusk', index: 15, label: 'Глициния', group: 'jewel', swatch: '#8a5fd6', swatchAlt: '#f7b2e6' },
  { id: 'verdant-mist', index: 16, label: 'Изумрудная дымка', group: 'jewel', swatch: '#38a682', swatchAlt: '#c0ffb2' },
  { id: 'sakura-amber', index: 17, label: 'Сакура и янтарь', group: 'jewel', swatch: '#c95276', swatchAlt: '#ffc68a' },
  { id: 'honey-topaz', index: 18, label: 'Медовый топаз', group: 'jewel', swatch: '#dfa036', swatchAlt: '#fff292' },
  { id: 'opal-silver', index: 19, label: 'Опаловое серебро', group: 'jewel', swatch: '#b2bed8', swatchAlt: '#b0f2ff' },
  { id: 'crimson-nocturne', index: 20, label: 'Рубиновый ноктюрн', group: 'jewel', swatch: '#bd2b4a', swatchAlt: '#ff9874' },
  { id: 'obsidian-jade', index: 21, label: 'Обсидиановый нефрит', group: 'idealized', swatch: '#357f6e', swatchAlt: '#98dec6' },
  { id: 'shadow-amber', index: 22, label: 'Теневой янтарь', group: 'idealized', swatch: '#b06c24', swatchAlt: '#ffda7c' },
  { id: 'ash-violet', index: 23, label: 'Дымчатый аметист', group: 'idealized', swatch: '#705e94', swatchAlt: '#c4b2ff' },
  { id: 'crimson-ember', index: 24, label: 'Багровый уголь', group: 'idealized', swatch: '#a22430', swatchAlt: '#ff9262' },
  { id: 'silver-wolf', index: 25, label: 'Серебряный волк', group: 'idealized', swatch: '#8692a2', swatchAlt: '#d8ecfc' },
  { id: 'celestial-jade', index: 26, label: '???????? ??????', group: 'organic', swatch: '#2a9480', swatchAlt: '#a8f6c6' },
];
export const IRISES = Object.fromEntries(IRIS_LIST.map((i) => [i.id, i]));

export const ORGANISM_LIST = [
  { id: 'abyssal', index: 0, label: 'Абиссаль', swatch: '#878b91' },
  { id: 'chitin', index: 1, label: 'Хитин', swatch: '#7d6b56' },
  { id: 'opal', index: 2, label: 'Опал · хрящ', swatch: '#b8b2bc' },
  { id: 'lichen', index: 3, label: 'Лишайник', swatch: '#737d64' },
  { id: 'obsidian', index: 4, label: 'Обсидиан', swatch: '#4a4e54' },
  { id: 'sanguine', index: 5, label: 'Препарат', swatch: '#9c7874' },
];
export const ORGANISMS = Object.fromEntries(ORGANISM_LIST.map((o) => [o.id, o]));

// Exact order matching `palettes.rs::SKINS` (indices 0..13)
export const SKIN_LIST = [
  { id: 'porcelain-white', index: 0, label: 'Фарфорово-белый', tier: 'экстрим · светлый', swatch: '#f6f0ef' },
  { id: 'porcelain', index: 1, label: 'Фарфор', tier: 'очень светлый', swatch: '#edd7cc' },
  { id: 'ivory-rose', index: 2, label: 'Кость · роза', tier: 'очень светлый', swatch: '#ecc8c0' },
  { id: 'ivory', index: 3, label: 'Слоновая кость', tier: 'светлый', swatch: '#dfc0ac' },
  { id: 'cool-alabaster', index: 4, label: 'Алебастр', tier: 'светлый', swatch: '#d6cbc6' },
  { id: 'warm-peach', index: 5, label: 'Тёплый персик', tier: 'светлый', swatch: '#e0b89e' },
  { id: 'warm-sand', index: 6, label: 'Тёплый песок', tier: 'средний', swatch: '#cfa482' },
  { id: 'golden-honey', index: 7, label: 'Золотой мёд', tier: 'средний', swatch: '#c99870' },
  { id: 'olive', index: 8, label: 'Оливковый', tier: 'средний', swatch: '#b89474' },
  { id: 'bronze', index: 9, label: 'Бронза', tier: 'тёмный', swatch: '#926448' },
  { id: 'espresso', index: 10, label: 'Эспрессо', tier: 'очень тёмный', swatch: '#523426' },
  { id: 'deep-obsidian', index: 11, label: 'Почти чёрный', tier: 'экстрим · тёмный', swatch: '#241918' },
  { id: 'stylized-black', index: 12, label: 'Оникс · чёрный', tier: 'стилизованный', swatch: '#14161c' },
  { id: 'moonlight', index: 13, label: 'Лунный шёлк', tier: 'холодный', swatch: '#c8cddc' },
  { id: 'deep-ebony', index: 14, label: 'Эбеновый · тёмный', tier: 'тёмный · v2', swatch: '#36241e' },
];
export const SKINS = Object.fromEntries(SKIN_LIST.map((s) => [s.id, s]));

export const LASH_COLOR_LIST = [
  { id: 'obsidian', index: 0, label: 'Обсидиан', swatch: '#14151c' },
  { id: 'espresso', index: 1, label: 'Кофе', swatch: '#2b1b16' },
  { id: 'ash', index: 2, label: 'Пепел', swatch: '#3d404a' },
  { id: 'indigo', index: 3, label: 'Индиго', swatch: '#1c2040' },
  { id: 'auburn', index: 4, label: 'Каштан', swatch: '#4a221c' },
  { id: 'frost', index: 5, label: 'Серебро', swatch: '#bfc8d8' },
];
export const LASH_COLORS = Object.fromEntries(LASH_COLOR_LIST.map((l) => [l.id, l]));

export const RENDER_MODE_LIST: {
  id: RenderModeId;
  label: string;
  en: string;
  badge?: string;
  desc: string;
  sample: string;
}[] = [
  { id: 'ascii', label: 'Classic ASCII', en: 'classic', desc: 'Структурные контуры, волокна и светотень', sample: '.:-=+*#%@/|\\' },
  { id: 'dense', label: 'Dense ASCII', en: 'dense', desc: 'Плотная 68-ступенчатая шкала полутонов', sample: ".'`:;Il!~+*#MW@" },
  { id: 'punctuation', label: 'Punctuation', en: 'punct', desc: 'Только знаки препинания без букв и цифр', sample: ".,:;!~-_?/|()*%$@" },
  { id: 'extended', label: 'Extended Symbols', en: 'unicode', desc: 'Unicode-глифы, ромбы, полутона и ♥', sample: '·≈─│◇◈◆♥░▒▓' },
  { id: 'alphanumeric', label: 'Alphanumeric', en: 'alpha', desc: 'Оптически выверенная буквенно-цифровая шкала', sample: 'i1lrcvxuo028KMW' },
  { id: 'etching', label: 'Etching / Hatching', en: 'etching', desc: 'Направленная штриховка медной гравюры', sample: ".,':;-_/\\|=+xX#" },
  { id: 'custom', label: 'Custom Glyphs', en: 'custom', badge: 'СВОЙ', desc: 'Ваш набор символов с сортировкой плотности', sample: '@#$%&*+=-/\\|<>' },
  { id: 'fullcolor-ascii', label: 'Full Color ASCII', en: 'ansi rgb', badge: 'RGB', desc: 'Двухслойный ANSI: цветной фон + глифы', sample: '.:;~=+*o#%@ + BG' },
  { id: 'pixel', label: 'Pixel RGB', en: 'half-block', badge: '▀▄', desc: 'Полноцветный движок (▀/▄ или HD Smooth)', sample: '▀ ▄ █ TrueColor' },
];
export const RENDER_MODES = Object.fromEntries(RENDER_MODE_LIST.map((r) => [r.id, r])) as Record<
  RenderModeId,
  (typeof RENDER_MODE_LIST)[number]
>;

export const COLOR_MODE_LIST: {
  id: ColorModeId;
  label: string;
  voidBg: [number, number, number];
  stops: string[];
}[] = [
  { id: 'truecolor', label: 'TrueColor 24-bit', voidBg: [6, 7, 9], stops: ['#12151b', '#6d707a', '#5f87a6', '#d8b87c', '#f4ede0'] },
  { id: 'ansi256', label: 'ANSI 256', voidBg: [0, 0, 0], stops: ['#080808', '#5f5f5f', '#87875f', '#d7875f', '#eeeeee'] },
  { id: 'ansi16', label: 'ANSI 16', voidBg: [0, 0, 0], stops: ['#000000', '#555555', '#aa5500', '#ffff55', '#ffffff'] },
  { id: 'mono', label: 'Монохром', voidBg: [5, 5, 6], stops: ['#0b0c0e', '#3c4045', '#878b90', '#cfd2d4', '#f7f7f5'] },
  { id: 'amber', label: 'Янтарь P3', voidBg: [8, 5, 3], stops: ['#1a0e04', '#6b3b0e', '#c97818', '#ffb642', '#fff0be'] },
  { id: 'cold-organic', label: 'Холодная органика', voidBg: [5, 8, 11], stops: ['#0c151d', '#2b4a59', '#618f96', '#b8d8d6', '#eef9f8'] },
  { id: 'biolum', label: 'Биолюминесценция', voidBg: [4, 5, 12], stops: ['#0c0e29', '#2b1e66', '#1687a7', '#5fffe0', '#e6fff9'] },
  { id: 'thermal', label: 'Термограмма', voidBg: [4, 2, 10], stops: ['#140836', '#69126e', '#cc2b52', '#ff9a2e', '#fff7cc'] },
  { id: 'sanguine', label: 'Сангвина', voidBg: [9, 5, 6], stops: ['#1c0b0e', '#5c1a22', '#a83c38', '#d99a7e', '#f5e4d4'] },
  { id: 'mycelium', label: 'Мицелий', voidBg: [6, 8, 5], stops: ['#12180e', '#3c4d2d', '#829448', '#d6d47a', '#f7f5d2'] },
];
export const COLOR_MODES = Object.fromEntries(COLOR_MODE_LIST.map((c) => [c.id, c])) as Record<
  ColorModeId,
  (typeof COLOR_MODE_LIST)[number]
>;

export const BACKDROP_LIST: {
  id: BackdropId;
  label: string;
  swatch: string;
  rgb: [number, number, number] | null;
  halo?: [number, number, number];
}[] = [
  { id: 'auto', label: 'Авто', swatch: '#060709', rgb: null },
  { id: 'obsidian', label: 'Тьма', swatch: '#030304', rgb: [3, 3, 4] },
  { id: 'carbon', label: 'Графит', swatch: '#111319', rgb: [17, 19, 25] },
  { id: 'midnight', label: 'Индиго', swatch: '#080d18', rgb: [8, 13, 24] },
  { id: 'espresso', label: 'Уголь', swatch: '#130f0d', rgb: [19, 15, 13] },
  { id: 'slate', label: 'Сланец', swatch: '#181e26', rgb: [24, 30, 38] },
  { id: 'studio-halo', label: 'Ореол', swatch: '#232836', rgb: [8, 10, 14], halo: [42, 48, 64] },
];
export const BACKDROPS = Object.fromEntries(BACKDROP_LIST.map((b) => [b.id, b])) as Record<
  BackdropId,
  (typeof BACKDROP_LIST)[number]
>;

export function resolveBackdropRGB(colorMode: ColorModeId, backdrop: BackdropId): [number, number, number] {
  return BACKDROPS[backdrop]?.rgb ?? COLOR_MODES[colorMode].voidBg;
}

export const BEHAVIOR_MODES: { id: BehaviorModeId; label: string; desc: string }[] = [
  { id: 'follow', label: 'Курсор', desc: 'Следит за курсором, при паузе живёт сам' },
  { id: 'auto', label: 'Автономно', desc: 'Естественные самостоятельные саккады' },
  { id: 'stare', label: 'В глаза', desc: 'Удерживает пристальный прямой взгляд' },
  { id: 'reading', label: 'Чтение', desc: 'Движется по невидимым строкам' },
  { id: 'scan', label: 'Скан', desc: 'Методично осматривает горизонт' },
  { id: 'manual', label: 'Ручной', desc: 'Фиксирует заданную точку взгляда' },
];

export const CELL_FILLS: { id: CellFillMode; label: string; desc: string }[] = [
  { id: 'void', label: 'Чистый', desc: 'Только символы на фоне' },
  { id: 'veil', label: 'Вуаль', desc: 'Мягкая подложка для объёма' },
  { id: 'solid', label: 'Плотный', desc: 'Двухцветный ANSI (фон + глиф)' },
];

export const CUSTOM_GLYPH_PRESETS = [
  { label: 'Символы', glyphs: '@ # $ % & * + = - / \\ | ~ ^ < >' },
  { label: 'Точки', glyphs: '.,:;!~-=+*#%@' },
  { label: 'Блоки', glyphs: '·░▒▓█' },
  { label: 'Геометрия', glyphs: '·:-=+◇◈◆△▽○●' },
  { label: 'Сердца', glyphs: '·.:~=+*♡♥◆●' },
  { label: 'Геном ACGT', glyphs: '.:acgtACGT#*@' },
  { label: 'HEX', glyphs: '.:0123456789ABCDEF' },
];

export const HEART_COLOR_SWATCHES = ['#ff4c94', '#ff2e63', '#ff7eb6', '#e056fd', '#ff6b6b', '#ffd166', '#5ef2d6', '#ffffff'];

export const BUILTIN_PRESETS: EyePreset[] = [
  { id: 'fem-cerulean', name: 'Лазурная ария', subtitle: 'v3 · Кость-роза · сапфир', anatomy: 'feminine', builtIn: true, swatch: ['#ecc8c0', '#4688e6'], emotion: 'neutral', iris: 'cerulean-aria', skin: 'ivory-rose', colorMode: 'truecolor' },
  { id: 'fem-wisteria', name: 'Фарфор · Глициния', subtitle: 'Белый фарфор · аметист', anatomy: 'feminine', builtIn: true, swatch: ['#f6f0ef', '#8a5fd6'], emotion: 'neutral', iris: 'wisteria-dusk', skin: 'porcelain-white', colorMode: 'truecolor' },
  { id: 'fem-heart-sakura', name: 'Влюблённая сакура', subtitle: 'Сердце-зрачок · сакура', anatomy: 'feminine', builtIn: true, swatch: ['#ff4c94', '#c95276'], emotion: 'strongly-in-love', iris: 'sakura-amber', skin: 'ivory-rose', colorMode: 'truecolor' },
  { id: 'fem-onyx-topaz', name: 'Оникс и топаз', subtitle: 'Чёрная кожа · золото', anatomy: 'feminine', builtIn: true, swatch: ['#14161c', '#dfa036'], emotion: 'neutral', iris: 'honey-topaz', skin: 'stylized-black', colorMode: 'truecolor' },
  { id: 'masc-steel', name: 'Стальной охотник', subtitle: 'v2 · Фарфор · лёд', anatomy: 'masculine', builtIn: true, swatch: ['#edd7cc', '#5f87a6'], emotion: 'neutral', iris: 'steel', skin: 'porcelain', colorMode: 'truecolor' },
  { id: 'masc-wolf', name: 'Янтарный волк', subtitle: 'v2 · Кость · янтарь', anatomy: 'masculine', builtIn: true, swatch: ['#dfc0ac', '#d98f2b'], emotion: 'neutral', iris: 'amber', skin: 'ivory', colorMode: 'truecolor' },
  { id: 'masc-jade', name: 'Изумрудный клинок', subtitle: 'Оливка · нефрит · фокус', anatomy: 'masculine', builtIn: true, swatch: ['#b89474', '#357f6e'], emotion: 'focus', iris: 'obsidian-jade', skin: 'olive', colorMode: 'truecolor' },
  { id: 'masc-rage-crimson', name: 'Багровая ярость', subtitle: 'Обсидиан · щель · рубин', anatomy: 'masculine', builtIn: true, swatch: ['#241918', '#b83242'], emotion: 'rage', iris: 'crimson', skin: 'deep-obsidian', colorMode: 'truecolor' },
  { id: 'ent-abyssal', name: 'Образец 1977', subtitle: 'Абиссаль · охра', anatomy: 'entity', builtIn: true, swatch: ['#878b91', '#9c8b4e'], emotion: 'neutral', iris: 'ochre', organism: 'abyssal', colorMode: 'truecolor' },
  { id: 'ent-cephalopod', name: 'Каракатица · W', subtitle: 'Опал · W-зрачок', anatomy: 'entity', builtIn: true, swatch: ['#b8b2bc', '#6b9a95'], emotion: 'neutral', iris: 'cephalopod', organism: 'opal', pupilShape: 'w-bar', colorMode: 'truecolor' },
  { id: 'ent-biolum', name: 'Биолюминесцент', subtitle: 'Индиго · щель · охота', anatomy: 'entity', builtIn: true, swatch: ['#2b1e66', '#5fffe0'], emotion: 'hunt', iris: 'cephalopod', organism: 'obsidian', pupilShape: 'slit', colorMode: 'biolum' },
  { id: 'ent-specimen', name: 'Офорт · Препарат', subtitle: 'Воск · гравюра · ромб', anatomy: 'entity', builtIn: true, swatch: ['#9c7874', '#b83242'], emotion: 'neutral', iris: 'crimson', organism: 'sanguine', pupilShape: 'diamond', renderMode: 'etching', colorMode: 'truecolor' },
  { id: 'fem-porcelain-opal', name: 'Фарфор · Опал', subtitle: 'v3 · Светлый · серебро', anatomy: 'feminine', builtIn: true, swatch: ['#f6ecea', '#b2bed8'], emotion: 'neutral', iris: 'opal-silver', skin: 'porcelain-white', colorMode: 'truecolor', renderMode: 'pixel' },
  { id: 'masc-love-dilate', name: 'Серебряный взгляд', subtitle: 'v2 · Расширение · волк', anatomy: 'masculine', builtIn: true, swatch: ['#edd7cc', '#8692a2'], emotion: 'love', iris: 'silver-wolf', skin: 'porcelain', colorMode: 'truecolor', renderMode: 'pixel' },
  { id: 'ent-crimson-rage', name: 'Багровый хищник', subtitle: 'Сангвин · щель · уголь', anatomy: 'entity', builtIn: true, swatch: ['#9c7874', '#a22430'], emotion: 'rage', iris: 'crimson-ember', organism: 'sanguine', pupilShape: 'slit', colorMode: 'truecolor', renderMode: 'pixel' },
  { id: 'fem-amber-crt', name: 'Янтарный CRT', subtitle: 'Dense ASCII · Amber', anatomy: 'feminine', builtIn: true, swatch: ['#e0b89e', '#b06c24'], emotion: 'focus', iris: 'shadow-amber', skin: 'warm-peach', colorMode: 'amber', renderMode: 'dense' },
];

export const CLI_COMPLETIONS = [
  'help',
  'anatomy entity',
  'anatomy masculine',
  'anatomy feminine',
  'emotion neutral',
  'emotion shock',
  'emotion love',
  'emotion strongly-in-love',
  'emotion rage',
  'emotion fear',
  'emotion focus',
  'emotion disgust',
  'emotion sadness',
  'emotion sleepy',
  'emotion hunt',
  'emotion dream',
  'render ascii',
  'render dense',
  'render extended',
  'render etching',
  'render fullcolor-ascii',
  'render pixel',
  'pixel hd',
  'pixel halfblock',
  'color truecolor',
  'color biolum',
  'color thermal',
  'color amber',
  'color mono',
  'skin porcelain-white',
  'skin deep-obsidian',
  'skin stylized-black',
  'skin ivory-rose',
  'skin-reset',
  'pupil auto',
  'pupil round',
  'pupil slit',
  'pupil heart',
  'pupil w-bar',
  'pupil diamond',
  'pupil expressive',
  'emotion curiosity',
  'emotion suspicion',
  'emotion awe',
  'heart on',
  'heart off',
  'heart size 0.65',
  'heart glow 1.4',
  'look left',
  'look right',
  'look up',
  'look down',
  'look center',
  'blink',
  'blink double',
  'tear',
  'startle',
  'seed 1977',
  'snapshot',
  'ansi',
  'text',
  'api',
  'reset',
];
