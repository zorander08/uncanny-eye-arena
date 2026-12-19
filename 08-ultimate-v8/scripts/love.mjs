import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  args: ['--no-sandbox', '--disable-gpu'],
});
const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
let encoded = '';
for (const [i, path] of [process.argv[2], 'dist/index.html'].entries()) {
  await p.goto(pathToFileURL(resolve(path)).href);
  await p.waitForSelector('.viewport canvas');
  await p.addStyleTag({
    content: '.viewport{flex:none!important;width:922px!important;height:542px!important}',
  });
  encoded = await p.evaluate(
    async ({ i, encoded }) => {
      const api = window.__UNCANNY_EYE__;
      api.setPaused(true);
      const c = document.createElement('canvas');
      c.width = 930;
      c.height = 600;
      const ctx = c.getContext('2d');
      if (i) {
        const img = new Image();
        img.src = encoded;
        await img.decode();
        ctx.drawImage(img, 0, 0);
      }
      ctx.fillStyle = '#111018';
      ctx.fillRect(0, i * 300, 930, 300);
      ctx.fillStyle = '#eee';
      ctx.font = '16px sans-serif';
      for (const [x, v] of (i ? [0, 0.5, 1] : [0, 0.5, 0.7]).entries()) {
        api.setEmotion('love', v);
        await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        const cv = document.querySelector('.viewport canvas');
        ctx.drawImage(cv, 140, 65, 640, 410, x * 310, i * 300 + 40, 310, 200);
        ctx.fillText(`V${7 + i} Love ${v * 100}%`, x * 310 + 12, i * 300 + 27);
      }
      return c.toDataURL();
    },
    { encoded, i },
  );
}
writeFileSync('visual/love.png', Buffer.from(encoded.split(',')[1], 'base64'));
await browser.close();
