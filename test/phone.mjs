// A phone in the hand: every game in the arcade upright and turned, each controller by real touches, the fullscreen
// button, and none of the phone's own gestures getting in the way of play. A game is slow to start, so everything asked of
// all of them is asked of one page each.
import test from 'node:test';
import { GAME_SLUGS } from './lib/games.mjs';
import assert from 'node:assert/strict';
import { gameReady, playAnimationsAt } from './lib/harness.mjs';
import { holdPhone, UPRIGHT, SIDEWAYS } from './lib/phone.mjs';
import { GAMES } from './lib/games.mjs';

playAnimationsAt(4);

const DIRECTIONS = /\+(Arrow(Left|Right|Up|Down)|Key[WASD]) /;
const sideways = (view) => view === SIDEWAYS;

/** The picture fills the screen, and the controls stand clear of it: the drive at its left, the buttons at its right. */
function fills({ picture, controls, scrolls }, view, at, touch) {
  assert.equal(scrolls, false, `${at}: nothing to scroll`);
  assert.ok(controls.every((r) => r.left >= 0 && r.right <= view.width && r.top >= 0 && r.bottom <= view.height), `${at}: controls on the screen`);
  if (!sideways(view)) return assert.ok(picture.w > view.width * 0.98, `${at}: as wide as the screen: ${Math.round(picture.w)}`);
  const left = touch ? 0 : controls[0].right, right = Math.min(view.width, ...controls.slice(touch ? 0 : 1).map((r) => r.left));
  assert.ok(left <= picture.left + 1 && picture.right <= right + 1, `${at}: the drive at its left, the buttons at its right: ${JSON.stringify({ picture, controls })}`);
  assert.ok(picture.h > view.height * 0.98 || picture.w > right - left - 16, `${at}: as tall as the screen, or all there is between the controls`);
}

/** The stick or the pad steers and springs back; the first button presses and lets go. */
async function deckAnswers(p, at) {
  const { left, top, right, bottom } = (await p.placed()).controls[0], x = (left + right) / 2, y = (top + bottom) / 2;
  await p.down(1, x, y);
  await p.move(1, x + (right - left) * 0.38, y);
  await p.page.waitForTimeout(120);
  await p.up(1);
  assert.match(await p.keys(), /\+(ArrowRight|KeyD) .*-(ArrowRight|KeyD)/, `${at}: steers right and springs back`);
  assert.match(await p.press('blip-deck [part~="button"]'), /\+(Space|Key\w+) .*-(Space|Key\w+)/, `${at}: the button presses and lets go`);
}

/** A finger steers, on the strip upright and on the picture itself sideways, and lets go of every key it held. */
async function touchAnswers(p, kind, view, at) {
  const r = await p.page.locator(sideways(view) ? '#glcanvas' : '.ts-glass').first().boundingBox();
  const x = r.x + r.width / 2 - 60, y = r.y + r.height / 2 + 20;
  const read = () => p.page.evaluate(() => [blipTouchDown(0), blipTouchPos(0, 0)]);
  await p.down(1, x, y);
  const [down, left] = await read();
  await p.move(1, x + 30, y - 4);
  await p.move(1, x + 60, y - 8);
  await p.page.waitForTimeout(80);
  if (kind === 'drag') assert.ok(down === 2 && (await read())[1] > left, `${at}: the ship follows the finger`);
  await p.up(1);
  if (kind === 'drag') return;
  const keys = await p.keys() + ' ', held = (sign) => [...keys.matchAll(new RegExp(`\\${sign}(\\w+) `, 'g'))].map((m) => m[1]).sort().join();
  assert.match(keys, DIRECTIONS, `${at}: a drag steers`);
  assert.equal(held('-'), held('+'), `${at}: lifting the finger lets go of every key`);
  if (kind === 'action') for (const button of [1, 2]) assert.match(await p.press(`.ts-action[data-button="${button}"]`), /\+(Space|Key\w+) .*-(Space|Key\w+)/, `${at}: button ${button}`);
}

/** A finger going round the dial moves the bat. */
async function dialAnswers(p, view, at) {
  const { left, top, right } = (await p.placed()).controls[0], x = (left + right) / 2, y = top + (right - left) / 2, R = (right - left) * (sideways(view) ? 0.4 : 0.62); // on the ring; sideways, on the knob
  const before = await p.page.evaluate(() => blipDial.position());
  await p.down(1, x + R, y);
  // Watched as it turns: a point scored meanwhile puts the bat back in the middle. The match may be lost by now and the
  // bats still until the next, which turning on starts once the end screen has had its time.
  let turned = false;
  for (let a = 0.1; a < 2.5 || !turned && a < 40; a += 0.1) {
    await p.move(1, x + R * Math.cos(a), y + R * Math.sin(a));
    await p.page.waitForTimeout(16);
    turned ||= await p.page.evaluate((b) => blipDial.position() !== b, before);
  }
  await p.up(1);
  assert.ok(turned, `${at}: the dial moves the bat`);
}

