import type { EyeController } from './wasmBridge';
import { sanitizeConfig } from './storage';

const CONFIG_CHANNEL = 'uncanny-eye:sync:v1';
const CONFIG_KEY = 'uncanny-eye:config:v5';
const VOICE_CHANNEL = 'uncanny-eye:voice:v1';
const PHOSPHOR_MIGRATION_KEY = 'uncanny-eye:phosphor-v6';

/** One-time switch to the terminal-default look (ASCII + truecolor) for existing installs. */
export function applyPhosphorDefaults(ctrl: EyeController) {
  try {
    if (typeof localStorage === 'undefined') return;
    if (localStorage.getItem(PHOSPHOR_MIGRATION_KEY) === '1') return;
    localStorage.setItem(PHOSPHOR_MIGRATION_KEY, '1');
  } catch {
    return;
  }
  ctrl.setConfig({ anatomy: 'feminine', renderMode: 'ascii', colorMode: 'truecolor', pixelMode: 'hd', pixelSmoothing: true, zoom: 1.0 });
}

type SyncMessage = { type: 'config'; from: string; config: unknown };
type VoiceMessage = { type: 'voice'; text: string; final: boolean; from: string };

let clientSeq = 0;
function clientId() {
  if (typeof window === 'undefined') return 'ssr';
  const w = window as unknown as { __ueSyncId?: string };
  if (!w.__ueSyncId) w.__ueSyncId = `ue-${Date.now().toString(36)}-${++clientSeq}`;
  return w.__ueSyncId;
}

/**
 * Cross-window config/emotion sync (Studio <-> overlay <-> agent shell).
 * Uses BroadcastChannel (immediate) plus localStorage 'storage' fallback.
 * Remote configs are applied silently so two windows never ping-pong.
 */
export function createSyncBridge(ctrl: EyeController): () => void {
  const me = clientId();
  let applying = false;
  let closed = false;
  let bc: BroadcastChannel | null = null;
  try {
    if (typeof BroadcastChannel !== 'undefined') {
      bc = new BroadcastChannel(CONFIG_CHANNEL);
    }
  } catch {
    bc = null;
  }

  const same = (a: unknown, b: unknown) => {
    try {
      return JSON.stringify(a) === JSON.stringify(b);
    } catch {
      return false;
    }
  };

  const applyRemote = (raw: unknown) => {
    if (closed) return;
    const next = sanitizeConfig(raw);
    if (same(next, ctrl.getConfig())) return;
    applying = true;
    try {
      ctrl.setConfig(next);
    } catch {
      // ignore malformed remote state
    } finally {
      queueMicrotask(() => {
        applying = false;
      });
    }
  };

  const unsub = ctrl.subscribe((ev) => {
    if (closed || applying || ev.type !== 'config') return;
    const cfg = ev.config;
    try {
      bc?.postMessage({ type: 'config', from: me, config: cfg } satisfies SyncMessage);
    } catch {
      // ignore channel errors
    }
  });

  if (bc) {
    bc.onmessage = (e: MessageEvent) => {
      const msg = e.data as SyncMessage | null;
      if (!msg || msg.type !== 'config' || msg.from === me) return;
      applyRemote(msg.config);
    };
  }

  const onStorage = (e: StorageEvent) => {
    if (e.key !== CONFIG_KEY || !e.newValue) return;
    try {
      applyRemote(JSON.parse(e.newValue));
    } catch {
      // ignore invalid JSON
    }
  };
  if (typeof window !== 'undefined') window.addEventListener('storage', onStorage);

  return () => {
    closed = true;
    unsub();
    if (bc) bc.close();
    if (typeof window !== 'undefined') window.removeEventListener('storage', onStorage);
  };
}

export function broadcastVoice(text: string, final = true) {
  try {
    const bc = new BroadcastChannel(VOICE_CHANNEL);
    bc.postMessage({ type: 'voice', from: clientId(), text, final } satisfies VoiceMessage);
    bc.close();
  } catch {
    // ignore
  }
}

export function subscribeVoice(fn: (text: string, final: boolean) => void): () => void {
  let bc: BroadcastChannel | null = null;
  try {
    if (typeof BroadcastChannel === 'undefined') return () => {};
    bc = new BroadcastChannel(VOICE_CHANNEL);
    const me = clientId();
    bc.onmessage = (e: MessageEvent) => {
      const msg = e.data as VoiceMessage | null;
      if (!msg || msg.type !== 'voice' || msg.from === me) return;
      fn(msg.text, !!msg.final);
    };
  } catch {
    return () => {};
  }
  return () => bc?.close();
}
