import type { CustomSkinPreset, EyePreset } from './types';

export interface PresetApiOptions {
  baseUrl?: string | null;
  fetchImpl?: typeof fetch;
}

const API_URL_STORAGE_KEY = 'uncanny-eye:api-url:v4';

export function loadSavedApiBaseUrl(): string {
  try {
    return localStorage.getItem(API_URL_STORAGE_KEY)?.trim() ?? '';
  } catch {
    return '';
  }
}

export function saveApiBaseUrl(url: string) {
  try {
    const clean = url.trim().replace(/\/+$/, '');
    if (clean) localStorage.setItem(API_URL_STORAGE_KEY, clean);
    else localStorage.removeItem(API_URL_STORAGE_KEY);
  } catch {
    // ignore storage errors
  }
}

/**
 * Optional REST client for `/api/presets` and `/api/skins`.
 * In offline single-file mode (empty `baseUrl`), methods are safe no-ops and
 * persistence relies purely on `localStorage` without emitting failed requests.
 */
export class PresetApiClient {
  private baseUrl: string;
  private fetchImpl?: typeof fetch;

  constructor(opts?: PresetApiOptions) {
    this.baseUrl = (opts?.baseUrl ?? '').trim().replace(/\/+$/, '');
    this.fetchImpl = opts?.fetchImpl ?? (typeof fetch !== 'undefined' ? fetch.bind(globalThis) : undefined);
  }

  getBaseUrl(): string {
    return this.baseUrl;
  }

  setBaseUrl(url: string) {
    this.baseUrl = url.trim().replace(/\/+$/, '');
    saveApiBaseUrl(this.baseUrl);
  }

  get enabled(): boolean {
    return this.baseUrl.length > 0 && typeof this.fetchImpl === 'function';
  }

  private url(path: string): string {
    return `${this.baseUrl}${path}`;
  }

  async listPresets(): Promise<EyePreset[] | null> {
    if (!this.enabled || !this.fetchImpl) return null;
    try {
      const res = await this.fetchImpl(this.url('/api/presets'));
      if (!res.ok) return null;
      const data = await res.json();
      return Array.isArray(data) ? (data as EyePreset[]) : null;
    } catch {
      return null;
    }
  }

  async createPreset(preset: EyePreset): Promise<boolean> {
    if (!this.enabled || !this.fetchImpl) return false;
    try {
      const res = await this.fetchImpl(this.url('/api/presets'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(preset),
      });
      return res.ok;
    } catch {
      return false;
    }
  }

  async deletePreset(id: string): Promise<boolean> {
    if (!this.enabled || !this.fetchImpl) return false;
    try {
      const res = await this.fetchImpl(this.url(`/api/presets/${encodeURIComponent(id)}`), {
        method: 'DELETE',
      });
      return res.ok;
    } catch {
      return false;
    }
  }

  async listSkins(): Promise<CustomSkinPreset[] | null> {
    if (!this.enabled || !this.fetchImpl) return null;
    try {
      const res = await this.fetchImpl(this.url('/api/skins'));
      if (!res.ok) return null;
      const data = await res.json();
      return Array.isArray(data) ? (data as CustomSkinPreset[]) : null;
    } catch {
      return null;
    }
  }

  async createSkin(skin: CustomSkinPreset): Promise<boolean> {
    if (!this.enabled || !this.fetchImpl) return false;
    try {
      const res = await this.fetchImpl(this.url('/api/skins'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(skin),
      });
      return res.ok;
    } catch {
      return false;
    }
  }

  async deleteSkin(id: string): Promise<boolean> {
    if (!this.enabled || !this.fetchImpl) return false;
    try {
      const res = await this.fetchImpl(this.url(`/api/skins/${encodeURIComponent(id)}`), {
        method: 'DELETE',
      });
      return res.ok;
    } catch {
      return false;
    }
  }
}