for (const { slug, buttons, touch, net } of GAMES) {
  test(`${slug} in the hand: it fills the screen upright and turned, waits for a touch when turned, answers every controller, and outlives a jump of the clock`, async (t) => {
    const p = await holdPhone(t, slug), { page } = p;
    if (net) {
      const pill = await page.locator('.friend-tab').boundingBox(), { picture, controls } = await p.placed();
      const over = (r) => pill.x < r.right && pill.x + pill.width > r.left && pill.y < r.bottom && pill.y + pill.height > r.top;
      assert.deepEqual([{ ...picture, bottom: picture.top + picture.h }, ...controls].filter(over), [], `${slug}: Play with a friend covers neither the title nor a control: ${JSON.stringify(pill)}`);
    }
    // In play from here on: that the game is lost meanwhile (a snake left alone), the page does not hear.
    await page.evaluate(() => { document.documentElement.setAttribute('data-in-play', ''); window.blipGameOver = window.blipSetMode = () => 0; });
    for (const controls of slug === 'rally' ? ['dial'] : ['stick', 'pad', 'touch']) {
      if (/pad|touch/.test(controls)) await page.evaluate((c) => blipSetControls(c), controls);
      for (const view of controls === 'pad' ? [SIDEWAYS, UPRIGHT] : [UPRIGHT, SIDEWAYS]) {
        const at = `${slug}, ${controls}, ${view.width}x${view.height}`;
        if (await page.evaluate(() => innerWidth) !== view.width) {
          await p.turn(view);
          assert.equal(await p.has('data-paused'), true, `${at}: turned round, it waits`);
          await page.touchscreen.tap(view.width / 2, view.height / 2);
          assert.equal(await p.has('data-paused'), false, `${at}: and goes on`);
          await p.keys();
        }
        const now = await p.placed();
        fills(now, view, at, controls === 'touch');
        if (controls === 'touch') { await touchAnswers(p, touch.kind, view, at); continue; }
        assert.equal(now.drive, controls, at);
        assert.equal(now.controls.length, 1 + (buttons || ['START']).length, `${at}: the drive and its buttons`);
        await (controls === 'dial' ? dialAnswers(p, view, at) : deckAnswers(p, at));
      }
    }
    await page.clock.install();
    await page.clock.fastForward(180000);
    await page.evaluate(() => new Promise((done) => { let left = 12; (function next() { if (left--) requestAnimationFrame(next); else done(); })(); }));
    assert.equal(await page.evaluate(() => document.getElementById('loader').style.display), 'none', `${slug}: the clock jumped and the game stopped`);
  });
}

test('a wide thumb that lands beside the stick and pushes askew still goes the right way, and never hits a button of the page', async (t) => {
  const OFF = 30, SKEW = 15, RADIUS = 28; // px off the middle each way, degrees off the way meant, px of a broad thumb
  for (const { slug, stick } of GAMES.filter((g) => ['serpent', 'brawler', 'coast', 'kubo'].includes(g.slug))) { // each tuning of the stick, one button and two
    const p = await holdPhone(t, slug, { game: false }), { page } = p;
    await page.locator('#fs-toggle').tap();
    await page.evaluate(() => { window.held = new Set(); addEventListener('blip-input', ({ detail: { name, down } }) => window.held[down ? 'add' : 'delete'](name)); });
    const ways = stick?.straight < 45 ? [['right,up', 45], ['down,right', 135], ['down,left', 225], ['left,up', 315]] : [['up', 0], ['right', 90], ['down', 180], ['left', 270]];
    for (const view of [UPRIGHT, SIDEWAYS]) {
      if (sideways(view)) await p.turn(view);
      const at = `${slug} at ${view.width}x${view.height}`, [{ left, top, right, bottom }] = (await p.placed()).controls;
      for (const [i, [way, angle]] of ways.entries()) for (const skew of [-SKEW, SKEW]) {
        const [dx, dy] = [[-OFF, -OFF], [OFF, OFF], [-OFF, OFF], [OFF, -OFF]][(i + (skew > 0)) % 4];
        const x = (left + right) / 2 + dx, y = (top + bottom) / 2 + dy, a = (angle + skew) * Math.PI / 180;
        await p.down(1, x, y, RADIUS);
        await p.move(1, x + 40 * Math.sin(a), y - 40 * Math.cos(a));
        const held = await page.evaluate(() => [...window.held].sort().join());
        await p.up(1);
        assert.equal(held, way, `${at}: landed ${dx},${dy}, pushed at ${angle + skew} degrees`);
        await page.waitForFunction(() => !window.held.size);
      }
      const hit = await page.evaluate((off) => [...document.querySelector('blip-deck').shadowRoot.querySelectorAll('.stick, .cap')].map((el) => el.getBoundingClientRect()).filter((r) => r.width)
        .flatMap((r) => [[r.left - off, r.top], [r.right + off, r.top], [r.left, r.top - off], [r.right, r.top - off]]).map(([x, y]) => document.elementFromPoint(x, y)?.closest('button, a')?.id).filter(Boolean), OFF);
      assert.deepEqual(hit, [], `${at}: a thumb ${OFF}px beside a control`);
    }
    await page.context().close();
  }
});

