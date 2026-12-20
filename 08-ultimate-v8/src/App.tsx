import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiModal } from './components/ApiModal';
import { ConsoleDrawer } from './components/ConsoleDrawer';
import { EyeCanvas, type EyeCanvasHandle } from './components/EyeCanvas';
import { GazePad } from './components/GazePad';
import { HelpModal } from './components/HelpModal';
import { Minimize } from 'lucide-react';
import { Header, SceneTools, Presets } from './components/Studio';
import { Inspector } from './components/Inspector';
import {
  EyeController,
  loadSavedConfig,
  type ExportKind,
  type EyeConfig,
  type EyeTelemetry,
  type InspectorTab,
  type LogEntry,
} from './eye';
import { createSyncBridge, applyPhosphorDefaults } from './eye/sync';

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
    fps: 0,
    renderFps: 0,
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

  const [tab, setTab] = useState<InspectorTab>('animation');
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const closeInspector = useCallback(() => setInspectorOpen(false), []);
  const openPresets = useCallback(() => {
    setInspectorOpen(true);
    setTab('customization');
    requestAnimationFrame(() => document.querySelector('.inspector')?.scrollIntoView({ block: 'nearest' }));
  }, []);
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [gazePadOpen, setGazePadOpen] = useState(false);
  const [apiOpen, setApiOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [zen, setZen] = useState(false);

  const [useAtlas, setUseAtlas] = useState(true);
  const auto180Hz=!!config?.motion.adaptive;
  const setAuto180Hz=useCallback((v:boolean)=>{if(controller)controller.setConfig({motion:{...controller.getConfig().motion,adaptive:Number(v)}})},[controller]);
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
    let detachSync: (() => void) | null = null;
    let unsub: (() => void) | null = null;

    const saved = loadSavedConfig();
    const prefersReduced =
      typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    const initial = saved ?? undefined;

    EyeController.create(initial)
      .then((ctrl) => {
        if (!alive) {
          ctrl.dispose();
          return;
        }
        if (!saved) {
          ctrl.applyPreset('fem-cerulean');
          ctrl.setConfig({ renderMode: 'ascii', colorMode: 'truecolor', pixelMode: 'hd', emotion: 'neutral' });
        }
        if (!saved) applyPhosphorDefaults(ctrl);
        if (prefersReduced) {
          ctrl.setConfig({ speed: 0.45, organicity: 0.25, blinkRate: 0.5 });
        }
        ctrl.skipBoot();
        instance = ctrl;
        setController(ctrl);
        setConfig(ctrl.getConfig());
        setLogs(ctrl.getLogs());
        unsub = ctrl.subscribe((ev) => {
          if (ev.type === 'config') setConfig({ ...ev.config });
          else setLogs(ev.logs);
        });
        detachBridge = ctrl.attachAgentBridge();
        detachSync = createSyncBridge(ctrl);
        if (ctrl.apiClient.enabled) {
          void ctrl.syncFromServer();
        }
      })
      .catch((err) => {
        if (alive) setInitError(err instanceof Error ? err.message : String(err));
      });

    return () => {
      if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
      alive = false;
      unsub?.();
      detachBridge?.();
      detachSync?.();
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
        downloadBlob(
          controller.exportANSI('truecolor'),
          `uncanny-eye-${stamp}.ans`,
          'text/plain;charset=utf-8',
        );
        notify('ANSI TrueColor сохранён');
      } else if (kind === 'ansi256') {
        downloadBlob(
          controller.exportANSI('ansi256'),
          `uncanny-eye-${stamp}-256.ans`,
          'text/plain;charset=utf-8',
        );
        notify('ANSI-256 сохранён');
      } else if (kind === 'text') {
        downloadBlob(controller.exportText(), `uncanny-eye-${stamp}.txt`, 'text/plain;charset=utf-8');
        notify('UTF-8 текст сохранён');
      } else if (kind === 'json') {
        downloadBlob(
          JSON.stringify(cfg, null, 2),
          `uncanny-eye-${stamp}.json`,
          'application/json;charset=utf-8',
        );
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
      else if (action === 'inspect') {
        setInspectorOpen(true);
        setTab('overview');
        setConsoleOpen(false);
        requestAnimationFrame(() =>
          document.querySelector('.inspector')?.scrollIntoView({ block: 'nearest' }),
        );
      }
    },
    [handleExport],
  );

  useEffect(() => {
    if (!controller) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing =
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          (e.code === 'Space' && target.tagName === 'BUTTON') ||
          target.isContentEditable);
      if (target?.closest('dialog') || apiOpen || helpOpen || e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.key === 'Escape' && !zen) {
        setGazePadOpen(false);
        setConsoleOpen(false);
        return;
      }
      if (typing) return;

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
        <div className="font-mono text-[11px] tracking-wider uppercase">Инициализация Rust/WASM…</div>
      </div>
    );
  }

  return (
    <div className={`studio ${zen ? 'zen' : ''}`}>
      {!zen && (
        <Header
          anatomy={config.anatomy}
          onAnatomy={(id) => controller.setAnatomy(id)}
          onExport={handleExport}
          consoleOpen={consoleOpen}
          toggleConsole={() => setConsoleOpen((v) => !v)}
          openApi={() => setApiOpen(true)}
          openHelp={() => setHelpOpen(true)}
          openInspector={inspectorOpen ? undefined : () => setInspectorOpen(true)}
          onBack={() => {
            window.location.search = '?mode=agent';
          }}
        />
      )}
      <main className="workspace">
        <div className="sceneColumn">
          <section className="viewport" aria-label="Сцена">
            <EyeCanvas
              ref={canvasRef}
              controller={controller}
              onTelemetry={setTelemetry}
              useAtlas={useAtlas}
              auto180Hz={auto180Hz}
            />
            {zen ? (
              <button className="zenClose" title="Выйти (Esc)" onClick={() => setZen(false)}>
                <Minimize />
              </button>
            ) : (
              <>
                <div className="registration" aria-hidden="true">
                  <i />
                  <i />
                  <i />
                  <i />
                </div>
                <SceneTools
                  config={config}
                  controller={controller}
                  telemetry={telemetry}
                  gaze={gazePadOpen}
                  onGaze={() => setGazePadOpen(!gazePadOpen)}
                  onShot={() => handleExport('png')}
                  onZen={() => setZen(true)}
                />
                {gazePadOpen && (
                  <div className="pad">
                    <GazePad controller={controller} onClose={() => setGazePadOpen(false)} />
                  </div>
                )}
              </>
            )}
          </section>
          {!zen && <Presets controller={controller} config={config} openAll={openPresets} />}
          {!zen && consoleOpen && (
            <div className="drawer">
              <ConsoleDrawer
                controller={controller}
                logs={logs}
                onAction={handleConsoleAction}
                onClose={() => setConsoleOpen(false)}
              />
            </div>
          )}
        </div>
        {!zen && inspectorOpen && (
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
            onClose={closeInspector}
          />
        )}
      </main>
      <div role="status" aria-live="polite" className={toast ? 'notification' : ''}>
        {toast}
      </div>
      {apiOpen && (
        <ApiModal controller={controller} onExport={handleExport} onClose={() => setApiOpen(false)} />
      )}
      {helpOpen && <HelpModal onClose={() => setHelpOpen(false)} />}
    </div>
  );
}

export default App;
