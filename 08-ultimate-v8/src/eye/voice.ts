import { useCallback, useEffect, useRef, useState } from 'react';
import { broadcastVoice } from './sync';

type SpeechRecognitionLike = {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  start: () => void;
  stop: () => void;
  abort: () => void;
  onresult: ((e: any) => void) | null;
  onend: (() => void) | null;
  onerror: ((e: any) => void) | null;
};

function getRecognitionCtor(): (new () => SpeechRecognitionLike) | null {
  if (typeof window === 'undefined') return null;
  const w = window as unknown as {
    SpeechRecognition?: new () => SpeechRecognitionLike;
    webkitSpeechRecognition?: new () => SpeechRecognitionLike;
  };
  return w.SpeechRecognition || w.webkitSpeechRecognition || null;
}

export type MicState = 'idle' | 'listening' | 'denied' | 'unsupported';

/**
 * Voice input hook: uses Web Speech API when available, otherwise falls back
 * to getUserMedia level (so the mic button still works as an audio indicator)
 * and reports a clear status message.
 */
export function useVoiceInput(opts: { onText?: (text: string, final: boolean) => void; onStatus?: (s: string) => void } = {}) {
  const [state, setState] = useState<MicState>('idle');
  const [interim, setInterim] = useState('');
  const recRef = useRef<SpeechRecognitionLike | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const onTextRef = useRef(opts.onText);
  const onStatusRef = useRef(opts.onStatus);
  onTextRef.current = opts.onText;
  onStatusRef.current = opts.onStatus;

  const stop = useCallback(() => {
    try {
      recRef.current?.stop();
    } catch {
      // ignore
    }
    recRef.current = null;
    streamRef.current?.getTracks().forEach((t) => t.stop());
    streamRef.current = null;
    setInterim('');
    setState('idle');
  }, []);

  useEffect(() => () => stop(), [stop]);

  const start = useCallback(async () => {
    if (state === 'listening') {
      stop();
      onStatusRef.current?.('Микрофон выключен');
      return;
    }
    const Ctor = getRecognitionCtor();
    if (Ctor) {
      onStatusRef.current?.('Слушаю...');
      try {
        const rec = new Ctor();
        rec.lang = 'ru-RU';
        rec.continuous = true;
        rec.interimResults = true;
        rec.onresult = (e: any) => {
          let finalText = '';
          let partial = '';
          for (let i = e.resultIndex; i < e.results.length; i++) {
            const r = e.results[i];
            if (r.isFinal) finalText += r[0].transcript;
            else partial += r[0].transcript;
          }
          if (partial) setInterim(partial);
          if (finalText) {
            setInterim('');
            onTextRef.current?.(finalText.trim(), true);
            broadcastVoice(finalText.trim(), true);
            onStatusRef.current?.('Услышано');
          }
        };
        rec.onerror = (e: any) => {
          if (e?.error === 'not-allowed' || e?.error === 'service-not-allowed') {
            setState('denied');
            onStatusRef.current?.('Микрофон запрещён');
          }
        };
        rec.onend = () => {
          recRef.current = null;
          setState((s) => (s === 'listening' ? 'idle' : s));
        };
        recRef.current = rec;
        rec.start();
        setState('listening');
        return;
      } catch {
        // fall through to getUserMedia
      }
    }
    if (typeof navigator !== 'undefined' && navigator.mediaDevices?.getUserMedia) {
      try {
        const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        streamRef.current = stream;
        setState('listening');
        onStatusRef.current?.('Микрофон активен (распознавание речи недоступно)');
        return;
      } catch {
        setState('denied');
        onStatusRef.current?.('Нет доступа к микрофону');
        return;
      }
    }
    setState('unsupported');
    onStatusRef.current?.('Микрофон не поддерживается');
  }, [state, stop]);

  return { state, interim, start, stop };
}
