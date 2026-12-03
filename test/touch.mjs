// Touch input in the games: what a finger on the touch strip or the deck sends
// to the canvas.
//
//   node --test --test-concurrency=1 test/touch.mjs        (after npm run build:web)

import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage, gameReady, arrivedAt, openPhone, PHONE, DESKTOP } from './lib/harness.mjs';
import { GAME_SLUGS } from './lib/games.mjs';

/** A game page on a 390x844 phone, played by touch (the home screen's controller) or another deck controller, with
 * five coins in and the canvas's keys recorded. */
async function phone(t, slug, controls = 'touch') {
  const { page, origin, cdp } = await openPhone(t);
  await page.goto(`${origin}/${slug}/index.html?controls=${controls}`);
  await gameReady(page);
  await page.evaluate(() => {
    for (let i = 0; i < 5; i++) document.getElementById('insert-coin-btn').click();
    window.__keys = [];
    const canvas = document.getElementById('glcanvas');
    for (const type of ['keydown', 'keyup']) {
      canvas.addEventListener(type, (e) => window.__keys.push((type === 'keydown' ? '+' : '-') + e.code));
    }
  });
  // The title screen can re-seat the strip (Bubbler opens its second seat): wait for it to hold still.
  let last = '';
  for (let steady = 0; steady < 3;) {
    await page.waitForTimeout(250);
    const now = await page.evaluate(() => JSON.stringify(document.querySelector('.ts-glass')?.getBoundingClientRect()));
    steady = now === last ? steady + 1 : 0;
    last = now;
  }

  const fingers = new Map();
  const send = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points });
  return {
    page,
    async down(id, x, y) { fingers.set(id, { id, x, y }); await send('touchStart', [...fingers.values()]); },
    async move(id, x, y) { fingers.set(id, { id, x, y }); await send('touchMove', [...fingers.values()]); },
    async up(id) {
      const finger = fingers.get(id);
      fingers.delete(id);
      await send('touchEnd', [finger]);
    },
    /** The keys the canvas heard since the last call, in order, as "+Code" and "-Code": read once none has come for
     * 200ms, so a tap's timed key-up is in even on a loaded machine. */
    async keys() {
      for (let count = -1, quiet = 0, waited = 0; quiet < 2 && waited < 2000; waited += 100) {
        await page.waitForTimeout(100);
        const now = await page.evaluate(() => window.__keys.length);
        quiet = now === count ? quiet + 1 : 0;
        count = now;
      }
      return (await page.evaluate(() => window.__keys.splice(0))).join(' ');
    },
    strip: () => page.evaluate(() => {
      const r = document.querySelector('.ts-glass').getBoundingClientRect();
      return { x: r.left, y: r.top, w: r.width, h: r.height };
    }),
  };
}

test('Serpent: a swipe on the strip steers, a longer drag chains turns, a tap starts', async (t) => {
  const p = await phone(t, 'serpent');
  const { x, y, w, h } = await p.strip();
  const [cx, cy] = [x + w / 2, y + h / 2];

  await p.down(1, cx, cy); await p.up(1);
  assert.equal(await p.keys(), '+Space -Space', 'a tap is the fire key');

  await p.down(1, cx - 40, cy); await p.move(1, cx, cy); await p.move(1, cx + 40, cy); await p.up(1);
  assert.equal(await p.keys(), '+ArrowRight -ArrowRight', 'a straight drag turns once');

  await p.down(1, cx, cy + 30); await p.move(1, cx, cy + 10); await p.move(1, cx, cy - 20); await p.up(1);
  assert.equal(await p.keys(), '+ArrowUp -ArrowUp');

  await p.down(1, cx - 30, cy - 20); await p.move(1, cx, cy - 20); await p.move(1, cx, cy + 10); await p.up(1);
  assert.equal(await p.keys(), '+ArrowRight -ArrowRight +ArrowDown -ArrowDown', 'one drag can turn a corner');

  await p.down(1, cx, cy); await p.move(1, cx + 30, cy + 20); await p.up(1);
  assert.equal(await p.keys(), '+ArrowRight -ArrowRight', 'a diagonal turns along its longer side');
});

