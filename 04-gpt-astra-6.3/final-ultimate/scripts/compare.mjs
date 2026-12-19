import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('../', import.meta.url));
const dirs = process.argv.slice(2);
if (dirs.length !== 2) throw new Error('Usage: node scripts/compare.mjs <01 folder> <03 folder>');
const names = ['baseline-01', 'baseline-03', 'results'];
const files = [...dirs, root].map((dir) => resolve(dir, 'public/wasm/uncanny_eye_unified.wasm'));
const dest = join(root, 'benchmarks');
mkdirSync(join(dest, 'runs'), { recursive: true });
const series = [[], [], []];
for (let round = 0; round < 3; round++) {
  for (let j = 0; j < 3; j++) {
    const i = (round + j) % 3;
    const report = join(dest, 'runs', `${names[i]}-${round + 1}.json`);
    console.log(`Round ${round + 1}: ${names[i]}`);
    execFileSync(process.execPath, ['scripts/bench-wasm.mjs'], {
      cwd: root,
      env: { ...process.env, EYE_WASM: files[i], EYE_REPORT: report },
    });
    const result = JSON.parse(readFileSync(report, 'utf8'));
    if (!round) writeFileSync(join(dest, `${names[i]}.json`), JSON.stringify(result, null, 2));
    series[i].push([
      ...result.scenarios,
      { scenario: 'composite_static', ...result.compositeAscii960x624 },
      { scenario: 'composite_live', ...result.animatedAscii960x624 },
    ]);
  }
}
const median = (values) => values.sort((a, b) => a - b)[1];
const rows = series[2][0].map(({ scenario }, index) => {
  const samples = series.map((runs) => runs.map((run) => run[index]));
  for (const group of samples) {
    for (const item of group) {
      assert.equal(item.scenario, scenario);
      assert.equal(item.digest, group[0].digest);
      assert.equal(item.misses ?? 0, 0);
    }
  }
  // HD intentionally includes additional subpixel tests on both sides of the eyelid.
  if (!scenario.includes('_hd_')) assert.equal(samples[1][0].digest, samples[2][0].digest);
  const values = samples.map((items) => ({
    avg: median(items.map((i) => i.avgMs)),
    p95: median(items.map((i) => i.p95Ms)),
  }));
  return { scenario, values, speedups: values.slice(0, 2).map((v) => +(v.avg / values[2].avg).toFixed(2)) };
});
writeFileSync(join(dest, 'comparison.json'), JSON.stringify(rows, null, 2));
for (const r of rows) console.log(r.scenario, ...r.values.map((v) => `${v.avg}/${v.p95}`), ...r.speedups);
