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
  PupilShapeMode,
  RenderModeId,
  RGB,
} from './types';

export interface AnatomyMeta {
  id: AnatomyId;
  idx: number;
  label: string;
  short: string;
  subtitle: string;
  source: string;
  desc: string;
  traits: [string, string, string];
  accent: string;
  defaultIris: string;
  defaultOrganism: string;
}

export const ANATOMIES: Record<AnatomyId, AnatomyMeta> = {
  entity: {
    id: 'entity',
    idx: 0,
    label: 'Entity',
    short: 'Организм',
    subtitle: 'Unknown Organism',
    source: 'best-eye / v2',
    desc: 'Автономная нечеловеческая сущность: скульптурная мышечная мантия с радиальными складками, сенсорные папиллы, био-нити и трансформирующийся зрачок.',
    traits: ['радиальная мантия', 'щелевой / W-зрачок', 'био-нити и папиллы'],
    accent: '#d8b87c',
    defaultIris: 'ochre',
    defaultOrganism: 'abyssal',
  },
  masculine: {
    id: 'masculine',
    idx: 1,
    label: 'Masculine',
    short: 'Hunter Eye',
    subtitle: 'Idealized Hunter Eye',
    source: 'second-best-eye (v2)',
    desc: 'Выразительный мужской hunter eye из второй версии: кубические кривые Безье век, вытянутый миндаль, позитивный наклон, низкая скульптурная бровь и пронзительная волокнистая радужка.',
    traits: ['v2 геометрия Безье', 'низкая бровь и веко', 'пронзительный взгляд'],
    accent: '#7cb5e2',
    defaultIris: 'steel',
    defaultOrganism: 'abyssal',
  },
  feminine: {
    id: 'feminine',
    idx: 2,
    label: 'Feminine',
    short: 'Anime · Real',
    subtitle: 'Anime-Inspired Realism',
    source: '3d-best-eye (v3)',
    desc: 'Идеализированный женский глаз из третьей версии: парящая открытая арка века, изящная двойная складка, 11 пучковых вееров ресниц со стрелкой и многослойная сияющая радужка.',
    traits: ['v3 Anime-Realism', '11×5 пучки ресниц', 'каустика радужки'],
    accent: '#c89be8',
    defaultIris: 'cerulean-aria',
    defaultOrganism: 'opal',
  },
};

export const ANATOMY_LIST: AnatomyMeta[] = [ANATOMIES.entity, ANATOMIES.masculine, ANATOMIES.feminine];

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
    browArch: 0.0,
    browThickness: 1.0,
    browStrength: 0.0,
    capillaries: 1.0,
    pupilShape: 'auto',
  },
  // Verbatim second-best-eye/ defaults
  masculine: {
    eyeWidth: 1.0,
    eyeHeight: 1.0,
    canthalTilt: 0.08,
    hoodDepth: 1.05,
    creaseHeight: 0.86,
    irisSize: 0.96,
    irisOval: 1.01,
    irisGlow: 1.05,
    limbusStrength: 1.15,
    lashLength: 0.72,
    lashDensity: 0.9,
    lashCurl: 0.18,
    eyelinerWeight: 1.0,
    browVisible: true,
    browArch: -0.06,
    browThickness: 1.08,
    browStrength: 0.92,
    capillaries: 0.55,
    pupilShape: 'auto',
  },
  // Verbatim 3d-best-eye/ defaults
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
    browArch: 0.22,
    browThickness: 0.85,
    browStrength: 0.42,
    capillaries: 0.3,
    pupilShape: 'auto',
  },
};

export function cloneAnatomyParams(): Record<AnatomyId, AnatomyParams> {
  return {
    entity: { ...DEFAULT_ANATOMY_PARAMS.entity },
    masculine: { ...DEFAULT_ANATOMY_PARAMS.masculine },
    feminine: { ...DEFAULT_ANATOMY_PARAMS.feminine },
  };
}

export interface EmotionMeta {
  id: EmotionId;
  idx: number;
  label: string;
  en: string;
  cue: string;
  accent: string;
  badge?: string;
}