test('Kubo: a flick snaps to its diagonal and taps both keys at once, one hop a flick; a tap stomps', async (t) => {
  const p = await phone(t, 'kubo');
  const { x, y, w, h } = await p.strip();
  const [cx, cy] = [x + w / 2, y + h / 2];

  await p.down(1, cx, cy); await p.up(1);
  assert.equal(await p.keys(), '+KeyF -KeyF', 'a tap is the stomp, and starts a game (main.rs starts)');

  await p.down(1, cx, cy); await p.move(1, cx + 30, cy - 12); await p.up(1);
  assert.equal(await p.keys(), '+ArrowUp +ArrowRight -ArrowUp -ArrowRight', 'up and to the right, even mostly sideways');

  await p.down(1, cx, cy - 20); await p.move(1, cx - 10, cy); await p.move(1, cx - 20, cy + 20); await p.up(1);
  assert.equal(await p.keys(), '+ArrowDown +ArrowLeft -ArrowDown -ArrowLeft', 'a long drag the same way is one hop');

  // With a partner the arrows are player two's: player one's flick is their own keys.
  await p.page.evaluate(() => document.documentElement.setAttribute('data-versus', ''));
  await p.down(1, cx, cy); await p.move(1, cx + 30, cy - 12); await p.up(1);
  assert.equal(await p.keys(), '+KeyW +KeyD -KeyW -KeyD', 'two up: W and D, not the arrows');
});

for (const slug of ['bouncer', 'defender']) {
  test(`${slug}: the strip spans the whole width of the picture`, async (t) => {
    const p = await phone(t, slug);
    const { x, y, w, h } = await p.strip();
    const reads = [];
    for (const at of [x + 2, x + w / 2, x + w - 2]) {
      await p.down(1, at, y + h / 2);
      reads.push(Number((await p.page.evaluate(() => blipTouchPos(0, 0))).toFixed(1)));
      await p.up(1);
    }
    assert.deepEqual(reads, [0, 0.5, 1], 'left edge, middle and right edge of the strip');
  });
}

test('Rally: a finger on the strip drags the bat by distance, at the picture\'s scale', async (t) => {
  const p = await phone(t, 'rally');
  const { x, y, w, h } = await p.strip();
  const canvasHeight = await p.page.evaluate(() => document.getElementById('glcanvas').getBoundingClientRect().height);
  const read = async () => { await p.page.waitForTimeout(150); return p.page.evaluate(() => blipTouchPos(0, 1)); };
  const left = x + w * 0.25;                     // player one's half; the middle is the line between the players
  await p.down(1, left, y + 10);
  const before = await read();
  await p.move(1, left, y + 10 + 50);
  const after = await read();
  assert.ok(Math.abs((after - before) * canvasHeight - 50) < 1, 'fifty pixels of finger are fifty pixels of picture');
});

test('Bubbler: touch blows a bubble, a slide runs, a flick up jumps, a lift stops', async (t) => {
  const p = await phone(t, 'bubbler');
  const { x, y, w, h } = await p.strip();
  const [left, cy] = [x + w * 0.25, y + h / 2];   // the left half is player one's

  await p.down(1, left, cy);
  const bubble = await p.keys();
  await p.move(1, left + 8, cy);
  const small = await p.keys();
  await p.move(1, left + 14, cy);
  const run = await p.keys();
  await p.move(1, left + 14, cy - 25);
  const jump = await p.keys();
  await p.up(1);
  const stop = await p.keys();

  assert.equal(bubble, '+KeyF -KeyF', 'touching blows one bubble');
  assert.equal(small, '', 'a slide under 10px does nothing');
  assert.equal(run, '+KeyD', 'a slide past 10px runs right');
  assert.equal(jump, '+KeyG -KeyG', 'a flick up jumps');
  assert.equal(stop, '-KeyD', 'lifting the finger stops the run');
});

test('Bubbler: the whole strip stays with player one until player two joins', async (t) => {
  const p = await phone(t, 'bubbler');
  const { x, y, w, h } = await p.strip();
  const right = x + w * .85, lower = y + h * .8;
  await p.page.evaluate(() => document.documentElement.setAttribute('data-open', ''));
  await p.down(1, right, lower);
  await p.up(1);
  assert.equal(await p.keys(), '+KeyF -KeyF', 'the right side still blows a player-one bubble');
  await p.page.evaluate(() => document.documentElement.setAttribute('data-versus', ''));
  await p.down(1, right, lower);
  await p.up(1);
  assert.equal(await p.keys(), '+KeyJ -KeyJ', 'the right side belongs to player two after joining');
});

test('Rally: in two-player play the strip is split down its middle, and each half is one player\'s', async (t) => {
  const p = await phone(t, 'rally');
  const { x, y, w, h } = await p.strip();
  await p.down(1, x + w * 0.9, y + h / 2);        // on the title, the right half starts a two-player game
  await p.up(1);
  await p.page.waitForFunction(() => document.documentElement.hasAttribute('data-versus'));
  const owner = async (fraction) => {
    await p.down(1, x + w * fraction, y + h / 2);
    const slots = await p.page.evaluate(() => [blipTouchDown(0), blipTouchDown(1)]);
    await p.up(1);
    return slots[0] ? 'P1' : slots[1] ? 'P2' : 'nobody';
  };
  assert.deepEqual([await owner(0.1), await owner(0.45), await owner(0.55), await owner(0.9)], ['P1', 'P1', 'P2', 'P2']);
});

