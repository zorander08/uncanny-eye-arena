import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  args: ['--no-sandbox', '--disable-gpu'],
});
const results = [];
try {
  for (const version of ['V7', 'V8']) {
    const p = await browser.newPage({ viewport: { width: 1440, height: 900 }, offline: true });
    await p.addInitScript(() => {
      const native = window.requestAnimationFrame.bind(window);
      let drew = false;
      const draw = CanvasRenderingContext2D.prototype.drawImage;
      CanvasRenderingContext2D.prototype.drawImage = function (...args) {
        if (this.canvas.width === 960) drew = true;
        return draw.apply(this, args);
      };
      window.requestAnimationFrame = (fn) =>
        native((t) => {
          drew = false;
          const start = performance.now();
          fn(t);
          if (drew) window.samples?.push([t, performance.now() - start]);
        });
    });
    await p.goto(pathToFileURL(resolve(version === 'V7' ? process.argv[2] : 'dist/index.html')).href);
    await p.waitForSelector('.viewport canvas');
    await p.addStyleTag({
      content: '.viewport{flex:none!important;width:962px!important;height:542px!important}',
    });
    await p.waitForFunction(() => document.querySelector('.viewport canvas').width === 960);
    for (const scene of ['base', 'micro', 'rapid', 'stress'])
      for (const mode of ['ASCII', 'Pixel', 'HD']) {
        const metrics = await p.evaluate(
          async ({ scene, mode }) => {
            const api = window.__UNCANNY_EYE__;
            const stress = scene === 'stress';
            api.setAnatomy(stress ? 'entity' : 'masculine');
            api.setConfig({
              renderMode: mode === 'ASCII' ? 'ascii' : 'pixel',
              pixelMode: mode === 'Pixel' ? 'halfblock' : 'hd',
              pixelSmoothing: true,
              emotion: scene === 'micro' ? 'fear' : stress ? 'rage' : 'neutral',
              intensity: 1,
              autonomous: true,
              showSpores: stress,
              showFilaments: stress,
              density: stress ? 1.7 : 1,
              organicity: scene === 'base' ? 0.74 : 1.4,
              microTremor: true,
              microRestless: true,
              seed: 1977,
            });
            const next = () => new Promise((resolve) => requestAnimationFrame(resolve));
            window.samples = [];
            for (let i = 0; i < 400 && window.samples.length < 101; i++) {
              if ((scene === 'rapid' || stress) && i % 4 === 0) api.setEmotion(api.emotions[(i / 4) % 15], 1);
              if (stress && i % 12 === 0) api.triggerTear();
              await next();
            }
            const times = window.samples.slice(20, 101);
            if (times.length !== 81) throw Error(`Missing frames: ${times.length}`);
            const stats = (a) => {
              a.sort((a, b) => a - b);
              const avg = a.reduce((s, v) => s + v, 0) / a.length;
              return {
                mean: +avg.toFixed(2),
                p50: +a[39].toFixed(2),
                p95: +a[75].toFixed(2),
                fps: +(1000 / avg).toFixed(1),
              };
            };
            return {
              interval: stats(times.slice(1).map(([t], i) => t - times[i][0])),
              render: stats(times.slice(1).map((t) => t[1])),
            };
          },
          { mode, scene },
        );
        const row = { version, scene, mode, ...metrics };
        results.push(row);
        console.log(JSON.stringify(row));
        writeFileSync(
          'benchmarks/studio-v8.json',
          JSON.stringify({ browser: browser.version(), size: [960, 540], warmup: 20, n: 80, results }, null, 2),
        );
      }
    await p.close();
  }
} finally {
  await browser.close();
}