export const EMOTIONS: Record<EmotionId, EmotionMeta> = {
  neutral: {
    id: 'neutral',
    idx: 0,
    label: 'Нейтрально',
    en: 'Neutral',
    cue: 'Спокойное живое присутствие и естественное дыхание',
    accent: '#c4b8a3',
  },
  shock: {
    id: 'shock',
    idx: 1,
    label: 'Шок',
    en: 'Shock',
    cue: 'Резкое раскрытие век, широкий зрачок и короткое замирание',
    accent: '#e6eef7',
  },
  love: {
    id: 'love',
    idx: 2,
    label: 'Привязанность',
    en: 'Love / Affection',
    cue: 'Сильно расширенный звёздный зрачок, чистая склера и мягкий тёплый взгляд',
    accent: '#f0b88a',
  },
  'strongly-in-love': {
    id: 'strongly-in-love',
    idx: 3,
    label: 'Влюблённость',
    en: 'Strongly in Love',
    cue: 'Геометрический сердцевидный зрачок внутри радужки, мягкая пульсация и сияние',
    accent: '#ff4f93',
    badge: '♥',
  },
  rage: {
    id: 'rage',
    idx: 4,
    label: 'Ярость',
    en: 'Rage',
    cue: 'Узкая вертикальная кошачья щель зрачка на всех профилях, напряжение и дрожь',
    accent: '#e05344',
  },
  fear: {
    id: 'fear',
    idx: 5,
    label: 'Страх',
    en: 'Fear',
    cue: 'Широко открытый глаз, расширенный чёткий зрачок и тревожный бегающий взгляд',
    accent: '#8cb8d4',
  },
  focus: {
    id: 'focus',
    idx: 6,
    label: 'Концентрация',
    en: 'Focus',
    cue: 'Собранный узкий зрачок, спокойная фиксация и редкое моргание',
    accent: '#d8c592',
  },
  disgust: {
    id: 'disgust',
    idx: 7,
    label: 'Отвращение',
    en: 'Disgust',
    cue: 'Асимметричный прищур, приподнятое нижнее веко и отвод взгляда',
    accent: '#9eb368',
  },
  sadness: {
    id: 'sadness',
    idx: 8,
    label: 'Грусть',
    en: 'Sadness',
    cue: 'Опущенный тихий взгляд, влага на нижнем веке и стекающие капли слёз',
    accent: '#7ea2cc',
  },
  sleepy: {
    id: 'sleepy',
    idx: 9,
    label: 'Сонливость',
    en: 'Sleepy',
    cue: 'Тяжёлые полуприкрытые веки, долгие моргания и вязкий взгляд',
    accent: '#9c92ad',
  },
  hunt: {
    id: 'hunt',
    idx: 10,
    label: 'Охота',
    en: 'Hunt',
    cue: 'Хищный захват цели, пронзительный зрачок и редкое моргание',
    accent: '#dfb94e',
  },
  dream: {
    id: 'dream',
    idx: 11,
    label: 'Сон · REM',
    en: 'Dream',
    cue: 'Сомкнутые веки и быстрые движения глаза во время сновидений',
    accent: '#848bb0',
  },
  // Restored from the original Interactive Terminal Eye (root `src/eye/emotions.ts`).
  curiosity: {
    id: 'curiosity',
    idx: 12,
    label: 'Любопытство',
    en: 'Curiosity',
    cue: 'живая подстройка фокуса · мягкий W-изгиб · поиск деталей',
    accent: '#82c4ad',
  },
  suspicion: {
    id: 'suspicion',
    idx: 13,
    label: 'Подозрение',
    en: 'Suspicion',
    cue: 'горизонтальный W-зрачок каракатицы · прищур · сканирование',
    accent: '#c49d56',
  },
  awe: {
    id: 'awe',
    idx: 14,
    label: 'Благоговение',
    en: 'Awe',
    cue: 'глубокая 6-лепестковая бездна · пульсирующая аура · тишина',
    accent: '#a994db',
  },
};

export const EMOTION_LIST: EmotionMeta[] = Object.values(EMOTIONS);

export interface RenderModeMeta {
  id: RenderModeId;
  idx: number;
  label: string;
  desc: string;
  sample: string;
  badge?: string;
}

