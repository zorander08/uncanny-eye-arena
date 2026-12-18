import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiModal } from './components/ApiModal';
import { ConsoleDrawer } from './components/ConsoleDrawer';
import { EyeCanvas, type EyeCanvasHandle } from './components/EyeCanvas';
import { GazePad } from './components/GazePad';
import { HelpModal } from './components/HelpModal';
import {
  IconCode,
  IconCrosshair,
  IconExpand,
  IconEye,
  IconHelp,
  IconPause,
  IconPlay,
  IconSliders,
  IconTerminal,
} from './components/Icons';
import { Inspector } from './components/Inspector';
import {
  ANATOMY_LIST,
  EMOTION_LIST,
  EyeController,
  loadSavedConfig,
  type ExportKind,
  type EyeConfig,
  type EyeTelemetry,
  type InspectorTab,
  type LogEntry,
} from './eye';

function downloadBlob(content: BlobPart, filename: string, mime: string) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function App() {
  const [controller, setController] = useState<EyeController | null>(null);
  const [initError, setInitError] = useState<string | null>(null);
  const [config, setConfig] = useState<EyeConfig | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [telemetry, setTelemetry] = useState<EyeTelemetry>({
    fps: 60,
    renderFps: 120,
    p95Ms: 0,
    frameMs: 0,
    cols: 0,
    rows: 0,
    yaw: 0,
    pitch: 0,
    lid: 0,
    pupil: 0.4,
    time: 0,
    blinkCount: 0,
    saccadeCount: 0,
    tearCount: 0,
    slitWeight: 0,
    heartWeight: 0,
    loveWeight: 0,
    activity: 'инициализация',
  });

  const [tab, setTab] = useState<InspectorTab>('anatomy');
  const [inspectorOpen, setInspectorOpen] = useState(() =>
    typeof window !== 'undefined' ? window.innerWidth >= 1024 : true,
  );
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [gazePadOpen, setGazePadOpen] = useState(false);
  const [apiOpen, setApiOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [zen, setZen] = useState(false);
  const [paused, setPaused] = useState(false);
  const [useAtlas, setUseAtlas] = useState(true);
  const [auto180Hz, setAuto180Hz] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const canvasRef = useRef<EyeCanvasHandle>(null);
  const toastTimerRef = useRef<number | null>(null);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2200);
  }, []);

  useEffect(() => {
    let alive = true;
    let instance: EyeController | null = null;
    let detachBridge: (() => void) | null = null;
    let unsub: (() => void) | null = null;

    const saved = loadSavedConfig();
    const prefersReduced =
      typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    const initial =
      !saved && prefersReduced
        ? undefined
        : saved ?? undefined;

    EyeController.create(initial)
      .then((ctrl) => {
        if (!alive) {
          ctrl.dispose();
          return;
        }
        if (!saved && prefersReduced) {
          ctrl.setConfig({ speed: 0.45, organicity: 0.25, blinkRate: 0.5 });
        }
        instance = ctrl;
        setController(ctrl);
        setConfig(ctrl.getConfig());
        setLogs(ctrl.getLogs());
        unsub = ctrl.subscribe((ev) => {
          if (ev.type === 'config') setConfig({ ...ev.config });
          else setLogs(ev.logs);
        });
        detachBridge = ctrl.attachAgentBridge();
        if (ctrl.apiClient.enabled) {
          void ctrl.syncFromServer();
        }
      })
      .catch((err) => {
        if (alive) setInitError(err instanceof Error ? err.message : String(err));
      });

    return () => {
      alive = false;
      unsub?.();
      detachBridge?.();
      instance?.dispose();
    };
  }, []);

  const handleExport = useCallback(
    (kind: ExportKind) => {
      if (!controller) return;
      const cfg = controller.getConfig();
      const stamp = `${cfg.anatomy}-${cfg.emotion}-${cfg.seed}`;
      if (kind === 'png') {
        const cv = canvasRef.current?.canvas;
        if (!cv) return;
        cv.toBlob((blob) => {
          if (!blob) return;
          downloadBlob(blob, `uncanny-eye-${stamp}.png`, 'image/png');
          notify('PNG сохранён');
        }, 'image/png');
      } else if (kind === 'ansi') {
        downloadBlob(controller.exportANSI('truecolor'), `uncanny-eye-${stamp}.ans`, 'text/plain;charset=utf-8');
        notify('ANSI TrueColor сохранён');
      } else if (kind === 'ansi256') {
        downloadBlob(controller.exportANSI('ansi256'), `uncanny-eye-${stamp}-256.ans`, 'text/plain;charset=utf-8');
        notify('ANSI-256 сохранён');
      } else if (kind === 'text') {
        downloadBlob(controller.exportText(), `uncanny-eye-${stamp}.txt`, 'text/plain;charset=utf-8');
        notify('UTF-8 текст сохранён');
      } else if (kind === 'json') {
        downloadBlob(JSON.stringify(cfg, null, 2), `uncanny-eye-${stamp}.json`, 'application/json;charset=utf-8');
        notify('JSON конфиг сохранён');
      } else if (kind === 'copy') {
        const txt = cfg.renderMode === 'pixel' ? JSON.stringify(cfg, null, 2) : controller.exportText();
        void navigator.clipboard?.writeText(txt).then(() => {
          notify(cfg.renderMode === 'pixel' ? 'JSON скопирован' : 'ASCII скопирован');
        });
      }
    },
    [controller, notify],
  );

  const handleConsoleAction = useCallback(
    (action: string) => {
      if (action === 'snapshot') handleExport('png');
      else if (action === 'ansi') handleExport('ansi');
      else if (action === 'text') handleExport('text');
      else if (action === 'api') setApiOpen(true);
    },
    [handleExport],
  );

  useEffect(() => {
    if (!controller) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing =
        target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
      if (typing || apiOpen || helpOpen) return;

      if (e.key === 'Escape' && zen) {
        setZen(false);
        return;
      }
      if (e.code === 'Space') {
        e.preventDefault();
        controller.blink({ double: e.shiftKey });
      } else if (e.code === 'KeyP') {
        controller.togglePixelMode();
      } else if (e.code === 'KeyZ') {
        setZen((z) => !z);
      } else if (e.code === 'KeyI') {
        setInspectorOpen((v) => !v);
      } else if (e.code === 'KeyG') {
        setGazePadOpen((v) => !v);
      } else if (e.code === 'Backquote') {
        e.preventDefault();
        setConsoleOpen((v) => !v);
      } else if (e.code === 'Digit1') {
        controller.setAnatomy('entity');
      } else if (e.code === 'Digit2') {
        controller.setAnatomy('masculine');
      } else if (e.code === 'Digit3') {
        controller.setAnatomy('feminine');
      } else if (e.code === 'KeyT') {
        controller.triggerTear();
      } else if (e.code === 'KeyS') {
        controller.startle(0.95);
      } else if (e.code === 'KeyR') {
        controller.reboot();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [controller, apiOpen, helpOpen, zen]);

  if (initError) {
    return (
      <div className="flex h-full w-full items-center justify-center bg-[#06070a] p-6 text-neutral-200">
        <div className="max-w-md rounded-2xl border border-rose-500/30 bg-rose-950/20 p-5 text-sm">
          <div className="font-semibold text-rose-300">Ошибка запуска Rust/WASM ядра</div>
          <p className="mt-2 font-mono text-xs text-rose-200/80">{initError}</p>
        </div>
      </div>
    );
  }

  if (!controller || !config) {
    return (
      <div className="flex h-full w-full flex-col items-center justify-center gap-3 bg-[#06070a] text-neutral-400">
        <div className="h-5 w-5 animate-spin rounded-full border-2 border-neutral-700 border-t-neutral-200" />
        <div className="font-mono text-[11px] tracking-wider uppercase">Инициализация Rust/WASM v4.2…</div>
      </div>
    );
  }

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[#06070a] text-neutral-100">
      {!zen && (
        <header className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-white/[0.08] bg-[#0a0c12]/95 px-3 backdrop-blur-md">
          <div className="flex min-w-0 items-center gap-3">
            <div className="flex items-center gap-2">
              <IconEye className="h-4 w-4 text-neutral-200" />
              <span className="text-[12.5px] font-semibold tracking-[0.06em] text-neutral-100">
                UNCANNY EYE
              </span>
              <span className="hidden rounded border border-white/[0.1] bg-white/[0.04] px-1.5 py-0.5 font-mono text-[9.5px] text-neutral-400 sm:inline">
                v4.2 · WASM
              </span>
            </div>

            <div className="hidden h-4 w-px bg-white/[0.08] md:block" />

            <nav aria-label="Выбор анатомии" className="hidden items-center gap-1 md:flex">
              {ANATOMY_LIST.map((a) => {
                const active = config.anatomy === a.id;
                return (
                  <button
                    key={a.id}
                    type="button"
                    aria-pressed={active}
                    onClick={() => controller.setAnatomy(a.id)}
                    className={`rounded-md px-2.5 py-1 text-[11px] font-medium transition ${
                      active
                        ? 'bg-neutral-100 text-neutral-950'
                        : 'text-neutral-400 hover:bg-white/[0.06] hover:text-neutral-200'
                    }`}
                  >
                    {a.label}
                  </button>
                );
              })}
            </nav>
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => controller.togglePixelMode()}
              title="Переключить ASCII / Pixel (P)"
              className="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-1 font-mono text-[10.5px] font-medium text-neutral-200 transition hover:bg-white/[0.09]"
            >
              {config.renderMode === 'pixel' ? 'Pixel' : 'ASCII'}
            </button>
            <button
              type="button"
              aria-label={paused ? 'Возобновить' : 'Пауза'}
              title={paused ? 'Возобновить' : 'Пауза'}
              onClick={() => {
                const next = !paused;
                setPaused(next);
                controller.setPaused(next);
              }}
              className={`rounded-md border p-1.5 transition ${
                paused
                  ? 'border-amber-400/40 bg-amber-500/15 text-amber-200'
                  : 'border-white/[0.08] bg-white/[0.03] text-neutral-300 hover:bg-white/[0.09]'
              }`}
            >
              {paused ? <IconPlay className="h-3.5 w-3.5" /> : <IconPause className="h-3.5 w-3.5" />}
            </button>
            <button
              type="button"
              aria-label="Контроллер взгляда"
              title="GazePad (G)"
              aria-pressed={gazePadOpen}
              onClick={() => setGazePadOpen((v) => !v)}
              className={`rounded-md border p-1.5 transition ${
                gazePadOpen
                  ? 'border-neutral-200/50 bg-neutral-100 text-neutral-950'
                  : 'border-white/[0.08] bg-white/[0.03] text-neutral-300 hover:bg-white/[0.09]'
              }`}
            >
              <IconCrosshair className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              aria-label="Консоль команд"
              title="Консоль (~)"
              aria-pressed={consoleOpen}
              onClick={() => setConsoleOpen((v) => !v)}
              className={`rounded-md border p-1.5 transition ${
                consoleOpen
                  ? 'border-neutral-200/50 bg-neutral-100 text-neutral-950'
                  : 'border-white/[0.08] bg-white/[0.03] text-neutral-300 hover:bg-white/[0.09]'
              }`}
            >
              <IconTerminal className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              aria-label="API и экспорт"
              title="API / CLI / Экспорт"
              onClick={() => setApiOpen(true)}
              className="rounded-md border border-white/[0.08] bg-white/[0.03] p-1.5 text-neutral-300 transition hover:bg-white/[0.09]"
            >
              <IconCode className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              aria-label="Справка"
              title="Справка и горячие клавиши"
              onClick={() => setHelpOpen(true)}
              className="rounded-md border border-white/[0.08] bg-white/[0.03] p-1.5 text-neutral-300 transition hover:bg-white/[0.09]"
            >
              <IconHelp className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              aria-label="Режим Zen"
              title="Режим Zen (Z)"
              onClick={() => setZen(true)}
              className="rounded-md border border-white/[0.08] bg-white/[0.03] p-1.5 text-neutral-300 transition hover:bg-white/[0.09]"
            >
              <IconExpand className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              aria-label="Инспектор"
              title="Инспектор (I)"
              aria-pressed={inspectorOpen}
              onClick={() => setInspectorOpen((v) => !v)}
              className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-1 text-[11px] font-medium transition ${
                inspectorOpen
                  ? 'border-neutral-200/50 bg-neutral-100 text-neutral-950'
                  : 'border-white/[0.08] bg-white/[0.03] text-neutral-200 hover:bg-white/[0.09]'
              }`}
            >
              <IconSliders className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">Инспектор</span>
            </button>
          </div>
        </header>
      )}

      <div className="relative flex min-h-0 flex-1 overflow-hidden">
        <div className="relative flex min-w-0 flex-1 flex-col overflow-hidden">
          <div className="relative min-h-0 flex-1">
            <EyeCanvas
              ref={canvasRef}
              controller={controller}
              onTelemetry={setTelemetry}
              useAtlas={useAtlas}
              auto180Hz={auto180Hz}
            />

            {zen ? (
              <button
                type="button"
                onClick={() => setZen(false)}
                className="absolute right-4 top-4 rounded-lg border border-white/[0.12] bg-black/60 px-3 py-1.5 text-[11px] font-medium text-neutral-200 backdrop-blur-md transition hover:bg-black/85"
              >
                Выйти из Zen (Esc / Z)
              </button>
            ) : (
              <div
                aria-hidden="true"
                className="pointer-events-none absolute left-3 top-3 flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg border border-white/[0.07] bg-black/55 px-2.5 py-1.5 font-mono text-[10px] text-neutral-300 backdrop-blur-md"
              >
                <span>
                  <span className="text-neutral-500">Hz</span> {telemetry.fps}
                </span>
                <span>
                  <span className="text-neutral-500">render</span> {telemetry.renderFps ?? '—'} FPS
                </span>
                <span>
                  <span className="text-neutral-500">p95</span> {(telemetry.p95Ms ?? telemetry.frameMs).toFixed(2)} мс
                </span>
                <span className="hidden sm:inline">
                  <span className="text-neutral-500">grid</span> {telemetry.cols}×{telemetry.rows}
                </span>
                <span className="hidden md:inline">
                  <span className="text-neutral-500">pupil</span> {telemetry.pupil.toFixed(2)}
                </span>
                {telemetry.usedAtlas && <span className="text-emerald-300/90">atlas</span>}
                <span className="hidden text-neutral-400 lg:inline">{telemetry.activity}</span>
              </div>
            )}

            {!zen && gazePadOpen && (
              <div className="absolute bottom-3 right-3 z-20">
                <GazePad controller={controller} onClose={() => setGazePadOpen(false)} />
              </div>
            )}

            {toast && (
              <div
                role="status"
                aria-live="polite"
                className="pointer-events-none absolute left-1/2 top-4 z-30 -translate-x-1/2 rounded-full border border-white/[0.14] bg-black/80 px-3.5 py-1.5 text-[11px] font-medium text-neutral-100 backdrop-blur-md"
              >
                {toast}
              </div>
            )}
          </div>

          {!zen && (
            <div className="flex shrink-0 items-center gap-1 overflow-x-auto border-t border-white/[0.07] bg-[#0a0c12]/90 px-2.5 py-1.5 backdrop-blur-md">
              {EMOTION_LIST.map((em) => {
                const active = config.emotion === em.id;
                return (
                  <button
                    key={em.id}
                    type="button"
                    aria-pressed={active}
                    onClick={() => controller.setEmotion(em.id)}
                    onMouseEnter={() => controller.setPreviewEmotion(em.id, config.intensity)}
                    onMouseLeave={() => controller.setPreviewEmotion(null)}
                    className={`flex shrink-0 items-center gap-1.5 rounded-full border px-2.5 py-1 text-[10.5px] font-medium transition ${
                      active
                        ? 'border-neutral-200/70 bg-neutral-100 text-neutral-950'
                        : 'border-white/[0.07] bg-white/[0.02] text-neutral-300 hover:border-white/[0.18] hover:text-white'
                    }`}
                  >
                    <span className="h-2 w-2 rounded-full" style={{ backgroundColor: em.accent }} />
                    {em.label}
                  </button>
                );
              })}
            </div>
          )}

          {!zen && consoleOpen && (
            <ConsoleDrawer
              controller={controller}
              logs={logs}
              onAction={handleConsoleAction}
              onClose={() => setConsoleOpen(false)}
            />
          )}
        </div>

        {!zen && inspectorOpen && (
          <div className="absolute inset-0 z-30 flex justify-end bg-black/50 lg:static lg:inset-auto lg:bg-transparent">
            <div className="h-full w-full max-w-[360px] lg:w-[360px]">
              <Inspector
                controller={controller}
                config={config}
                telemetry={telemetry}
                tab={tab}
                onTab={setTab}
                useAtlas={useAtlas}
                onUseAtlas={setUseAtlas}
                auto180Hz={auto180Hz}
                onAuto180Hz={setAuto180Hz}
                onExport={handleExport}
                onClose={() => setInspectorOpen(false)}
              />
            </div>
          </div>
        )}
      </div>

      {apiOpen && <ApiModal controller={controller} onExport={handleExport} onClose={() => setApiOpen(false)} />}
      {helpOpen && <HelpModal onClose={() => setHelpOpen(false)} />}

      <div className="sr-only" aria-live="polite">
        Профиль {config.anatomy}, эмоция {config.emotion}, режим {config.renderMode}
      </div>
    </div>
  );
}

export default App;
