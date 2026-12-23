#!/usr/bin/env node
// Benchmark harness for the local Qwen4-35B-A3B / PolyStrata server.
// Usage: node scripts/bench-qwen4.mjs [--url http://127.0.0.1:8080/v1] [--model qwen4-35b-a3b-ud-iq3_xxs] [--runs 2]
// Env: UNCANNY_POLYSTRATA_URL, UNCANNY_POLYSTRATA_API_KEY, UNCANNY_POLYSTRATA_MODEL

const args = process.argv.slice(2);
function arg(name, fallback) {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback;
}
const base = (arg('--url', process.env.UNCANNY_POLYSTRATA_URL || 'http://127.0.0.1:8080/v1')).replace(/\/+$/, '');
const model = arg('--model', process.env.UNCANNY_POLYSTRATA_MODEL || 'qwen4-35b-a3b-ud-iq3_xxs');
const key = process.env.UNCANNY_POLYSTRATA_API_KEY || process.env.UNCANNY_LOCAL_API_KEY || 'local';
const runs = Math.max(1, Number(arg('--runs', '2')));

const scenarios = [
  { name: 'short_ru', messages: [{ role: 'user', content: 'Ответь одним коротким предложением по-русски: ты работаешь?' }], tools: false, max_tokens: 64 },
  { name: 'tool_call', messages: [{ role: 'user', content: 'Создай в workspace файл notes.txt с текстом "hello" и прочитай его. Используй инструменты.' }], tools: true, max_tokens: 256 },
  { name: 'code_reasoning', messages: [{ role: 'user', content: 'Напиши функцию на Rust, которая считает сумму цифр строки, и коротко объясни.' }], tools: false, max_tokens: 320 },
];

async function health() {
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), 2500);
  try {
    const r = await fetch(`${base}/models`, { signal: ctrl.signal, headers: { Authorization: `Bearer ${key}` } });
    if (!r.ok) return { ok: false, error: `HTTP ${r.status}` };
    const data = await r.json().catch(() => ({}));
    const list = Array.isArray(data.data) ? data.data : Array.isArray(data.models) ? data.models : [];
    return { ok: true, count: list.length };
  } catch (e) {
    return { ok: false, error: e?.cause?.code || e?.name || String(e) };
  } finally {
    clearTimeout(timer);
  }
}

async function call(scenario) {
  const body = { model, messages: scenario.messages, temperature: 0.7, max_tokens: scenario.max_tokens, stream: false };
  if (scenario.tools) {
    body.tools = [{ type: 'function', function: { name: 'fs_write', description: 'Write a workspace file', parameters: { type: 'object', properties: { path: { type: 'string' }, content: { type: 'string' } }, required: ['path', 'content'] } } }];
    body.tool_choice = 'auto';
  }
  const started = performance.now();
  const r = await fetch(`${base}/chat/completions`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${key}` },
    body: JSON.stringify(body),
  });
  const text = await r.text();
  const ms = performance.now() - started;
  if (!r.ok) throw new Error(`HTTP ${r.status}: ${text.slice(0, 120)}`);
  let data = {};
  try { data = JSON.parse(text); } catch {}
  const msg = data?.choices?.[0]?.message || {};
  const usage = data?.usage || {};
  return {
    ms,
    model: data?.model || model,
    chars: (msg.content || '').length,
    toolCalls: Array.isArray(msg.tool_calls) ? msg.tool_calls.length : 0,
    completionTokens: usage.completion_tokens || 0,
    tokPerSec: usage.completion_tokens && ms > 0 ? (usage.completion_tokens / (ms / 1000)) : 0,
  };
}

function stats(values) {
  const s = [...values].sort((a, b) => a - b);
  const avg = s.reduce((a, b) => a + b, 0) / s.length;
  return { avg, p50: s[Math.floor(s.length / 2)], min: s[0], max: s[s.length - 1] };
}

const h = await health();
if (!h.ok) {
  console.error(`Qwen4/PolyStrata offline at ${base}: ${h.error}`);
  console.error('Start the PolyStrata server (strata-poly) and re-run: node scripts/bench-qwen4.mjs');
  process.exit(2);
}
console.log(`Server: ${base} (models: ${h.count}), model: ${model}, runs: ${runs}`);

for (const scenario of scenarios) {
  const rows = [];
  let error = '';
  for (let i = 0; i < runs; i++) {
    try {
      rows.push(await call(scenario));
    } catch (e) {
      error = e.message;
      break;
    }
  }
  if (error && !rows.length) {
    console.log(`${scenario.name.padEnd(16)} ERROR ${error}`);
    continue;
  }
  const st = stats(rows.map((r) => r.ms));
  const tok = stats(rows.map((r) => r.tokPerSec).filter((x) => x > 0));
  const tc = rows.reduce((a, r) => a + r.toolCalls, 0);
  console.log(
    `${scenario.name.padEnd(16)} avg ${st.avg.toFixed(0)} ms  p50 ${st.p50.toFixed(0)}  min ${st.min.toFixed(0)}  max ${st.max.toFixed(0)}` +
      (tok.avg ? `  ~${tok.avg.toFixed(1)} tok/s` : '') +
      (scenario.tools ? `  tool_calls=${tc}` : '')
  );
}
