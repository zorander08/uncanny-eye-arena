import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const wasmTs = readFileSync('src/eye/wasmBytes.ts', 'utf8');
const b64Match = wasmTs.match(/export const WASM_BASE64 = "([A-Za-z0-9+/=]+)";/);
const shaMatch = wasmTs.match(/export const WASM_SHA256 = "([0-9a-f]{64})";/);
const lenMatch = wasmTs.match(/export const WASM_BYTE_LENGTH = (\d+);/);

assert.ok(b64Match && shaMatch && lenMatch, 'wasmBytes.ts metadata missing');
const wasmBuf = Buffer.from(b64Match[1], 'base64');
const pubBuf = readFileSync('public/wasm/uncanny_eye_unified.wasm');

test('WASM asset matches embedded wasmBytes.ts SHA-256 and has zero imports', () => {
  assert.equal(wasmBuf.length, Number(lenMatch[1]));
  const sha = createHash('sha256').update(wasmBuf).digest('hex');
  assert.equal(sha, shaMatch[1]);
  assert.equal(createHash('sha256').update(pubBuf).digest('hex'), sha);
  const mod = new WebAssembly.Module(wasmBuf);
  assert.equal(WebAssembly.Module.imports(mod).length, 0);
  const exports = WebAssembly.Module.exports(mod).map((e) => e.name);
  assert.ok(exports.length >= 68, `expected >=68 exports, got ${exports.length}`);
  assert.ok(exports.includes('engine_composite_ascii'));
  assert.ok(exports.includes('engine_export_diff_ansi'));
  assert.ok(exports.includes('engine_version_ptr'));
});

test('Large UTF-8 Cyrillic command executes safely through growable strScratch', () => {
  const mod = new WebAssembly.Module(wasmBuf);
  const inst = new WebAssembly.Instance(mod);
  const w = inst.exports;
  const ptr = w.engine_new(1977);

  // Simulate > 4500 byte Cyrillic command (would have crashed old 1024B strScratch!)
  const hugeCmd = `команда ${'глаз_тест_кириллица_'.repeat(160)}`;
  const enc = new TextEncoder();
  const dec = new TextDecoder('utf-8');
  const bytes = enc.encode(hugeCmd);
  assert.ok(bytes.length > 4500, `expected >4500 UTF-8 bytes, got ${bytes.length}`);

  const scratch = w.wasm_alloc(bytes.length);
  new Uint8Array(w.memory.buffer, scratch, bytes.length).set(bytes);
  const ok = w.engine_exec_command(ptr, scratch, bytes.length);
  w.wasm_dealloc(scratch, bytes.length);
  assert.equal(ok, 0, 'unknown Cyrillic command should safely return ok=0 without panic');
  const msgLen = w.engine_cmd_msg_len(ptr);
  assert.ok(msgLen > 0);

  // Verify valid version string
  const vp = w.engine_version_ptr();
  const vl = w.engine_version_len();
  const ver = dec.decode(new Uint8Array(w.memory.buffer, vp, vl));
  assert.ok(ver.startsWith('4.3'));

  w.engine_free(ptr);
});

test('Deterministic pixel frame renders identically in Node V8 WASM', () => {
  const mod = new WebAssembly.Module(wasmBuf);
  const runOnce = () => {
    const inst = new WebAssembly.Instance(mod);
    const w = inst.exports;
    const ptr = w.engine_new(1977);
    const cfgPtr = w.wasm_alloc(64 * 4);
    const f = new Float32Array(w.memory.buffer, cfgPtr, 64);
    f[0] = 2; // feminine
    f[1] = 3; // strongly-in-love
    f[2] = 0.95;
    f[6] = 8; // pixel
    f[25] = 1; f[26] = 1; f[27] = 1; f[28] = 1; f[29] = 1; f[30] = 1; f[31] = 1;
    f[35] = 1; f[36] = 0.56; f[37] = 255; f[38] = 76; f[39] = 148;
    f[40] = 1; f[41] = 0.95; f[44] = 1; f[45] = 1; f[50] = 1; f[51] = 1; f[53] = 1977;
    w.engine_apply_config(ptr, cfgPtr, 64);
    w.engine_render_static(ptr, 64, 24, 128, 96, 2, 4, 1.0, 0.25);
    const pw = w.engine_pix_w(ptr);
    const ph = w.engine_pix_h(ptr);
    const rgba = new Uint8Array(w.memory.buffer, w.engine_pix_rgba_ptr(ptr), pw * ph * 4).slice();
    w.wasm_dealloc(cfgPtr, 64 * 4);
    w.engine_free(ptr);
    return createHash('sha256').update(rgba).digest('hex');
  };
  const h1 = runOnce();
  const h2 = runOnce();
  assert.equal(h1, h2);
});