export const RENDER_MODES: Record<RenderModeId, RenderModeMeta> = {
  ascii: { id: 'ascii', idx: 0, label: 'Classic ASCII', desc: 'Классические 17 глифов + направленные штрихи', sample: '.:-=+*#%@' },
  dense: { id: 'dense', idx: 1, label: 'Dense ASCII', desc: 'Расширенная 70-символьная шкала плотности', sample: ".'`Ilrxz#MW@" },
  punctuation: { id: 'punctuation', idx: 2, label: 'Punctuation', desc: 'Только знаки препинания и операторы', sample: ".,:;~-_!+*#@" },
  extended: { id: 'extended', idx: 3, label: 'Extended Symbols', desc: 'Unicode · ≈ ◇ ◈ ✦ ♥ и тонкие контуры', sample: '·≈◇◈✦♥' },
  alphanumeric: { id: 'alphanumeric', idx: 4, label: 'Alphanumeric', desc: 'Типографская матрица из букв и цифр', sample: 'il1rx0O9MW' },
  etching: { id: 'etching', idx: 5, label: 'Etching / Hatching', desc: 'Анатомическая гравюра перекрёстным штрихом', sample: '.:-/\\xX#' },
  custom: { id: 'custom', idx: 6, label: 'Custom Glyphs', desc: 'Свой набор символов от светлого к плотному', sample: '.:acgt#*' },
  'fullcolor-ascii': { id: 'fullcolor-ascii', idx: 7, label: 'Full Color ASCII', desc: 'Плотные глифы + 24-bit фон и передний план', sample: '█▓▒@#*+:', badge: 'FG+BG' },
  pixel: { id: 'pixel', idx: 8, label: 'Pixel RGB', desc: 'Полноцветный рендер: ▀▄ 2×Y или чёткий HD', sample: '▀▄█░▒▓', badge: '24-BIT' },
};

export const RENDER_MODE_LIST: RenderModeMeta[] = Object.values(RENDER_MODES);

export interface ColorModeMeta {
  id: ColorModeId;
  idx: number;
  label: string;
  en: string;
  voidBg: RGB;
  stops: string[];
}

export const COLOR_MODES: Record<ColorModeId, ColorModeMeta> = {
  truecolor: { id: 'truecolor', idx: 0, label: 'TrueColor 24-bit', en: 'true color', voidBg: [6, 7, 9], stops: ['#12151b', '#6d707a', '#5f87a6', '#d8b87c', '#f4ede0'] },
  ansi256: { id: 'ansi256', idx: 1, label: 'ANSI 256', en: 'xterm-256', voidBg: [0, 0, 0], stops: ['#080808', '#5f5f5f', '#87875f', '#d7875f', '#eeeeee'] },
  ansi16: { id: 'ansi16', idx: 2, label: 'ANSI 16', en: 'ansi-16', voidBg: [0, 0, 0], stops: ['#000000', '#555555', '#aa5500', '#ffff55', '#ffffff'] },
  mono: { id: 'mono', idx: 3, label: 'Монохром', en: 'monochrome', voidBg: [5, 5, 6], stops: ['#0b0c0e', '#3c4045', '#878b90', '#cfd2d4', '#f7f7f5'] },
  amber: { id: 'amber', idx: 4, label: 'Янтарь P3', en: 'amber CRT', voidBg: [8, 5, 3], stops: ['#1a0e04', '#6b3b0e', '#c97818', '#ffb642', '#fff0be'] },
  'cold-organic': { id: 'cold-organic', idx: 5, label: 'Холодная органика', en: 'cold organic', voidBg: [5, 8, 11], stops: ['#0c151d', '#2b4a59', '#618f96', '#b8d8d6', '#eef9f8'] },
  biolum: { id: 'biolum', idx: 6, label: 'Биолюминесценция', en: 'biolum', voidBg: [4, 5, 12], stops: ['#0c0e29', '#2b1e66', '#1687a7', '#5fffe0', '#e6fff9'] },
  thermal: { id: 'thermal', idx: 7, label: 'Термограмма', en: 'thermal IR', voidBg: [4, 2, 10], stops: ['#140836', '#69126e', '#cc2b52', '#ff9a2e', '#fff7cc'] },
  sanguine: { id: 'sanguine', idx: 8, label: 'Сангвина', en: 'sanguine ink', voidBg: [9, 5, 6], stops: ['#1c0b0e', '#5c1a22', '#a83c38', '#d99a7e', '#f5e4d4'] },
  mycelium: { id: 'mycelium', idx: 9, label: 'Мицелий', en: 'mycelium', voidBg: [6, 8, 5], stops: ['#12180e', '#3c4d2d', '#829448', '#d6d47a', '#f7f5d2'] },
};

export const COLOR_MODE_LIST: ColorModeMeta[] = Object.values(COLOR_MODES);

export interface IrisMeta {
  id: string;
  idx: number;
  label: string;
  group: 'entity' | 'masculine' | 'feminine';
  swatch: string;
  swatchAlt: string;
}

