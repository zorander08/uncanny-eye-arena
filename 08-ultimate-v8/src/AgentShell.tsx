import {
  ChevronDown,
  PanelsTopLeft, PanelLeft, Maximize, Minimize, Heart, Orbit, AudioLines, SlidersHorizontal,
  MessageSquare,
  Mic,
  MicOff,
  Paperclip,
  Plus,
  ArrowUp,
  Square,
  Settings,
  Sparkles,
  X,
  Check,
  Copy,
} from 'lucide-react';
import { type CSSProperties, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { EyeCanvas } from './components/EyeCanvas';
import {
  ANATOMY_LIST,
  BACKDROP_LIST,
  BEHAVIOR_MODES,
  BUILTIN_PRESETS,
  CELL_FILLS,
  COLOR_MODE_LIST,
  EMOTION_LIST,
  EyeController,
  IRIS_LIST,
  loadSavedConfig,
  ORGANISM_LIST,
  RENDER_MODE_LIST,
  SKIN_LIST,
  type AnatomyId,
  type BackdropId,
  type BehaviorModeId,
  type CellFillMode,
  type ColorModeId,
  type EmotionId,
  type EyeConfig,
  type EyeTelemetry,
  type PupilShapeMode,
  type RenderModeId,
} from './eye';
import { createSyncBridge, applyPhosphorDefaults, subscribeVoice } from './eye/sync';
import { useVoiceInput } from './eye/voice';
import './agent-shell.css';

type ChatRole = 'user' | 'assistant' | 'system';
type ChatMessage = { id: string; role: ChatRole; text: string };
type AgentSession = { id: string; title: string; updated: number };
type Attachment = { id: string; name: string; size: number; text?: string };
type AgentModel = { id: string; label: string; hint: string };

const AGENT_STORE_KEY = 'uncanny-eye:agent-workspace-v1';
const AGENT_MODEL_KEY = 'uncanny-eye:agent-model-v1';

const AGENT_MODELS: AgentModel[] = [
  { id: 'builtin', label: 'Uncanny Local', hint: 'встроенный Rust-агент, офлайн' },
  { id: 'ollama', label: 'Ollama', hint: 'локальная модель · 127.0.0.1:11434' },
  { id: 'gemini', label: 'Google AI Studio', hint: 'Gemini · ключ GEMINI_API_KEY' },
  { id: 'openai', label: 'ChatGPT', hint: 'OpenAI · ключ OPENAI_API_KEY' },
  { id: 'local-router', label: 'OmniRoute', hint: 'localhost:20128 · auto/best-fast' },
  { id: 'local-free', label: 'OmniRoute Free', hint: 'auto/best-free · бесплатные модели' },
  { id: 'local-coding-free', label: 'OmniRoute Coding Free', hint: 'auto/coding:free · код' },
  { id: 'qwen4-local', label: 'Qwen4 · PolyStrata', hint: 'локальный 127.0.0.1:8080 · 128K' },
];

type AgentWorkspace = {
  sessions: AgentSession[];
  active: string;
  history: Record<string, ChatMessage[]>;
};

function freshSession(): AgentSession {
  return { id: 'current', title: 'Новая сессия', updated: Date.now() };
}

function loadWorkspace(): AgentWorkspace {
  const fallback: AgentWorkspace = { sessions: [freshSession()], active: 'current', history: { current: [] } };
  try {
    if (typeof localStorage === 'undefined') return fallback;
    const raw = localStorage.getItem(AGENT_STORE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as Partial<AgentWorkspace>;
    if (!parsed || !Array.isArray(parsed.sessions) || parsed.sessions.length === 0) return fallback;
    const sessions = parsed.sessions.filter((s): s is AgentSession => !!s && typeof s.id === 'string' && typeof s.title === 'string');
    if (!sessions.length) return fallback;
    const history: Record<string, ChatMessage[]> = {};
    for (const s of sessions) {
      const list = parsed.history?.[s.id];
      history[s.id] = Array.isArray(list)
        ? list.filter((m): m is ChatMessage => !!m && typeof m.text === 'string' && typeof m.id === 'string' && ['assistant','user','system'].includes(m.role))
        : [];
    }
    const active = typeof parsed.active === 'string' && sessions.some((s) => s.id === parsed.active)
      ? parsed.active
      : sessions[0].id;
    return { sessions, active, history };
  } catch {
    return fallback;
  }
}

function loadModel(): string {
  try {
    if (typeof localStorage === 'undefined') return 'local-router';
    const saved = localStorage.getItem(AGENT_MODEL_KEY);
    return AGENT_MODELS.some((m) => m.id === saved) ? (saved as string) : 'local-router';
  } catch {
    return 'local-router';
  }
}

const QUICK_PROMPTS = [
  { icon: Orbit, label: 'Спокойствие', emotion: 'neutral' as const, text: 'Покажи спокойствие и посмотри на курсор' },
  { icon: Sparkles, label: 'Восторг', emotion: 'awe' as const, text: 'Покажи восторг и плавно переведи взгляд вверх' },
  { icon: Heart, label: 'Любовь', emotion: 'strongly-in-love' as const, text: 'Покажи любовь' },
];

function uid() {
  return `m-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

function findIrisLabel(id: string) {
  return IRIS_LIST.find((i) => i.id === id)?.label ?? id;
}
function findSkinLabel(id: string) {
  return SKIN_LIST.find((s) => s.id === id)?.label ?? id;
}
function findOrganismLabel(id: string) {
  return ORGANISM_LIST.find((o) => o.id === id)?.label ?? id;
}

/** Built-in responder used only when running outside the desktop runtime. */
function localAgentReply(prompt: string, ctrl: EyeController): string {
  const p = prompt.toLowerCase();
  const setEmotion = (emotion: EmotionId, intensity = 0.86) => {
    ctrl.setEmotion(emotion, { intensity });
  };
  if (/(злост|гнев|ярост|rage|сердит)/.test(p)) {
    setEmotion('rage', 0.92);
    return 'Показываю гнев: прищур век сужен, зрачок-щель, дыхание и микро-тремор усилены.';
  }
  if (/(восторг|благогов|восхищ|awe|удивл)/.test(p)) {
    setEmotion('awe', 0.94);
    return 'Показываю благоговение: широко раскрытый глаз, мягкий блик и замедленный взгляд вверх.';
  }
  if (/(влюб|сильная любов|сильно люб|любов|strongly)/.test(p)) {
    setEmotion('strongly-in-love', 1);
    return 'Включаю любовь на полной интенсивности: максимальное расширение зрачка и тёплый контур-сердце.';
  }
  if (/(симпат|нежн|love)/.test(p)) {
    setEmotion('love', 1);
    return 'Включаю симпатию на полной интенсивности: расширение зрачка, тёплый оттенок, мягкий взгляд.';
  }
  if (/(страх|бояз|fear|испуг)/.test(p)) {
    setEmotion('fear', 0.9);
    return 'Показываю страх: расширенный зрачок, приподнятые веки и учащённое микро-дыхание.';
  }
  if (/(любопыт|интерес|curios)/.test(p)) {
    setEmotion('curiosity', 0.9);
    return 'Включаю любопытство: зрачок сужается в фокус, взгляд следует за курсором.';
  }
  if (/(подозр|недовер|suspicion)/.test(p)) {
    setEmotion('suspicion', 0.9);
    return 'Показываю подозрение: асимметричный прищур и медленное сканирование.';
  }
  if (/(спокой|нейтрал|neutral|расслаб)/.test(p)) {
    setEmotion('neutral', 0.78);
    return 'Возвращаюсь в спокойное нейтральное состояние.';
  }
  if (/(фокус|сосред|работа|код|coding)/.test(p)) {
    setEmotion('focus', 0.95);
    return 'Сосредоточен: взгляд стабилен, микро-движения минимальны.';
  }
  if (/(сон|спать|sleep|дрем)/.test(p)) {
    setEmotion('sleepy', 0.92);
    return 'Перехожу в сонное состояние: веки тяжелеют, взгляд замедляется.';
  }
  if (/(охот|hunt|цель)/.test(p)) {
    setEmotion('hunt', 0.95);
    return 'Режим охоты: взгляд собран, зрачок сфокусирован.';
  }
  if (/(сброс|reset|сбрось)/.test(p)) {
    setEmotion('neutral', 0.78);
    ctrl.clearGaze();
    return 'Сбрасываю взгляд и возвращаю нейтральную эмоцию.';
  }
  setEmotion('focus', 0.82);
  return `Принял запрос: «${prompt.slice(0, 160)}». Перевожу глаз в режим внимания. Настольное приложение обрабатывает запросы встроенным Rust-агентом.`;
}

const PUPIL_SHAPES: { id: PupilShapeMode; label: string }[] = [
  { id: 'auto', label: 'Авто' },
  { id: 'round', label: 'Круглый' },
  { id: 'ovoid', label: 'Овальный' },
  { id: 'slit', label: 'Щель' },
  { id: 'w-bar', label: 'W-Bar' },
  { id: 'diamond', label: 'Ромб' },
  { id: 'heart', label: 'Сердце' },
  { id: 'expressive', label: 'Выразительный' },
];

const SETTINGS_TABS = [
  { id: 'look', label: 'Вид' },
  { id: 'fx', label: 'Эффекты' },
  { id: 'motion', label: 'Движение' },
] as const;

type SettingsTab = (typeof SETTINGS_TABS)[number]['id'];

function emotionLabel(id: EmotionId) {
  return EMOTION_LIST.find(e => e.id === id)?.label ?? id;
}

function CopyAnswerButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), 1800);
    return () => window.clearTimeout(timer);
  }, [copied]);
  return (
    <button
      type="button"
      className={`agent-copy-btn ${copied ? 'is-copied' : ''}`}
      aria-label={copied ? 'Ответ скопирован' : 'Скопировать ответ'}
      title={copied ? 'Скопировано' : 'Скопировать ответ'}
      onClick={() => {
        const fallback = () => {
          try {
            const ta = document.createElement('textarea');
            ta.value = text;
            ta.setAttribute('readonly', '');
            ta.style.position = 'fixed';
            ta.style.top = '-1000px';
            ta.style.opacity = '0';
            document.body.appendChild(ta);
            ta.select();
            const ok = document.execCommand('copy');
            document.body.removeChild(ta);
            if (ok) setCopied(true);
          } catch {
            /* clipboard unavailable */
          }
        };
        const clipboard = navigator.clipboard;
        if (clipboard?.writeText) {
          void clipboard.writeText(text).then(() => setCopied(true)).catch(fallback);
        } else {
          fallback();
        }
      }}
    >
      {copied ? <Check size={13} /> : <Copy size={13} />}
      <span>{copied ? 'Скопировано' : 'Копировать'}</span>
    </button>
  );
}

function inlineMarkdown(text: string, keyPrefix: string): ReactNode[] {
  const out: ReactNode[] = [];
  const re = /(\*\*[^*]+\*\*|`[^`]+`|\*[^*\s][^*]*\*|\[[^\]]+\]\(https?:\/\/[^\s)]+\))/g;
  let last = 0;
  let index = 0;
  let match: RegExpExecArray | null;
  while ((match = re.exec(text))) {
    if (match.index > last) out.push(text.slice(last, match.index));
    const token = match[0];
    if (token.startsWith('**')) {
      out.push(<strong key={`${keyPrefix}-b${index++}`}>{token.slice(2, -2)}</strong>);
    } else if (token.startsWith('`')) {
      out.push(
        <code key={`${keyPrefix}-c${index++}`} className="agent-inline-code">
          {token.slice(1, -1)}
        </code>,
      );
    } else if (token.startsWith('[')) {
      const sep = token.indexOf('](');
      const label = token.slice(1, sep);
      const href = token.slice(sep + 2, -1);
      out.push(
        <a key={`${keyPrefix}-a${index++}`} href={href} target="_blank" rel="noopener noreferrer">
          {label}
        </a>,
      );
    } else {
      out.push(<em key={`${keyPrefix}-i${index++}`}>{token.slice(1, -1)}</em>);
    }
    last = re.lastIndex;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}

function renderMarkdown(text: string): ReactNode {
  const lines = text.split('\n');
  const out: ReactNode[] = [];
  let i = 0;
  let key = 0;
  while (i < lines.length) {
    const line = lines[i];
    // Fenced code block (```...```)
    const fence = /^\s*```(\S*)\s*$/.exec(line);
    if (fence) {
      const lang = fence[1] || '';
      const code: string[] = [];
      i++;
      while (i < lines.length && !/^\s*```\s*$/.test(lines[i])) {
        code.push(lines[i]);
        i++;
      }
      if (i < lines.length) i++;
      out.push(
        <pre key={`f${key++}`} className="agent-code-block" data-lang={lang || undefined}>
          <code>{code.join('\n')}</code>
        </pre>,
      );
      continue;
    }
    if (!line.trim()) {
      out.push(<p key={`e${key++}`}>{'\u00a0'}</p>);
      i++;
      continue;
    }
    const heading = /^(#{1,3})\s+(.*)$/.exec(line);
    if (heading) {
      const level = heading[1].length;
      const Tag = (level === 1 ? 'h3' : level === 2 ? 'h4' : 'h5') as 'h3' | 'h4' | 'h5';
      out.push(
        <Tag key={`h${key++}`} className={`agent-md-heading agent-md-h${level}`}>
          {inlineMarkdown(heading[2], `h${key}`)}
        </Tag>,
      );
      i++;
      continue;
    }
    if (/^\s*([-*_])\1{2,}\s*$/.test(line)) {
      out.push(<hr key={`r${key++}`} />);
      i++;
      continue;
    }
    const quote = /^\s*>\s?(.*)$/.exec(line);
    if (quote) {
      out.push(
        <blockquote key={`q${key++}`} className="agent-md-quote">
          {inlineMarkdown(quote[1], `q${key}`)}
        </blockquote>,
      );
      i++;
      continue;
    }
    const listLine = /^\s*(?:\d+[.)]|[-*•])\s+/.test(line);
    out.push(
      <p key={`p${key++}`} className={listLine ? 'agent-list-line' : undefined}>
        {inlineMarkdown(line, `l${key}`)}
      </p>,
    );
    i++;
  }
  return out;
}

