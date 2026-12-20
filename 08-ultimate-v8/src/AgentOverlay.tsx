import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';
import { Mic, MicOff, Settings } from 'lucide-react';
import { EyeCanvas } from './components/EyeCanvas';
import {
  EyeController,
  loadSavedConfig,
  sanitizeMotion,
  type AnatomyId,
  type BehaviorModeId,
  type EmotionId,
  type EyeConfig,
  type RenderModeId,
} from './eye';
import { createSyncBridge, applyPhosphorDefaults } from './eye/sync';
import { useVoiceInput } from './eye/voice';

/**
 * AgentOverlay — transparent always-on-top eye surface.
 *
 * Load with `?overlay=1` inside a transparent Tauri/WebView window. It connects
 * to the local Rust `eye-daemon` (SSE /events) and applies agent commands to
 * the same Rust/WASM engine as the Studio. The overlay is intentionally tiny:
 * no dashboard, no manual emotion buttons — everything behavioural is driven by
 * the agent; the human only picks the eye look/render.
 */
export function AgentOverlay() {
  const [controller, setController] = useState<EyeController | null>(null);
  const [connected, setConnected] = useState(false);
  const [status, setStatus] = useState('ожидание агента');
  const [fps, setFps] = useState<{ hz: number; ms: number }>({ hz: 0, ms: 0 });
  const [error, setError] = useState<string | null>(null);
  const ctrlRef = useRef<EyeController | null>(null);
  const cfgRef = useRef<EyeConfig | null>(null);
  const lastFpsAtRef = useRef(0);
  const agentHoldRef = useRef(0);
  const dragRef = useRef<{ x: number; y: number } | null>(null);
  const voice = useVoiceInput({ onStatus: (s) => setStatus(s) });

  const openStudio = () => {
    const t = (window as any).__TAURI__;
    if (t?.core?.invoke) {
      void t.core.invoke('open_studio').catch(() => {});
    } else {
      window.open('?mode=agent', '_blank');
    }
  };

  // Drag the overlay widget after a tiny threshold; plain clicks still reach
  // EyeCanvas (poke/gaze) and buttons keep working.
  const beginDrag = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (e.button !== 0 || (e.target as Element | null)?.closest?.('button')) return;
    dragRef.current = { x: e.clientX, y: e.clientY };
  };

  useEffect(() => {
    const onMove = (e: PointerEvent) => {
      const d = dragRef.current;
      if (!d) return;
      if (Math.hypot(e.clientX - d.x, e.clientY - d.y) < 5) return;
      dragRef.current = null;
      const t = (window as any).__TAURI__;
      try {
        const win = t?.window?.getCurrentWindow?.();
        if (win?.startDragging) void win.startDragging();
        else if (t?.core?.invoke) void t.core.invoke('plugin:window|start_dragging', { label: 'overlay' });
      } catch {
        // browser preview: dragging is a no-op
      }
    };
    const onUp = () => {
      dragRef.current = null;
    };
    window.addEventListener('pointermove', onMove, true);
    window.addEventListener('pointerup', onUp, true);
    window.addEventListener('pointercancel', onUp, true);
    return () => {
      window.removeEventListener('pointermove', onMove, true);
      window.removeEventListener('pointerup', onUp, true);
      window.removeEventListener('pointercancel', onUp, true);
    };
  }, []);

  // Follow the global system cursor (Tauri emits 'cursor-gaze' from Rust).
  useEffect(() => {
    const ctrl = controller;
    if (!ctrl) return;
    let alive = true;
    let unlisten: (() => void) | null = null;
    const t = (window as any).__TAURI__;
    let pending: [number, number] | undefined;
    let timer = 0;
    let listening = false;
    const follow = () => {
      timer = 0;
      if (!alive || !pending) return;
      const remaining = agentHoldRef.current - performance.now();
      if (remaining > 0) {
        timer = window.setTimeout(follow, remaining + 1);
        return;
      }
      ctrl.noticePointer(pending[0], pending[1]);
      ctrl.setTarget(...pending, { duration: 0.18 });
      pending = undefined;
    };
    if (t?.event?.listen) {
      t.event
        .listen('cursor-gaze', (ev: any) => {
          const p = ev?.payload;
          if (typeof p?.nx === 'number' && typeof p?.ny === 'number') {
            window.dispatchEvent(new Event('uncanny-eye-activity'));
            pending = [p.nx, p.ny];
            if (!timer) follow();
          }
        })
        .then((fn: any) => {
          if (alive) { unlisten = fn; listening = true; }
          else fn?.();
        })
        .catch(() => {});
    }
    const onMove = (e: PointerEvent) => {
      if (listening) return;
      const nx = (e.clientX / Math.max(1, window.innerWidth)) * 2 - 1;
      const ny = (e.clientY / Math.max(1, window.innerHeight)) * 2 - 1;
      pending = [nx, ny];
      if (!timer) follow();
    };
    window.addEventListener('pointermove', onMove, { passive: true });
    return () => {
      alive = false;
      clearTimeout(timer);
      unlisten?.();
      window.removeEventListener('pointermove', onMove);
    };
  }, [controller]);

  // Transparency: Studio CSS paints a dark canvas by default.
  useEffect(() => {
    const html = document.documentElement;
    const body = document.body;
    const prevHtml = html.style.background;
    const prevBody = body.style.background;
    const prevMargin = body.style.margin;
    const prevOverflow = body.style.overflow;
    html.style.background = 'transparent';
    body.style.background = 'transparent';
    body.style.margin = '0';
    body.style.overflow = 'hidden';
    return () => {
      html.style.background = prevHtml;
      body.style.background = prevBody;
      body.style.margin = prevMargin;
      body.style.overflow = prevOverflow;
    };
  }, []);

  useEffect(() => {
    let alive = true;
    let unsub: (() => void) | null = null;
    let detachSync: (() => void) | null = null;
    let source: EventSource | null = null;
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
            intensity: 0.65,
          });
        }
        if (!saved) applyPhosphorDefaults(ctrl);
        ctrlRef.current = ctrl;
        cfgRef.current = ctrl.getConfig();
        setController(ctrl);
        unsub = ctrl.subscribe((ev) => {
          if (ev.type === 'config') cfgRef.current = ev.config;
        });
        detachSync = createSyncBridge(ctrl);

        const params = new URLSearchParams(location.search);
        const port = params.get('port') || '47822';
        const base = params.get('daemon') || `http://127.0.0.1:${port}`;

        const applyLook = (state: any) => {
          if (!state) return;
          const cur = ctrl.getConfig();
          if (state.emotion) {
            const em = String(state.emotion) as EmotionId;
            const intensity = typeof state.intensity === 'number' ? state.intensity : cur.intensity;
            if ((em as string) in (awaitEmotions())) ctrl.setEmotion(em, { intensity });
          }
          if (state.anatomy && state.anatomy !== cur.anatomy) {
            ctrl.setAnatomy(String(state.anatomy) as AnatomyId, { applyLook: false });
          }
          if (state.iris && state.iris !== cur.iris) ctrl.setIris(String(state.iris));
          if (state.skin && state.skin !== cur.skin) ctrl.setSkin(String(state.skin));
          if (state.organism && state.organism !== cur.organism) ctrl.setOrganism(String(state.organism));
          if (state.behavior && state.behavior !== cur.behavior) {
            ctrl.setBehavior(String(state.behavior) as BehaviorModeId);
          }
          if (state.render && state.render !== cur.renderMode) {
            const rm = String(state.render) as RenderModeId;
            if (['ascii', 'dense', 'punctuation', 'extended', 'alphanumeric', 'etching', 'custom', 'fullcolor-ascii', 'pixel'].includes(rm)) {
              ctrl.setRenderMode(rm);
            }
          }
          if (state.motion && typeof state.motion === 'object') {
            ctrl.setConfig({ motion: sanitizeMotion({ ...ctrl.getConfig().motion, ...state.motion }) });
          }
        };

        const applyEvent = (ev: any) => {
          window.dispatchEvent(new Event('uncanny-eye-activity'));
          if (!ev || typeof ev !== 'object') return;
          if (ev.state) applyLook(ev.state);
          switch (ev.event) {
            case 'state':
              applyLook(ev);
              setStatus(String(ev.state || 'idle'));
              break;
            case 'state_changed':
              setStatus(String(ev.state?.state || 'idle'));
              break;
            case 'emotion_changed':
              if (ev.emotion) ctrl.setEmotion(String(ev.emotion) as EmotionId, { intensity: Number(ev.intensity ?? 0.7) });
              break;
            case 'intensity_changed':
              if (typeof ev.intensity === 'number') ctrl.setIntensity(ev.intensity);
              break;
            case 'pulse':
              if (ev.emotion) ctrl.pulseEmotion(String(ev.emotion) as EmotionId, Number(ev.intensity ?? 0.85), Math.max(0.1, Number(ev.duration_ms ?? 900) / 1000));
              break;
            case 'gaze_changed':
              if (ev.gaze) {
                const speed = Math.max(0.2, Number(ev.gaze.speed ?? 1));
                agentHoldRef.current = performance.now() + Math.max(1200, (1.4 / speed) * 1000 + 500);
                if (ev.gaze.space === 'normalized') ctrl.setTarget(Number(ev.gaze.x ?? 0), Number(ev.gaze.y ?? 0), { duration: 1.4 / speed });
                else ctrl.lookAt(Number(ev.gaze.x ?? 0) * 0.68, Number(ev.gaze.y ?? 0) * 0.44, { duration: 1.4 / speed });
              }
              break;
            case 'blink':
              ctrl.blink({ double: Number(ev.count ?? 1) > 1, slow: 1 / Math.max(0.4, Number(ev.speed ?? 1)) });
              break;
            case 'tear':
              ctrl.triggerTear();
              break;
            case 'startle':
              ctrl.startle(Number(ev.intensity ?? 0.9));
              break;
            case 'poke':
              ctrl.poke();
              break;
            case 'preset_changed':
              if (ev.preset) ctrl.applyPreset(String(ev.preset));
              break;
            case 'appearance_changed':
              applyLook(ev.state);
              break;
            case 'motion_changed':
              if (ev.motion && typeof ev.motion === 'object') {
                ctrl.setConfig({ motion: sanitizeMotion({ ...ctrl.getConfig().motion, ...ev.motion }) });
              }
              break;
            case 'interrupted':
              setStatus('прервано');
              break;
            case 'sequence_started':
              setStatus(`сценарий: ${ev.sequence_id}`);
              break;
            case 'sequence_finished':
              setStatus('idle');
              break;
            default:
              break;
          }
        };

        try {
          source = new EventSource(`${base}/events`);
          source.onopen = () => {
            setConnected(true);
            setStatus('агент подключён');
          };
          source.onerror = () => {
            setConnected(false);
            setStatus('ожидание eye-daemon');
          };
          source.addEventListener('state', (e: MessageEvent) => {
            try {
              const st = JSON.parse(e.data);
              applyLook(st);
              setStatus(String(st.state || 'idle'));
            } catch {
              /* ignore malformed */
            }
          });
          source.onmessage = (e: MessageEvent) => {
            try {
              applyEvent(JSON.parse(e.data));
            } catch {
              /* ignore malformed */
            }
          };
          void fetch(`${base}/state`)
            .then((r) => (r.ok ? r.json() : null))
            .then((st) => {
              if (st) applyLook(st);
            })
            .catch(() => {});
        } catch (err) {
          setError(err instanceof Error ? err.message : String(err));
        }
      })
      .catch((err) => setError(err instanceof Error ? err.message : String(err)));
    return () => {
      alive = false;
      source?.close();
      unsub?.();
      detachSync?.();
      ctrlRef.current?.dispose();
      ctrlRef.current = null;
    };
  }, []);

  if (error) {
    return (
      <div style={{ position: 'fixed', inset: 0, display: 'grid', placeItems: 'center', color: '#fca5a5', fontFamily: 'system-ui', fontSize: 12 }}>
        UNCANNY EYE: {error}
      </div>
    );
  }
  if (!controller) {
    return <div style={{ position: 'fixed', inset: 0, background: 'transparent' }} />;
  }

  return (
    <div
      aria-label="UNCANNY EYE overlay"
      style={{
        position: 'fixed',
        inset: 0,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        background: 'transparent',
        overflow: 'hidden',
        userSelect: 'none',
      }}
    >
      <div
        data-tauri-drag-region
        onPointerDown={beginDrag}
        style={{
          position: 'relative',
          width: '100%',
          height: '100%',
        }}
      >
        {/* Soft dark cloud hugging the eye so it stays readable on bright windows. */}
        <div
          aria-hidden="true"
          style={{
            position: 'absolute',
            inset: '-2%',
            borderRadius: '50%',
            background:
              'radial-gradient(circle at 50% 50%, rgba(3,5,9,0.92) 0%, rgba(3,5,9,0.80) 34%, rgba(3,5,9,0.52) 55%, rgba(3,5,9,0.20) 74%, rgba(3,5,9,0) 90%)',
            pointerEvents: 'none',
          }}
        />
        <div
          style={{
            position: 'relative',
            width: '100%',
            height: '100%',
            pointerEvents: 'auto',
            cursor: 'grab',
            filter:
              'brightness(1.45) drop-shadow(1px 0 0 #000) drop-shadow(-1px 0 0 #000) drop-shadow(0 1px 0 #000) drop-shadow(0 -1px 0 #000) drop-shadow(0 0 2px #000) drop-shadow(0 0 5px rgba(0,0,0,0.85))',
          }}
        >
        <EyeCanvas
          controller={controller}
          onTelemetry={(t) => {
            const now = performance.now();
            if (now - lastFpsAtRef.current < 1000) return;
            lastFpsAtRef.current = now;
            setFps({ hz: Math.round(t.fps || 0), ms: Math.round((t.p95Ms || t.frameMs || 0) * 10) / 10 });
          }}
          overlay
          useAtlas
          auto180Hz
          transparent
          fit
          className="h-full w-full"
          ariaStatus={`UNCANNY EYE overlay: ${status}`}
        />
        </div>
      </div>
      <div
        style={{
          position: 'absolute',
          right: 12,
          bottom: 40,
          display: 'flex',
          flexDirection: 'column',
          gap: 4,
        }}
      >
        <button
          type="button"
          title="Настройки глаза"
          aria-label="Настройки глаза"
          onClick={openStudio}
          style={{
            width: 30,
            height: 30,
            borderRadius: 7,
            display: 'grid',
            placeItems: 'center',
            color: '#c8d5eb',
            background: 'rgba(16, 19, 26, 0.92)',
            border: '1px solid #303644',
            cursor: 'pointer',
          }}
        >
          <Settings size={15} />
        </button>
        <button
          type="button"
          title={voice.state === 'listening' ? 'Выключить микрофон' : 'Голосовой ввод'}
          aria-label={voice.state === 'listening' ? 'Выключить микрофон' : 'Голосовой ввод'}
          aria-pressed={voice.state === 'listening'}
          onClick={() => {
            void voice.start();
          }}
          style={{
            width: 30,
            height: 30,
            borderRadius: 7,
            display: 'grid',
            placeItems: 'center',
            color: voice.state === 'listening' ? '#10130d' : '#c8d5eb',
            background: voice.state === 'listening' ? '#69ccab' : 'rgba(16, 19, 26, 0.92)',
            border: voice.state === 'listening' ? '1px solid #69ccab' : '1px solid #303644',
            cursor: 'pointer',
          }}
        >
          {voice.state === 'listening' ? <MicOff size={17} /> : <Mic size={17} />}
        </button>
      </div>
      <div
        aria-live="polite"
        style={{
          position: 'absolute',
          bottom: 8,
          whiteSpace: 'nowrap',
          maxWidth: '95%',
          overflow: 'hidden',
          left: '50%',
          transform: 'translateX(-50%)',
          display: 'flex',
          gap: 7,
          alignItems: 'center',
          padding: '3px 8px',
          borderRadius: 7,
          background: 'rgba(16, 19, 26, 0.88)',
          border: '1px solid #242935',
          color: '#d6dfef',
          fontFamily: '"IBM Plex Mono", ui-monospace, Consolas, monospace',
          fontSize: 10,
          letterSpacing: '0.03em',
          pointerEvents: 'none',
          opacity: connected ? 0.94 : 0.85,
        }}
      >
        <span style={{ width: 5, height: 5, borderRadius: 1, background: connected ? '#69ccab' : '#8ab1ff' }} />
        <span>{status}</span>
        {voice.interim && <span style={{ maxWidth: 120, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{voice.interim}</span>}
        {fps.hz > 0 && (
          <span style={{ fontVariantNumeric: 'tabular-nums', color: fps.hz >= 175 ? '#69ccab' : fps.hz >= 115 ? '#c8d5eb' : '#8ab1ff' }}>
            {fps.hz} Hz{fps.ms > 0 ? ` · ${fps.ms} ms` : ''}
          </span>
        )}
      </div>
    </div>
  );
}

// Canonical list used only for defensive validation before calling WASM.
function awaitEmotions(): Record<string, true> {
  return {
    neutral: true, shock: true, love: true, 'strongly-in-love': true, rage: true, fear: true,
    focus: true, disgust: true, sadness: true, sleepy: true, hunt: true, dream: true,
    curiosity: true, suspicion: true, awe: true,
  };
}

export default AgentOverlay;