// Strict 1:1 index order matching `crates/uncanny-eye-core/src/palettes.rs` IRISES
export const IRIS_LIST: IrisMeta[] = [
  { id: 'ochre', idx: 0, label: 'Минеральная охра', group: 'entity', swatch: '#9c8b4e', swatchAlt: '#e8d686' },
  { id: 'cephalopod', idx: 1, label: 'Каракатица', group: 'entity', swatch: '#6b9a95', swatchAlt: '#94eedb' },
  { id: 'glaucous', idx: 2, label: 'Призрачный лёд', group: 'entity', swatch: '#84a2b8', swatchAlt: '#c4ecfa' },
  { id: 'amber', idx: 3, label: 'Янтарный хищник', group: 'entity', swatch: '#d98f2b', swatchAlt: '#ffe47a' },
  { id: 'crimson', idx: 4, label: 'Венозный рубин', group: 'entity', swatch: '#a6383a', swatchAlt: '#ffa87e' },
  { id: 'violet', idx: 5, label: 'Абиссальный аметист', group: 'entity', swatch: '#8264a8', swatchAlt: '#f2b8f6' },
  { id: 'emerald', idx: 6, label: 'Серный малахит', group: 'entity', swatch: '#529c72', swatchAlt: '#b0f8bc' },
  { id: 'albino', idx: 7, label: 'Альбинос · жемчуг', group: 'entity', swatch: '#d9c0c2', swatchAlt: '#fcdce0' },
  { id: 'steel', idx: 8, label: 'Ледяная сталь', group: 'masculine', swatch: '#4e86ba', swatchAlt: '#9ee8ff' },
  { id: 'sapphire', idx: 9, label: 'Сапфир · рассвет', group: 'masculine', swatch: '#346cd6', swatchAlt: '#76f6ff' },
  { id: 'honey', idx: 10, label: 'Медовый янтарь', group: 'masculine', swatch: '#cc8236', swatchAlt: '#ffe280' },
  { id: 'rose-quartz', idx: 11, label: 'Розовый кварц', group: 'feminine', swatch: '#d16b92', swatchAlt: '#ffd4c4' },
  { id: 'cerulean-aria', idx: 12, label: 'Лазурная ария', group: 'feminine', swatch: '#4080e0', swatchAlt: '#76f2ff' },
  { id: 'wisteria-dusk', idx: 13, label: 'Глициния', group: 'feminine', swatch: '#8056d0', swatchAlt: '#ffa8e4' },
  { id: 'verdant-mist', idx: 14, label: 'Изумрудная дымка', group: 'feminine', swatch: '#309e80', swatchAlt: '#c0ffb2' },
  { id: 'sakura-amber', idx: 15, label: 'Сакура и янтарь', group: 'feminine', swatch: '#c44e76', swatchAlt: '#ffc68a' },
  { id: 'honey-topaz', idx: 16, label: 'Медовый топаз', group: 'feminine', swatch: '#d68e2a', swatchAlt: '#fff292' },
  { id: 'opal-silver', idx: 17, label: 'Опаловое серебро', group: 'feminine', swatch: '#98a6d0', swatchAlt: '#b0f2ff' },
  { id: 'crimson-nocturne', idx: 18, label: 'Рубиновый ноктюрн', group: 'feminine', swatch: '#b82644', swatchAlt: '#ff9874' },
  { id: 'shadow-amber', idx: 19, label: 'Теневой янтарь', group: 'masculine', swatch: '#b06c24', swatchAlt: '#ffda7c' },
  { id: 'obsidian-jade', idx: 20, label: 'Обсидиановый нефрит', group: 'masculine', swatch: '#307e6c', swatchAlt: '#90f4ce' },
  { id: 'ash-violet', idx: 21, label: 'Дымчатый аметист', group: 'masculine', swatch: '#705e94', swatchAlt: '#c4b2ff' },
  { id: 'crimson-ember', idx: 22, label: 'Багровый уголь', group: 'masculine', swatch: '#a22430', swatchAlt: '#ff9262' },
  { id: 'silver-wolf', idx: 23, label: 'Серебряный волк', group: 'masculine', swatch: '#8692a2', swatchAlt: '#d8ecfc' },
  // Restored from `180-frames-best-eye` (originally `best-eye`).
  { id: 'amethyst-rose', idx: 24, label: 'Аметистовая роза', group: 'feminine', swatch: '#8a4ac2', swatchAlt: '#ee8ebc' },
  { id: 'celestial-jade', idx: 25, label: 'Небесный нефрит', group: 'entity', swatch: '#26947a', swatchAlt: '#8ef0c2' },
  { id: 'obsidian-silver', idx: 26, label: 'Обсидиановое серебро', group: 'masculine', swatch: '#585e6c', swatchAlt: '#c2cadb' },
];

export const IRISES: Record<string, IrisMeta> = Object.fromEntries(IRIS_LIST.map((x) => [x.id, x]));

export interface OrganismMeta {
  id: string;
  idx: number;
  label: string;
  swatch: string;
}

