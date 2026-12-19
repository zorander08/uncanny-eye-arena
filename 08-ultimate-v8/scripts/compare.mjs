import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';

// Optional argument: reference WASM. Without it summarize the saved runs only.
const baseline = process.argv[2];
const versions = [4,5];
const reports = {4:[],5:[]};
for(let i=1;i<=5;i++) {
  for(const v of i%2 ? versions : [5,4]) {
    const path = `benchmarks/v${v}-${i}.json`;
    if(baseline) execFileSync(process.execPath,['scripts/bench-wasm.mjs'],{
      env:{...process.env,EYE_REPORT:path,EYE_WASM:resolve(v===4?baseline:'public/wasm/uncanny_eye_unified.wasm')},stdio:'inherit'
    });
    reports[v].push(JSON.parse(readFileSync(path,'utf8')));
  }
}
const summary = {};
for(const v of versions) {
  const runs=reports[v];
  const median = pick=>runs.map(pick).sort((a,b)=>a-b)[2];
  for(const run of runs) {
    assert.equal(run.sha256,runs[0].sha256);
    assert.equal(run.runtime,reports[4][0].runtime);
    assert.deepEqual(run.scenarios.map(s=>s.scenario),reports[4][0].scenarios.map(s=>s.scenario));
  }
  for(const [i,row] of runs[0].scenarios.entries()) {
    const entry=summary[row.scenario]??={};
    for(const key of ['p50Ms','avgMs','p95Ms'])entry[`v${v}_${key}`]=median(run=>run.scenarios[i][key]);
  }
  for(const name of ['compositeAscii960x624','animatedAscii960x624']) {
    const entry=summary[name]??={};
    entry[`v${v}_avgMs`]=median(run=>run[name].avgMs);
    entry[`v${v}_p95Ms`]=median(run=>run[name].p95Ms);
  }
}
writeFileSync('benchmarks/comparison.json', JSON.stringify(summary,null,2)+'\n');
console.table(summary);
