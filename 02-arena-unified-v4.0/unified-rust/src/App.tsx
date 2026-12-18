import { useCallback, useEffect, useRef, useState } from 'react';
import {
  Camera,
  Code2,
  Eye,
  HelpCircle,
  Maximize2,
  Minimize2,
  PanelRightClose,
  PanelRightOpen,
  RotateCcw,
  SlidersHorizontal,
  Terminal,
} from 'lucide-react';
import { ApiModal, type ExportKind } from './components/ApiModal';
import { ConsoleDrawer } from './components/ConsoleDrawer';
import { EyeCanvas, type EyeCanvasHandle } from './components/EyeCanvas';
import { HelpModal } from './components/HelpModal';
import { Inspector } from './components/Inspector';
import {
  ANATOMIES,
  EMOTIONS,
  EyeController,
  loadSavedConfig,
  RENDER_MODES,
  saveConfig,
  type CustomSkinPreset,
  type EyeConfig,
  type EyeLogEntry,
  type EyePreset,
  type EyeTelemetry,
  type InspectorTab,
} from './eye';

function downloadFile(name: string, content: BlobPart, type = 'text/plain;charset=utf-8') {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 800);
}

export function App() {
  const controllerRef = useRef<EyeController | null>(null);
  if (!controllerRef.current) {
    const saved = loadSavedConfig();
    controllerRef.current = new EyeController(saved ?? undefined);
  }
  const controller = controllerRef.current;

  const canvasHandleRef = useRef<EyeCanvasHandle>(null);
  const saveTimerRef = useRef<number | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const [config, setConfig] = useState<EyeConfig>(() => controller.getConfig());
  const [telemetry, setTelemetry] = useState<EyeTelemetry>(() => controller.getTelemetry());
  const [userPresets, setUserPresets] = useState<EyePreset[]>(() => controller.getUserPresets());
  const [customSkins, setCustomSkins] = useState<CustomSkinPreset[]>(() => controller.getCustomSkins());
  const [logs, setLogs] = useState<EyeLogEntry[]>(() => controller.getLogs());
  const [tab, setTab] = useState<InspectorTab>('overview');
  const [panelOpen, setPanelOpen] = useState(true);
  const [mobilePanelOpen, setMobilePanelOpen] = useState(false);
  const [zen, setZen] = useState(false);
  const [paused, setPaused] = useState(false);
  const [apiOpen, setApiOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2200);
  }, []);

  useEffect(() => {
    const unsub = controller.subscribe((ev) => {
      if (ev.type === 'configChange') {
        setConfig(ev.config);
        if (saveTimerRef.current) window.clearTimeout(saveTimerRef.current);
        saveTimerRef.current = window.setTimeout(() => saveConfig(ev.config), 220);
      } else if (ev.type === 'log') {
        setLogs(controller.getLogs());
      }
    });
    const detach = controller.attachAgentBridge();
    return () => {
      unsub();
      detach();
      if (saveTimerRef.current) window.clearTimeout(saveTimerRef.current);
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    };
  }, [controller]);

  const handleExport = useCallback(
    (kind: ExportKind) => {
      const handle = canvasHandleRef.current;
      const cfg = controller.getConfig();
      if (kind === 'json') {
        downloadFile(`uncanny-eye-${cfg.anatomy}.json`, JSON.stringify(cfg, null, 2), 'application/json');
        notify('Конфигурация JSON сохранена');
        return;
      }
      if (!handle) return;
      if (kind === 'png') {
        handle.canvas?.toBlob((blob) => {
          if (blob) {
            downloadFile(`uncanny-eye-${cfg.anatomy}-${cfg.renderMode}.png`, blob, 'image/png');
            notify('Снимок PNG сохранён');
          }
        });
      } else if (kind === 'ansi') {
        downloadFile(`uncanny-eye-${cfg.anatomy}.ans`, handle.exportANSI('truecolor'));
        notify('Экспортирован ANSI 24-bit (.ans)');
      } else if (kind === 'ansi256') {
        downloadFile(`uncanny-eye-${cfg.anatomy}-256.ans`, handle.exportANSI('ansi256'));
        notify('Экспортирован ANSI-256 (.ans)');
      } else if (kind === 'text') {
        downloadFile(`uncanny-eye-${cfg.anatomy}.txt`, handle.exportText());
        notify('Экспортирован текст (.txt)');
      } else if (kind === 'copy') {
        navigator.clipboard
          ?.writeText(handle.exportANSI(cfg.colorMode))
          .then(() => notify('ANSI-кадр скопирован в буфер'))
          .catch(() => notify('Нет доступа к буферу обмена'));
      }
    },
    [controller, notify],
  );

  const runCommand = useCallback(
    (raw: string) => {
      const res = controller.executeCommand(raw);
      if (res.action === 'clear') {
        controller.clearLogs();
        setLogs(controller.getLogs());
      } else if (res.action === 'api') {
        setApiOpen(true);
      } else if (res.action === 'help') {
        setHelpOpen(true);
      } else if (res.action === 'fullscreen') {
        document.documentElement.requestFullscreen?.().catch(() => undefined);
      } else if (res.action === 'snapshot') handleExport('png');
      else if (res.action === 'ansi') handleExport('ansi');
      else if (res.action === 'ansi256') handleExport('ansi256');
      else if (res.action === 'text') handleExport('text');
      else if (res.action === 'copy') handleExport('copy');
      else if (res.action === 'json') handleExport('json');
      else if (res.action === 'tab' && res.tab) setTab(res.tab);
    },
    [controller, handleExport],
  );

  const togglePause = useCallback(() => {
    setPaused((prev) => {
      const next = !prev;
      controller.setPaused(next);
      return next;
    });
  }, [controller]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        controller.setPreview(null);
        if (apiOpen) setApiOpen(false);
        else if (helpOpen) setHelpOpen(false);
        else if (consoleOpen) setConsoleOpen(false);
        else if (zen) setZen(false);
        else if (mobilePanelOpen) setMobilePanelOpen(false);
        return;
      }
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (e.metaKey || e.ctrlKey || e.altKey) return;

      const dirs: Record<string, [number, number]> = {
        ArrowLeft: [-0.62, 0],
        ArrowRight: [0.62, 0],
        ArrowUp: [0, -0.38],
        ArrowDown: [0, 0.38],
      };
      if (dirs[e.key]) {
        e.preventDefault();
        const [y, p] = dirs[e.key];
        controller.lookAt(y, p, { duration: 1.9 });
      } else if (e.key === ' ') {
        e.preventDefault();
        controller.blink();
      } else if (e.key === '+' || e.key === '=') {
        // Restored global light control (original Interactive Terminal Eye `+`).
        controller.adjustLight(0.05);
      } else if (e.key === '-' || e.key === '_') {
        // Restored global light control (original Interactive Terminal Eye `-`).
        controller.adjustLight(-0.05);
      } else if (e.key === 'n' || e.key === 'N') {
        controller.nictitate();
      } else if (e.key === '1') {
        controller.setAnatomy('entity');
      } else if (e.key === '2') {
        controller.setAnatomy('masculine');
      } else if (e.key === '3') {
        controller.setAnatomy('feminine');
      } else if (e.key === 'p' || e.key === 'P') {
        controller.togglePixelMode();
      } else if (e.key === 'h' || e.key === 'H') {
        setZen((v) => !v);
      } else if (e.key === '/') {
        e.preventDefault();
        setConsoleOpen((v) => !v);
      } else if (e.key === '?') {
        e.preventDefault();
        setHelpOpen((v) => !v);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [apiOpen, consoleOpen, controller, helpOpen, mobilePanelOpen, zen]);

  const activeAnatomy = ANATOMIES[config.anatomy];
  const activeEmotion = EMOTIONS[config.emotion];
  const activeRender = RENDER_MODES[config.renderMode];
  const isPixel = config.renderMode === 'pixel';
  const isZoomed = Math.abs(config.zoom - 1) > 0.03;

  const hudBtn =
    'flex h-8 items-center justify-center gap-1.5 rounded-lg border border-white/[0.08] bg-[#0b0d12]/70 px-2.5 text-[11.5px] text-white/65 backdrop-blur-md transition-all hover:border-white/20 hover:bg-[#13161e]/85 hover:text-white';

  return (
    <div className="relative flex h-dvh w-screen overflow-hidden bg-[#060709]">
      {/* ======================== MAIN LIVING EYE STAGE ======================== */}
      <main className="relative min-w-0 flex-1">
        <EyeCanvas
          ref={canvasHandleRef}
          controller={controller}
          onTelemetry={setTelemetry}
          className="h-full w-full"
        />

        {/* Subtle top-left identity & live status (from best-eye/) */}
        {!zen && (
          <div className="pointer-events-none absolute left-3.5 top-3.5 flex items-center gap-3 sm:left-5 sm:top-5">
            <div className="pointer-events-auto flex items-center gap-2 rounded-full border border-white/[0.075] bg-[#0b0d12]/68 px-3 py-1.5 backdrop-blur-md sm:gap-2.5 sm:px-3.5">
              <span
                className="pulse-live h-2 w-2 shrink-0 rounded-full"
                style={{
                  backgroundColor: paused ? '#7a808c' : activeEmotion.accent,
                  boxShadow: paused ? 'none' : `0 0 10px ${activeEmotion.accent}`,
                }}
              />
              <span className="font-mono-raw whitespace-nowrap text-[10.5px] font-semibold tracking-[0.16em] text-[#f2eee7] sm:text-[11px] sm:tracking-[0.2em]">
                UNCANNY EYE
              </span>
              <span className="hidden rounded bg-[#d8b87c]/15 px-1.5 py-0.5 font-mono-raw text-[9px] font-medium text-[#e8ca91] sm:inline">
                RUST
              </span>
              <span className="hidden h-3 w-px bg-white/12 md:block" />
              <span className="hidden max-w-[200px] truncate text-[11px] text-white/48 md:block">
                {paused ? 'на паузе' : telemetry.activity}
              </span>
            </div>
          </div>
        )}

        {/* Minimal top-right stage actions */}
        <div className="absolute right-3.5 top-3.5 flex items-center gap-1.5 sm:right-5 sm:top-5">
          {!zen && (
            <>
              <div className="hidden items-center rounded-lg border border-white/[0.08] bg-[#0b0d12]/70 p-0.5 backdrop-blur-md sm:flex">
                <button
                  type="button"
                  onClick={() => controller.togglePixelMode(false)}
                  className={`rounded-md px-2.5 py-1 font-mono-raw text-[10.5px] font-medium transition-all ${
                    !isPixel ? 'bg-white/[0.13] text-[#f4efe6]' : 'text-white/45 hover:text-white/80'
                  }`}
                >
                  ASCII
                </button>
                <button
                  type="button"
                  onClick={() => controller.togglePixelMode(true)}
                  className={`rounded-md px-2.5 py-1 font-mono-raw text-[10.5px] font-medium transition-all ${
                    isPixel ? 'bg-[#d8b87c] text-[#141009]' : 'text-white/45 hover:text-white/80'
                  }`}
                >
                  PIXEL
                </button>
              </div>

              <button
                type="button"
                onClick={() => handleExport('png')}
                title="Сохранить снимок PNG"
                aria-label="Сохранить снимок PNG"
                className={`${hudBtn} hidden w-8 px-0 sm:flex`}
              >
                <Camera className="h-3.5 w-3.5" />
              </button>

              <button
                type="button"
                onClick={() => setApiOpen(true)}
                title="API v4.0 и экспорт"
                aria-label="API и экспорт"
                className={`${hudBtn} hidden w-8 px-0 sm:flex`}
              >
                <Code2 className="h-3.5 w-3.5" />
              </button>

              <button
                type="button"
                onClick={() => setHelpOpen(true)}
                title="Справка (?)"
                aria-label="Справка"
                className={`${hudBtn} hidden w-8 px-0 sm:flex`}
              >
                <HelpCircle className="h-3.5 w-3.5" />
              </button>
            </>
          )}

          <button
            type="button"
            onClick={() => setZen((v) => !v)}
            title={zen ? 'Показать интерфейс (H)' : 'Чистый экран (H)'}
            aria-label={zen ? 'Показать интерфейс' : 'Чистый экран'}
            className={`${hudBtn} w-8 px-0 ${zen ? 'opacity-35 hover:opacity-100' : ''}`}
          >
            {zen ? <Minimize2 className="h-3.5 w-3.5" /> : <Maximize2 className="h-3.5 w-3.5" />}
          </button>

          {!zen && (
            <>
              <button
                type="button"
                onClick={() => setPanelOpen((v) => !v)}
                title={panelOpen ? 'Свернуть панель' : 'Открыть панель'}
                aria-label={panelOpen ? 'Свернуть панель' : 'Открыть панель'}
                className={`${hudBtn} hidden w-8 px-0 lg:flex`}
              >
                {panelOpen ? <PanelRightClose className="h-3.5 w-3.5" /> : <PanelRightOpen className="h-3.5 w-3.5" />}
              </button>
              <button
                type="button"
                onClick={() => setMobilePanelOpen(true)}
                aria-label="Открыть настройки"
                className={`${hudBtn} lg:hidden`}
              >
                <SlidersHorizontal className="h-3.5 w-3.5 text-[#d8b87c]" />
                <span>Панель</span>
              </button>
            </>
          )}
        </div>

        {/* Mobile bottom-left ASCII / Pixel toggle */}
        {!zen && (
          <div className="absolute bottom-4 left-3.5 flex items-center rounded-lg border border-white/[0.08] bg-[#0b0d12]/72 p-0.5 backdrop-blur-md sm:hidden">
            <button
              type="button"
              onClick={() => controller.togglePixelMode(false)}
              className={`rounded-md px-2.5 py-1 font-mono-raw text-[10px] font-medium transition-all ${
                !isPixel ? 'bg-white/[0.13] text-[#f4efe6]' : 'text-white/45'
              }`}
            >
              ASCII
            </button>
            <button
              type="button"
              onClick={() => controller.togglePixelMode(true)}
              className={`rounded-md px-2.5 py-1 font-mono-raw text-[10px] font-medium transition-all ${
                isPixel ? 'bg-[#d8b87c] text-[#141009]' : 'text-white/45'
              }`}
            >
              PIXEL
            </button>
          </div>
        )}

        {/* Quiet bottom-left status readout */}
        {!zen && (
          <div className="pointer-events-none absolute bottom-4 left-4 hidden items-center gap-2 font-mono-raw text-[10.5px] text-white/32 sm:bottom-5 sm:left-5 sm:flex">
            <span className="text-white/55">{activeAnatomy.label}</span>
            <span>·</span>
            <span>{activeEmotion.label}</span>
            <span>·</span>
            <span>{activeRender.label}</span>
            <span>·</span>
            <span className="tabular-nums">{Math.round(telemetry.fps)} fps</span>
            {isZoomed && (
              <button
                type="button"
                onClick={() => controller.setConfig({ zoom: 1 })}
                className="pointer-events-auto ml-1 flex items-center gap-1 rounded-md border border-white/10 bg-black/40 px-1.5 py-0.5 text-[10px] text-white/60 hover:text-white"
              >
                <RotateCcw className="h-2.5 w-2.5" />
                {config.zoom.toFixed(2)}×
              </button>
            )}
          </div>
        )}

        {/* Quiet bottom-right quick blink & console drawer trigger */}
        {!zen && (
          <div className="absolute bottom-4 right-4 flex items-center gap-1.5 sm:bottom-5 sm:right-5">
            <button
              type="button"
              onClick={() => controller.blink()}
              title="Моргнуть (Space)"
              className={`${hudBtn} h-7 px-2 text-[11px] text-white/55`}
            >
              <Eye className="h-3 w-3" />
              <span className="hidden sm:inline">Моргнуть</span>
            </button>
            <button
              type="button"
              onClick={() => setConsoleOpen((v) => !v)}
              title="Консоль CLI (/)"
              aria-label="Консоль CLI"
              className={`${hudBtn} h-7 w-7 px-0 ${consoleOpen ? 'border-[#d8b87c]/60 text-[#f0d5a0]' : 'text-white/55'}`}
            >
              <Terminal className="h-3 w-3" />
            </button>
          </div>
        )}

        {consoleOpen && !zen && (
          <ConsoleDrawer
            logs={logs}
            onRun={runCommand}
            onTyping={(len) => controller.noticeTyping(len)}
            onClear={() => {
              controller.clearLogs();
              setLogs(controller.getLogs());
            }}
            onClose={() => setConsoleOpen(false)}
          />
        )}

        {toast && (
          <div className="panel-in pointer-events-none absolute bottom-14 left-1/2 z-20 -translate-x-1/2 rounded-full border border-[#d8b87c]/35 bg-[#0f1218]/92 px-3.5 py-1.5 text-[11.5px] text-[#f2e2c2] shadow-xl backdrop-blur-md">
            {toast}
          </div>
        )}
      </main>

      {/* ======================== DESKTOP INSPECTOR ======================== */}
      {!zen && panelOpen && (
        <div className="hidden h-full shrink-0 lg:block">
          <Inspector
            controller={controller}
            config={config}
            telemetry={telemetry}
            tab={tab}
            onTabChange={setTab}
            userPresets={userPresets}
            onPresetsChange={setUserPresets}
            customSkins={customSkins}
            onCustomSkinsChange={setCustomSkins}
            paused={paused}
            onTogglePause={togglePause}
            onOpenApi={() => setApiOpen(true)}
            onExport={handleExport}
            onNotify={notify}
          />
        </div>
      )}

      {/* ======================== MOBILE BOTTOM SHEET ======================== */}
      {!zen && mobilePanelOpen && (
        <div
          className="fixed inset-0 z-30 flex items-end bg-black/45 backdrop-blur-[2px] lg:hidden"
          onClick={() => setMobilePanelOpen(false)}
        >
          <div
            className="modal-in h-[70dvh] w-full overflow-hidden rounded-t-2xl border-t border-white/[0.12] shadow-2xl"
            onClick={(e) => e.stopPropagation()}
          >
            <Inspector
              controller={controller}
              config={config}
              telemetry={telemetry}
              tab={tab}
              onTabChange={setTab}
              userPresets={userPresets}
              onPresetsChange={setUserPresets}
              customSkins={customSkins}
              onCustomSkinsChange={setCustomSkins}
              paused={paused}
              onTogglePause={togglePause}
              onOpenApi={() => {
                setMobilePanelOpen(false);
                setApiOpen(true);
              }}
              onExport={handleExport}
              onCloseMobile={() => setMobilePanelOpen(false)}
              onNotify={notify}
            />
          </div>
        </div>
      )}

      {apiOpen && <ApiModal controller={controller} onExport={handleExport} onClose={() => setApiOpen(false)} />}
      {helpOpen && <HelpModal onClose={() => setHelpOpen(false)} />}
    </div>
  );
}

export default App;