export const ORGANISM_LIST: OrganismMeta[] = [
  { id: 'abyssal', idx: 0, label: 'Абиссаль', swatch: '#878b91' },
  { id: 'chitin', idx: 1, label: 'Хитин', swatch: '#7d6b56' },
  { id: 'opal', idx: 2, label: 'Опал · хрящ', swatch: '#b8b2bc' },
  { id: 'lichen', idx: 3, label: 'Лишайник', swatch: '#737d64' },
  { id: 'obsidian', idx: 4, label: 'Обсидиан', swatch: '#4a4e54' },
  { id: 'sanguine', idx: 5, label: 'Препарат', swatch: '#9c7874' },
];
export const ORGANISMS: Record<string, OrganismMeta> = Object.fromEntries(ORGANISM_LIST.map((x) => [x.id, x]));

export interface SkinMeta {
  id: string;
  idx: number;
  label: string;
  en: string;
  swatch: string;
}

// Strict 1:1 index order matching `crates/uncanny-eye-core/src/palettes.rs` SKINS
export const SKIN_LIST: SkinMeta[] = [
  { id: 'porcelain-white', idx: 0, label: 'Фарфорово-белый', en: 'porcelain white', swatch: '#f6ecea' },
  { id: 'porcelain', idx: 1, label: 'Очень светлый', en: 'porcelain', swatch: '#e6c4b4' },
  { id: 'ivory-rose', idx: 2, label: 'Слоновая кость · роза', en: 'ivory rose', swatch: '#ecc8c0' },
  { id: 'ivory', idx: 3, label: 'Слоновая кость', en: 'ivory', swatch: '#d8b49e' },
  { id: 'warm-peach', idx: 4, label: 'Тёплый персик', en: 'warm peach', swatch: '#e0b89e' },
  { id: 'cool-alabaster', idx: 5, label: 'Холодный алебастр', en: 'cool alabaster', swatch: '#d2c6c2' },
  { id: 'warm-sand', idx: 6, label: 'Тёплый песок', en: 'warm sand', swatch: '#cfa482' },
  { id: 'olive', idx: 7, label: 'Оливковый', en: 'olive', swatch: '#b89474' },
  { id: 'golden-honey', idx: 8, label: 'Золотой мёд', en: 'golden honey', swatch: '#c99870' },
  { id: 'bronze', idx: 9, label: 'Бронза', en: 'bronze', swatch: '#926448' },
  { id: 'espresso', idx: 10, label: 'Эспрессо', en: 'espresso', swatch: '#5e3e2e' },
  { id: 'deep-ebony', idx: 11, label: 'Очень тёмный', en: 'deep ebony', swatch: '#38251f' },
  { id: 'near-black', idx: 12, label: 'Почти чёрный', en: 'near black', swatch: '#1c181a' },
  { id: 'stylized-black', idx: 13, label: 'Стилизованный чёрный', en: 'stylized black', swatch: '#12151f' },
  { id: 'moonlight', idx: 14, label: 'Лунный алебастр', en: 'moonlight', swatch: '#c8cddc' },
];
export const SKINS: Record<string, SkinMeta> = Object.fromEntries(SKIN_LIST.map((x) => [x.id, x]));

export interface LashColorMeta {
  id: string;
  idx: number;
  label: string;
  swatch: string;
}

export const LASH_COLOR_LIST: LashColorMeta[] = [
  { id: 'obsidian', idx: 0, label: 'Обсидиан', swatch: '#14151c' },
  { id: 'espresso', idx: 1, label: 'Тёмный кофе', swatch: '#2b1b16' },
  { id: 'ash', idx: 2, label: 'Пепельный', swatch: '#3d404a' },
  { id: 'indigo', idx: 3, label: 'Ночной индиго', swatch: '#1c2040' },
  { id: 'auburn', idx: 4, label: 'Каштан', swatch: '#4a221c' },
  { id: 'frost', idx: 5, label: 'Серебро', swatch: '#bfc8d8' },
];
export const LASH_COLORS: Record<string, LashColorMeta> = Object.fromEntries(LASH_COLOR_LIST.map((x) => [x.id, x]));

export interface BackdropMeta {
  id: BackdropId;
  idx: number;
  label: string;
  swatch: string;
  rgb: RGB | null;
}