test('the fullscreen button: no bar, a larger picture, kept for the next page; its way back over neither the game nor a control', async (t) => {
  const p = await holdPhone(t, 'raider', { view: SIDEWAYS }), { page } = p;
  const before = (await p.placed()).picture;
  await page.locator('#fs-toggle').tap();
  await page.waitForTimeout(300);
  const after = (await p.placed()).picture;
  assert.ok(after.h > before.h * 1.15 && after.h > SIDEWAYS.height * 0.98, `${Math.round(before.h)} then ${Math.round(after.h)}`);
  assert.equal(await page.locator('#marquee-bar').isVisible(), false);
  await page.reload();
  await gameReady(page);
  assert.equal(await p.has('data-fullscreen'), true, 'the next page keeps it');
  for (const view of [{ width: 375, height: 553 }, UPRIGHT]) { // an iPhone SE, too
    await p.turn(view);
    const { picture, controls } = await p.placed(), at = `${view.width}x${view.height}`, deck = Math.min(...controls.map((r) => r.top));
    assert.ok(picture.w > view.width - 5 && picture.top === 0 && picture.h < deck, `${at}: ${JSON.stringify(picture)}`);
    if (view === UPRIGHT) {
      const out = await page.locator('#fs-toggle').boundingBox();
      assert.ok(out.y >= picture.h - 1 && out.y + out.height < deck, `${at}: ${JSON.stringify({ out, picture, deck })}`);
    }
  }
  await page.locator('#fs-toggle').tap();
  await page.waitForTimeout(300);
  assert.equal(await page.locator('#marquee-bar').isVisible(), true, 'the bar is back');
});

test('the phone keeps its gestures to itself: no menu, no selection, no zoom, no scroll; a code can still be typed', async (t) => {
  const { page } = await holdPhone(t, 'brawler', { game: false });
  const taken = await page.evaluate(() => {
    document.body.append(Object.assign(document.createElement('input'), { id: 'name-field' }));
    const on = (selector, type) => { const e = new Event(type, { bubbles: true, cancelable: true }); document.querySelector(selector).dispatchEvent(e); return e.defaultPrevented; };
    return { free: ['#glcanvas', '#topbar'].flatMap((at) => ['contextmenu', 'selectstart', 'dragstart', 'dblclick', 'gesturestart', 'touchstart'].filter((type) => !on(at, type)).map((type) => `${type} on ${at}`)),
      field: on('#name-field', 'contextmenu') };
  });
  assert.deepEqual(taken, { free: [], field: false }, 'and a name can still be copied and pasted');
  await page.locator('.friend-tab').tap();
  const code = page.locator('.net-code-input');
  await code.tap();
  await code.pressSequentially('ac');
  assert.equal((await code.inputValue()).toLowerCase(), 'ac');
  assert.ok(await code.evaluate((el) => parseFloat(getComputedStyle(el).fontSize)) >= 16, 'iOS zooms in on a smaller field');
});

test('a tap on the middle of the picture starts every game opened from the Home Screen', async (t) => {
  for (const slug of GAME_SLUGS) {
    const { page } = await holdPhone(t, slug, { query: '?app' });
    await page.waitForTimeout(500);
    for (let taps = 0; taps < (slug === 'brawler' ? 2 : 1); taps++) { // Brawler's second chooses the fighter
      const at = await page.evaluate(() => { const r = document.getElementById('glcanvas').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
      await page.touchscreen.tap(...at);
      await page.waitForTimeout(600);
    }
    assert.ok(await page.evaluate(() => document.documentElement.hasAttribute('data-in-play')), slug);
  }
});

test('a tap on the picture starts the game; under the controls card of an app it waits, silent, and goes on with its sound; and the end of a touch wakes the sound', async (t) => {
  const p = await holdPhone(t, 'kubo', { query: '?app&controls=stick' }), { page } = p;
  await page.waitForTimeout(500);
  await page.touchscreen.tap(195, 300);
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-in-play') && Howler.ctx?.state === 'running', null, { timeout: 8000 });
  const sound = (state) => page.waitForFunction((state) => Howler.ctx.state === state, state, { timeout: 5000 });
  await page.locator('#card-button').tap();
  await sound('suspended');
  assert.equal(await p.has('data-paused'), true);
  await page.evaluate(() => document.getElementById('controls-card').dispatchEvent(new Event('touchend', { bubbles: true }))); // a finger lifted from the card
  await page.waitForTimeout(300);
  await sound('suspended');
  await page.locator('#card-button').tap();
  await sound('running');
  assert.equal(await p.has('data-paused'), false);
  await page.evaluate(() => Howler.ctx.suspend()); // by a phone call, say: iOS starts sound at a touch's end, not its start
  await page.evaluate(() => document.dispatchEvent(new Event('touchend', { bubbles: true })));
  await sound('running');
});
