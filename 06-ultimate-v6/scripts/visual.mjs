import { mkdirSync, writeFileSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({executablePath:process.env.CHROME_BIN, args:['--no-sandbox','--disable-dev-shm-usage']});
mkdirSync('visual',{recursive:true});
try {
  const page = await browser.newPage({ viewport:{width:1440,height:900}, offline:true });
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto(pathToFileURL(resolve('dist/index.html')).href);
  await page.waitForSelector('.viewport canvas',{timeout:8000});
  await page.evaluate(()=>document.fonts.ready);
  await page.waitForFunction(()=>window.__UNCANNY_EYE__?.getTelemetry().cols>0);
  await page.screenshot({path:'visual/desktop.png'});
  const models=['masculine','feminine','entity'];
  const modes=['ASCII','Pixel','HD'];
  for(const anatomy of models) {
    const data = await page.evaluate(async ({anatomy,modes})=>{
      const eye=window.__UNCANNY_EYE__;
      eye.setPaused(true);
      eye.setAnatomy(anatomy);
      eye.setConfig({colorMode:'truecolor', intensity:0.95,organism:'abyssal',iris:{masculine:'steel',feminine:'cerulean-aria',entity:'ochre'}[anatomy]});
      eye.resetAnatomy(anatomy);
      const ids='neutral shock fear rage disgust sadness love strongly-in-love focus sleepy hunt dream curiosity suspicion awe'.split(' ');
      const cv=document.querySelector('.viewport canvas');
      const sheet=document.createElement('canvas');sheet.width=1200;sheet.height=15*250;
      const ctx=sheet.getContext('2d');ctx.fillStyle='#13131c';ctx.fillRect(0,0,sheet.width,sheet.height);
      ctx.font='600 16px Manrope';ctx.fillStyle='#dcd4ff';
      const frame=()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
      for(const [x,mode] of modes.entries()) {
        document.querySelectorAll('.displayChoice button')[x].click();
        const seen=new Set();
        for (const [y,id] of ids.entries()) {
          const btn=document.querySelectorAll('.expressions button')[y];btn.click();await frame();
          if(eye.getConfig().emotion!==id || btn.getAttribute('aria-pressed')!=='true')throw Error(id);
          seen.add(cv.toDataURL('image/jpeg',.7));
          ctx.fillText(`${anatomy}  /  ${mode}  ·  ${btn.textContent}`,x*400+12,y*250+24);
          const height=220*cv.width/390;
          ctx.drawImage(cv,0,(cv.height-height)/2,cv.width,height,x*400+5,y*250+30,390,220);
        }
        if(seen.size!==15) throw Error(`${anatomy}/${mode}: ${seen.size}`);
      }
      const comparison = window.comparison ??= document.createElement('canvas');
      if (anatomy === 'masculine') { comparison.width=1200; comparison.height=750; }
      comparison.getContext('2d').drawImage(sheet,0,0,1200,250,0,250*['masculine','feminine','entity'].indexOf(anatomy),1200,250);
      return sheet.toDataURL('image/jpeg',.94).split(',')[1];
    },{anatomy,modes});
    writeFileSync(`visual/${anatomy}.jpg`,Buffer.from(data,'base64'));
    console.log(anatomy,'45/45');
  }
  const comparison=await page.evaluate(async base=>{
    const before=new Image();before.src=base;await before.decode();
    const board=document.createElement('canvas');board.width=2424;board.height=812;
    const ctx=board.getContext('2d');ctx.fillStyle='#0c1017';ctx.fillRect(0,0,2424,812);
    ctx.font='bold 24px Manrope';ctx.fillStyle='#95a4ba';ctx.fillText('05    /    ULTIMATE V5',20,39);
    ctx.fillStyle='#79d4ff';ctx.fillText('06    /    ULTIMATE V6     ·     HUNTER',1244,39);
    ctx.drawImage(before,0,62);ctx.drawImage(window.comparison,1224,62);
    return board.toDataURL('image/jpeg',.95).split(',')[1];
  },'data:image/jpeg;base64,'+readFileSync('art/v5.jpg').toString('base64'));
  writeFileSync('visual/comparison.jpg',Buffer.from(comparison,'base64'));
  await page.evaluate(()=>{const eye=window.__UNCANNY_EYE__;eye.applyPreset('masc-steel');eye.setEmotion('neutral');eye.setConfig({pixelMode:'hd',intensity:.9});});
  for(const width of [1280,1024,900,768,390,320]) {
    await page.setViewportSize({width,height:844});await page.waitForTimeout(150);
    if(width===390)await page.screenshot({path:'visual/mobile.png',fullPage:true});
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
  }
  assert.deepEqual(errors,[]);
} finally {await browser.close()}
