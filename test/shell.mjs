// The game shell: fullscreen leaves a PC the top bar and the picture, the cabinet plays from its own controls and the
// keyboard, sound and faults are handled, and coins need no mouse.

import test from 'node:test';
import assert from 'node:assert/strict';
import { GAMES } from './lib/games.mjs';
import { openPage, gameReady, machineReady, arrivedAt, DESKTOP } from './lib/harness.mjs';

/** A page of its own for one case; `open(path)` goes there and waits until it can be used. */
async function shell(t, viewport = DESKTOP, hasTouch = false) {
  const { page, origin } = await openPage(t, { hasTouch, viewport });
  const open = async (path) => {
    await page.goto(`${origin}/${path}`);
    if (path.includes('/')) await gameReady(page);
    else if (path === 'index.html') await machineReady(page);
  };
  return { page, open, at: (path) => arrivedAt(page, `${origin}/${path}`) };
}

const wall = (page) => page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible'));
const coins = (page) => page.evaluate(() => getCoins());
const focused = (page, title) => page.waitForFunction((title) =>
  document.querySelector('.card-focused .card-title').textContent === title, title);
/** The aisle has come to rest with the player stepped up to a machine, or standing back. */
const standing = (page, up) => page.waitForFunction((up) => {
  const grid = document.getElementById('game-grid');
  return grid.hasAttribute('data-stepped-up') === up && !grid.hasAttribute('data-aisle-moving');
}, up);

test('fullscreen on a PC is the top bar and the picture, and comes off again', async (t) => {
  const { page, open } = await shell(t);
  await open('meteors/index.html');
  const state = () => page.evaluate(() => {
    const c = document.getElementById('glcanvas'), r = c.getBoundingClientRect(), topbar = document.getElementById('topbar');
    return { panel: topbar.querySelector('blip-deck').checkVisibility(), barHeight: topbar.getBoundingClientRect().height,
      box: [r.left, r.top, r.width, r.height], buf: [c.width, c.height],
      marqueeBottom: document.getElementById('marquee-bar').getBoundingClientRect().bottom };
  });
  const before = await state();
  assert.equal(before.panel, true);

  await page.evaluate(() => blipSetFullscreen(true));
  await page.waitForFunction(() => document.getElementById('glcanvas').width === innerWidth);
  const on = await state();
  assert.equal(on.panel, false, 'the deck panel is still shown');
  assert.equal(on.barHeight, 0, 'the collapsed bar still takes up screen space');
  assert.deepEqual(on.box, [0, on.marqueeBottom, 1280, 800 - on.marqueeBottom], 'the picture does not run edge to edge under the bar');
  // No window resize happened: the drawing buffer has to follow anyway.
  assert.deepEqual(on.buf, [on.box[2], on.box[3]], 'the drawing buffer kept its old size');
  await page.evaluate(() => blipSetFullscreen(false));
  await page.waitForFunction((width) => document.getElementById('glcanvas').width === width, before.buf[0]);
  assert.deepEqual(await state(), before, 'turning it off did not restore the layout');
});

test('the choice carries to the next page, where the cabinet drops its deck', async (t) => {
  const { page, open } = await shell(t, { width: 1920, height: 1080 });
  await open('index.html');
  await page.evaluate(() => blipSetFullscreen(true));
  assert.equal(await page.locator('blip-deck').count(), 0, 'the arcade has a deck of its own');
  await page.waitForFunction(() => document.documentElement.scrollHeight <= innerHeight); // no scrolling on a 1080p kiosk
  await open('serpent/index.html');
  assert.ok(await page.evaluate(() => document.documentElement.hasAttribute('data-fullscreen')), 'the game page forgot the choice');
  assert.equal(await page.evaluate(() => document.querySelector('#topbar blip-deck').checkVisibility()), false, 'the game page still shows its deck');

  // A mouse left lying loses its pointer.
  const idle = () => page.evaluate(() => document.documentElement.hasAttribute('data-cursor-idle'));
  await page.mouse.move(400, 400);
  assert.equal(await idle(), false);
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-cursor-idle'));
});

