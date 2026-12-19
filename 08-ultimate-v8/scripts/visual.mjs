import { mkdirSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  args: ['--no-sandbox', '--disable-dev-shm-usage'],
});
mkdirSync('visual', { recursive: true });
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, offline: true });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(pathToFileURL(resolve('dist/index.html')).href);
  await page.waitForSelector('.viewport canvas', { timeout: 8000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => window.__UNCANNY_EYE__?.getTelemetry().cols > 0);
  await page.waitForTimeout(850);
  await page.screenshot({ path: 'visual/desktop.png' });
  await page.locator('.inspector').screenshot({ path: 'visual/animation-panel.png' });
  const v7 = await browser.newPage({ viewport: { width: 1440, height: 900 }, offline: true });
  await v7.goto(pathToFileURL(resolve(process.argv[2] || '../07-ultimate-v7/dist/index.html')).href);
  await v7.waitForSelector('.viewport canvas');
  await v7.waitForTimeout(600);
  const old = await v7.screenshot({ type: 'jpeg', quality: 92 });
  await v7.close();
  const now = await page.screenshot({ type: 'jpeg', quality: 92 });
  const board = await page.evaluate(
    async (imgs) => {
      const cv = document.createElement('canvas');
      cv.width = 2880;
      cv.height = 900;
      for (const [i, url] of imgs.entries()) {
        const img = new Image();
        img.src = url;
        await img.decode();
        cv.getContext('2d').drawImage(img, i * 1440, 0);
      }
      return cv.toDataURL('image/jpeg', 0.94).split(',')[1];
    },
    [old, now].map((b) => 'data:image/jpeg;base64,' + b.toString('base64')),
  );
  writeFileSync('visual/comparison.jpg', Buffer.from(board, 'base64'));
  const tab = async (name) => page.locator('.panelTabs').getByText(name, { exact: true }).click();
  const more = async (name) => {
    await page.locator('.more>button').click();
    await page.locator('.more>div').getByText(name, { exact: true }).click();
  };
  await more('Метрики');
  await page.waitForTimeout(800);
  await page.screenshot({ path: 'visual/performance.png' });
  await tab('Эмоции');
  await page.screenshot({ path: 'visual/dashboard.png' });
  const transition = await page.evaluate(async () => {
    const api = window.__UNCANNY_EYE__,
      src = document.querySelector('.viewport canvas'),
      cv = document.createElement('canvas');
    cv.width = 1500;
    cv.height = 900;
    const ctx = cv.getContext('2d');
    ctx.fillStyle = '#18161f';
    ctx.fillRect(0, 0, 1500, 900);
    ctx.font = '16px Manrope';
    ctx.fillStyle = '#e2d8ff';
    api.setConfig({ autonomous: false });
    api.setIntensity(1);
    for (const [i, name] of ['shock', 'rage', 'love'].entries()) {
      const start = performance.now();
      api.setEmotion(name);
      for (const [j, delay] of [0, 90, 180, 330, 760].entries()) {
        while (performance.now() - start < delay) await new Promise((r) => requestAnimationFrame(r));
        ctx.drawImage(src, 300 * j, i * 300 + 55, 300, 190);
        ctx.fillText(`${name} · ${Math.round(performance.now() - start)} ms`, 300 * j + 16, i * 300 + 40);
      }
    }
    return cv.toDataURL().split(',')[1];
  });
  writeFileSync('visual/animation-transitions.png', Buffer.from(transition, 'base64'));
  const models = ['masculine', 'feminine', 'entity'];
  const modes = ['ASCII', 'Pixel', 'HD'];
  for (const anatomy of models) {
    const data = await page.evaluate(
      async ({ anatomy, modes }) => {
        const eye = window.__UNCANNY_EYE__;
        eye.setPaused(true);
        eye.setAnatomy(anatomy);
        eye.setConfig({
          colorMode: 'truecolor',
          intensity: 1,
          organism: 'abyssal',
          iris: { masculine: 'steel', feminine: 'cerulean-aria', entity: 'ochre' }[anatomy],
        });
        eye.resetAnatomy(anatomy);
        const ids =
          'neutral shock fear rage disgust sadness love strongly-in-love focus sleepy hunt dream curiosity suspicion awe'.split(
            ' ',
          );
        const cv = document.querySelector('.viewport canvas');
        const sheet = document.createElement('canvas');
        sheet.width = 1200;
        sheet.height = 15 * 250;
        const ctx = sheet.getContext('2d');
        ctx.fillStyle = '#13131c';
        ctx.fillRect(0, 0, sheet.width, sheet.height);
        ctx.font = '600 16px Manrope';
        ctx.fillStyle = '#dcd4ff';
        const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        for (const [x, mode] of modes.entries()) {
          document.querySelectorAll('.displayChoice button')[x].click();
          const seen = new Set();
          for (const [y, id] of ids.entries()) {
            const btn = document.querySelectorAll('.expressions button')[y];
            btn.click();
            await frame();
            if (eye.getConfig().emotion !== id || btn.getAttribute('aria-pressed') !== 'true') throw Error(id);
            seen.add(cv.toDataURL('image/jpeg', 0.7));
            ctx.fillText(`${anatomy}  /  ${mode}  ·  ${btn.textContent}`, x * 400 + 12, y * 250 + 24);
            const height = (220 * cv.width) / 390;
            ctx.drawImage(
              cv,
              0,
              (cv.height - height) / 2,
              cv.width,
              height,
              x * 400 + 5,
              y * 250 + 30,
              390,
              220,
            );
          }
          if (seen.size !== 15) throw Error(`${anatomy}/${mode}: ${seen.size}`);
        }
        if (anatomy === 'masculine') window.grid = sheet;
        const comparison = (window.comparison ??= document.createElement('canvas'));
        if (anatomy === 'masculine') {
          comparison.width = 1200;
          comparison.height = 750;
        }
        comparison
          .getContext('2d')
          .drawImage(
            sheet,
            0,
            0,
            1200,
            250,
            0,
            250 * ['masculine', 'feminine', 'entity'].indexOf(anatomy),
            1200,
            250,
          );
        return sheet.toDataURL('image/jpeg', 0.94).split(',')[1];
      },
      { anatomy, modes },
    );
    writeFileSync(`visual/${anatomy}.jpg`, Buffer.from(data, 'base64'));
    console.log(anatomy, '45/45');
  }
  const grid = await page.evaluate(() => window.grid.toDataURL().split(',')[1]);
  writeFileSync('visual/emotion-grid.png', Buffer.from(grid, 'base64'));
  await page.evaluate(() => {
    const eye = window.__UNCANNY_EYE__;
    eye.setPaused(false);
    eye.applyPreset('masc-steel');
    eye.setEmotion('neutral');
    eye.setConfig({ pixelMode: 'hd', intensity: 0.9, autonomous: true });
  });
  await tab('Анимация');
  for (const width of [1280, 1024, 900, 768, 390, 320]) {
    await page.setViewportSize({ width, height: 844 });
    await page.waitForTimeout(150);
    if (width === 390) await page.evaluate(() => window.scrollTo(0, 0));
    if (width === 390) await page.screenshot({ path: 'visual/mobile.png', fullPage: true });
    for (const name of ['Эмоции', 'Анимация', 'Облик', 'Анатомия', 'Рендер', 'Метрики', 'Пресеты']) {
      if (['Эмоции', 'Облик', 'Анимация'].includes(name)) await tab(name);
      else await more(name);
      const sizes = await page.evaluate(() =>
        [document.documentElement, ...document.querySelectorAll('.panelBody,.panelTabs')].map(
          (e) => e.scrollWidth - e.clientWidth,
        ),
      );
      console.log(width, name, sizes);
      assert.ok(sizes.every((v) => v < 2));
    }
    await tab('Анимация');
  }
  for (const [i, life] of [0.34, 0.8, 1, 1.22].entries()) {
    await page.locator('.signals button').nth(i).click();
    assert.equal(await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().motion.life), life);
  }
  await page.locator('.life input').fill('0.68');
  await page.waitForTimeout(400);
  await page.reload();
  await page.waitForSelector('.life input');
  assert.equal(await page.locator('.life input').inputValue(), '0.68');
  assert.deepEqual(errors, []);
  console.log('Presets, reload and responsive tabs OK');
} finally {
  await browser.close();
}