test('POST /api/presets REST contract & offline fallback logic', async () => {
  const calls = [];
  const mockFetch = async (url, init = {}) => {
    calls.push({ url, method: init.method || 'GET', body: init.body });
    return {
      ok: true,
      json: async () => [],
    };
  };

  const { createServer } = await import('vite');
  const server = await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
  const {PresetApiClient} = await server.ssrLoadModule('/src/eye/presetApi.ts').finally(()=>server.close());
  const makeClient = baseUrl => new PresetApiClient({baseUrl, fetchImpl:mockFetch});

  const offline = makeClient('');
  assert.equal(await offline.createPreset({ id: 'p1', name: 'Test' }), false);
  assert.equal(calls.length, 0, 'offline mode must not issue fetch calls');

  const online = makeClient('https://presets.local');
  assert.equal(await online.createPreset({ id: 'p1', name: 'Сакура' }), true);
  assert.equal(await online.deletePreset('p1'), true);
  assert.equal(calls.length, 2);
  assert.equal(calls[0].method, 'POST');
  assert.equal(calls[0].url, 'https://presets.local/api/presets');
  assert.ok(calls[0].body.includes('Сакура'));
  assert.equal(calls[1].method, 'DELETE');
});

test('Catalog files contain full unified counts and zero duplicate pixelAA ternary', () => {
  const catalog = readFileSync('src/eye/catalog.ts', 'utf8');
  assert.equal((catalog.match(/\{ id: '[^']+', index: \d+, label:/g) || []).length >= 53, true);
  assert.ok(catalog.includes('BUILTIN_PRESETS'));
  const canvasSrc = readFileSync('src/components/EyeCanvas.tsx', 'utf8');
  const canvasCodeOnly = canvasSrc.replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
  assert.ok(!/elapsed\s*<\s*14\.5/.test(canvasCodeOnly), '14.5ms cap must remain removed from render loop');
  assert.ok(!canvasCodeOnly.includes('pixelAA : cfg.pixelAA'), 'duplicate pixelAA ternary must remain fixed');
  assert.ok(canvasCodeOnly.includes("cfg.pixelMode === 'hd' && cfg.pixelSmoothing"));
});

test('Controller: all pupil shapes survive validation, frame views invalidate on memory.grow', async () => {
  const { createServer } = await import('vite');
  const server = await createServer({configFile:false,server:{middlewareMode:true, hmr:false},optimizeDeps:{noDiscovery:true}});
  try {
    const {EyeController,PUPIL_INDEX,IRIS_LIST,EMOTION_LIST,BUILTIN_PRESETS,SKIN_LIST,ORGANISM_LIST} = await server.ssrLoadModule('/src/eye/index.ts');
    const wasm = new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports;
    const ctrl = new EyeController(wasm);
    try {
      assert.equal(Object.keys(PUPIL_INDEX).length,8);
      assert.equal(SKIN_LIST.length,15);
      assert.equal(ORGANISM_LIST.length,6);
      assert.equal(IRIS_LIST.length,27);
      assert.equal(PUPIL_INDEX.expressive,7);
      assert.equal(IRIS_LIST[26].id,'celestial-jade');
      assert.equal(EMOTION_LIST.length,15);
      assert.equal(BUILTIN_PRESETS.length,16);
      assert.equal(ctrl.getConfig().renderMode,'ascii');
      assert.equal(ctrl.getConfig().colorMode,'truecolor');
      for (const pupilShape of Object.keys(PUPIL_INDEX)) {
        ctrl.setAnatomyParams({pupilShape},'feminine');
        assert.equal(ctrl.getConfig().anatomyParams.feminine.pupilShape,pupilShape);
      }
      ctrl.setConfig({renderMode:'pixel',pixelMode:'halfblock'});
      ctrl.stepAndShade(64,24,128,96,2,4,1,1/144);
      const frame = ctrl.readPixelFrame();
      assert.equal(ctrl.readPixelFrame().rgba,frame.rgba);
      wasm.memory.grow(1);
      assert.equal(frame.rgba.byteLength,0);
      assert.equal(ctrl.readPixelFrame().rgba.byteLength,64*48*4);
      ctrl.setRenderMode('ascii');
      ctrl.stepAndShade(64,24,128,96,2,4,1,1/240);
      assert.equal(ctrl.readAsciiFrame().chars,ctrl.readAsciiFrame().chars);
    } finally {ctrl.dispose()}
  } finally {await server.close()}
});

test('WASM allocation plateau after repeated resize, shade, tear and dispose', () => {
  const w = new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports;
  const cycle = () => {
    const p = w.engine_new(1977);
    w.engine_trigger_tear(p);
    for (let n=0;n<20;n++) {
      const cols=n%2?96:64;
      w.engine_step(p,1/144);
      w.engine_shade(p,cols,32,cols*4,256,4,8,1);
    }
    w.engine_free(p);
    return w.memory.buffer.byteLength;
  };
  for(let i=0;i<5;i++) cycle();
  const start=cycle();
  for(let i=0;i<24;i++) assert.equal(cycle(),start);
  console.log(`WASM plateau: ${start} bytes`);
});

test('v5: TS → WASM IDs, console, immediate paused frames (3 × 3 × 15)', async () => {
  const {createServer} = await import('vite');
  const server = await createServer({configFile:false, server:{middlewareMode:true,hmr:false}, optimizeDeps:{noDiscovery:true}});
  const {EyeController, EMOTION_INDEX, EMOTION_LIST, EMOTIONS, BUILTIN_PRESETS} = await server.ssrLoadModule('/src/eye/index.ts').finally(()=>server.close());
  const ids = 'neutral shock love strongly-in-love rage fear focus disgust sadness sleepy hunt dream curiosity suspicion awe'.split(' ');
  assert.deepEqual(EMOTION_LIST.map(e=>e.id),ids);
  const w = new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports;
  const c = new EyeController(w);
  const step = (dt=0) => c.stepAndShade(100,32,400,256,4,8,1,dt);
  const telemetry = () => new Float32Array(w.memory.buffer,w.engine_telemetry_ptr(c.ptr),16);
  try {
    c.skipBoot(); c.setPaused(true);
    for (const id of ids) {
      assert.equal(EMOTION_INDEX[id],ids.indexOf(id));
      assert.equal(c.executeCommand(`feel ${EMOTIONS[id].label.toLowerCase()} 35`).ok,true,id);
      step(); assert.equal(c.getConfig().emotion,id);
      assert.ok(Math.abs(telemetry()[10]-.35)<1e-5);
    }
    for (const anatomy of ['masculine','feminine','entity']) {
      c.setAnatomy(anatomy);
      for (const mode of ['ascii','halfblock','hd']) {
        c.setConfig(mode==='ascii'?{renderMode:'ascii'}:{renderMode:'pixel',pixelMode:mode});
        const hashes = new Set();
        for (const id of ids) {
          c.setEmotion(id,{intensity:0.95}); step();
          assert.equal(telemetry()[9],EMOTION_INDEX[id]);
          const pixels = mode==='ascii'?c.readAsciiFrame().chars:c.readPixelFrame().rgba;
          hashes.add(createHash('sha256').update(pixels).digest('hex'));
        }
        assert.equal(hashes.size,15,`${anatomy}/${mode}`);
      }
    }
    for (const preset of BUILTIN_PRESETS) {
      c.applyPreset(preset.id); step(); assert.equal(telemetry()[9],EMOTION_INDEX[preset.emotion]);
    }
    c.setConfig({emotion:'strongly-in-love',intensity:1});step();
    const heart = telemetry()[12]; c.setIntensity(.1);step();assert.ok(telemetry()[12]<heart*.2);
    c.setPaused(false); c.setConfig({emotion:'fear',autoReturn:true,speed:3,intensity:.8});
    for(let i=0;i<900;i++) {
      if(i%10===0)c.setAnatomy(i%20?'masculine':'entity');
      c.stepAndShade(12,6,48,48,4,8,1,.05);
      if(i===90)assert.equal(c.getConfig().emotion,'fear');
    }
    assert.equal(c.getConfig().emotion,'neutral');
  } finally { c.dispose(); }
});

test('v5 migrates untouched masculine defaults without overwriting custom looks', async () => {
  const {createServer} = await import('vite');
  const server = await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
  const {loadSavedConfig} = await server.ssrLoadModule('/src/eye/storage.ts').finally(()=>server.close());
  const previous=Object.getOwnPropertyDescriptor(globalThis,'localStorage');
  const masculine={lashLength:.72, lashDensity:.9, lashCurl:.36, eyelinerWeight:1};
  try {
    Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:key=>
      key==='uncanny-eye:config:v4'?JSON.stringify({anatomyParams:{masculine}}):null}});
    assert.equal(loadSavedConfig().anatomyParams.masculine.eyelinerWeight,0);
    masculine.lashLength=.55;
    assert.equal(loadSavedConfig().anatomyParams.masculine.lashLength,.55);
    assert.equal(loadSavedConfig().anatomyParams.masculine.eyelinerWeight,1);
  } finally {
    if(previous) Object.defineProperty(globalThis,'localStorage',previous);
    else delete globalThis.localStorage;
  }
});

