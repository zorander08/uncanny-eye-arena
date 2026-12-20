import {
  ChevronDown,
  Code2,
  Eye,
  MessageSquare,
  Mic,
  MicOff,
  Paperclip,
  Plus,
  Send,
  Settings,
  Sparkles,
  X,
} from 'lucide-react';
import { type CSSProperties, useCallback, useEffect, useMemo, useRef, useState } from 'react';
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
  { id: 'local-router', label: 'OmniRoute · local', hint: '127.0.0.1:20128 · auto/best-fast' },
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
    const sessions = parsed.sessions.filter((s): s is AgentSession => !!s && typeof s.id === 'string');
    if (!sessions.length) return fallback;
    const history: Record<string, ChatMessage[]> = {};
    for (const s of sessions) {
      const list = parsed.history?.[s.id];
      history[s.id] = Array.isArray(list)
        ? list.filter((m): m is ChatMessage => !!m && typeof m.text === 'string' && typeof m.role === 'string')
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
  'Покажи спокойствие и посмотри на курсор',
  'Покажи благоговение и расскажи, что ты видишь',
  'Покажи восторг и плавно переведи взгляд вверх',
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
  if (/(любов|симпат|love|нежн)/.test(p)) {
    setEmotion('love', 1);
    return 'Включаю любовь на полной интенсивности: расширение зрачка, тёплый оттенок, сердечный контур.';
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

const EMOTION_LABEL: Partial<Record<EmotionId, string>> = {
  neutral: 'Спокойствие',
  focus: 'Фокус',
  love: 'Любовь',
  'strongly-in-love': 'Сильная любовь',
  rage: 'Гнев',
  fear: 'Страх',
  curiosity: 'Любопытство',
  suspicion: 'Подозрение',
  awe: 'Благоговение',
};

function emotionLabel(id: EmotionId) {
  return EMOTION_LABEL[id] ?? id;
}

export function AgentShell() {
  const [controller, setController] = useState<EyeController | null>(null);
  const [config, setConfig] = useState<EyeConfig | null>(null);
  const [telemetry, setTelemetry] = useState<EyeTelemetry | null>(null);
  const [initError, setInitError] = useState<string | null>(null);
  const [docked, setDocked] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>('look');
  const [sessions, setSessions] = useState<AgentSession[]>(() => loadWorkspace().sessions);
  const [activeSession, setActiveSession] = useState<string>(() => loadWorkspace().active);
  const [history, setHistory] = useState<Record<string, ChatMessage[]>>(() => loadWorkspace().history);
  const [model, setModel] = useState<string>(loadModel);
  const [modelOpen, setModelOpen] = useState(false);
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const [prompt, setPrompt] = useState('');
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('Встроенный агент готов');
  const [micNote, setMicNote] = useState('');
  const [toast, setToast] = useState<{ id: number; text: string } | null>(null);
  const chatRef = useRef<HTMLDivElement>(null);
  const eyeRef = useRef<HTMLDivElement>(null);
  const promptRef = useRef<HTMLTextAreaElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const ctrlRef = useRef<EyeController | null>(null);
  const cursorRef = useRef<{ x: number; y: number } | null>(null);
  const busyRef = useRef(false);
  const holdUntilRef = useRef(0);
  const readTimerRef = useRef<number | null>(null);
  const messages = history[activeSession] ?? [];

  const aimAtPoint = useCallback((cx: number, cy: number, duration = 0.22) => {
    const ctrl = ctrlRef.current;
    if (!ctrl) return;
    const r = eyeRef.current?.getBoundingClientRect();
    const ex = r ? r.left + r.width / 2 : window.innerWidth * 0.5;
    const ey = r ? r.top + r.height / 2 : window.innerHeight * 0.5;
    const nx = Math.max(-1, Math.min(1, (cx - ex) / Math.max(160, window.innerWidth * 0.42)));
    const ny = Math.max(-1, Math.min(1, (cy - ey) / Math.max(140, window.innerHeight * 0.42)));
    ctrl.setTarget(nx, ny, { duration });
  }, []);

  const stopReading = useCallback(() => {
    if (readTimerRef.current !== null) {
      window.clearInterval(readTimerRef.current);
      readTimerRef.current = null;
    }
  }, []);

  const lookAtElement = useCallback(
    (el: Element | null, holdMs = 850) => {
      if (!el || busyRef.current) return;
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
      const started = performance.now();
      holdUntilRef.current = started + durationMs + 350;
      const tick = () => {
        const now = performance.now();
        const p = Math.min(1, (now - started) / durationMs);
        const r = el.getBoundingClientRect();
        if (r.width > 0 && r.height > 0) {
          // Text-crawler style: sweep left→right down the answer text.
          const lines = Math.max(2, Math.min(14, Math.round(r.height / 26)));
          const local = p * lines;
          const line = Math.min(lines - 1, Math.floor(local));
          const frac = local - line;
          aimAtPoint(
            r.left + 18 + Math.max(0, r.width - 36) * frac,
            r.top + ((line + 0.5) / lines) * r.height,
            0.11,
          );
        }
        if (p >= 1) stopReading();
      };
      tick();
      readTimerRef.current = window.setInterval(tick, 110);
    },
    [aimAtPoint, stopReading],
  );

  const voice = useVoiceInput({
    onText: (text) => {
      setPrompt((prev) => (prev.trim() ? `${prev.trim()} ${text}` : text));
      promptRef.current?.focus();
    },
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
        applyPhosphorDefaults(ctrl);
        ctrl.skipBoot();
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

    unsubVoice = subscribeVoice((text) => {
      setPrompt((prev) => (prev.trim() ? `${prev.trim()} ${text}` : text));
      promptRef.current?.focus();
    });

    // Cursor-follow relative to the eye's actual center: global Win32 cursor
    // events from Tauri (window-local CSS px for this dashboard), plus local
    // pointer fallback for browser previews. Agent control and reading pauses
    // temporarily take priority; afterwards the eye returns to the cursor.
    const followPoint = (x: number, y: number, duration = 0.22) => {
      cursorRef.current = { x, y };
      if (busyRef.current || performance.now() < holdUntilRef.current) return;
      aimAtPoint(x, y, duration);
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
    }

    return () => {
      alive = false;
      window.removeEventListener('pointermove', onMove);
      unlistenCursor?.();
      if (readTimerRef.current !== null) window.clearInterval(readTimerRef.current);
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
      /* storage disabled: keep in memory */
    }
  }, [sessions, activeSession, history]);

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

  const appendMessage = useCallback((sid: string, msg: ChatMessage) => {
    setHistory((prev) => ({ ...prev, [sid]: [...(prev[sid] ?? []), msg] }));
  }, []);

  const newSession = useCallback(() => {
    const id = `s-${Date.now().toString(36)}`;
    const s: AgentSession = { id, title: 'Новая сессия', updated: Date.now() };
    setSessions((prev) => [s, ...prev]);
    setHistory((prev) => ({ ...prev, [id]: [] }));
    setActiveSession(id);
    setPrompt('');
    setAttachments([]);
    setDocked(false);
    stopReading();
    holdUntilRef.current = 0;
    setToast(null);
    ctrlRef.current?.setEmotion('neutral', { intensity: 0.78 });
    setStatus('Новая сессия');
    promptRef.current?.focus();
  }, [stopReading]);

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
      if (!typed || busy) return;
      const sid = activeSession;
      const attached = attachments;
      const suffix = attached.length ? `\n\n[Вложения: ${attached.map((a) => a.name).join(', ')}]` : '';
      const backendInput = attached.length
        ? `${typed}\n\nПрикреплённые файлы:\n${attached
            .map((a) => `--- ${a.name} ---\n${(a.text ?? '(бинарный или слишком большой файл)').slice(0, 12000)}`)
            .join('\n\n')}`
        : typed;
      appendMessage(sid, { id: uid(), role: 'user', text: `${typed}${suffix}` });
      setPrompt('');
      setAttachments([]);
      busyRef.current = true;
      holdUntilRef.current = performance.now() + 120000;
      stopReading();
      setToast(null);
      setBusy(true);
      setDocked(true);
      setStatus(`${modelInfo.label} работает...`);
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
      try {
        const invoke = (window as any).__TAURI__?.core?.invoke;
        if (typeof invoke === 'function') {
          const result = await invoke('run_agent_prompt', {
            prompt: backendInput,
            sessionId: sid,
            model,
          });
          if (typeof result === 'string') reply = result;
          else if (result && typeof result.output === 'string') {
            reply = result.output;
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
      } catch (err) {
        const note = err instanceof Error ? err.message : String(err);
        reply = ctrl ? localAgentReply(typed, ctrl) : `Не удалось получить ответ: ${note}`;
        appliedEmotion = true;
      }
      if (!reply) {
        reply = ctrl ? localAgentReply(typed, ctrl) : 'Готово.';
        appliedEmotion = true;
      }
      const assistantId = uid();
      appendMessage(sid, { id: assistantId, role: 'assistant', text: reply });
      busyRef.current = false;
      setBusy(false);
      setStatus('Готов к работе');
      setToast({ id: Date.now(), text: reply.replace(/\s+/g, ' ').trim().slice(0, 220) });
      holdUntilRef.current = performance.now() + 2700;
      window.setTimeout(() => {
        const bubble = document.querySelector(
          `[data-msg-id="${assistantId}"] .agent-bubble`,
        ) as HTMLElement | null;
        readElement(bubble, 2300);
      }, 60);
      if (ctrl && !appliedEmotion) {
        const p = typed.toLowerCase();
        if (!/(злост|гнев|ярост|rage|восторг|благогов|awe|любов|симпат|love|страх|fear|любопыт|curios|подозр|suspicion|спокой|neutral|фокус|focus|сон|sleep)/.test(p)) {
          ctrl.setEmotion('curiosity', { intensity: 0.72 });
        }
      }
      window.setTimeout(() => promptRef.current?.focus(), 30);
    },
    [activeSession, aimAtPoint, appendMessage, attachments, busy, model, modelInfo.label, prompt, readElement, stopReading],
  );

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
    <div className="agent-shell">
      <aside className="agent-sidebar" aria-label="Сессии агента">
        <div className="agent-brand">
          <span className="agent-brand-mark" aria-hidden="true">
            <Eye size={18} />
          </span>
          <div>
            <strong>UNCANNY EYE</strong>
            <small>local agent / standalone</small>
          </div>
        </div>
        <button className="agent-new" type="button" onClick={newSession}>
          <Plus size={16} />
          Новая сессия
          <kbd>Ctrl N</kbd>
        </button>
        <div className="agent-side-label">Sessions</div>
        <nav className="agent-sessions" aria-label="Список сессий">
          {sessions.map((s) => (
            <button
              key={s.id}
              type="button"
              className={s.id === activeSession ? 'is-active' : ''}
              onClick={() => {
                if (s.id === activeSession) return;
                setActiveSession(s.id);
                setPrompt('');
                setAttachments([]);
                setModelOpen(false);
                setDocked((history[s.id]?.length ?? 0) > 0);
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
            <span>uncanny-core · rust</span>
          </div>
          <button type="button" className="agent-side-action" onClick={() => setSettingsOpen((v) => !v)}>
            <Settings size={15} />
            Настройки глаза
          </button>
          <button
            type="button"
            className="agent-side-action"
            onClick={() => {
              window.location.search = '?mode=studio';
            }}
          >
            <Code2 size={15} />
            Открыть Studio
          </button>
        </div>
      </aside>

      <main className={`agent-main ${messages.length > 0 ? 'is-split' : ''}`}>
        <header className="agent-topbar">
          <div className="agent-title">
            <span className="agent-path">~/uncanny-eye</span>
            <span className="agent-path-sep" aria-hidden="true">/</span>
            <span className="agent-session-title">{activeTitle}</span>
            <span className="agent-badge">
              <Sparkles size={12} /> uncanny-agent
            </span>
          </div>
          <div className="agent-top-actions">
            <span className={`agent-status ${busy ? 'is-busy' : ''}`}>{status}</span>
          </div>
        </header>

        <section className="agent-chat" aria-live="polite" ref={chatRef}>
          {messages.length === 0 ? (
            <div className="agent-empty">
              <span className="agent-kicker">UNCANNY EYE / TERMINAL AGENT</span>
              <h1>Терминальный агент с живым глазом</h1>
              <p>ASCII-глаз следит за курсором и реагирует на каждое действие. Отправь первое сообщение — диалог останется слева, а глаз займёт правую сторону и будет читать ответы.</p>
            </div>
          ) : (
            messages.map((m) => (
              <article key={m.id} data-msg-id={m.id} className={`agent-msg is-${m.role}`}>
                <div className="agent-avatar">{m.role === 'user' ? 'you' : 'eye'}</div>
                <div className="agent-bubble">
                  {m.text.split('\n').map((line, i) => (
                    <p key={i}>{line || '\u00a0'}</p>
                  ))}
                </div>
              </article>
            ))
          )}
          {busy && (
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
          className={`agent-eye-cloud ${docked ? 'is-docked' : ''}`}
          data-docked={docked ? '1' : '0'}
          style={{ '--eye-zoom': String(Math.min(2, Math.max(0.6, config?.zoom ?? 1))) } as CSSProperties}
        >
          <div className="agent-eye-disc">
            {controller ? (
              <EyeCanvas
                controller={controller}
                onTelemetry={setTelemetry}
                useAtlas
                auto180Hz={!!config?.motion.adaptive}
                transparent
                fit
                className="agent-eye-canvas"
                ariaStatus="Глаз агента UNCANNY EYE"
              />
            ) : null}
          </div>
          <div className="agent-eye-actions">
            <button
              type="button"
              className={`agent-round-btn ${voice.state === 'listening' ? 'is-live' : ''}`}
              title={voice.state === 'listening' ? 'Выключить микрофон' : 'Голосовой ввод'}
              aria-label={voice.state === 'listening' ? 'Выключить микрофон' : 'Голосовой ввод'}
              aria-pressed={voice.state === 'listening'}
              onClick={() => {
                void voice.start();
              }}
            >
              {voice.state === 'listening' ? <MicOff size={16} /> : <Mic size={16} />}
            </button>
            <button
              type="button"
              className="agent-round-btn"
              title="Настройки глаза"
              aria-label="Настройки глаза"
              aria-expanded={settingsOpen}
              onClick={() => setSettingsOpen((v) => !v)}
            >
              <Settings size={16} />
            </button>
          </div>
          {telemetry && (
            <span className="agent-eye-fps">
              {config?.renderMode ?? 'ascii'} · {Math.round(telemetry.fps || 0)} Hz
            </span>
          )}
          {(voice.interim || micNote) && (
            <span className="agent-voice-note" aria-live="polite">
              {voice.interim || micNote}
            </span>
          )}
        </div>

        {toast && (
          <div className="agent-eye-toast" role="status" aria-live="polite">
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

        <footer className="agent-composer-wrap">
          {messages.length === 0 && (
            <div className="agent-suggestions" aria-label="Быстрые запросы">
              {QUICK_PROMPTS.map((q) => (
                <button key={q} type="button" onClick={() => void submit(q)}>
                  {q}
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
              onFocus={() => lookAtElement(promptRef.current, 650)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey) {
                  e.preventDefault();
                  void submit();
                }
              }}
              placeholder="Напиши агенту или скажи голосом…"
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
                    title={modelInfo.hint}
                    aria-haspopup="listbox"
                    aria-expanded={modelOpen}
                    onClick={() => setModelOpen((v) => !v)}
                  >
                    <span className="dot" />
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
                            setStatus(`Модель: ${m.label}`);
                          }}
                        >
                          <strong>{m.label}</strong>
                          <small>{m.hint}</small>
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              </div>
              <button type="submit" className="agent-send" disabled={!prompt.trim() || busy} aria-label="Отправить">
                <Send size={16} />
              </button>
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
                <strong>SETTINGS / EYE</strong>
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
    </div>
  );
}

export default AgentShell;
