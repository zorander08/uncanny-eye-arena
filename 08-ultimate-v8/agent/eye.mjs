#!/usr/bin/env node
// UNCANNY EYE agent CLI — small wrapper around eye-daemon HTTP API.
// Usage: node agent/eye.mjs <command> [...args]
// Env: UNCANNY_EYE_AGENT_PORT (default 47822)
const PORT = process.env.UNCANNY_EYE_AGENT_PORT || '47822';
const BASE = process.env.UNCANNY_EYE_AGENT_URL || `http://127.0.0.1:${PORT}`;

async function get(path) {
  const r = await fetch(BASE + path);
  const j = await r.json();
  if (!r.ok) throw new Error(j.error || `HTTP ${r.status}`);
  return j;
}
async function post(path, body) {
  const r = await fetch(BASE + path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  const j = await r.json();
  if (!r.ok) throw new Error(j.error || `HTTP ${r.status}`);
  return j;
}
function print(v) {
  console.log(typeof v === 'string' ? v : JSON.stringify(v, null, 2));
}
const [cmd, ...args] = process.argv.slice(2);
try {
  switch (cmd) {
    case undefined:
    case 'help':
    case '--help':
      print(`UNCANNY EYE agent CLI (${BASE})
  state | status                         текущее состояние
  manifest                               каталог эмоций/пресетов/состояний
  set-state <state> [intensity]          idle|listening|thinking|coding|speaking|success|error|sleep
  emotion <name> [intensity]             задать эмоцию
  intensity <0..1>                       интенсивность
  pulse <emotion> [intensity] [ms]       эмоциональный импульс
  look <x> <y> [space] [speed]           взгляд (normalized|screen|window)
  blink [count] [speed]                  моргнуть
  tear [level] [rate] | startle [intensity] | poke
  preset <id>                            применить пресет
  appearance '<json>'                    anatomy/iris/skin/organism/render/pupil_shape
  motion '<json>'                        настройки анимации (частичный объект)
  sequence '<json>'                      шаги последовательности (массив)
  interrupt [soft|hard] [fallback]       прервать последовательность
  reset                                  сброс в idle
  raw '<json>'                           произвольная команда`);
      break;
    case 'state':
    case 'status': print(await get('/state')); break;
    case 'manifest': print(await get('/manifest')); break;
    case 'set-state': print(await post('/command', { cmd: 'set_state', state: args[0], ...(args[1] ? { intensity: Number(args[1]) } : {}) })); break;
    case 'emotion': print(await post('/command', { cmd: 'set_emotion', emotion: args[0], ...(args[1] !== undefined ? { intensity: Number(args[1]) } : {}) })); break;
    case 'intensity': print(await post('/command', { cmd: 'set_intensity', intensity: Number(args[0]) })); break;
    case 'pulse': print(await post('/command', { cmd: 'pulse', emotion: args[0], ...(args[1] ? { intensity: Number(args[1]) } : {}), ...(args[2] ? { duration_ms: Number(args[2]) } : {}) })); break;
    case 'look': print(await post('/command', { cmd: 'look_at', x: Number(args[0] ?? 0), y: Number(args[1] ?? 0), space: args[2] || 'normalized', speed: Number(args[3] ?? 1) })); break;
    case 'blink': print(await post('/command', { cmd: 'blink', ...(args[0] ? { count: Number(args[0]) } : {}), ...(args[1] ? { speed: Number(args[1]) } : {}) })); break;
    case 'tear': print(await post('/command', { cmd: 'tear', ...(args[0] ? { level: Number(args[0]) } : {}) })); break;
    case 'startle': print(await post('/command', { cmd: 'startle', ...(args[0] ? { intensity: Number(args[0]) } : {}) })); break;
    case 'poke': print(await post('/command', { cmd: 'poke' })); break;
    case 'preset': print(await post('/command', { cmd: 'set_preset', preset: args[0] })); break;
    case 'appearance': print(await post('/command', { cmd: 'set_appearance', ...JSON.parse(args[0] || '{}') })); break;
    case 'motion': print(await post('/command', { cmd: 'set_motion', motion: JSON.parse(args[0] || '{}') })); break;
    case 'sequence': print(await post('/command', { cmd: 'play_sequence', sequence_id: 'cli-sequence', steps: JSON.parse(args[0] || '[]') })); break;
    case 'interrupt': print(await post('/command', { cmd: 'interrupt', mode: args[0] || 'hard', ...(args[1] ? { fallback_state: args[1] } : {}) })); break;
    case 'reset': print(await post('/command', { cmd: 'reset' })); break;
    case 'raw': print(await post('/command', JSON.parse(args[0] || '{}'))); break;
    default: throw new Error(`unknown command "${cmd}" (try --help)`);
  }
} catch (e) {
  console.error(String(e.message || e));
  process.exit(1);
}
