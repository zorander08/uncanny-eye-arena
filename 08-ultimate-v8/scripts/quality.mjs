const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
import assert from 'node:assert/strict';
const b = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  args: ['--no-sandbox', '--disable-gpu'],
});
try {
  const p = await b.newPage({ viewport: { width: 1280, height: 720 } });
  await p.goto('file://' + process.cwd() + '/dist/index.html');
  await p.waitForSelector('.inspector');
  await p.waitForTimeout(1000);
  const sample = async () =>
    p.evaluate(() => {
      const { fps, cols, rows, qualityScale, frame95 } = window.__UNCANNY_EYE__.getTelemetry();
      return { fps, cols, rows, qualityScale, frame95 };
    });
  const a = await sample();
  console.log('full', a);
  await p.screenshot({ path: 'visual/compact.png' });
  await p.evaluate(() => window.__UNCANNY_EYE__.setMotion({ quality: 0.6, cap: 30 }));
  await p.waitForTimeout(2000);
  const m = await sample();
  console.log('manual', m);
  assert.ok(m.cols < a.cols && m.fps <= 31 && m.fps > 0);
  await p.evaluate(() => window.__UNCANNY_EYE__.setMotion({ adaptive: 1, cap: 0 }));
  await p.waitForTimeout(3100);
  const t = await sample();
  console.log('adaptive', t);
  assert.ok(t.qualityScale < 1 && t.qualityScale > 0.55);
  await p.evaluate(() => {
    const api = window.__UNCANNY_EYE__;
    api.setMotion({ life: 0.62 });
    api.savePreset('Run');
    api.setMotion({ life: 0.97 });
  });
  await p.waitForTimeout(350);
  await p.reload();
  await p.waitForSelector('.inspector');
  assert.equal(
    await p.evaluate(() => {
      const api = window.__UNCANNY_EYE__;
      api.applyPreset(api.listPresets().find((p) => p.name === 'Run').id);
      return api.getConfig().motion.life;
    }),
    0.62,
  );
  console.log('User preset reload OK');
} finally {
  await b.close();
}