export function AgentShell() {
  const [controller, setController] = useState<EyeController | null>(null);
  const [config, setConfig] = useState<EyeConfig | null>(null);
  const [telemetry, setTelemetry] = useState<EyeTelemetry | null>(null);
  const onEyeTelemetry = useCallback((t: EyeTelemetry) => {
    setTelemetry((prev) => {
      if (prev && Math.round(prev.fps || 0) === Math.round(t.fps || 0)) return prev;
      return t;
    });
  }, []);
  const [initError, setInitError] = useState<string | null>(null);
  const [workspace] = useState(loadWorkspace);
  const [compact, setCompact] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [mobileMenu, setMobileMenu] = useState(false);
  const native = typeof (window as any).__TAURI__?.core?.invoke === 'function';
  const [settingsOpen, setSettingsOpen] = useState(false);
  useEffect(() => {
    if (!settingsOpen) return;
    const previous = document.activeElement;
    document.querySelector<HTMLButtonElement>('.agent-settings-head button')?.focus();
    return () => { if (previous instanceof HTMLElement && previous.isConnected) previous.focus(); };
  }, [settingsOpen]);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>('look');
  const [sessions, setSessions] = useState<AgentSession[]>(() => workspace.sessions);
  const [activeSession, setActiveSession] = useState<string>(() => workspace.active);
  const [history, setHistory] = useState<Record<string, ChatMessage[]>>(() => workspace.history);
  const [model, setModel] = useState<string>(loadModel);
  const [modelOpen, setModelOpen] = useState(false);
  const [health, setHealth] = useState<{ model: string; state: 'checking' | 'ok' | 'fail'; text: string } | null>(null);
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const [prompt, setPrompt] = useState('');
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState(native ? 'Агент готов' : 'Локальный режим');
  const [micNote, setMicNote] = useState('');
  const [toast, setToast] = useState<{ id: number; text: string } | null>(null);
  const [progressSteps, setProgressSteps] = useState<string[]>([]);
  const [permission, setPermission] = useState<{ id: string; tool: string; detail: string } | null>(null);
  const chatRef = useRef<HTMLDivElement>(null);
  const eyeRef = useRef<HTMLDivElement>(null);
  const promptRef = useRef<HTMLTextAreaElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const ctrlRef = useRef<EyeController | null>(null);
  const cursorRef = useRef<{ x: number; y: number } | null>(null);
  const busyRef = useRef(false);
  const runTokenRef = useRef(0);
  const holdUntilRef = useRef(0);
  const readTimerRef = useRef<number | null>(null);
  const messages = history[activeSession] ?? [];
  const activeRef = useRef(activeSession);
  const readDelay = useRef(0);
  const returnTimer = useRef(0);
  const [pendingSession, setPendingSession] = useState('');
  const restoredRef = useRef<Set<string>>(new Set());
  const pendingRemindersRef = useRef<string[]>([]);
  const selectSession = (id: string) => {
    activeRef.current = id;
    setActiveSession(id);
    setExpanded(false);
    setSettingsOpen(false);
    setMobileMenu(false);
    stopReading();
    holdUntilRef.current = 0;
    setToast(null);
    setProgressSteps([]);
  };

  const aimAtPoint = useCallback((cx: number, cy: number, duration = 0.22, noticeCursor = false) => {
    const ctrl = ctrlRef.current;
    if (!ctrl) return;
    const r = eyeRef.current?.getBoundingClientRect();
    const ex = r ? r.left + r.width / 2 : window.innerWidth * 0.5;
    const ey = r ? r.top + r.height / 2 : window.innerHeight * 0.5;
    const nx = Math.max(-1, Math.min(1, (cx - ex) / Math.max(140, window.innerWidth * 0.34)));
    const ny = Math.max(-1, Math.min(1, (cy - ey) / Math.max(120, window.innerHeight * 0.32)));
    // Feed the behavior cursor target too, otherwise the gaze falls back to
    // straight ahead as soon as the short manual look_at expires.
    if (noticeCursor) ctrl.noticePointer(nx, ny);
    ctrl.setTarget(nx, ny, { duration });
  }, []);

  const stopReading = useCallback(() => {
    clearTimeout(readDelay.current);
    if (readTimerRef.current !== null) {
      window.clearInterval(readTimerRef.current);
      readTimerRef.current = null;
    }
  }, []);

  const lookAtElement = useCallback(
    (el: Element | null, holdMs = 850) => {
      if (!el || busyRef.current || performance.now() < holdUntilRef.current) return;
      const r = el.getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) return;
      holdUntilRef.current = performance.now() + holdMs;
      aimAtPoint(r.left + r.width * 0.55, r.top + r.height * 0.5, 0.24);
    },
    [aimAtPoint],
  );

  const readElement = useCallback(
    (el: HTMLElement | null, durationMs = 2300) => {
      stopReading();
      if (!el) return;
      const range = document.createRange();
      range.selectNodeContents(el);
      const started = performance.now();
      holdUntilRef.current = started + durationMs + 350;
      const tick = () => {
        const now = performance.now();
        const p = Math.min(1, (now - started) / durationMs);
        const bounds = chatRef.current?.getBoundingClientRect();
        const lines = Array.from(range.getClientRects()).filter(r =>
          r.width && bounds && r.top >= bounds.top && r.bottom <= bounds.bottom);
        if (lines.length) {
          const offset = p * lines.length;
          const i = Math.min(lines.length - 1, Math.floor(offset));
          const line = lines[i];
          aimAtPoint(line.left + line.width * (offset - i), line.top + line.height / 2, 0.11);
        }
        if (p >= 1) stopReading();
      };
      tick();
      readTimerRef.current = window.setInterval(tick, 110);
    },
    [aimAtPoint, stopReading],
  );

  const voiceBufRef = useRef('');
  const voiceTimerRef = useRef(0);
  const submitRef = useRef<(raw?: string) => void>(() => {});

  const queueVoiceTranscript = useCallback(
    (text: string, final = true) => {
      const clean = text.trim();
      if (!clean) return;
      voiceBufRef.current = (voiceBufRef.current ? `${voiceBufRef.current} ${clean}` : clean).trim();
      setPrompt(voiceBufRef.current);
      if (!final) return;
      promptRef.current?.focus();
      window.clearTimeout(voiceTimerRef.current);
      voiceTimerRef.current = window.setTimeout(() => {
        const full = voiceBufRef.current.trim();
        voiceBufRef.current = '';
        if (!full || busyRef.current) return;
        setPrompt('');
        submitRef.current(full);
      }, 750);
    },
    [],
  );

  const voice = useVoiceInput({
    onText: (text, final = true) => queueVoiceTranscript(text, final),
    onStatus: (s) => {
      setMicNote(s);
      setStatus(s);
    },
  });

  useEffect(() => {
    let alive = true;
    let detachSync: (() => void) | null = null;
    let unsub: (() => void) | null = null;
    let unsubVoice: (() => void) | null = null;
    let unlistenCursor: (() => void) | null = null;
    let unlistenProgress: (() => void) | null = null;
    let unlistenPermission: (() => void) | null = null;
    let unlistenReminder: (() => void) | null = null;

    const saved = loadSavedConfig();
    EyeController.create(saved ?? undefined)
      .then((ctrl) => {
        if (!alive) {
          ctrl.dispose();
          return;
        }
        if (!saved) {
          ctrl.applyPreset('fem-cerulean');
          ctrl.setConfig({
            renderMode: 'ascii',
            colorMode: 'truecolor',
            pixelMode: 'hd',
            emotion: 'neutral',
            intensity: 0.78,
          });
        }
        if (!saved) applyPhosphorDefaults(ctrl);
        ctrlRef.current = ctrl;
        setController(ctrl);
        setConfig(ctrl.getConfig());
        unsub = ctrl.subscribe((ev) => {
          if (ev.type === 'config') setConfig({ ...ev.config });
        });
        detachSync = createSyncBridge(ctrl);
      })
      .catch((err) => {
        if (alive) setInitError(err instanceof Error ? err.message : String(err));
      });

    unsubVoice = subscribeVoice((text, final = true) => {
      queueVoiceTranscript(text, final);
    });

    // Cursor-follow relative to the eye's actual center: global Win32 cursor
    // events from Tauri (window-local CSS px for this dashboard), plus local
    // pointer fallback for browser previews. Agent control and reading pauses
    // temporarily take priority; afterwards the eye returns to the cursor.
    const followPoint = (x: number, y: number, duration = 0.22) => {
      cursorRef.current = { x, y };
      window.dispatchEvent(new Event('uncanny-eye-activity'));
      if (busyRef.current || performance.now() < holdUntilRef.current) return;
      aimAtPoint(x, y, duration, true);
    };
    const onMove = (e: PointerEvent) => followPoint(e.clientX, e.clientY, 0.25);
    window.addEventListener('pointermove', onMove, { passive: true });

    const tauri = (window as any).__TAURI__;
    if (tauri?.event?.listen) {
      tauri.event
        .listen('cursor-gaze', (event: { payload?: any }) => {
          const d = event?.payload?.dashboard ?? event?.payload;
          if (d && typeof d.x === 'number' && typeof d.y === 'number') followPoint(d.x, d.y, 0.22);
        })
        .then((un: () => void) => {
          if (alive) unlistenCursor = un;
          else un();
        })
        .catch(() => {});
      tauri.event
        .listen('agent-progress', (event: { payload?: { message?: unknown } }) => {
          const message = event?.payload?.message;
          if (typeof message === 'string' && message.trim()) {
            setProgressSteps((prev) => [...prev.slice(-4), message.trim()]);
          }
        })
        .then((un: () => void) => {
          if (alive) unlistenProgress = un;
          else un();
        })
        .catch(() => {});
      tauri.event
        .listen('agent-permission', (event: { payload?: { id?: unknown; tool?: unknown; detail?: unknown } }) => {
          const p = event?.payload;
          if (p && typeof p.id === 'string') {
            setPermission({ id: p.id, tool: String(p.tool ?? 'tool'), detail: String(p.detail ?? '') });
          }
        })
        .then((un: () => void) => {
          if (alive) unlistenPermission = un;
          else un();
        })
        .catch(() => {});
      tauri.event
        .listen('agent-reminder', (event: { payload?: { id?: unknown; prompt?: unknown } }) => {
          const text = typeof event?.payload?.prompt === 'string' ? event.payload.prompt.trim() : '';
          if (!text) return;
          if (busyRef.current) {
            pendingRemindersRef.current.push(text);
            setStatus('Напоминание в очереди');
          } else {
            setToast({ id: Date.now(), text: `Напоминание: ${text}` });
            submitRef.current(text);
          }
        })
        .then((un: () => void) => {
          if (alive) unlistenReminder = un;
          else un();
        })
        .catch(() => {});
    }

    return () => {
      alive = false;
      window.removeEventListener('pointermove', onMove);
      unlistenCursor?.();
      unlistenProgress?.();
      unlistenPermission?.();
      unlistenReminder?.();
      stopReading();
      clearTimeout(returnTimer.current);
      clearTimeout(voiceTimerRef.current);
      voiceBufRef.current = '';
      unsubVoice?.();
      detachSync?.();
      unsub?.();
      ctrlRef.current?.dispose();
      ctrlRef.current = null;
    };
  }, [aimAtPoint]);

  useEffect(() => {
    if (!toast) return;
    const t = window.setTimeout(() => setToast(null), 9000);
    return () => window.clearTimeout(t);
  }, [toast]);

  useEffect(() => {
    const el = chatRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [messages, busy]);

  useEffect(() => {
    try {
      localStorage.setItem(AGENT_STORE_KEY, JSON.stringify({ sessions, active: activeSession, history }));
    } catch {
      setStatus('История только в памяти');
    }
  }, [sessions, activeSession, history]);

  // Local memory recovery: if localStorage lost a chat, restore it from the
  // Rust JSONL session journal (workspace/.uncanny-sessions/<id>.jsonl).
  useEffect(() => {
    const sid = activeSession;
    if (!sid || busyRef.current || (history[sid]?.length ?? 0) > 0 || restoredRef.current.has(sid)) return;
    restoredRef.current.add(sid);
    const invoke = (window as any).__TAURI__?.core?.invoke;
    if (typeof invoke !== 'function') return;
    void invoke('load_agent_session', { sessionId: sid })
      .then((rows: any) => {
        if (!Array.isArray(rows) || rows.length === 0) return;
        setHistory((prev) => {
          if ((prev[sid]?.length ?? 0) > 0) return prev;
          const msgs: ChatMessage[] = [];
          rows.slice(-100).forEach((r: any, i: number) => {
            if (typeof r?.user === 'string' && r.user.trim()) msgs.push({ id: `restored-${sid}-${i}-u`, role: 'user', text: r.user });
            if (typeof r?.assistant === 'string' && r.assistant.trim()) msgs.push({ id: `restored-${sid}-${i}-a`, role: 'assistant', text: r.assistant });
          });
          if (msgs.length === 0) return prev;
          const title = (msgs.find((m) => m.role === 'user')?.text || 'Восстановленная сессия').trim().slice(0, 60);
          setSessions((sp) => sp.map((s) => (s.id === sid && s.title === 'Новая сессия' ? { ...s, title } : s)));
          return { ...prev, [sid]: msgs };
        });
      })
      .catch(() => {});
  }, [activeSession, history]);

  useEffect(() => {
    try {
      localStorage.setItem(AGENT_MODEL_KEY, model);
    } catch {
      /* ignore */
    }
  }, [model]);

  const activeTitle = useMemo(
    () => sessions.find((s) => s.id === activeSession)?.title ?? 'Новая сессия',
    [sessions, activeSession],
  );

  const modelInfo = AGENT_MODELS.find((m) => m.id === model) ?? AGENT_MODELS[0];
  const contextUsage = useMemo(() => {
    const chars = messages.reduce((n, m) => n + m.text.length, 0);
    // Conservative estimate for Russian text in the Qwen tokenizer (~3 chars/token).
    const tokens = Math.round(chars / 3);
    const budget = model.startsWith('qwen4') ? 131072 : 64000;
    const pct = Math.min(100, Math.round((tokens / budget) * 100));
    return { tokens, budget, pct };
  }, [messages, model]);

  const checkProvider = useCallback(async (m: AgentModel) => {
    if (!native) { setHealth(null); return; }
    setHealth({ model: m.id, state: 'checking', text: 'проверка соединения…' });
    try {
      const t = (window as any).__TAURI__;
      const res = await t?.core?.invoke?.('check_agent_provider', { model: m.id });
      if (!res) { setHealth({ model: m.id, state: 'fail', text: 'нет ответа проверки' }); return; }
      if (res.ok) {
        const tail = typeof res.models === 'number' && res.models > 0 ? ` · ${res.models} моделей` : '';
        setHealth({ model: m.id, state: 'ok', text: `${res.route || res.engine || 'доступно'}${tail}` });
      } else {
        setHealth({ model: m.id, state: 'fail', text: String(res.error || 'недоступно') });
      }
    } catch {
      setHealth({ model: m.id, state: 'fail', text: 'ошибка проверки' });
    }
  }, [native]);

  const answerPermission = useCallback(async (allow: boolean) => {
    const current = permission;
    if (!current) return;
    setPermission(null);
    const t = (window as any).__TAURI__;
    try {
      await t?.core?.invoke?.('respond_agent_permission', { id: current.id, allow });
    } catch { /* ignore */ }
  }, [permission]);

  const appendMessage = useCallback((sid: string, msg: ChatMessage) => {
    setHistory((prev) => ({ ...prev, [sid]: [...(prev[sid] ?? []), msg] }));
  }, []);

  const newSession = useCallback(() => {
    const id = `s-${Date.now().toString(36)}`;
    const s: AgentSession = { id, title: 'Новая сессия', updated: Date.now() };
    setSessions((prev) => [
      s,
      ...prev.filter((x) => x.title !== 'Новая сессия' || (history[x.id]?.length ?? 0) > 0),
    ]);
    setHistory((prev) => ({ ...prev, [id]: [] }));
    selectSession(id);
    setPrompt('');
    setAttachments([]);
    stopReading();
    holdUntilRef.current = 0;
    setToast(null);
    setProgressSteps([]);
    const ctrl = ctrlRef.current;
    ctrl?.setEmotion('neutral', { intensity: 0.78 });
    // Fresh session: relaxed open gaze toward the user, not locked down at
    // the auto-focused empty composer.
    ctrl?.setTarget(0, -0.06, { duration: 0.32 });
    setStatus(native ? 'Агент готов' : 'Локальный режим');
    promptRef.current?.focus();
  }, [history, stopReading]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();
      if (mod && key === 'n') {
        e.preventDefault();
        newSession();
      } else if (mod && key === 'k') {
        e.preventDefault();
        promptRef.current?.focus();
      } else if (e.key === 'Escape') {
        setModelOpen(false);
        setSettingsOpen(false);
        setExpanded(false);
        setMobileMenu(false);
        setToast(null);
      }
    };
    const onDown = (e: PointerEvent) => {
      const target = e.target as Element | null;
      if (!target?.closest?.('.agent-model-wrap')) setModelOpen(false);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('pointerdown', onDown);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('pointerdown', onDown);
    };
  }, [newSession]);

  const submit = useCallback(
    async (raw?: string) => {
      const typed = (raw ?? prompt).trim();
      if (!typed || busyRef.current) return;
      const sid = activeSession;
      const attached = attachments;
      const suffix = attached.length ? `\n\n[Вложения: ${attached.map((a) => a.name).join(', ')}]` : '';
      const backendInput = attached.length
        ? `${typed}\n\nПрикреплённые файлы:\n${attached
            .map((a) => `--- ${a.name} ---\n${(a.text ?? '(бинарный или слишком большой файл)').slice(0, 12000)}`)
            .join('\n\n')}`
        : typed;
      const runToken = ++runTokenRef.current;
      appendMessage(sid, { id: uid(), role: 'user', text: `${typed}${suffix}` });
      setPrompt('');
      setAttachments([]);
      busyRef.current = true;
      holdUntilRef.current = performance.now() + 120000;
      stopReading();
      setToast(null);
      setProgressSteps([]);
      setBusy(true);
      setPendingSession(sid);
      clearTimeout(returnTimer.current);
      setStatus(native ? `${modelInfo.label} работает…` : 'Локальный ответ…');
      setSessions((prev) =>
        prev.map((s) =>
          s.id === sid
            ? { ...s, title: s.title === 'Новая сессия' ? typed.slice(0, 42) : s.title, updated: Date.now() }
            : s,
        ),
      );
      const ctrl = ctrlRef.current;
      ctrl?.setEmotion('focus', { intensity: 0.86 });
      let reply = '';
      let appliedEmotion = false;
      let gazeCommand = false;
      try {
        const invoke = (window as any).__TAURI__?.core?.invoke;
        if (typeof invoke === 'function') {
          const result = await invoke('run_agent_prompt', {
            prompt: backendInput,
            sessionId: sid,
            history: (model.startsWith('local-') || model.startsWith('qwen4'))
              ? messages
                  .slice(model.startsWith('qwen4') ? -48 : -24)
                  .map(({ role, text }) => ({ role, text: text.slice(0, model.startsWith('qwen4') ? 16000 : 8000) }))
              : [],
            model,
          });
          if (typeof result === 'string') reply = result;
          else if (result && typeof result.output === 'string') {
            reply = result.output;
            if (activeRef.current === sid) {
              if (ctrl && typeof result.emotion === 'string') {
                ctrl.setEmotion(result.emotion as EmotionId, {
                  intensity: Number(result.intensity ?? 0.86),
                });
                appliedEmotion = true;
              }
              if (result.action === 'open_settings') setSettingsOpen(true);
              if (result.action === 'close_settings') setSettingsOpen(false);
              if (ctrl && typeof result.action === 'string') {
                const act = result.action;
                const gaze: Record<string, [number, number]> = {
                  look_left: [-0.85, 0],
                  look_right: [0.85, 0],
                  look_up: [0, -0.85],
                  look_down: [0, 0.85],
                };
                gazeCommand = !!gaze[act] || act === 'follow_cursor';
                if (gaze[act]) {
                  holdUntilRef.current = performance.now() + 2600;
                  ctrl.setTarget(gaze[act][0], gaze[act][1], { duration: 0.32 });
                } else if (act === 'follow_cursor') {
                  holdUntilRef.current = 0;
                  if (cursorRef.current) aimAtPoint(cursorRef.current.x, cursorRef.current.y, 0.25);
                } else if (act === 'blink') {
                  ctrl.blink({});
                }
              }
            }
          }
        }
      } catch {
        reply = 'Ошибка связи с оболочкой. Повторите запрос.';
        appliedEmotion = true;
      }
      // Cancelled while the backend request was still in flight.
      if (runTokenRef.current !== runToken) return;
      if (!reply) {
        reply = ctrl && activeRef.current === sid ? localAgentReply(typed, ctrl) : 'Нет ответа от агента.';
        appliedEmotion = true;
      }
      const assistantId = uid();
      appendMessage(sid, { id: assistantId, role: 'assistant', text: reply });
      busyRef.current = false;
      setBusy(false);
      setPendingSession('');
      setProgressSteps([]);
      setStatus(native ? 'Агент готов' : 'Локальный режим');
      const queuedReminder = pendingRemindersRef.current.shift();
      if (queuedReminder) {
        setToast({ id: Date.now(), text: `Напоминание: ${queuedReminder}` });
        window.setTimeout(() => submitRef.current(queuedReminder), 500);
      }
      if (activeRef.current !== sid) return;
      setToast({ id: Date.now(), text: reply.replace(/\s+/g, ' ').trim().slice(0, 220) });
      if (!gazeCommand) {
        holdUntilRef.current = performance.now() + 200;
        readDelay.current = window.setTimeout(() => {
          const bubble = chatRef.current?.querySelector<HTMLElement>(`[data-msg-id="${assistantId}"] .agent-bubble`);
          readElement(bubble ?? null, Math.min(6500, 1400 + reply.length * 12));
        }, 60);
      }
      const resumeCursor = () => {
        if (busyRef.current || activeRef.current !== sid) return;
        const left = holdUntilRef.current - performance.now();
        if (left > 0) returnTimer.current = window.setTimeout(resumeCursor, left + 1);
        else if (cursorRef.current) aimAtPoint(cursorRef.current.x, cursorRef.current.y, 0.22, true);
      };
      returnTimer.current = window.setTimeout(resumeCursor, 220);
      if (ctrl && !appliedEmotion) {
        const p = typed.toLowerCase();
        if (!/(злост|гнев|ярост|rage|восторг|благогов|awe|любов|симпат|love|страх|fear|любопыт|curios|подозр|suspicion|спокой|neutral|фокус|focus|сон|sleep)/.test(p)) {
          ctrl.setEmotion('curiosity', { intensity: 0.72 });
        }
      }

    },
    [activeSession, messages, aimAtPoint, appendMessage, attachments, busy, model, modelInfo.label, prompt, readElement, stopReading],
  );
  submitRef.current = submit;

  const stopGeneration = useCallback(() => {
    if (!busyRef.current) return;
    const t = (window as any).__TAURI__;
    try { void Promise.resolve(t?.core?.invoke?.('cancel_agent_prompt')).catch(() => {}); } catch { /* ignore */ }
    runTokenRef.current += 1;
    busyRef.current = false;
    setBusy(false);
    setPendingSession('');
    setProgressSteps([]);
    setPermission(null);
    holdUntilRef.current = 0;
    stopReading();
    setStatus('Остановлено');
    ctrlRef.current?.setEmotion('neutral', { intensity: 0.78 });
  }, [stopReading]);

  const pickFiles = useCallback(async (files: FileList | null) => {
    if (!files || files.length === 0) return;
    const list = Array.from(files).slice(0, 6);
    const picked: Attachment[] = [];
    for (const f of list) {
      let text: string | undefined;
      if (f.size <= 256 * 1024 && /^(text\/|application\/(json|xml|javascript|typescript)|image\/svg)/.test(f.type || 'text/plain')) {
        try {
          text = await f.text();
        } catch {
          text = undefined;
        }
      }
      picked.push({ id: uid(), name: f.name, size: f.size, text });
    }
    setAttachments((prev) => {
      const ids = new Set(prev.map((a) => a.name + a.size));
      const merged = [...prev, ...picked.filter((a) => !ids.has(a.name + a.size))];
      return merged.slice(0, 6);
    });
    promptRef.current?.focus();
  }, []);

  const applyConfig = useCallback(
    (patch: Partial<EyeConfig>) => {
      const ctrl = ctrlRef.current;
      if (!ctrl) return;
      ctrl.setConfig(patch);
    },
    [],
  );

  const renderRanges = (rows: [keyof EyeConfig, string, number, number, number][]) =>
    rows.map(([key, label, min, max, step]) => {
      const raw = config ? Number(config[key] ?? 0) : 0;
      const shown = min === 0 && max <= 1.01 ? `${Math.round(raw * 100)}%` : `${Math.round(raw * 100) / 100}`;
      return (
        <label key={String(key)} className="agent-range">
          <span>
            {label} <b>{shown}</b>
          </span>
          <input
            type="range"
            min={min}
            max={max}
            step={step}
            value={raw}
            onChange={(e) =>
              applyConfig({ [key]: Number(e.target.value) } as unknown as Partial<EyeConfig>)
            }
          />
        </label>
      );
    });

  const resetEyeLook = () =>
    applyConfig({
      renderMode: 'ascii',
      colorMode: 'truecolor',
      cellFill: 'veil',
      backdrop: 'auto',
      brightness: 1,
      contrast: 1,
      saturation: 1,
      reflections: 1.05,
      detail: 1,
      light: 0.6,
      pupilScale: 1,
      zoom: 1,
      density: 1.08,
      showFilaments: true,
      showSpores: true,
      microTremor: true,
      microRestless: true,
      speed: 1,
      blinkRate: 1,
      organicity: 0.74,
      smoothness: 1,
      behavior: 'follow',
      autoReturn: false,
    });

  if (initError) {
    return (
      <div className="agent-shell agent-error" role="alert">
        <strong>UNCANNY EYE</strong>
        <span>{initError}</span>
      </div>
    );
  }

  return (
    <div className={`agent-shell ${compact ? 'compact' : ''} ${mobileMenu ? 'menu-open' : ''} ${expanded ? 'expanded' : ''}`}>
      {mobileMenu && <button className="menu-shade" aria-label="Закрыть меню" onClick={() => setMobileMenu(false)} />}
      <aside className="agent-sidebar" aria-label="Сессии агента">
        <div className="agent-brand">
          <svg width="36" height="32" viewBox="0 0 40 32" fill="none" stroke="currentColor" strokeWidth="2.4" aria-hidden="true">
            <path d="M2 16Q20 -8 38 16Q20 40 2 16Z"/><circle cx="20" cy="16" r="8"/><circle cx="20" cy="16" r="3.5" stroke="none" fill="currentColor"/><path d="M13 3Q20 0 27 3M13 29Q20 32 27 29"/>
          </svg>
          <strong>UNCANNY EYE</strong>
        </div>
        <button className="agent-new" type="button" onClick={newSession}>
          <Plus size={16} />
          Новая сессия
          <kbd>Ctrl N</kbd>
        </button>
        <div className="agent-side-label">Сессии</div>
        <nav className="agent-sessions" aria-label="Список сессий">
          {sessions.map((s) => (
            <button
              key={s.id}
              aria-current={s.id === activeSession ? "page" : undefined}
              type="button"
              className={s.id === activeSession ? 'is-active' : ''}
              onClick={() => {
                if (s.id === activeSession) { setMobileMenu(false); return; }
                selectSession(s.id);
                setPrompt('');
                setAttachments([]);
                setModelOpen(false);
              }}
              title={s.title}
            >
              <MessageSquare size={15} />
              <span>{s.title}</span>
            </button>
          ))}
        </nav>
        <div className="agent-side-bottom">
          <div className="agent-connection">
            <span className="dot" />
            <span>Rust / WASM</span>
          </div>
          <button type="button" className="agent-side-action" onClick={() => {setSettingsOpen(v => !v); setMobileMenu(false);}}>
            <Settings size={18} />
            Настройки глаза
          </button>
          <button
            type="button"
            className="agent-side-action"
            onClick={() => {
              window.location.search = '?mode=studio';
            }}
          >
            <PanelsTopLeft size={18} />
            Открыть Studio
          </button>
        </div>
      </aside>

      <main className={`agent-main ${messages.length > 0 ? 'is-split' : ''}`}>
        <header className="agent-topbar">
          <div className="agent-title">
            <button className="agent-icon-btn" aria-label="Меню сессий" onClick={() => {
              if (window.matchMedia('(max-width: 860px)').matches) setMobileMenu(v => !v);
              else setCompact(v => !v);
            }}><PanelLeft size={19}/></button>
            <span className="agent-session-title">{activeTitle}</span>
          </div>
          <div className="agent-top-actions">
            {messages.length > 0 && (
              <span
                className={`agent-context-meter${contextUsage.pct >= 70 ? ' is-high' : ''}`}
                title={`История сессии ~${contextUsage.tokens} токенов из ${contextUsage.budget} (оценка ~3 символа/токен). Старые реплики автоматически сжимаются в краткую сводку.`}
              >
                контекст ~{contextUsage.pct}% · {Math.round(contextUsage.budget / 1024)}K
              </span>
            )}
            <span role="status" className={`agent-status ${busy ? 'is-busy' : ''}`}>{status}</span>
            <button className="agent-icon-btn" title="Настройки глаза" aria-label="Настройки глаза" aria-expanded={settingsOpen} onClick={() => setSettingsOpen(v => !v)}><SlidersHorizontal size={18}/></button>
            <button className="agent-icon-btn" title="Развернуть глаз" aria-label="Развернуть глаз" aria-pressed={expanded} onClick={() => setExpanded(v => !v)}>{expanded ? <Minimize size={18}/> : <Maximize size={18}/>}</button>
          </div>
        </header>

        <section className="agent-chat" aria-live="polite" ref={chatRef}>
          {messages.length > 0 && (
            messages.map((m) => (
              <article key={m.id} data-msg-id={m.id} className={`agent-msg is-${m.role}`}>
                <div className="agent-avatar">{m.role === 'user' ? 'you' : 'eye'}</div>
                <div className="agent-bubble">
                  {renderMarkdown(m.text)}
                </div>
                {m.role === 'assistant' && <CopyAnswerButton text={m.text} />}
              </article>
            ))
          )}
          {busy && activeSession === pendingSession && (
            <div className="agent-thinking" role="status">
              <span />
              <span />
              <span />
              <em>агент обрабатывает запрос…</em>
            </div>
          )}
        </section>

        <div
          ref={eyeRef}
          className="agent-eye-cloud"
          style={{ '--eye-zoom': String(Math.min(2, Math.max(0.6, config?.zoom ?? 1))) } as CSSProperties}
        >
          <div className="agent-eye-disc">
            {controller ? (
              <EyeCanvas
                controller={controller}
                onTelemetry={onEyeTelemetry}
                useAtlas
                auto180Hz={!!config?.motion.adaptive}
                transparent
                fit
                className="agent-eye-canvas"
                ariaStatus="Глаз агента UNCANNY EYE"
              />
            ) : null}
          </div>
          <div className="agent-eye-fps">
            <AudioLines size={17}/><strong>{emotionLabel(config?.emotion ?? 'neutral')}</strong>
            <span>{config?.renderMode ?? 'ascii'}</span>
            <span>{Math.round(telemetry?.fps || 0)} FPS</span>
          </div>
          {(voice.interim || micNote) && (
            <span className="agent-voice-note" aria-live="polite">
              {voice.interim || micNote}
            </span>
          )}
        </div>

        {toast && (
          <div className="agent-eye-toast" aria-label="Краткий ответ">
            <span className="agent-eye-toast-mark" aria-hidden="true">eye</span>
            <span className="agent-eye-toast-text">{toast.text}</span>
            <button
              type="button"
              aria-label="Скрыть уведомление"
              onClick={() => setToast(null)}
            >
              <X size={12} />
            </button>
          </div>
        )}

        {busy && activeSession === pendingSession && progressSteps.length > 0 && (
          <div className="agent-progress" role="status" aria-live="polite" aria-label="Шаги агента">
            {progressSteps.slice(-3).map((step, i, arr) => (
              <div key={`${i}-${step}`} className={`agent-progress-step${i === arr.length - 1 ? ' is-current' : ''}`}>
                <span className="agent-progress-dot" aria-hidden="true" />
                <span>{step}</span>
              </div>
            ))}
          </div>
        )}

        <footer className="agent-composer-wrap">
          {messages.length === 0 && (
            <div className="agent-suggestions" aria-label="Быстрые запросы">
              {QUICK_PROMPTS.map(({icon:Icon,text,label,emotion}) => (
                <button
                  key={label}
                  type="button"
                  title={text}
                  className={config?.emotion === emotion ? 'is-active' : ''}
                  aria-pressed={config?.emotion === emotion}
                  onClick={() => void submit(text)}
                >
                  <Icon size={16}/>{label}
                </button>
              ))}
            </div>
          )}
          <form
            className="agent-composer"
            onSubmit={(e) => {
              e.preventDefault();
              void submit();
            }}
          >
            <span className="agent-prompt-mark" aria-hidden="true">›</span>
            {attachments.length > 0 && (
              <div className="agent-attachments" aria-label="Прикреплённые файлы">
                {attachments.map((a) => (
                  <span key={a.id} className="agent-attachment">
                    <Paperclip size={12} />
                    <span>{a.name}</span>
                    <small>{a.size < 1024 ? `${a.size} Б` : `${Math.round(a.size / 1024)} КБ`}</small>
                    <button
                      type="button"
                      aria-label={`Убрать ${a.name}`}
                      onClick={() => setAttachments((prev) => prev.filter((x) => x.id !== a.id))}
                    >
                      <X size={12} />
                    </button>
                  </span>
                ))}
              </div>
            )}
            <input
              ref={fileRef}
              type="file"
              multiple
              hidden
              onChange={(e) => {
                void pickFiles(e.target.files);
                e.target.value = '';
              }}
            />
            <textarea
              ref={promptRef}
              value={prompt}
              onChange={(e) => {
                setPrompt(e.target.value);
                lookAtElement(promptRef.current, 900);
              }}
              onFocus={() => {
                // Only look down at the composer while there is text to read;
                // an empty auto-focused prompt must not roll the big eye down.
                if (prompt.trim()) lookAtElement(promptRef.current, 650);
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) {
                  e.preventDefault();
                  void submit();
                }
              }}
              placeholder="Напишите сообщение…"
              rows={2}
              aria-label="Сообщение агенту"
            />
            <div className="agent-composer-bar">
              <div className="agent-composer-left">
                <button
                  type="button"
                  className="agent-icon-btn"
                  title="Прикрепить файл"
                  aria-label="Прикрепить файл"
                  onClick={() => fileRef.current?.click()}
                >
                  <Paperclip size={17} />
                </button>
                <button
                  type="button"
                  className={`agent-icon-btn ${voice.state === 'listening' ? 'is-live' : ''}`}
                  title="Голосовой ввод"
                  aria-label="Голосовой ввод"
                  onClick={() => {
                    void voice.start();
                  }}
                >
                  {voice.state === 'listening' ? <MicOff size={17} /> : <Mic size={17} />}
                </button>
                <div className="agent-model-wrap">
                  <button
                    type="button"
                    className="agent-model"
                    title={native ? modelInfo.hint : 'В браузере отвечает встроенный агент. Для внешних моделей запустите Tauri.'}
                    aria-haspopup="listbox"
                    aria-expanded={modelOpen}
                    onClick={() => setModelOpen((v) => { const next = !v; if (next) void checkProvider(modelInfo); return next; })}
                  >
                    <AudioLines size={16}/>
                    {modelInfo.label}
                    <ChevronDown size={13} />
                  </button>
                  {modelOpen && (
                    <div className="agent-model-menu" role="listbox" aria-label="Модель агента">
                      {AGENT_MODELS.map((m) => (
                        <button
                          key={m.id}
                          type="button"
                          role="option"
                          aria-selected={m.id === model}
                          className={m.id === model ? 'is-active' : ''}
                          onClick={() => {
                            setModel(m.id);
                            setModelOpen(false);
                            void checkProvider(m);
                            setStatus(native ? `Модель: ${m.label}` : 'Локальный режим');
                            if (!native && m.id !== 'builtin') setToast({id: Date.now(), text: 'Внешние модели доступны в Tauri. В браузере отвечает встроенный агент.'});
                          }}
                        >
                          <strong>{m.label}</strong>
                          <small>{m.hint}</small>
                        </button>
                      ))}
                      {health?.model === model && (
                        <div className={`agent-model-health is-${health.state}`} role="status" aria-live="polite">
                          <span className="agent-model-health-dot" />
                          {health.text}
                        </div>
                      )}
                    </div>
                  )}
                </div>
              </div>
              {busy ? (
                <button
                  type="button"
                  className="agent-send is-stop"
                  onClick={stopGeneration}
                  aria-label="Остановить"
                  title="Остановить ответ"
                >
                  <Square size={15} fill="currentColor" />
                </button>
              ) : (
                <button type="submit" className="agent-send" disabled={!prompt.trim()} aria-label="Отправить">
                  <ArrowUp size={21} />
                </button>
              )}
            </div>
          </form>
          <div className="agent-keyhints" aria-hidden="true">
            <span><kbd>Enter</kbd> отправить</span>
            <span><kbd>Shift+Enter</kbd> новая строка</span>
            <span><kbd>Ctrl+N</kbd> сессия</span>
            <span><kbd>Ctrl+K</kbd> фокус</span>
            <span><kbd>Esc</kbd> закрыть</span>
          </div>
        </footer>

        {settingsOpen && config && (
          <aside className="agent-settings" aria-label="Настройки глаза">
            <div className="agent-settings-head">
              <div>
                <strong>Настройки глаза</strong>
                <small>{config.anatomy} · {config.renderMode} · {config.colorMode}</small>
              </div>
              <button
                type="button"
                className="agent-icon-btn"
                onClick={() => setSettingsOpen(false)}
                aria-label="Закрыть настройки"
              >
                <X size={16} />
              </button>
            </div>

            <div className="agent-settings-tabs" role="tablist" aria-label="Разделы настроек">
              {SETTINGS_TABS.map((tab) => (
                <button
                  key={tab.id}
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === tab.id}
                  className={`agent-settings-tab ${settingsTab === tab.id ? 'is-active' : ''}`}
                  onClick={() => setSettingsTab(tab.id)}
                >
                  {tab.label}
                </button>
              ))}
            </div>

            <div className="agent-settings-body">
              {settingsTab === 'look' && (
                <>
                  <section className="agent-settings-section">
                    <h2>Профиль</h2>
                    <label>
                      Анатомия
                      <select
                        value={config.anatomy}
                        onChange={(e) => controller?.setAnatomy(e.target.value as AnatomyId)}
                      >
                        {ANATOMY_LIST.map((a) => (
                          <option key={a.id} value={a.id}>
                            {a.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Пресет
                      <select
                        value=""
                        onChange={(e) => {
                          if (e.target.value) controller?.applyPreset(e.target.value);
                        }}
                      >
                        <option value="">— применить пресет —</option>
                        {BUILTIN_PRESETS.map((p) => (
                          <option key={p.id} value={p.id}>
                            {p.name}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Эмоция
                      <select
                        value={config.emotion}
                        onChange={(e) =>
                          controller?.setEmotion(e.target.value as EmotionId, {
                            intensity: config.intensity,
                          })
                        }
                      >
                        {EMOTION_LIST.map((em) => (
                          <option key={em.id} value={em.id}>
                            {em.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    {renderRanges([['intensity', 'Интенсивность', 0, 1, 0.01]])}
                  </section>

                  <section className="agent-settings-section">
                    <h2>Цвет и облик</h2>
                    <label>
                      Цветовая схема
                      <select
                        value={config.colorMode}
                        onChange={(e) => controller?.setColorMode(e.target.value as ColorModeId)}
                      >
                        {COLOR_MODE_LIST.map((c) => (
                          <option key={c.id} value={c.id}>
                            {c.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Радужка
                      <select value={config.iris} onChange={(e) => controller?.setIris(e.target.value)}>
                        {IRIS_LIST.map((i) => (
                          <option key={i.id} value={i.id}>
                            {i.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Кожа
                      <select value={config.skin} onChange={(e) => controller?.setSkin(e.target.value)}>
                        {SKIN_LIST.map((s) => (
                          <option key={s.id} value={s.id}>
                            {s.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Организм
                      <select
                        value={config.organism}
                        onChange={(e) => controller?.setOrganism(e.target.value)}
                      >
                        {ORGANISM_LIST.map((o) => (
                          <option key={o.id} value={o.id}>
                            {o.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Форма зрачка
                      <select
                        value={config.anatomyParams[config.anatomy]?.pupilShape ?? 'auto'}
                        onChange={(e) =>
                          controller?.setAnatomyParams(
                            { pupilShape: e.target.value as PupilShapeMode },
                            config.anatomy,
                          )
                        }
                      >
                        {PUPIL_SHAPES.map((p) => (
                          <option key={p.id} value={p.id}>
                            {p.label}
                          </option>
                        ))}
                      </select>
                    </label>
                  </section>

                  <section className="agent-settings-section">
                    <h2>Рендер</h2>
                    <label>
                      Режим рендера
                      <select
                        value={config.renderMode}
                        onChange={(e) => controller?.setRenderMode(e.target.value as RenderModeId)}
                      >
                        {RENDER_MODE_LIST.map((r) => (
                          <option key={r.id} value={r.id}>
                            {r.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Заливка ячеек
                      <select
                        value={config.cellFill}
                        onChange={(e) => controller?.setCellFill(e.target.value as CellFillMode)}
                      >
                        {CELL_FILLS.map((f) => (
                          <option key={f.id} value={f.id}>
                            {f.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label>
                      Фон
                      <select
                        value={config.backdrop}
                        onChange={(e) => controller?.setBackdrop(e.target.value as BackdropId)}
                      >
                        {BACKDROP_LIST.map((b) => (
                          <option key={b.id} value={b.id}>
                            {b.label}
                          </option>
                        ))}
                      </select>
                    </label>
                  </section>
                </>
              )}

              {settingsTab === 'fx' && (
                <>
                  <section className="agent-settings-section">
                    <h2>Цветокоррекция</h2>
                    {renderRanges([
                      ['light', 'Свет', 0, 1, 0.01],
                      ['brightness', 'Яркость', 0.4, 1.8, 0.02],
                      ['contrast', 'Контраст', 0.4, 1.8, 0.02],
                      ['saturation', 'Насыщенность', 0, 2, 0.02],
                    ])}
                  </section>
                  <section className="agent-settings-section">
                    <h2>Фактура</h2>
                    {renderRanges([
                      ['reflections', 'Отражения', 0, 2, 0.02],
                      ['detail', 'Детализация', 0.3, 2, 0.02],
                      ['pupilScale', 'Размер зрачка', 0.5, 1.8, 0.02],
                    ])}
                  </section>
                  <section className="agent-settings-section">
                    <h2>Композиция</h2>
                    {renderRanges([
                      ['zoom', 'Масштаб', 0.6, 1.6, 0.02],
                      ['density', 'Плотность ASCII', 0.6, 1.6, 0.02],
                    ])}
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.showFilaments}
                        onChange={(e) => applyConfig({ showFilaments: e.target.checked })}
                      />
                      Филаменты
                    </label>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.showSpores}
                        onChange={(e) => applyConfig({ showSpores: e.target.checked })}
                      />
                      Споры
                    </label>
                  </section>
                </>
              )}

              {settingsTab === 'motion' && (
                <>
                  <section className="agent-settings-section">
                    <h2>Поведение</h2>
                    <label>
                      Режим взгляда
                      <select
                        value={config.behavior}
                        onChange={(e) => controller?.setBehavior(e.target.value as BehaviorModeId)}
                      >
                        {BEHAVIOR_MODES.map((b) => (
                          <option key={b.id} value={b.id}>
                            {b.label}
                          </option>
                        ))}
                      </select>
                    </label>
                    {renderRanges([
                      ['speed', 'Скорость', 0.2, 2, 0.02],
                      ['blinkRate', 'Частота моргания', 0.2, 2.5, 0.02],
                      ['organicity', 'Органичность', 0, 1.2, 0.02],
                      ['smoothness', 'Плавность', 0.2, 2, 0.02],
                    ])}
                  </section>
                  <section className="agent-settings-section">
                    <h2>Динамика</h2>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={!!config.motion.adaptive}
                        onChange={(e) =>
                          applyConfig({
                            motion: { ...config.motion, adaptive: e.target.checked ? 1 : 0 },
                          })
                        }
                      />
                      Адаптив 180 Hz
                    </label>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.microTremor}
                        onChange={(e) => applyConfig({ microTremor: e.target.checked })}
                      />
                      Микро-тремор
                    </label>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.microRestless}
                        onChange={(e) => applyConfig({ microRestless: e.target.checked })}
                      />
                      Микро-непоседливость
                    </label>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.autoReturn}
                        onChange={(e) => applyConfig({ autoReturn: e.target.checked })}
                      />
                      Автовозврат к нейтрали
                    </label>
                    <label className="agent-check">
                      <input
                        type="checkbox"
                        checked={config.autonomous}
                        onChange={(e) => applyConfig({ autonomous: e.target.checked })}
                      />
                      Автономное поведение
                    </label>
                  </section>
                </>
              )}
            </div>

            <div className="agent-settings-foot">
              <button type="button" className="agent-reset" onClick={resetEyeLook}>
                СБРОС ВИДА
              </button>
              <span>
                {findOrganismLabel(config.organism)} · {findSkinLabel(config.skin)} · {findIrisLabel(config.iris)} · {emotionLabel(config.emotion)}
              </span>
            </div>
          </aside>
        )}

      </main>

      {permission && (
        <div className="agent-permission-shade">
          <div className="agent-permission" role="dialog" aria-modal="true" aria-label="Подтверждение действия">
            <span className="agent-permission-kicker">Требуется подтверждение</span>
            <strong>{permission.tool}</strong>
            <code className="agent-permission-detail">{permission.detail || 'действие в рабочей папке'}</code>
            <div className="agent-permission-actions">
              <button type="button" className="agent-permission-deny" onClick={() => void answerPermission(false)}>Отклонить</button>
              <button type="button" className="agent-permission-allow" onClick={() => void answerPermission(true)}>Разрешить</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default AgentShell;
