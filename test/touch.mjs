// Touch input in the games: what a finger on the touch strip or Rally's dial sends to the canvas, and the game page's
// cards and coins. test/phone.mjs holds every game in the hand.
//
//   node --test --test-concurrency=1 test/touch.mjs        (after npm run build:web)

import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage, gameReady, arrivedAt, openPhone, PHONE, DESKTOP } from './lib/harness.mjs';
import { holdPhone } from './lib/phone.mjs';
import { GAME_SLUGS } from './lib/games.mjs';

/** A game on a phone, played by its touch strip (Rally by its dial). */
const phone = (t, slug) => holdPhone(t, slug, { query: '?controls=touch' });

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
  test(`${slug}: the strip spans the whole width of the picture, and a second finger never takes the ship from the first`, async (t) => {
    const p = await phone(t, slug);
    const { x, y, w, h } = await p.strip();
    const at = () => p.page.evaluate(() => Number(blipTouchPos(0, 0).toFixed(1)));
    const reads = [];
    for (const finger of [x + 2, x + w / 2, x + w - 2]) {
      await p.down(1, finger, y + h / 2);
      reads.push(await at());
      await p.up(1);
    }
    assert.deepEqual(reads, [0, 0.5, 1], 'left edge, middle and right edge of the strip');
    const read = async () => {
      await p.page.waitForTimeout(100);
      return [await p.page.evaluate(() => blipTouchDown(0)), await at()];
    };
    await p.down(1, x + w * 0.2, y + h / 2);
    await p.down(2, x + w * 0.8, y + h / 2);
    assert.deepEqual(await read(), [2, 0.2], 'a second finger landing is ignored');
    await p.up(2);
    await p.move(1, x + w * 0.4, y + h / 2);
    assert.deepEqual(await read(), [2, 0.4], 'the first finger still steers after the second lifts');
  });
}

test('Rally on a phone plays by its dial, not a strip: SERVE serves, and half a turn, grabbed beside the knob, moves the bat a third of its travel', async (t) => {
  const p = await phone(t, 'rally');
  const page = p.page;
  assert.equal(await p.has('data-touch'), false);
  assert.ok(await page.locator('blip-deck [part~="dial"]').isVisible());
  assert.equal(await page.locator('#touch-strip').isVisible(), false);
  assert.deepEqual(await page.evaluate(() => BLIP_GAMES.rally.touchControls), [['MOVE YOUR BAT', ['SPIN THE DIAL']], ['SERVE', ['TAP']]], 'the How to play card says so');

  const box = await page.locator('blip-deck [part~="dial"]').boundingBox();
  const cx = box.x + box.width / 2, cy = box.y + box.height / 2, R = box.width * 0.62;   // on the ring, off the knob
  const spin = async (from, to) => {
    const step = Math.sign(to - from) * 0.1;
    await p.down(1, cx + R * Math.cos(from), cy + R * Math.sin(from));
    for (let a = from + step; Math.abs(a - from) <= Math.abs(to - from) + 1e-6; a += step) {
      await p.move(1, cx + R * Math.cos(a), cy + R * Math.sin(a));
      await page.waitForTimeout(16);
    }
  };
  // How far the bat has gone in all, down less up. The CPU scores on an idle bat, and a point puts the bats back in the
  // middle (0.5) at one jump, which the turn goes on from: a jump does not count.
  await page.evaluate(() => {
    let seen = null;
    window.__gone = 0;
    (function watch() {
      const at = blipDial.position();
      if (seen !== null && at !== 0.5) window.__gone += at - seen;
      seen = at;
      requestAnimationFrame(watch);
    })();
  });
  const bat = () => page.evaluate(() => blipDial.position());
  // Turns start the game (a start puts the bats in the middle): turn a little until the bat answers, then let it settle.
  for (let i = 0; i < 6 && [0, 0.5].includes(await bat()); i++) {   // 0 on the title
    await spin(0, 0.6);
    await p.up(1);
    await page.waitForTimeout(500);
  }
  const way = await bat() > 0.5 ? -1 : 1, want = way / 3;   // where there is room; a third of the travel is half of the knob's 1½ turns
  await page.evaluate(() => { window.__gone = 0; });
  await spin(0, way * Math.PI);
  await page.waitForFunction((want) => Math.abs(window.__gone - want) < 0.04, want, { timeout: 8000 }).catch(() => {});
  await page.waitForTimeout(300);
  const gone = await page.evaluate(() => window.__gone);
  await p.up(1);
  assert.ok(Math.abs(gone - want) < 0.08, `half a turn moved the bat ${gone.toFixed(3)} of its travel, not ${want.toFixed(3)}`);
  await p.keys();
  assert.match(await p.press('blip-deck [part~="button"]'), /\+Space( -Arrow\w+)* -Space/);
});