test('a long press raises no context menu, except in a text field', async (t) => {
  const p = await phone(t, 'serpent');
  const prevented = (selector) => p.page.evaluate((sel) => {
    const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true });
    document.querySelector(sel).dispatchEvent(event);
    return event.defaultPrevented;
  }, selector);
  assert.equal(await prevented('#glcanvas'), true);
  assert.equal(await prevented('#topbar'), true);
  await p.page.evaluate(() => {
    const field = document.createElement('input');
    field.id = 'name-field';
    document.body.append(field);
  });
  assert.equal(await prevented('#name-field'), false, 'a name can still be copied and pasted');
});

for (const held of [true, false]) {
  test(`fullscreen ${held ? 'stays on the game while a finger is held down' : 'returns to the cabinet after two idle minutes'}`, async (t) => {
    const p = await phone(t, 'defender');
    await p.page.evaluate(() => blipSetFullscreen(true));
    await p.page.clock.install();
    const { x, y, w, h } = await p.strip();
    if (held) await p.down(1, x + w / 2, y + h / 2);
    await p.page.clock.fastForward(180000);
    if (held) {
      await new Promise((resolve) => setTimeout(resolve, 1500));
      assert.match(p.page.url(), /defender/);
    } else {
      await arrivedAt(p.page, (url) => !url.pathname.includes('defender'), { timeout: 10000 });
    }
  });
}

for (const slug of GAME_SLUGS) {
  test(`${slug} keeps running when the clock jumps back and then a long way forward`, async (t) => {
    const { page, origin } = await openPage(t, 'chromium', { viewport: PHONE });
    await page.goto(`${origin}/${slug}/index.html`);
    await gameReady(page);
    await page.clock.install();
    await page.clock.fastForward(180000);
    await new Promise((resolve) => setTimeout(resolve, 3000));
    assert.equal(await page.evaluate(() => document.getElementById('loader').style.display), 'none', 'the game stopped');
  });
}

for (const slug of ['bouncer', 'defender']) {
  test(`${slug}: a second finger does not take the ship from the first, or drop it on lifting`, async (t) => {
    const p = await phone(t, slug);
    const { x, y, w, h } = await p.strip();
    const read = async () => {
      await p.page.waitForTimeout(100);
      return p.page.evaluate(() => [blipTouchDown(0), Number(blipTouchPos(0, 0).toFixed(1))]);
    };
    await p.down(1, x + w * 0.2, y + h / 2);
    await p.down(2, x + w * 0.8, y + h / 2);
    assert.deepEqual(await read(), [2, 0.2], 'a second finger landing is ignored');
    await p.up(2);
    await p.move(1, x + w * 0.4, y + h / 2);
    assert.deepEqual(await read(), [2, 0.4], 'the first finger still steers after the second lifts');
  });
}

test('the end of a touch wakes a sleeping audio context, as iOS requires', async (t) => {
  const p = await phone(t, 'serpent');
  await p.page.evaluate(() => {
    window.__resumes = 0;
    Howler.volume();
    Howler.ctx.resume = () => { window.__resumes++; return Promise.resolve(); };
    Object.defineProperty(Howler.ctx, 'state', { value: 'suspended', configurable: true });
  });
  await p.page.evaluate(() => document.dispatchEvent(new Event('touchend', { bubbles: true })));
  assert.equal(await p.page.evaluate(() => window.__resumes), 1);
});

test('on a PC a click on the coin wall inserts a coin and leaves the game focused', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: DESKTOP });
  await page.goto(`${origin}/meteors/index.html`);
  await gameReady(page);
  await page.waitForTimeout(1500);
  assert.equal(await page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible')), true);
  await page.mouse.click(640, 300);
  await page.waitForFunction(() => !document.getElementById('need-coin-overlay').classList.contains('visible'));
  assert.equal(await page.evaluate(() => document.activeElement.id), 'glcanvas');
});