export const BACKDROP_LIST: BackdropMeta[] = [
  { id: 'auto', idx: 0, label: 'Авто', swatch: '#060709', rgb: null },
  { id: 'obsidian', idx: 1, label: 'Тьма', swatch: '#030304', rgb: [3, 3, 4] },
  { id: 'carbon', idx: 2, label: 'Графит', swatch: '#111319', rgb: [17, 19, 25] },
  { id: 'midnight', idx: 3, label: 'Индиго', swatch: '#080d18', rgb: [8, 13, 24] },
  { id: 'espresso', idx: 4, label: 'Уголь', swatch: '#130f0d', rgb: [19, 15, 13] },
  { id: 'slate', idx: 5, label: 'Сланец', swatch: '#181e26', rgb: [24, 30, 38] },
  { id: 'studio-halo', idx: 6, label: 'Ореол', swatch: 'radial-gradient(#2d3447, #080a0e)', rgb: [8, 10, 14] },
  // Restored from `180-frames-best-eye` (rust slots 7/8; `custom` is carried by the
  // dedicated `use_custom_bg` flag and keeps an out-of-range idx sentinel).
  { id: 'void', idx: 7, label: 'Пустота', swatch: '#040406', rgb: [4, 4, 6] },
  { id: 'warm', idx: 8, label: 'Тепло', swatch: '#100b0a', rgb: [16, 11, 10] },
  { id: 'custom', idx: 9, label: 'Свой', swatch: 'conic-gradient(#d8b87c,#7cb5e2,#c89be8,#d8b87c)', rgb: null },
];
export const BACKDROPS: Record<BackdropId, BackdropMeta> = Object.fromEntries(BACKDROP_LIST.map((x) => [x.id, x])) as Record<BackdropId, BackdropMeta>;

export const BEHAVIOR_MODES: { id: BehaviorModeId; idx: number; label: string; en: string; desc: string }[] = [
  { id: 'follow', idx: 0, label: 'Курсор', en: 'follow', desc: 'Следит за курсором, при паузе живёт сам' },
  { id: 'auto', idx: 1, label: 'Автономно', en: 'auto', desc: 'Естественные самостоятельные саккады' },
  { id: 'stare', idx: 2, label: 'В глаза', en: 'stare', desc: 'Удерживает пристальный прямой взгляд' },
  { id: 'reading', idx: 3, label: 'Чтение', en: 'reading', desc: 'Движется по невидимым строкам' },
  { id: 'scan', idx: 4, label: 'Скан', en: 'scan', desc: 'Методично осматривает горизонт' },
  { id: 'manual', idx: 5, label: 'Ручной', en: 'manual', desc: 'Фиксирует заданную точку взгляда' },
];

export const CELL_FILLS: { id: CellFillMode; idx: number; label: string; desc: string }[] = [
  { id: 'void', idx: 0, label: 'Чистый', desc: 'Только символы на фоне' },
  { id: 'veil', idx: 1, label: 'Вуаль', desc: 'Мягкая подложка для объёма' },
  { id: 'solid', idx: 2, label: 'Плотный', desc: 'Двухцветный ANSI (фон + глиф)' },
];

export const PUPIL_SHAPES: { id: PupilShapeMode; idx: number; label: string }[] = [
  { id: 'auto', idx: 0, label: 'Авто' },
  { id: 'round', idx: 1, label: 'Круг' },
  { id: 'slit', idx: 2, label: 'Щель' },
  { id: 'heart', idx: 5, label: 'Сердце ♥' },
  { id: 'diamond', idx: 3, label: 'Ромб' },
  { id: 'w-bar', idx: 4, label: 'W-форма' },
  { id: 'ovoid', idx: 6, label: 'Овал' },
  { id: 'expressive', idx: 7, label: 'Экспрессив' },
];

export const CUSTOM_GLYPH_PRESETS: { label: string; glyphs: string }[] = [
  { label: 'Символы', glyphs: '@ # $ % & * + = - / \\ | ~ ^ < >' },
  { label: 'Точки и знаки', glyphs: ' .,:;!~-=+*#%@' },
  { label: 'Блоки', glyphs: ' ·░▒▓█' },
  { label: 'Геометрия', glyphs: ' ·:-=+◇◈◆△▽○●' },
  { label: 'Геном ACGT', glyphs: ' .:acgtACGT#*@' },
  { label: 'HEX', glyphs: ' .:0123456789ABCDEF' },
  { label: 'Бинарный', glyphs: ' ·01' },
];

export const HEART_COLOR_SWATCHES = ['#ff2a7a', '#ff4d6d', '#e11d48', '#f472b6', '#c084fc', '#fb7185', '#ff6b35', '#facc15'];

export const ACTIVITY_LABELS: string[] = [
  'пробуждается',
  'следит за курсором',
  'спокойно наблюдает',
  'автономное наблюдение',
  'смотрит прямо на вас',
  'читает невидимые строки',
  'сканирует пространство',
  'удерживает направление',
  'замер в шоке',
  'напряжённый взгляд',
  'удерживает цель',
  'отводит взгляд',
  'мягко удерживает взгляд',
  'влюблённо любуется',
  'тихо опустил взгляд',
  'тревожно озирается',
  'сфокусирован',
  'видит сны · REM',
  'тяжело дремлет',
  'осматривается',
];