test('v6: Hunter HD pair distances after spatial averaging',async()=>{
  const {createServer}=await import('vite');
  const server=await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
  const {EyeController,EMOTION_LIST}=await server.ssrLoadModule('/src/eye/index.ts').finally(()=>server.close());
  const c=new EyeController(new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports);
  try {
    c.applyPreset('masc-steel');c.setConfig({pixelMode:'hd',renderMode:'pixel'});c.skipBoot();c.setPaused(true);
    const frames=new Map();
    for(const {id} of EMOTION_LIST){
      c.setEmotion(id,{intensity:1});c.stepAndShade(144,54,576,324,4,6,1,0);
      const {rgba}=c.readPixelFrame();assert.equal(rgba.length,320*180*4);
      const thumbnail=[];
      for(let y=20;y<156;y+=4)for(let x=48;x<272;x+=4){
        let l=0;
        for(let j=0;j<4;j++)for(let i=0;i<4;i++){
          const k=4*((y+j)*320+x+i);l+=rgba[k]+2*rgba[k+1]+rgba[k+2];
        }
        thumbnail.push(l/64);
      }
      for(const [name,other] of frames){
        const rms=Math.sqrt(other.reduce((sum,v,i)=>sum+(v-thumbnail[i])**2,0)/other.length);
        assert.ok(rms>8,`${id}/${name}: RMS ${rms}`);
      }
      frames.set(id,thumbnail);
    }
  } finally {c.dispose()}
});