test('the end of a game stays in view; starting again without a credit brings up the coin wall', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: DESKTOP });
  await page.goto(`${origin}/serpent/index.html`);
  await gameReady(page);
  const wall = () => page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible'));
  await page.evaluate(() => document.getElementById('insert-coin-btn').click());
  await page.waitForFunction(() => !document.getElementById('need-coin-overlay').classList.contains('visible'));
  // The credit goes on a game, which ends: won or lost, its last screen shows.
  assert.equal(await page.evaluate(() => window.blipSpendCoin()), 1);
  await page.evaluate(() => window.blipGameOver(120));
  await page.waitForTimeout(300);
  assert.equal(await wall(), false, 'the game-over screen is not covered');
  // Start again: no credit, so the wall asks for one.
  assert.equal(await page.evaluate(() => window.blipSpendCoin()), 0);
  assert.equal(await wall(), true, 'starting again without a credit warns');
});

/** Resolves once the controls card has stopped sliding. */
async function cardSettled(page) {
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  await page.waitForFunction(() => document.getElementById('controls-card').getAnimations().length === 0);
}

for (const [label, phoneish] of [['a PC', false], ['a phone', true]]) {
  test(`on ${label} the controls card stays away until its button is pressed, then shows every control`, async (t) => {
    const size = phoneish ? PHONE : DESKTOP;
    const { page, origin } = phoneish ? await openPhone(t, size) : await openPage(t, 'chromium', { viewport: size });
    const failures = [];
    await page.route('**/*.wasm', () => {});          // the card belongs to the shell; no game needs to run
    for (const slug of GAME_SLUGS) {
      await page.goto(`${origin}/${slug}/index.html`);
      await page.waitForSelector('#card-button');
      await page.waitForTimeout(150);
      if (await page.evaluate(() => document.documentElement.hasAttribute('data-card') || getComputedStyle(document.getElementById('controls-card')).visibility !== 'hidden')) {
        failures.push(`${slug}: the card is out before it is asked for`);
      }
      await page.evaluate(() => {
        window.__whirrs = [];
        const original = window.playControlsCard;
        window.playControlsCard = (out) => { window.__whirrs.push(out); original(out); };
      });
      await page.click('#card-button');
      await cardSettled(page);
      const card = await page.evaluate((viewport) => {
        const box = document.getElementById('controls-card').getBoundingClientRect();
        return {
          labels: [...document.querySelectorAll('#controls-card .pc-label')].map((l) => l.textContent),
          inside: box.left >= 0 && box.right <= viewport.width && box.top >= 0 && box.bottom <= viewport.height,
          focus: document.activeElement.id,
        };
      }, size);
      if (!card.labels.length) failures.push(`${slug}: no controls on the card`);
      if (!card.inside) failures.push(`${slug}: the card leaves the screen`);
      if (card.focus !== 'glcanvas') failures.push(`${slug}: the game lost the keyboard`);
      await page.keyboard.press('Escape');
      await page.waitForTimeout(300);
      if ((await page.evaluate(() => window.__whirrs.join())) !== 'true,false') failures.push(`${slug}: the arm whirs once out and once back`);
      if (await page.evaluate(() => document.documentElement.hasAttribute('data-card'))) failures.push(`${slug}: Escape did not put the card away`);
      await page.click('#card-button');
      await cardSettled(page);
      await page.mouse.click(size.width / 2, size.height / 2);
      await page.waitForTimeout(300);
      if (await page.evaluate(() => document.documentElement.hasAttribute('data-card'))) failures.push(`${slug}: a click outside did not put the card away`);
    }
    assert.deepEqual(failures, []);
  });
}

test('Adder: in a two-player match each player steers on their own half of the strip', async (t) => {
  const p = await phone(t, 'adder');
  const s = await p.strip();
  const y = s.y + s.h / 2;
  // Alone, the whole strip is player one's: its left edge turns left.
  await p.down(1, s.x + s.w * 0.6, y);
  assert.ok(await p.page.evaluate(() => blipTouchDown(0) === 2 && blipTouchPos(0, 0) > 0.55 && blipTouchDown(1) === 0));
  await p.up(1);
  await p.page.evaluate(() => window.blipSetMode(1));
  await p.page.waitForTimeout(150);
  assert.equal(await p.page.evaluate(() => getComputedStyle(document.querySelector('.ts-half[data-slot="1"]')).display), 'block',
    'the strip splits for two');
  // Two playing: the left of the right half is player two turning left; player one still has the left half.
  await p.down(1, s.x + s.w * 0.6, y);
  await p.down(2, s.x + s.w * 0.4, y);
  const got = await p.page.evaluate(() => [blipTouchDown(0), blipTouchPos(0, 0), blipTouchDown(1), blipTouchPos(1, 0)]);
  assert.equal(got[0], 2);
  assert.ok(got[1] > 0.55, `player one at ${got[1]} of their half`);
  assert.equal(got[2], 2);
  assert.ok(got[3] < 0.45, `player two at ${got[3]} of their half`);
  await p.up(1);
  await p.up(2);
});
