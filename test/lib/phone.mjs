// A game page on a phone, played by real touches, for the suites that hold one.

import { openPhone, gameReady, emulatePhone, insertCoins } from './harness.mjs';

/** Safari on an iPhone 14, its bars showing: upright, and turned, with the notch's insets. */
export const UPRIGHT = { width: 390, height: 664 }, SIDEWAYS = { width: 844, height: 340 };
const NOTCH = { top: 0, bottom: 21, left: 47, right: 47 }, NONE = { top: 0, bottom: 0, left: 0, right: 0 };

/** `slug` on a phone of the size `view`, five coins in and the canvas's keys recorded; `query` as in the page's address.
 * `game: false` leaves the game itself out, for what is only the page's: the page is there at once, and quick. One pixel a
 * point: the browser draws in software, and nothing here looks at how sharp the picture is. */
export async function holdPhone(t, slug, { view = UPRIGHT, query = '', game = true } = {}) {
  const { page, origin, cdp } = await openPhone(t, view, { scale: 1, insets: view.width > view.height ? NOTCH : NONE });
  if (!game) await page.route('**/*.wasm', () => {});
  await page.goto(`${origin}/${slug}/index.html${query}`);
  await (game ? gameReady(page) : page.waitForSelector('blip-deck [part~="button"]'));
  await insertCoins(page, 5);
  await page.evaluate(() => {
    window.__keys = [];
    const canvas = document.getElementById('glcanvas');
    for (const type of ['keydown', 'keyup']) canvas.addEventListener(type, (e) => window.__keys.push((type === 'keydown' ? '+' : '-') + e.code));
  });
  const fingers = new Map();
  const send = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points });
  const p = {
    page, cdp,
    async down(id, x, y, radius = 1) { fingers.set(id, { id, x, y, radiusX: radius, radiusY: radius }); await send('touchStart', [...fingers.values()]); },
    async move(id, x, y) { Object.assign(fingers.get(id), { x, y }); await send('touchMove', [...fingers.values()]); },
    async up(id) {
      const finger = fingers.get(id);
      fingers.delete(id);
      await send('touchEnd', [finger]);
    },
    has: (name) => page.evaluate((name) => document.documentElement.hasAttribute(name), name),
    /** The keys the canvas heard since the last call, in order, as "+Code" and "-Code": read once none has come for
     * 200 ms, or for 100 with every key up again, so a tap's timed key-up is in even on a loaded machine. */
    async keys() {
      await page.evaluate(() => new Promise((done) => {
        let count = -1, quiet = 0, waited = 0;
        const poll = setInterval(() => {
          const heard = window.__keys, down = new Set();
          for (const k of heard) down[k[0] === '+' ? 'add' : 'delete'](k.slice(1));
          quiet = heard.length === count ? quiet + 50 : 0;
          count = heard.length;
          waited += 50;
          if (quiet >= (heard.length && !down.size ? 100 : 200) || waited >= 2000) { clearInterval(poll); done(); }
        }, 50);
      }));
      return (await page.evaluate(() => window.__keys.splice(0))).join(' ');
    },
    /** The touch strip's glass, once it stands still (Bubbler's second seat moves it). */
    async strip() {
      const box = () => page.evaluate(() => { const r = document.querySelector('.ts-glass').getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; });
      for (let last = '', same = 0; ;) {
        const now = await box();
        same = JSON.stringify(now) === last ? same + 1 : 0;
        if (same === 3) return now;
        last = JSON.stringify(now);
        await page.waitForTimeout(100);
      }
    },
    /** Turn the phone, and wait until the page has laid itself out. */
    async turn(view) {
      await emulatePhone(page, { ...view, scale: 1, insets: view.width > view.height ? NOTCH : NONE });
      await page.waitForFunction((way) => document.documentElement.dataset.layout === way, view.width > view.height ? 'landscape' : 'upright');
      await page.waitForTimeout(450);   // game.js fits the picture again 60 and 400 ms after a turn
    },
    /** Where the picture and the controls that show are (the drive first), in screen pixels. */
    placed: () => page.evaluate(() => {
      const canvas = document.getElementById('glcanvas').getBoundingClientRect(), pic = window.blipPicture ?? { w: 1, h: 1 }, k = Math.min(canvas.width / pic.w, canvas.height / pic.h);
      const touch = document.documentElement.hasAttribute('data-touch'), deck = document.querySelector('blip-deck');
      const controls = [...(touch ? document.querySelectorAll('.ts-action') : deck.shadowRoot.querySelectorAll('.stick, .dpad, .dial, .cap'))]
        .map((el) => el.getBoundingClientRect()).filter((r) => r.width).map((r) => ({ left: r.left, top: r.top, right: r.right, bottom: r.bottom }));
      const x = canvas.left + (canvas.width - pic.w * k) / 2;
      return { picture: { left: x, right: x + pic.w * k, top: canvas.top, w: pic.w * k, h: pic.h * k }, controls, drive: deck.getAttribute('controls'),
        scrolls: document.documentElement.scrollWidth > innerWidth || document.documentElement.scrollHeight > innerHeight };
    }),
    /** Hold a part of the deck or the strip for a moment: its keys. */
    async press(selector) {
      const r = await page.locator(selector).first().boundingBox();
      await p.down(9, r.x + r.width / 2, r.y + r.height / 2);
      await page.waitForTimeout(80);
      await p.up(9);
      return p.keys();
    },
  };
  return p;
}