test('v7: low-resolution Hunter ASCII separates all expressions without skin speckle', async () => {
  const {createServer}=await import('vite');
  const server=await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
  const {EyeController,EMOTION_LIST}=await server.ssrLoadModule('/src/eye/index.ts').finally(()=>server.close());
  const c=new EyeController(new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports);
  try {
    c.applyPreset('masc-steel');c.setRenderMode('ascii');c.skipBoot();c.setPaused(true);
    const frames=new Map();
    for(const {id} of EMOTION_LIST){
      c.setEmotion(id,{intensity:1});c.stepAndShade(96,30,576,360,6,12,1,0);
      const {cols,rows,chars}=c.readAsciiFrame();
      assert.equal(cols*rows,2880);
      for(const [other,prev] of frames) {
        const diff=chars.reduce((n,v,i)=>n+Number(v!==prev[i]),0);
        assert.ok(diff>45,`${id}/${other}: ${diff} cells`);
      }
      if(id==='neutral') {
        const field=String.fromCodePoint(...chars.slice(cols*21,cols*26));
        assert.ok(new Set(field).size<=8,field);
        assert.ok(field.trim().length>0);
      }
      frames.set(id,chars.slice());
    }
    assert.equal(frames.size,15);
  } finally {c.dispose()}
});

