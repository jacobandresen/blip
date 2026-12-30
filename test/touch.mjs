// Touch input in the games: what a finger on the touch strip or the deck sends
// to the canvas.
//
//   node --test --test-concurrency=1 test/touch.mjs        (after npm run build:web)

import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage, gameReady, arrivedAt, openPhone, emulatePhone, PHONE, DESKTOP } from './lib/harness.mjs';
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
  assert.equal(await p.keys(), '+ArrowDown +ArrowLeft -ArrowDown -ArrowLeft', 'a long drag the same way is one hop');});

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

test('Rally on a phone plays by its dial: no touch strip, and the How to play card says so', async (t) => {
  const p = await phone(t, 'rally');
  const page = p.page;
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-touch')), false);
  assert.ok(await page.locator('blip-deck [part~="dial"]').isVisible());
  assert.equal(await page.evaluate(() => { const s = document.getElementById('touch-strip'); return !!s && getComputedStyle(s).display !== 'none'; }), false);
  assert.deepEqual(BLIP_RALLY_TOUCH, await page.evaluate(() => BLIP_GAMES.rally.touchControls));
});
const BLIP_RALLY_TOUCH = [['MOVE YOUR BAT', ['SPIN THE DIAL']], ['SERVE', ['TAP']]];

test('Rally\'s bat follows the deck\'s dial: half a turn, grabbed beside the knob, moves it a third of its travel', async (t) => {
  const p = await phone(t, 'rally');
  const page = p.page;
  const box = await page.locator('blip-deck [part~="dial"]').boundingBox();
  const cx = box.x + box.width / 2, cy = box.y + box.height / 2, R = box.width * 0.62;   // on the ring, off the knob
  const cdp = await page.context().newCDPSession(page);
  const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y]) => ({ x, y, id: 1 })) });
  const spin = async (from, to) => {
    const step = Math.sign(to - from) * 0.1;
    await touch('touchStart', [[cx + R * Math.cos(from), cy + R * Math.sin(from)]]);
    for (let a = from + step; Math.abs(a - from) <= Math.abs(to - from) + 1e-6; a += step) {
      await touch('touchMove', [[cx + R * Math.cos(a), cy + R * Math.sin(a)]]);
      await page.waitForTimeout(16);
    }
  };
  const bat = () => page.evaluate(() => blipDial.position());
  // Turns start the game (a start puts the bats in the middle): turn a little until the bat answers, then let it settle.
  for (let i = 0; i < 6 && [0, 0.5].includes(await bat()); i++) {   // 0 on the title
    await spin(0, 0.6);
    await touch('touchEnd', []);
    await page.waitForTimeout(500);
  }
  // The CPU scores on an idle bat, and a point puts the bats back in the middle: a turn caught by one tries again.
  const tries = [];
  for (let attempt = 0; attempt < 3; attempt++) {
    await page.waitForTimeout(500);
    const from = await bat();
    await spin(0, Math.PI);
    const want = Math.min(1, from + 1 / 3);   // a third of the travel: half of the knob's 1½ turns
    await page.waitForFunction((want) => Math.abs(blipDial.position() - want) < 0.06, want, { timeout: 3000 }).catch(() => {});
    const to = await bat();
    await touch('touchEnd', []);
    tries.push({ from, to, want });
    if (Math.abs(to - want) < 0.06) break;
    // Back up, for room to turn down again.
    await spin(0, -Math.PI);
    await touch('touchEnd', []);
  }
  const last = tries.at(-1);
  assert.ok(Math.abs(last.to - last.want) < 0.06, `half a turn did not move the bat a third of its travel: ${JSON.stringify(tries)}`);
});

