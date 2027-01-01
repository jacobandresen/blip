// The logo belongs on the marquee, whatever the page or the screen, and the control deck carries no coin box.

import test from 'node:test';
import assert from 'node:assert/strict';
import { GAME_SLUGS } from './lib/games.mjs';
import { openPage, machineReady } from './lib/harness.mjs';

// Wide to narrow, a desktop, phones, and a phone on its side.
const SIZES = [[1280, 800], [768, 600], [390, 700], [320, 568], [700, 360]];
// Sub-pixel rounding and the bar's own 1px border are not "hanging out of the bar".
const SLACK = 1.5;

test('the BLIP logo stays on the marquee , nothing on it covers the name of the game, and the deck carries no coin box', async (t) => {
  const { page, origin } = await openPage(t);
  await page.route('**/*.wasm', () => {});   // the bar belongs to the shell; no game needs to run
  for (const path of ['index.html', ...GAME_SLUGS.map((slug) => `${slug}/index.html`)]) {
    await page.goto(`${origin}/${path}`);
    if (path === 'index.html') await machineReady(page);
    else await page.waitForSelector('.deck-housing', { state: 'attached' });
    for (const [width, height] of SIZES) {
      await page.setViewportSize({ width, height });
      const m = await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => {
        const box = (selector) => document.querySelector(selector).getBoundingClientRect().toJSON();
        done({ bar: box('#marquee-bar, .top-marquee-bar'), logo: box('.blip-logo'),
          covers: [...document.querySelectorAll('#share-link, #docs-link, #github-link, #fs-toggle, .friend-tab')].filter((el) => {
            const sign = document.querySelector('#marquee-name .machine-marquee-name');
            if (!sign || getComputedStyle(sign).visibility === 'hidden') return false;
            const a = el.getBoundingClientRect(), b = sign.getBoundingClientRect();
            return a.width && a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
          }).map((el) => el.id || el.className),
          coin: Boolean(document.querySelector('#insert-coin-btn, #kiosk-insert-btn')?.getClientRects().length) });
      }))));
      const { bar, logo } = m, label = `${path} at ${width}x${height}`;
      assert.ok(logo.top >= bar.top - SLACK && logo.bottom <= bar.bottom + SLACK && logo.left >= -SLACK && logo.right <= width + SLACK,
        `${label}: the logo leaves the bar: ${JSON.stringify(m)}`);
      assert.deepEqual(m.covers, [], `${label}: the game's name is covered`);
      // Coins go in at the cabinet's door, never on the deck.
      assert.equal(m.coin, false, `${label}: a coin box shows on the control deck`);
    }
  }
});
