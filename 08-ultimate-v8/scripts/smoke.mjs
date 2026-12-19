import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// The browser is test tooling only, never needed by the offline product.
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright-core');
const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  headless: true,
  args: ['--disable-dev-shm-usage'],
});
const errors = [];
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, offline: true });
  page.setDefaultTimeout(8000);
  page.on('pageerror', (err) => errors.push(err.message));
  page.on('request', (req) => {
    if (/^https?:/.test(req.url())) errors.push(req.url());
  });
  await page.goto(new URL('../dist/index.html', import.meta.url).href);
  await page.waitForFunction(() => window.__UNCANNY_EYE__?.getTelemetry().cols > 0);
  const text = (name) => page.getByText(name, { exact: true }).first();
  const clickTitle = (title) => page.locator(`button[title="${title}"]`).click();
  await text('Эмоции').click();
  assert.equal(await page.locator('.expressions button').count(), 15);
  assert.equal(await page.locator('.track button').count(), 16);
  await text('Любовь').click();
  assert.equal(await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().emotion), 'strongly-in-love');
  await page.locator('.models button').nth(1).click();
  assert.equal(await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().emotion), 'strongly-in-love');
  await page.locator('.models button').nth(2).click();
  await clickTitle('Сбросить настройки');
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().emotion), 'strongly-in-love');
  await text('Ещё').click();
  await text('Анатомия').click();
  await text('Экспрессивный').click();
  assert.equal(
    await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().anatomyParams.feminine.pupilShape),
    'expressive',
  );
  await text('Эмоции').click();
  await clickTitle('Горячие клавиши');
  await page.waitForTimeout(400);
  assert.ok(
    await page.evaluate(() =>
      document.querySelector('[role=dialog][aria-modal=true]')?.contains(document.activeElement),
    ),
  );
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => document.activeElement.title), 'Горячие клавиши');
  await clickTitle('Агентский API');
  await page.keyboard.press('Escape');
  await clickTitle('Консоль');
  await page.locator('.drawer input').fill('emotion curiosity');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => window.__UNCANNY_EYE__.getConfig().emotion), 'curiosity');
  const reply = await page.evaluate(
    () =>
      new Promise((resolve) => {
        const guard = setTimeout(() => resolve(null), 3000);
        window.addEventListener('message', function listener(e) {
          if (e.data.source === 'uncanny-eye' && e.data.id === 0) {
            clearTimeout(guard);
            window.removeEventListener('message', listener);
            resolve(e.data.result);
          }
        });
        window.postMessage({ source: 'uncanny-eye-agent', id: 0, method: 'getConfig', args: [] }, '*');
      }),
  );
  assert.equal(reply?.emotion, 'curiosity');
  await clickTitle('Консоль');
  await page.locator('.drawer input').fill('inspect');
  await page.keyboard.press('Enter');
  await text('Запустить').click();
  await page.waitForSelector('.inspector tbody tr', { timeout: 25000 });
  assert.equal(await page.locator('.inspector tbody tr').count(), 10);
  await text('Эмоции').click();
  await text('ASCII').click();
  await page.waitForFunction(() => window.__UNCANNY_EYE__.getTelemetry().usedAtlas);
  const exported = {};
  for (const name of ['Изображение PNG', 'ANSI TrueColor', 'ANSI 256', 'Текст UTF-8', 'Настройки JSON']) {
    await page.locator('.export').click();
    const download = page.waitForEvent('download');
    await page.locator('.formats').getByText(name, { exact: true }).click();
    const stream = await (await download).createReadStream();
    let size = 0;
    for await (const bytes of stream) size += bytes.length;
    assert.ok(size > 100);
    exported[name] = size;
  }
  await text('HD').click();
  await page.waitForFunction(() => window.__UNCANNY_EYE__.getTelemetry().cols > 300);
  await text('Pixel').click();
  await clickTitle('Пауза');
  await page.waitForFunction(() => window.__UNCANNY_EYE__.getTelemetry().fps === 0);
  await clickTitle('Продолжить');
  await page.waitForFunction(() => window.__UNCANNY_EYE__.getTelemetry().fps > 0);
  await clickTitle('На весь экран (Z)');
  await page.keyboard.press('Escape');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForSelector('.inspector');
  await page.waitForTimeout(350);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  const cdp = await page.context().newCDPSession(page);
  const heap = [];
  for (let pass = 0; pass < 12; pass++) {
    await page.evaluate(async () => {
      const api = window.__UNCANNY_EYE__;
      const presets = api.listPresets();
      for (let i = 0; i < 96; i++) {
        if (i % 6 === 0) api.applyPreset(presets[i / 6].id);
        if (i % 12 === 0) api.setRenderMode('ascii');
        if (i % 12 === 6) api.setRenderMode('pixel');
        await new Promise((r) => requestAnimationFrame(r));
      }
    });
    await cdp.send('HeapProfiler.collectGarbage');
    const { usedSize } = await cdp.send('Runtime.getHeapUsage');
    heap.push({
      jsBytes: usedSize,
      ...(await cdp.send('Memory.getDOMCounters')),
      wasmMB: await page.evaluate(() => window.__UNCANNY_EYE__.getWasmMeta().memoryMb),
    });
  }
  assert.ok(heap.at(-1).jsBytes - heap[1].jsBytes < 2 * 1024 * 1024);
  assert.equal(heap.at(-1).wasmMB, heap[1].wasmMB);
  assert.deepEqual(errors, []);
  const report = { browser: browser.version(), offline: true, exported, heap, errors };
  writeFileSync(
    fileURLToPath(new URL('../benchmarks/browser.json', import.meta.url)),
    JSON.stringify(report, null, 2),
  );
  console.log(report);
} finally {
  await browser.close();
}
