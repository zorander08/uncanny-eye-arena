import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = resolve(__dirname, '..');

const tsPath = join(rootDir, 'src', 'eye', 'wasmBytes.ts');
const pubPath = join(rootDir, 'public', 'wasm', 'uncanny_eye_unified.wasm');

const ts = readFileSync(tsPath, 'utf8');
const b64Match = ts.match(/export const WASM_BASE64 = "([A-Za-z0-9+/=]+)";/);
const shaMatch = ts.match(/export const WASM_SHA256 = "([0-9a-f]{64})";/);
const lenMatch = ts.match(/export const WASM_BYTE_LENGTH = (\d+);/);

if (!b64Match || !shaMatch || !lenMatch) {
  throw new Error('src/eye/wasmBytes.ts is missing expected metadata exports');
}

const embedded = Buffer.from(b64Match[1], 'base64');
const embeddedSha = createHash('sha256').update(embedded).digest('hex');
if (embedded.length !== Number(lenMatch[1])) {
  throw new Error(`Byte length mismatch: header=${lenMatch[1]} actual=${embedded.length}`);
}
if (embeddedSha !== shaMatch[1]) {
  throw new Error(`SHA-256 mismatch: header=${shaMatch[1]} actual=${embeddedSha}`);
}

const pubBuf = readFileSync(pubPath);
const pubSha = createHash('sha256').update(pubBuf).digest('hex');
if (pubSha !== embeddedSha) {
  throw new Error(`public/wasm binary out of sync with wasmBytes.ts (${pubSha} != ${embeddedSha})`);
}

const mod = new WebAssembly.Module(embedded);
const imports = WebAssembly.Module.imports(mod);
if (imports.length !== 0) {
  throw new Error(`Expected 0 imports, got ${imports.length}`);
}
const exportNames = new Set(WebAssembly.Module.exports(mod).map((e) => e.name));

const REQUIRED_EXPORTS = [
  'memory',
  'wasm_alloc',
  'wasm_dealloc',
  'engine_new',
  'engine_free',
  'engine_apply_config',
  'engine_apply_anatomy_params',
  'engine_set_custom_glyphs',
  'engine_set_emotion',
  'engine_pulse_emotion',
  'engine_notice_pointer',
  'engine_notice_typing',
  'engine_look_at',
  'engine_clear_gaze',
  'engine_blink',
  'engine_dilate',
  'engine_startle',
  'engine_poke',
  'engine_trigger_tear',
  'engine_reboot',
  'engine_skip_boot',
  'engine_step',
  'engine_shade',
  'engine_render_preview',
  'engine_exec_command',
  'engine_export_ansi',
  'engine_export_diff_ansi',
  'engine_diff_ansi_ptr',
  'engine_export_text',
  'engine_pix_w',
  'engine_pix_h',
  'engine_pix_rgba_ptr',
  'engine_pix_ox',
  'engine_pix_oy',
  'engine_pix_step_x',
  'engine_pix_step_y',
  'engine_cols',
  'engine_rows',
  'engine_ox',
  'engine_oy',
  'engine_chars_ptr',
  'engine_fg_ptr',
  'engine_bg_rgba_ptr',
  'engine_has_bg_ptr',
  'engine_preview_w',
  'engine_preview_h',
  'engine_preview_rgba_ptr',
  'engine_telemetry_ptr',
  'engine_activity_ptr',
  'engine_activity_len',
  'engine_ansi_ptr',
  'engine_text_ptr',
  'engine_cmd_msg_ptr',
  'engine_cmd_msg_len',
  'engine_cmd_action_ptr',
  'engine_cmd_action_len',
  'engine_atlas_cp_ptr',
  'engine_atlas_alloc_alpha',
  'engine_composite_ascii',
  'engine_ascii_rgba_ptr',
  'engine_ascii_rgba_w',
  'engine_ascii_rgba_h',
  'engine_set_quality_scale',
  'engine_set_preview_emotion',
  'engine_clear_preview_emotion',
  'engine_render_static',
  'engine_version_ptr',
  'engine_version_len',
];

const missing = REQUIRED_EXPORTS.filter((name) => !exportNames.has(name));
if (missing.length > 0) {
  throw new Error(`Missing required WASM exports: ${missing.join(', ')}`);
}

console.log(
  `[verify-wasm] OK: ${embedded.length} bytes, ${exportNames.size} exports, 0 imports, sha256=${embeddedSha.slice(0, 16)}...`,
);