export const DEFAULT_CONFIG: EyeConfig = {
  anatomy: 'feminine',
  anatomyParams: cloneAnatomyParams(),
  syncAnatomyLook: true,

  emotion: 'neutral',
  intensity: 0.9,
  autoReturn: false,

  behavior: 'follow',
  renderMode: 'pixel',
  customGlyphs: ' .,:;-~=+*#%@',
  customGlyphsAutoSort: true,
  customGlyphsInvert: false,
  customGlyphsContours: true,

  pixelMode: 'halfblock',
  pixelAA: true,
  pixelDither: true,
  pixelGrid: false,

  colorMode: 'truecolor',
  cellFill: 'veil',
  backdrop: 'auto',
  customBg: '#060709',

  iris: 'cerulean-aria',
  organism: 'abyssal',
  skin: 'porcelain',
  skinAdjust: {
    hueShift: 0,
    brightness: 1.0,
    saturation: 1.0,
    temperature: 0.0,
    useCustom: false,
    customBase: '#dab4a6',
  },
  lashColor: 'obsidian',
  useCustomLash: false,
  customLash: '#141016',

  brightness: 1.0,
  contrast: 1.0,
  saturation: 1.0,
  reflections: 1.0,
  detail: 1.0,
  light: 0.58,
  pupilScale: 1.0,

  speed: 1.0,
  blinkRate: 1.0,
  organicity: 0.78,
  smoothness: 1.0,

  showFilaments: true,
  showSpores: true,
  showMembrane: true,
  microTremor: true,
  microRestless: true,

  zoom: 1.0,
  density: 1.0,
  seed: 2026,

  loveDilation: {
    maxSize: 0.82,
    intensity: 1.0,
  },
  heartPupil: {
    enabled: true,
    size: 0.56,
    color: '#ff2a7a',
    intensity: 1.0,
    glowIntensity: 1.2,
    pulseSpeed: 1.35,
    pulseAmount: 0.12,
  },
  rageSlit: {
    humanEnabled: true,
    intensity: 1.0,
  },
};

