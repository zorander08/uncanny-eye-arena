import type { WasmExports } from './wasmBridge';
import { measure } from './benchmark';

self.onmessage = ({ data }: MessageEvent<{ module: WebAssembly.Module; hz: number }>) => {
  const instance = new WebAssembly.Instance(data.module);
  self.postMessage(measure(instance.exports as unknown as WasmExports, data.hz));
};
