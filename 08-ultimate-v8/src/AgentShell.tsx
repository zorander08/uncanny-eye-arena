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
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { EyeCanvas } from './components/EyeCanvas';
import {
  ANATOMY_LIST,
  EyeController,
  IRIS_LIST,
  loadSavedConfig,
  ORGANISM_LIST,
  RENDER_MODE_LIST,
  SKIN_LIST,
  type AnatomyId,
  type EmotionId,
  type EyeConfig,
  type EyeTelemetry,
  type RenderModeId,
} from './eye';
import { createSyncBridge, applyPhosphorDefaults, subscribeVoice } from './eye/sync';
import { useVoiceInput } from './eye/voice';
import './agent-shell.css';

type ChatRole = 'user' | 'assistant' | 'system';
type ChatMessage = { id: string; role: ChatRole; text: string };
type AgentSession = { id: string; title: string; updated: number };

const INITIAL_SESSIONS: AgentSession[] = [
  { id: 'current', title: 'Новая сессия', updated: Date.now() },
  { id: 'design', title: 'Дизайн-система и визуал', updated: Date.now() - 1000 * 60 * 42 },
  { id: 'perf', title: '180 FPS и оптимизация', updated: Date.now() - 1000 * 60 * 60 * 5 },
  { id: 'agent', title: 'Управление эмоциями агента', updated: Date.now() - 1000 * 60 * 60 * 26 },
];