test('Bubbler: touch blows a bubble, a slide runs, a flick up jumps, a lift stops; the whole strip is the player\'s own, even with a friend in the game', async (t) => {
  const p = await phone(t, 'bubbler');
  const { x, y, w, h } = await p.strip();
  const [left, cy] = [x + w * 0.25, y + h / 2];

  await p.down(1, left, cy);
  assert.equal(await p.keys(), '+KeyF -KeyF', 'touching blows one bubble');
  await p.move(1, left + 8, cy);
  assert.equal(await p.keys(), '', 'a slide under 10px does nothing');
  await p.move(1, left + 14, cy);
  assert.equal(await p.keys(), '+KeyD', 'a slide past 10px runs right');
  await p.move(1, left + 14, cy - 25);
  assert.equal(await p.keys(), '+KeyG -KeyG', 'a flick up jumps');
  await p.up(1);
  assert.equal(await p.keys(), '-KeyD', 'lifting the finger stops the run');

  await p.page.evaluate(() => window.blipSetMode(1));
  await p.down(1, x + w * .85, y + h * .8);
  await p.up(1);
  assert.equal(await p.keys(), '+KeyF -KeyF', 'the right side blows this player\'s own bubble');
});

test('fullscreen stays on the game while a finger is held down, and returns to the cabinet after two idle minutes', async (t) => {
  const p = await phone(t, 'defender');
  await p.page.evaluate(() => blipSetFullscreen(true));
  const { x, y, w, h } = await p.strip();
  await p.page.clock.install();
  await p.down(1, x + w / 2, y + h / 2);
  await p.page.clock.fastForward(180000);
  await p.page.waitForTimeout(1500);
  assert.match(p.page.url(), /defender/);
  await p.up(1);
  await p.page.clock.fastForward(180000);
  await arrivedAt(p.page, (url) => !url.pathname.includes('defender'), { timeout: 10000 });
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

for (const [label, size] of [['a PC', DESKTOP], ['a phone', PHONE]]) {
  test(`on ${label} the controls card stays away until its button is pressed, then shows every control`, async (t) => {
    const { page, origin } = size === PHONE ? await openPhone(t, size) : await openPage(t, { viewport: size });
    const failures = [];
    const out = () => page.evaluate(() => document.documentElement.hasAttribute('data-card'));
    await page.route('**/*.wasm', () => {});          // the card belongs to the shell; no game needs to run
    for (const slug of GAME_SLUGS) {
      await page.goto(`${origin}/${slug}/index.html`);
      await page.waitForSelector('#card-button');
      if (await out() || await page.isVisible('#controls-card')) failures.push(`${slug}: the card is out before it is asked for`);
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
          labels: document.querySelectorAll('#controls-card .pc-label').length,
          inside: box.left >= 0 && box.right <= viewport.width && box.top >= 0 && box.bottom <= viewport.height,
          focus: document.activeElement.id,
        };
      }, size);
      if (!card.labels) failures.push(`${slug}: no controls on the card`);
      if (!card.inside) failures.push(`${slug}: the card leaves the screen`);
      if (card.focus !== 'glcanvas') failures.push(`${slug}: the game lost the keyboard`);
      if (slug !== GAME_SLUGS[0]) continue;           // how it goes away is the shell's, the same in every game
      await page.keyboard.press('Escape');
      await page.waitForTimeout(300);
      assert.equal(await page.evaluate(() => window.__whirrs.join()), 'true,false', 'the arm whirs once out and once back');
      assert.equal(await out(), false, 'Escape puts the card away');
      await page.click('#card-button');
      await cardSettled(page);
      await page.mouse.click(size.width / 2, size.height / 2);
      await page.waitForTimeout(300);
      assert.equal(await out(), false, 'a click outside puts the card away');
      await page.emulateMedia({ reducedMotion: 'reduce' });
    }
    assert.deepEqual(failures, []);
  });
}