test('on the cabinet, up steps up to the machine and up again plays it; down or a walk steps back', async (t) => {
  const { page, open, at } = await shell(t);
  await open('index.html');
  assert.equal(await page.evaluate(() => new Set([...document.querySelectorAll('.card')].map((c) => c.offsetTop)).size), 1,
    'the machines should share one horizontal aisle');
  await page.keyboard.press('ArrowUp');
  await standing(page, true);
  await focused(page, 'RALLY');
  assert.equal(await page.evaluate(() => blipArcadeSound.state().ducked), true, 'stepping up quietens the room');
  await page.keyboard.press('ArrowDown');
  await standing(page, false);
  await page.keyboard.press('ArrowUp');
  await standing(page, true);
  await page.keyboard.press('ArrowRight');
  await focused(page, 'BOUNCER');
  await standing(page, false);
  // Up, up: with a coin in, the second Up plays the machine.
  await page.locator('.card-focused .machine-coinbox').click();
  await page.keyboard.press('ArrowUp');
  await standing(page, true);
  await page.keyboard.press('ArrowUp');
  await at('bouncer/index.html');
});

test('each machine wears its own marquee and starts from its own controls', async (t) => {
  const { page, open, at } = await shell(t);
  await open('index.html');
  const room = await page.evaluate(() => {
    const cards = [...document.querySelectorAll('.card')], card = document.querySelector('.card-focused');
    return { bar: document.querySelector('.top-marquee-bar').getBoundingClientRect().height,
      barTitle: Boolean(document.querySelector('.top-marquee-bar #marquee-name')), title: card.querySelector('.card-title').textContent,
      tall: card.offsetHeight >= Math.min(500, document.getElementById('game-grid').clientHeight - 50) - 1, count: cards.length,
      bare: cards.filter((c) => !c.querySelector('.machine-coinbox') || !c.querySelector('.machine-start')).map((c) => c.dataset.machine) };
  });
  assert.deepEqual(room, { bar: 60, barTitle: false, title: 'RALLY', tall: true, count: GAMES.length, bare: [] });

  // Enter through the selected machine's own coin door.
  await page.locator('.card-focused .machine-coinbox').click();
  await page.keyboard.press('ArrowRight');
  await focused(page, 'BOUNCER'); // the machine is picked when the walk arrives at it
  await page.keyboard.press(' ');
  await at('bouncer/index.html');
  assert.ok([0, 1].includes(await coins(page)), 'the inserted credit reaches the game or starts play');
});

test('a phone shows a game its title upright and not sideways', async (t) => {
  const { page, open } = await shell(t, { width: 390, height: 844 }, true);
  await open('defender/index.html');
  for (const [width, height, visibility] of [[390, 844, 'visible'], [320, 700, 'visible'], [844, 390, 'hidden']]) {
    await page.setViewportSize({ width, height });
    await page.waitForFunction((visibility) => getComputedStyle(document.querySelector('#marquee-name')).visibility === visibility, visibility);
  }
});

test('a game that traps says so and goes back to the cabinet; a lost picture loads again', async (t) => {
  const { page, open, at } = await shell(t);
  const status = () => page.evaluate(() => document.getElementById('status').textContent);
  await open('serpent/index.html');
  await page.evaluate(() => { dispatchEvent(new ErrorEvent('error', { error: new WebAssembly.RuntimeError('unreachable') })); });
  assert.equal(await status(), 'GAME STOPPED');
  assert.notEqual(await page.evaluate(() => getComputedStyle(document.getElementById('loader')).display), 'none');
  await at('index.html');

  // A lost GL context loads the game again, with no dialog to hang on; nor do the runtime's own alerts raise one.
  await open('serpent/index.html');
  page.on('dialog', () => assert.fail('a dialog opened'));
  await page.evaluate(() => {
    alert('x');
    window.__mark = 1;
    document.getElementById('glcanvas').dispatchEvent(new Event('webglcontextlost', { cancelable: true }));
  });
  assert.equal(await status(), 'ONE MOMENT');
  await page.waitForFunction(() => !window.__mark && location.pathname === '/serpent/index.html');
});