export const BUILTIN_PRESETS: EyePreset[] = [
  {
    id: 'fem-cerulean',
    label: 'Лазурная ария',
    en: 'v3 Signature',
    builtin: true,
    patch: { anatomy: 'feminine', iris: 'cerulean-aria', skin: 'porcelain', emotion: 'neutral', lashColor: 'obsidian', renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'fem-strongly-love',
    label: 'Сакура · Влюблённость',
    en: 'Heart Pupil',
    builtin: true,
    patch: { anatomy: 'feminine', iris: 'wisteria-dusk', skin: 'ivory-rose', emotion: 'strongly-in-love', intensity: 1.0, renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'fem-porcelain-opal',
    label: 'Фарфор · Опал',
    en: 'Porcelain White',
    builtin: true,
    patch: { anatomy: 'feminine', iris: 'opal-silver', skin: 'porcelain-white', emotion: 'neutral', lashColor: 'indigo', renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'fem-obsidian-ruby',
    label: 'Ночной рубин',
    en: 'Stylized Black',
    builtin: true,
    patch: { anatomy: 'feminine', iris: 'crimson-nocturne', skin: 'stylized-black', emotion: 'love', intensity: 0.95, lashColor: 'frost', renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'masc-steel-hunter',
    label: 'Северная сталь',
    en: 'v2 Signature',
    builtin: true,
    patch: { anatomy: 'masculine', iris: 'steel', skin: 'porcelain', emotion: 'neutral', lashColor: 'obsidian', renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'masc-rage-slit',
    label: 'Янтарный гнев',
    en: 'Cat Slit Rage',
    builtin: true,
    patch: { anatomy: 'masculine', iris: 'shadow-amber', skin: 'ivory', emotion: 'rage', intensity: 1.0, renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'masc-ebony-jade',
    label: 'Эбен · Нефрит',
    en: 'Near Black',
    builtin: true,
    patch: { anatomy: 'masculine', iris: 'obsidian-jade', skin: 'near-black', emotion: 'focus', intensity: 0.95, renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'masc-love-dilate',
    label: 'Сапфир · Нежность',
    en: 'Deep Dilation',
    builtin: true,
    patch: { anatomy: 'masculine', iris: 'sapphire', skin: 'cool-alabaster', emotion: 'love', intensity: 1.0, renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'ent-abyssal',
    label: 'Абиссаль · Охра',
    en: 'Organism',
    builtin: true,
    patch: { anatomy: 'entity', iris: 'ochre', organism: 'abyssal', emotion: 'neutral', renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'ent-biolum-ascii',
    label: 'Био-ASCII',
    en: 'Terminal Biolum',
    builtin: true,
    patch: { anatomy: 'entity', iris: 'cephalopod', organism: 'opal', emotion: 'focus', renderMode: 'extended', colorMode: 'biolum', cellFill: 'veil' },
  },
  {
    id: 'ent-crimson-rage',
    label: 'Обсидиан · Рубин',
    en: 'Predator Rage',
    builtin: true,
    patch: { anatomy: 'entity', iris: 'crimson', organism: 'obsidian', emotion: 'rage', intensity: 1.0, renderMode: 'pixel', colorMode: 'truecolor' },
  },
  {
    id: 'fem-amber-crt',
    label: 'Янтарный CRT',
    en: 'Dense ASCII',
    builtin: true,
    patch: { anatomy: 'feminine', iris: 'cerulean-aria', skin: 'porcelain', emotion: 'neutral', renderMode: 'dense', colorMode: 'amber', cellFill: 'void' },
  },
];

export function hexToRgb(hex: string, fallback: RGB = [6, 7, 9]): [number, number, number] {
  const clean = hex.replace('#', '').trim();
  if (clean.length === 3) {
    const r = parseInt(clean[0] + clean[0], 16);
    const g = parseInt(clean[1] + clean[1], 16);
    const b = parseInt(clean[2] + clean[2], 16);
    return Number.isNaN(r) ? [fallback[0], fallback[1], fallback[2]] : [r, g, b];
  }
  if (clean.length === 6) {
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    return Number.isNaN(r) ? [fallback[0], fallback[1], fallback[2]] : [r, g, b];
  }
  return [fallback[0], fallback[1], fallback[2]];
}

export function resolveVoidBgRGB(config: Pick<EyeConfig, 'colorMode' | 'backdrop' | 'customBg'>): [number, number, number] {
  if (config.backdrop === 'custom') return hexToRgb(config.customBg, [6, 7, 9]);
  const b = BACKDROPS[config.backdrop];
  if (b && b.rgb) return [b.rgb[0], b.rgb[1], b.rgb[2]];
  const v = COLOR_MODES[config.colorMode].voidBg;
  return [v[0], v[1], v[2]];
}

const INK_ORDER = " .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$·░▒▓█◇◈◆○●♥";

export function compileCustomRamp(raw: string, autoSort: boolean): string[] {
  const stripped = raw.replace(/\s+/g, '');
  const uniq = Array.from(new Set(Array.from(stripped)));
  if (uniq.length === 0) return [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
  const list = [' ', ...uniq];
  if (!autoSort) return list;
  const weight = (ch: string) => {
    const i = INK_ORDER.indexOf(ch);
    return i >= 0 ? i : 40 + (ch.charCodeAt(0) % 25);
  };
  return list.sort((a, b) => weight(a) - weight(b));
}

export const CLI_COMPLETIONS: string[] = [
  'help',
  'status',
  'blink',
  'double-blink',
  'tear',
  'startle',
  'poke',
  'reboot',
  'clear',
  'reset',
  'api',
  'snapshot',
  'export ansi',
  'export ansi256',
  'export text',
  'export json',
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
  'render pixel',
  'render ascii',
  'render dense',
  'render punctuation',
  'render extended',
  'render alphanumeric',
  'render etching',
  'render fullcolor-ascii',
  'render custom',
  'color truecolor',
  'color ansi256',
  'color ansi16',
  'color mono',
  'color amber',
  'color cold-organic',
  'color biolum',
  'color thermal',
  'color sanguine',
  'color mycelium',
  'fill void',
  'fill veil',
  'fill solid',
  'skin porcelain-white',
  'skin porcelain',
  'skin ivory-rose',
  'skin warm-peach',
  'skin olive',
  'skin bronze',
  'skin espresso',
  'skin deep-ebony',
  'skin near-black',
  'skin stylized-black',
  'skin moonlight',
  'pupil auto',
  'pupil round',
  'pupil slit',
  'pupil heart',
  'pupil diamond',
  'pupil w-bar',
  'behavior follow',
  'behavior auto',
  'behavior stare',
  'behavior reading',
  'behavior scan',
  'behavior manual',
  'look left',
  'look right',
  'look up',
  'look down',
  'look center',
  'seed 2026',
  'intensity 1',
  'intensity 0.5',
];
