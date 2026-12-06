import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { openPage, gameReady, arrivedAt, DESKTOP, playAnimationsAt } from './lib/harness.mjs';

// The shell's transitions four times as fast: these tests check where things go, not how long it takes.
playAnimationsAt(4);

for (const engine of ['chromium']) {
  test(`fullscreen kiosk cabinets retain every physical control deck in ${engine}`, async (t) => {
    const { page, origin } = await openPage(t, engine, { viewport: { width: 1080, height: 1920 } });
    await page.addInitScript(() => localStorage.setItem('blip-fullscreen', '1'));
    // Not the whole load: ten deck previews and their pictures can outlast a busy machine's 30 s; the machine is enough.
    await page.goto(`${origin}/index.html`, { waitUntil: 'domcontentloaded' });
    await page.waitForSelector('.card-focused[data-loop-ready]');
    assert.equal(await page.locator('html').getAttribute('data-fullscreen'), '');
    const cards = page.locator('#game-grid .card');
    const games = await cards.evaluateAll((cards) => cards.map((card) => card.dataset.machine));
    for (const game of games) {
      await page.waitForFunction((game) => document.querySelector('.card-focused')?.dataset.machine === game &&
        !document.getElementById('game-grid').hasAttribute('data-aisle-moving'), game);
      const deck = page.locator('.card-focused iframe').contentFrame();
      const control = deck.locator(game === 'rally' ? 'blip-deck [part~="dial"]' : 'blip-deck [part~="stick"]').first();
      await control.waitFor({ state: 'visible' });
      assert.equal(await deck.locator('html').getAttribute('data-fullscreen'), null, `${game}: preview retains its deck`);
      // Painted and on top: the control is what its frame finds at its own centre (an element screenshot is no
      // proof here: the card scales its frame, and the screenshot's box lands beside the control).
      const onTop = await control.evaluate((el) => {
        const r = el.getBoundingClientRect(), root = el.getRootNode(), at = root.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        return r.width > 20 && (at === el || el.contains(at));
      });
      assert.ok(onTop, `${game}: the physical control is not painted on top`);
      const picture = await control.screenshot();
      const dir = new URL('artifacts/kiosk-room/', import.meta.url);
      await mkdir(dir, { recursive: true });
      await writeFile(new URL(`${engine}-${game}.png`, dir), picture);
      await page.keyboard.press('ArrowRight');
    }
    assert.equal(await page.evaluate(() => localStorage.getItem('blip-fullscreen')), '1', 'previews preserve the kiosk preference');
  });
}

test('a kiosk keeps fullscreen through a real Start and a simulated two-minute idle return', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: DESKTOP });
  await page.goto(`${origin}/home.html`);
  await page.locator('#dock-settings').click();
  await page.locator('#set-fullscreen').check();
  await page.waitForFunction(() => !!document.fullscreenElement);
  await page.locator('#set-cabinet').click();
  await arrivedAt(page, (url) => url.pathname.endsWith('/index.html'));
  await page.waitForSelector('.card-focused[data-loop-ready]');
  assert.equal(await page.locator('html').getAttribute('data-fullscreen'), '');
  await page.locator('.card-focused .machine-coinbox').click();
  await page.waitForFunction(() => !!document.fullscreenElement);
  await page.locator('.card-focused .machine-start').click();
  await arrivedAt(page, (url) => url.pathname.includes('/rally/'));
  await gameReady(page);
  assert.equal(await page.locator('html').getAttribute('data-fullscreen'), '');
  await page.keyboard.press('ArrowUp');
  await page.waitForFunction(() => !!document.fullscreenElement);
  await page.clock.install();
  await page.clock.fastForward(125000);
  await arrivedAt(page, (url) => url.pathname.endsWith('/index.html') && !url.pathname.includes('/rally/'));
  await page.waitForSelector('.card-focused[data-loop-ready]');
  assert.equal(await page.locator('html').getAttribute('data-fullscreen'), '');
  assert.equal(await page.evaluate(() => localStorage.getItem('blip-fullscreen')), '1');
  await page.keyboard.press('ArrowRight');
  await page.waitForFunction(() => !!document.fullscreenElement);
});

test('on a PC the corner toggle takes a game fullscreen, alone on the screen, and back', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: DESKTOP });
  await page.goto(`${origin}/serpent/index.html`);
  await gameReady(page);
  const toggle = page.locator('#fs-toggle');
  // Beside the picture's top-right corner, never over it (the game's hearts are there).
  const clear = () => page.evaluate(() => {
    const b = document.getElementById('fs-toggle').getBoundingClientRect(), c = document.getElementById('glcanvas').getBoundingClientRect();
    const p = window.blipPicture, a = p && p.h ? p.w / p.h : c.width / c.height, w = Math.min(c.width, c.height * a);
    return b.left >= c.left + (c.width + w) / 2 || b.bottom <= c.top + (c.height - w / a) / 2;
  });
  assert.equal(await clear(), true, 'the toggle stands clear of the picture');
  await toggle.click();
  await page.waitForFunction(() => !!document.fullscreenElement);
  assert.equal(await page.locator('#marquee-bar').isVisible(), false, 'no top bar');
  assert.equal(await page.locator('#topbar').isVisible(), false, 'no deck');
  assert.deepEqual(await page.evaluate(() => { const r = document.getElementById('glcanvas').getBoundingClientRect(); return [r.top, r.height]; }), [0, DESKTOP.height]);
  await page.mouse.move(10, 10);
  await toggle.click();
  await page.waitForFunction(() => !document.fullscreenElement && !document.documentElement.hasAttribute('data-fullscreen'));
  assert.equal(await page.locator('#marquee-bar').isVisible(), true, 'the top bar is back');
});