test('no page is wider than a 360px phone', async (t) => {
  const { page, open } = await shell(t, { width: 360, height: 760 }, true);
  for (const path of ['index.html', 'home.html', 'lobby.html']) {
    await open(path);
    // A page that overflows makes a phone lay it out wider and zoom out.
    assert.deepEqual(await page.evaluate(() => [innerWidth, document.documentElement.scrollWidth]), [360, 360], path);
  }
});

test('M toggles sound and the choice carries to the next page', async (t) => {
  const { page, open } = await shell(t);
  const muted = () => page.evaluate(() => [Howler._muted, document.documentElement.hasAttribute('data-muted'), localStorage.getItem('blip-mute')]);
  await open('meteors/index.html');
  assert.deepEqual(await muted(), [false, false, null]);
  await page.keyboard.press('m');
  assert.deepEqual(await muted(), [true, true, '1']);
  // The cabinet's own sounds leave through one gain, shut with it.
  assert.equal(await page.evaluate(() => blipOut(getKioskAudio()).gain.value), 0);

  await open('index.html');
  assert.deepEqual(await muted(), [true, true, '1'], 'the next page forgot it');
  await page.keyboard.press('m');
  assert.deepEqual(await muted(), [false, false, '0'], 'M did not turn the sound back on');
});

test('a loud moment is rounded off at the page\'s way out, not cut', async (t) => {
  const { page, open } = await shell(t);
  await page.addInitScript(() => {
    const { connect, disconnect } = AudioNode.prototype;
    window.__outs = new Set();
    AudioNode.prototype.connect = function (to, ...more) { if (to === this.context.destination) __outs.add(this); return connect.call(this, to, ...more); };
    AudioNode.prototype.disconnect = function (...from) { __outs.delete(this); return disconnect.apply(this, from); };
  });
  await open('meteors/index.html');
  await page.waitForFunction(() => window.Howler && Howler.ctx && [...__outs].some((n) => n instanceof WaveShaperNode));
  await page.keyboard.press('m');
  await page.keyboard.press('m');
  const peaks = await page.evaluate(async () => {
    const { ctx } = Howler, outs = [...__outs].filter((n) => n.context === ctx);
    await ctx.resume();
    Howler.stop();
    const tone = ctx.createOscillator(), loud = ctx.createGain(), heard = ctx.createAnalyser(), wave = new Float32Array(heard.fftSize);
    tone.connect(loud).connect(Howler.masterGain);
    for (const out of outs) out.connect(heard);
    tone.start();
    const peaks = [];
    for (const amp of [0.5, 1.6, 4]) {
      loud.gain.value = amp;
      await new Promise((done) => setTimeout(done, 300));
      heard.getFloatTimeDomainData(wave);
      peaks.push(Math.max(...wave));
    }
    tone.stop();
    return peaks;
  });
  assert.ok(Math.abs(peaks[0] - 0.5) < 0.01, `what fits is changed: ${peaks[0]}`);
  assert.ok(peaks[1] > 0.95 && peaks[1] < 1 && peaks[2] <= 1.001, `over the top comes out at ${peaks.slice(1)}`);
});

test('a PC arrives on a wall that says what to press; coins need no mouse: fire at the wall, 5 at any time', async (t) => {
  const { page, open, at } = await shell(t);
  await open('meteors/index.html');
  assert.equal(await page.evaluate(() => document.activeElement.id), 'glcanvas', 'the game does not have focus');
  assert.equal(await wall(page), true, 'no coin wall on arrival with no credit');
  const says = (selector) => page.evaluate((selector) => [...document.querySelectorAll('#need-coin-overlay ' + selector)]
    .filter((s) => s.offsetParent).map((s) => s.textContent).join(), selector);
  assert.equal(await says('.nco-play'), 'Play');
  assert.match(await says('.nco-how span'), /press Space/);
  assert.equal(await says('.nco-legend .pc-label'), 'TURN,THRUST,FIRE,HYPERSPACE'); // the keys, before the first coin
  await page.keyboard.press(' ');
  await page.waitForFunction(() => !document.getElementById('need-coin-overlay').classList.contains('visible'));
  assert.equal(await coins(page), 0, 'fire at the wall did not pay the owed start');
  await page.keyboard.press('5');
  assert.equal(await coins(page), 1);

  // And Backspace is the way back to the cabinet.
  await page.keyboard.press('Backspace');
  await at('index.html');
});
