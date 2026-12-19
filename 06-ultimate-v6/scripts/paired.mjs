// Run both binaries through exactly the same JS driver, reversing order on run 2.
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
const baseline=process.argv[2];
if(!baseline)throw Error('Expected path to v5 WASM');
const cases=new Map();
for(let run=1;run<=3;run++)for(const v of run===2?[6,5]:[5,6]){
  const out=`benchmarks/paired-${v}-${run}.json`;
  execFileSync(process.execPath,['scripts/bench-wasm.mjs'],{env:{...process.env,EYE_WASM:v===5?baseline:'public/wasm/uncanny_eye_unified.wasm',EYE_REPORT:out}});
  const r=JSON.parse(readFileSync(out,'utf8'));
  for(const {scenario,p50Ms,p95Ms} of [...r.scenarios,...['compositeAscii960x624','animatedAscii960x624'].map(scenario=>({scenario,...r[scenario]}))]){
    if(!cases.has(scenario))cases.set(scenario,{scenario,v5p50:[],v5p95:[],v6p50:[],v6p95:[]});
    const c=cases.get(scenario);c[`v${v}p50`].push(p50Ms);c[`v${v}p95`].push(p95Ms);
  }
}
const summary=[...cases.values()].map(c=>Object.fromEntries(Object.entries(c).map(([key,x])=>[key,Array.isArray(x)?x.sort((a,b)=>a-b)[1]:x])));
writeFileSync('benchmarks/paired.json',JSON.stringify(summary,null,2));console.table(summary);