test('V8: validated motion round trip, WASM stagger and live changes',async()=>{
 const {createServer}=await import('vite');
 const server=await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
 const {EyeController,sanitizeConfig}=await server.ssrLoadModule('/src/eye/index.ts').finally(()=>server.close());
 const old=sanitizeConfig({emotion:'love'});assert.equal(old.motion.duration,480);
 const invalid=sanitizeConfig({motion:{duration:-3,gazeK:NaN,mass:'x'}});
 assert.equal(invalid.motion.duration,100);assert.equal(invalid.motion.gazeK,480);
 const w=new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports;
 const c=new EyeController(w);
 try{
 c.skipBoot();c.setConfig({motion:{...old.motion,stagger:120,pupil:4}});
 c.setEmotion('strongly-in-love',{intensity:1});
 const step=()=>c.stepAndShade(20,10,120,120,6,12,1,.01);
 const heart=()=>new Float32Array(w.memory.buffer,w.engine_telemetry_ptr(c.ptr),16)[12];
 for(let i=0;i<20;i++)step();assert.equal(heart(),0);
 c.setConfig({motion:{...old.motion,stagger:0,pupil:0,duration:200}});
 for(let i=0;i<20;i++)step();assert.ok(heart()>.4);
 const cfg=JSON.stringify(c.getConfig());assert.deepEqual(sanitizeConfig(JSON.parse(cfg)).motion,c.getConfig().motion);
 c.executeCommand('emotion love 73');assert.ok(Math.abs(c.getConfig().intensity-.73)<1e-5);
 const preset=c.savePreset('Test');c.setConfig({motion:old.motion});c.applyPreset(preset.id);assert.equal(c.getConfig().motion.duration,200);
 }finally{c.dispose()}
});

test('Fresh feminine ASCII defaults never overwrite a v5 profile without migration flags', async () => {
  const { createServer } = await import('vite');
  const server = await createServer({ configFile:false, server:{ middlewareMode:true, hmr:false }, optimizeDeps:{ noDiscovery:true } });
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  try {
    const { loadSavedConfig, sanitizeConfig } = await server.ssrLoadModule('/src/eye/storage.ts');
    assert.equal(sanitizeConfig({}).anatomy, 'feminine');
    assert.equal(sanitizeConfig({}).renderMode, 'ascii');
    const saved = { anatomy:'masculine', renderMode:'pixel', zoom:1.25 };
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{
      getItem: key => key === 'uncanny-eye:config:v5' ? JSON.stringify(saved) : null,
    }});
    const actual = loadSavedConfig();
    for (const [key, value] of Object.entries(saved)) assert.equal(actual[key], value);
  } finally {
    if (previous) Object.defineProperty(globalThis, 'localStorage', previous);
    else delete globalThis.localStorage;
    await server.close();
  }
});

test('Transparent WASM compositor fills optics, not the skin ellipse, even with an empty ink mask', async () => {
  const { createServer } = await import('vite');
  const server = await createServer({configFile:false,server:{middlewareMode:true,hmr:false},optimizeDeps:{noDiscovery:true}});
  const {EyeController} = await server.ssrLoadModule('/src/eye/index.ts').finally(() => server.close());
  const ctrl = new EyeController(new WebAssembly.Instance(new WebAssembly.Module(wasmBuf)).exports);
  try {
    ctrl.applyPreset('fem-cerulean');
    ctrl.skipBoot();
    ctrl.stepAndShade(96,60,384,384,4,6.4,1,1/60);
    const codepoints = Uint32Array.from(new Set(ctrl.readAsciiFrame().chars));
    ctrl.uploadGlyphAtlas({cellW:4,cellH:6,codepoints,alpha:new Uint8Array(codepoints.length*24),key:'blank'});
    for (const transparent of [true, false, true]) {
      const {w,h,rgba} = ctrl.compositeAscii(false, transparent);
      const alpha = (x,y) => rgba[(Math.floor(y*h)*w+Math.floor(x*w))*4+3];
      assert.equal(alpha(.5,.5),255);
      assert.equal(alpha(.5,.31),transparent ? 0 : 255);
      assert.equal(alpha(.01,.01),transparent ? 0 : 255);
    }
  } finally {ctrl.dispose()}
});