test('Rally\'s SERVE button on the deck serves, as Space does', async (t) => {
  const p = await phone(t, 'rally');
  const cap = await p.page.locator('blip-deck [part~="button"]').boundingBox();
  await p.down(1, cap.x + cap.width / 2, cap.y + cap.height / 2);
  await p.page.waitForTimeout(60);
  await p.up(1);
  assert.match(await p.keys(), /\+Space -Space/);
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

test('Bubbler: the whole strip is the player\'s own, even with a friend in the game', async (t) => {
  const p = await phone(t, 'bubbler');
  const { x, y, w, h } = await p.strip();
  const right = x + w * .85, lower = y + h * .8;
  await p.page.evaluate(() => window.blipSetMode(1));
  await p.down(1, right, lower);
  await p.up(1);
  assert.equal(await p.keys(), '+KeyF -KeyF', 'the right side blows this player\'s own bubble');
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
    const { page, origin } = await openPage(t, { viewport: PHONE });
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
  const { page, origin } = await openPage(t, { viewport: DESKTOP });
  await page.goto(`${origin}/meteors/index.html`);
  await gameReady(page);
  await page.waitForTimeout(1500);
  assert.equal(await page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible')), true);
  await page.mouse.click(640, 300);
  await page.waitForFunction(() => !document.getElementById('need-coin-overlay').classList.contains('visible'));
  assert.equal(await page.evaluate(() => document.activeElement.id), 'glcanvas');
});

test('the level of AI is chosen on the Play card, or by the stick on the title', async (t) => {
  const { page, origin } = await openPage(t, { viewport: PHONE, hasTouch: true, isMobile: true });
  const chosen = () => page.evaluate(() => [window.blipAiLevel, document.querySelector('#need-coin-overlay [aria-pressed="true"]').textContent]);
  await page.goto(`${origin}/bouncer/index.html`);
  assert.deepEqual(await chosen(), [1, 'SHARP']);
  await page.locator('#need-coin-overlay [data-ai="2"]').tap();
  assert.deepEqual(await chosen(), [2, 'WICKED']);
  assert.equal(await page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible')), true, 'choosing is not playing');
  await page.evaluate(() => document.getElementById('insert-coin-btn').click());
  await gameReady(page);
  await page.waitForTimeout(500);
  await page.keyboard.press('ArrowLeft', { delay: 100 });
  await page.waitForFunction(() => window.blipAiLevel === 1);
  assert.equal(await page.evaluate(() => getCoins()), 1, 'nor is the stick');
});

test('someone new on a phone: Play is the one big button, and one tap starts a game for one', async (t) => {
  const { page, origin } = await openPage(t, { viewport: PHONE, hasTouch: true, isMobile: true });
  await page.goto(`${origin}/bubbler/index.html`);
  assert.ok(!await page.locator('.friend-tab').isVisible(), 'a friend can come later');
  const [play, friend] = await Promise.all(['.nco-play', '.nco-net'].map((s) => page.locator(s).evaluate((el) => parseFloat(getComputedStyle(el).fontSize))));
  assert.ok(play > 2 * friend, `Play stands out: ${play} px against ${friend} px`);
  await page.locator('.nco-play').tap(); // the game may still be loading
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-in-play'));
  assert.equal(await page.evaluate(() => getCoins()), 0, 'one tap, one coin');
  assert.ok(!await page.locator('#net-card').isVisible());
});

test('the end of a game stays in view; starting again without a credit brings up the coin wall', async (t) => {
  const { page, origin } = await openPage(t, { viewport: DESKTOP });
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

test("today's game is the same for everyone, is won with its bronze medal, and counts the days in a row", async (t) => {
  const { page, origin } = await openPage(t, { viewport: DESKTOP, newDay: true });
  const day = async (date, path) => { await page.clock.setFixedTime(new Date(date)); await page.goto(origin + path); };
  await day('2026-12-21T12:00:00', '/home.html');
  const games = await page.evaluate(() => Object.keys(BLIP_GAMES).filter((s) => BLIP_GAMES[s].medals).length);
  const days = [];
  for (let d = 1; d <= games; d++) { await page.clock.setFixedTime(new Date(2027, 0, d, 12)); days.push(await page.evaluate(() => blipToday().slug)); }
  assert.equal(new Set(days).size, games, `every game has its day: ${days}`);
  await day('2026-12-21T12:00:00', '/home.html');
  const badge = () => page.locator('#app-grid .app-badge.today').allTextContents();
  assert.deepEqual(await badge(), ['TODAY']);
  const first = await page.evaluate(() => blipToday());
  // Short of the bronze medal, or in another game, nothing is won.
  assert.deepEqual(await page.evaluate(({ slug, goal }) => [blipWinToday(slug, goal - 1), blipWinToday('rally', 1e6)], first), [0, 0]);
  // The arcade opens at it.
  await page.goto(`${origin}/index.html`);
  assert.equal(await page.getAttribute('.card-focused', 'data-machine'), first.slug);
  await page.goto(`${origin}/${first.slug}/index.html`);
  assert.match(await page.textContent('.nco-msg'), /^TODAY'S GAME: SCORE [\d,]+ TO WIN THE DAY$/);
  await page.evaluate((score) => window.blipGameOver(score), first.goal);
  assert.equal(await page.textContent('.today-note'), "★ Today's game won!");
  await day('2026-12-22T12:00:00', '/home.html');
  assert.deepEqual(await badge(), ['TODAY']);
  assert.equal(await page.evaluate(() => { const t = blipToday(); return blipWinToday(t.slug, t.goal); }), 2);
  await page.reload();
  assert.deepEqual(await badge(), ['★ 2']);
  // A day missed starts again.
  await day('2026-12-24T12:00:00', '/home.html');
  assert.equal(await page.evaluate(() => blipToday().row), 0);
});

test("a friend's dare shows the score to beat, stays out of this device's best, and can be sent back", async (t) => {
  const { page, origin } = await openPage(t, { viewport: DESKTOP });
  await page.goto(`${origin}/serpent/index.html?beat=300`);
  await gameReady(page);
  assert.equal(await page.textContent('.nco-msg'), 'CAN YOU BEAT 300?');
  assert.equal(await page.evaluate(() => window.blipGoal(3)), 300);
  assert.equal(await page.evaluate(() => window.blipHighScore()), 0, 'a best belongs to one device: a dare never sets it');
  const medals = await page.evaluate(() => [0, 1, 2].map((i) => window.blipGoal(i)));
  assert.ok(medals[0] > 0 && medals[0] < medals[1] && medals[1] < medals[2], `medals climb: ${medals}`);
  await page.evaluate(() => {
    navigator.clipboard.writeText = (text) => { window.__copied = text; return Promise.resolve(); };
    window.blipGameOver(120);
  });
  assert.equal(await page.evaluate(() => window.blipHighScore()), 120);
  await page.click('.dare-tab');
  await page.waitForFunction(() => window.__copied);
  assert.match(await page.evaluate(() => window.__copied), /^I scored 120 in Serpent.*\/serpent\/\?beat=120$/);
  // A medal goes along, and a won day with its row.
  await page.evaluate(() => {
    const day = blipToday().day;
    window.blipToday = () => ({ slug: 'serpent', day, goal: 300, won: true, row: 3 });
    window.__copied = '';
    window.blipGameOver(2500);
  });
  await page.click('.dare-tab');
  await page.waitForFunction(() => window.__copied);
  assert.match(await page.evaluate(() => window.__copied), /^🥈 I scored 2,500 in Serpent, today's game on BLIP, and have won 3 days in a row\. Can you beat it\? http/);
  assert.equal(await page.evaluate(() => document.activeElement.id), 'glcanvas', 'the keys go back to the game');
  // The next game takes the button away: with a credit left, and out of credits once the coin it waits for is in.
  for (const credits of [1, 0]) {
    await page.evaluate((n) => { sessionStorage.setItem('blip-coins', n); window.blipGameOver(120); }, credits);
    assert.equal(await page.isVisible('.dare-tab'), true);
    assert.equal(await page.evaluate(() => window.blipSpendCoin()), credits, 'the game starts, or waits for a coin');
    if (!credits) await page.evaluate(() => document.getElementById('insert-coin-btn').click());
    assert.equal(await page.isVisible('.dare-tab'), false, `${credits} credits`);
  }
  await page.evaluate(() => { window.blipGameOver(120); window.blipSetMode(2); });
  assert.equal(await page.isVisible('.dare-tab'), false, 'the title is back');
  // A match has no medals or dares.
  assert.deepEqual(await page.evaluate(() => {
    window.blipNetMatch = {};
    const goals = [0, 1, 2, 3].map((i) => window.blipGoal(i));
    window.blipNetMatch = null;
    return goals;
  }), [0, 0, 0, 0]);
});

/** Resolves once the controls card has stopped sliding. */
async function cardSettled(page) {
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  await page.waitForFunction(() => document.getElementById('controls-card').getAnimations().length === 0);
}

for (const [label, phoneish] of [['a PC', false], ['a phone', true]]) {
  test(`on ${label} the controls card stays away until its button is pressed, then shows every control`, async (t) => {
    const size = phoneish ? PHONE : DESKTOP;
    const { page, origin } = phoneish ? await openPhone(t, size) : await openPage(t, { viewport: size });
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

// Every game by real touches with each controller it offers, on a phone held upright and then turned on its side.
const HELD = { portrait: PHONE, landscape: { width: PHONE.height, height: PHONE.width } };
const DIRECTIONS = /\+(Arrow(Left|Right|Up|Down)|Key[WASD]) /;
for (const slug of GAME_SLUGS) {
  test(`${slug} answers its controllers on a phone in portrait and landscape`, async (t) => {
    for (const controls of slug === 'rally' ? ['stick'] : ['touch', 'stick', 'pad']) {
      const p = await phone(t, slug, controls);
      // In play, as a game would say: sideways the top sign is gone and the picture has the whole height.
      await p.page.evaluate(() => document.documentElement.setAttribute('data-in-play', ''));
      for (const [way, size] of Object.entries(HELD)) {
        const at = `${slug}, ${controls}, ${way}`;
        await emulatePhone(p.page, size);
        await p.page.waitForFunction((way) => document.documentElement.dataset.layout === (way === 'portrait' ? 'upright' : way), way);
        await p.page.waitForTimeout(250);
        const middle = async (selector) => {
          const r = await p.page.locator(selector).first().boundingBox();
          assert.ok(r && r.x >= 0 && r.y >= 0 && r.x + r.width <= size.width + 1 && r.y + r.height <= size.height + 1, `${at}: ${selector} is on the screen: ${JSON.stringify(r)}`);
          return [r.x + r.width / 2, r.y + r.height / 2, r];
        };
        const press = async (selector) => {
          const [x, y] = await middle(selector);
          await p.down(2, x, y);
          await p.page.waitForTimeout(80);
          await p.up(2);
          assert.match(await p.keys(), /\+(Space|Key\w+) .*-(Space|Key\w+)/, `${at}: ${selector} presses and lets go`);
        };
        if (slug === 'rally') {
          const [x, y, r] = await middle('blip-deck [part~="dial"]'), R = r.width * (way === 'portrait' ? 0.62 : 0.4);   // on the ring; sideways, on the knob (the ring lies over the picture)
          const before = await p.page.evaluate(() => blipDial.position());
          await p.down(1, x + R, y);
          // Watched as it turns: a point scored meanwhile puts the bat back in the middle. The match may be lost by now
          // and the bats still until the next, which turning on starts once the end screen has had its time.
          let turned = false;
          for (let a = 0.1; a < 2.5 || !turned && a < 40; a += 0.1) {
            await p.move(1, x + R * Math.cos(a), y + R * Math.sin(a));
            await p.page.waitForTimeout(16);
            turned ||= await p.page.evaluate((b) => blipDial.position() !== b, before);
          }
          await p.up(1);
          assert.ok(turned, `${at}: the dial moves the bat`);
        } else if (controls === 'touch') {
          const kind = await p.page.evaluate(() => document.documentElement.getAttribute('data-touch'));
          // Upright the thumb works the strip; sideways, the picture itself.
          const [x, y] = await middle(way === 'portrait' ? '.ts-glass' : '#glcanvas');
          const from = [x - 60, y + 20];
          await p.down(1, ...from);
          if (kind === 'drag') {
            const read = () => p.page.evaluate(() => [blipTouchDown(0), blipTouchPos(0, 0)]);
            const [down, left] = await read();
            await p.move(1, from[0] + 60, from[1]);
            await p.page.waitForTimeout(100);
            assert.ok(down === 2 && (await read())[1] > left, `${at}: the ship follows the finger`);
            await p.up(1);
          } else {
            await p.move(1, from[0] + 30, from[1] - 4);
            await p.move(1, from[0] + 60, from[1] - 8);
            await p.page.waitForTimeout(80);
            await p.up(1);
            const keys = await p.keys() + ' ';
            assert.match(keys, DIRECTIONS, `${at}: a drag steers`);
            const held = (sign) => [...keys.matchAll(new RegExp(`\\${sign}(\\w+) `, 'g'))].map((m) => m[1]).sort().join();
            assert.equal(held('-'), held('+'), `${at}: lifting the finger lets go of every key`);
            if (kind === 'action') for (const button of [1, 2]) await press(`.ts-action[data-button="${button}"]`);
          }
        } else {
          const part = controls === 'stick' ? 'stick' : 'dpad';
          const [x, y, r] = await middle(`blip-deck [part~="${part}"]`);
          await p.down(1, x, y);
          await p.move(1, x + r.width * 0.38, y);
          await p.page.waitForTimeout(120);
          await p.up(1);
          const keys = await p.keys() + ' ';
          assert.match(keys, /\+(ArrowRight|KeyD) /, `${at}: the ${part} steers right`);
          assert.match(keys, /-(ArrowRight|KeyD) /, `${at}: and springs back`);
          await press('blip-deck [part~="button"]');
        }
      }
      await p.page.context().close();
    }
  });
}