const QUICK_PROMPTS = [
  'Покажи спокойствие и посмотри на курсор',
  'Включи анимацию «Внимание» и расскажи, что ты видишь',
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

/** Built-in lightweight responder used when OpenCode CLI / Tauri runtime is absent. */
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
  return `Принял запрос: «${prompt.slice(0, 160)}». Перевожу глаз в режим внимания. Полноценный OpenCode-агент подключится через Tauri-мост run_agent_prompt, когда запущено desktop-приложение.`;
}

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
  const [sessions, setSessions] = useState<AgentSession[]>(INITIAL_SESSIONS);
  const [activeSession, setActiveSession] = useState('current');
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [prompt, setPrompt] = useState('');
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('Готов к работе');
  const [micNote, setMicNote] = useState('');
  const chatRef = useRef<HTMLDivElement>(null);
  const promptRef = useRef<HTMLTextAreaElement>(null);
  const ctrlRef = useRef<EyeController | null>(null);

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

    const saved = loadSavedConfig();
    EyeController.create(saved ?? undefined)
      .then((ctrl) => {
        if (!alive) {
          ctrl.dispose();
          return;
        }
        if (!saved) {
          ctrl.applyPreset('masc-steel');
          ctrl.setConfig({
            renderMode: 'ascii',
            colorMode: 'amber',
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

    // Local cursor follow in the agent workspace.
    const onMove = (e: PointerEvent) => {
      const ctrl = ctrlRef.current;
      if (!ctrl) return;
      const nx = (e.clientX / Math.max(1, window.innerWidth)) * 2 - 1;
      const ny = (e.clientY / Math.max(1, window.innerHeight)) * 2 - 1;
      ctrl.setTarget(nx, ny, { duration: 0.35 });
    };
    window.addEventListener('pointermove', onMove, { passive: true });

    return () => {
      alive = false;
      window.removeEventListener('pointermove', onMove);
      unsubVoice?.();
      detachSync?.();
      unsub?.();
      ctrlRef.current?.dispose();
      ctrlRef.current = null;
    };
  }, []);

  useEffect(() => {
    const el = chatRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [messages, busy]);

  const activeTitle = useMemo(
    () => sessions.find((s) => s.id === activeSession)?.title ?? 'Новая сессия',
    [sessions, activeSession],
  );

  const newSession = useCallback(() => {
    const id = `s-${Date.now().toString(36)}`;
    const s: AgentSession = { id, title: 'Новая сессия', updated: Date.now() };
    setSessions((prev) => [s, ...prev]);
    setActiveSession(id);
    setMessages([]);
    setPrompt('');
    setDocked(false);
    ctrlRef.current?.setEmotion('neutral', { intensity: 0.78 });
    setStatus('Новая сессия');
    promptRef.current?.focus();
  }, []);

  const submit = useCallback(
    async (raw?: string) => {
      const text = (raw ?? prompt).trim();
      if (!text || busy) return;
      const userMsg: ChatMessage = { id: uid(), role: 'user', text };
      setMessages((prev) => [...prev, userMsg]);
      setPrompt('');
      setBusy(true);
      setDocked(true);
      setStatus('Думаю...');
      setSessions((prev) =>
        prev.map((s) =>
          s.id === activeSession
            ? { ...s, title: s.title === 'Новая сессия' ? text.slice(0, 42) : s.title, updated: Date.now() }
            : s,
        ),
      );
      const ctrl = ctrlRef.current;
      ctrl?.setEmotion('focus', { intensity: 0.86 });
      let reply = '';
      try {
        const invoke = (window as any).__TAURI__?.core?.invoke;
        if (typeof invoke === 'function') {
          setStatus('OpenCode агент работает...');
          const result = await invoke('run_agent_prompt', {
            prompt: text,
            sessionId: activeSession,
          });
          if (typeof result === 'string') reply = result;
          else if (result && typeof result.output === 'string') reply = result.output;
        }
      } catch (err) {
        reply = `OpenCode CLI пока недоступен (${err instanceof Error ? err.message : String(err)}).\n\n${ctrl ? localAgentReply(text, ctrl) : ''}`;
      }
      if (!reply) reply = ctrl ? localAgentReply(text, ctrl) : 'Готово.';
      setMessages((prev) => [...prev, { id: uid(), role: 'assistant', text: reply }]);
      setBusy(false);
      setStatus('Готов к работе');
      if (ctrl) {
        const p = text.toLowerCase();
        if (!/(злост|гнев|ярост|rage|восторг|благогов|awe|любов|симпат|love|страх|fear|любопыт|curios|подозр|suspicion|спокой|neutral|фокус|focus|сон|sleep)/.test(p)) {
          ctrl.setEmotion('curiosity', { intensity: 0.72 });
        }
      }
      window.setTimeout(() => promptRef.current?.focus(), 30);
    },
    [activeSession, busy, prompt],
  );

  const applyConfig = useCallback(
    (patch: Partial<EyeConfig>) => {
      const ctrl = ctrlRef.current;
      if (!ctrl) return;
      ctrl.setConfig(patch);
    },
    [],
  );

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
                setActiveSession(s.id);
                if (s.id !== activeSession) {
                  setMessages([]);
                  setDocked(false);
                }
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
            <span>eye-daemon · 127.0.0.1</span>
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

      <main className="agent-main">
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
              <p>ASCII-глаз следит за курсором и реагирует на каждое действие. Отправь первое сообщение — он плавно переместится в правый верхний угол.</p>
            </div>
          ) : (
            messages.map((m) => (
              <article key={m.id} className={`agent-msg is-${m.role}`}>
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

        <div className={`agent-eye-cloud ${docked ? 'is-docked' : ''}`} data-docked={docked ? '1' : '0'}>
          <div className="agent-eye-reticle" aria-hidden="true" />
          <div className="agent-eye-aura" aria-hidden="true" />
          <div className="agent-eye-disc">
            {controller ? (
              <EyeCanvas
                controller={controller}
                onTelemetry={setTelemetry}
                useAtlas
                auto180Hz={!!config?.motion.adaptive}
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
            <textarea
              ref={promptRef}
              value={prompt}
              onChange={(e) => setPrompt(e.target.value)}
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
                <button type="button" className="agent-icon-btn" title="Прикрепить файл" aria-label="Прикрепить файл">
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
                <span className="agent-model">
                  <span className="dot" />
                  local agent
                  <ChevronDown size={13} />
                </span>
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
          </div>
        </footer>

        {settingsOpen && config && (
          <aside className="agent-settings" aria-label="Настройки глаза">
            <div className="agent-settings-head">
              <div>
                <strong>Настройки глаза</strong>
                <small>внешность и рендер</small>
              </div>
              <button type="button" className="agent-icon-btn" onClick={() => setSettingsOpen(false)} aria-label="Закрыть настройки">
                <X size={16} />
              </button>
            </div>
            <div className="agent-settings-body">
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
                <select value={config.organism} onChange={(e) => controller?.setOrganism(e.target.value)}>
                  {ORGANISM_LIST.map((o) => (
                    <option key={o.id} value={o.id}>
                      {o.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="agent-range">
                <span>
                  Свет <b>{Math.round(config.light * 100)}%</b>
                </span>
                <input
                  type="range"
                  min={0}
                  max={1}
                  step={0.01}
                  value={config.light}
                  onChange={(e) => applyConfig({ light: Number(e.target.value) })}
                />
              </label>
              <label className="agent-check">
                <input
                  type="checkbox"
                  checked={!!config.motion.adaptive}
                  onChange={(e) =>
                    applyConfig({ motion: { ...config.motion, adaptive: e.target.checked ? 1 : 0 } })
                  }
                />
                Адаптивный 180 Hz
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
              <div className="agent-meta">
                {findIrisLabel(config.iris)} · {findSkinLabel(config.skin)} · {findOrganismLabel(config.organism)}
                <br />
                Эмоция: {emotionLabel(config.emotion)} · {Math.round(config.intensity * 100)}%
              </div>
            </div>
          </aside>
        )}
      </main>
    </div>
  );
}

export default AgentShell;
