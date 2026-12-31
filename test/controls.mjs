// Rally's dial on the game page: the deck reports grabs and turns (blip-deck's `dial` and `blip-turn`), and
// BlipController.bindDial makes the bat follow the knob, holding the keyboard's key until the bat is where the turn
// put it. Here a stand-in deck sends those events and a stand-in bat moves while its key is held, so every case is
// exact; test/touch.mjs turns the real deck's knob in the real game.

import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage } from './lib/harness.mjs';

const SWEEP = 3 * Math.PI;

/** Rally's page with a rig: a stand-in deck bound to the dial, a bat at 0.5 moving 0.01 a frame while I or K is held,
 *  and the canvas's keys recorded. */
async function rig(t) {
  const { page, origin } = await openPage(t);
  await page.goto(`${origin}/rally/index.html`);
  await page.waitForFunction(() => typeof window.BlipController === 'object' && document.getElementById('glcanvas'));
  await page.evaluate((SWEEP) => {
    // credits, so the coin wall lets the rig's keys through
    for (let i = 0; i < 20; i++) document.getElementById('insert-coin-btn').click();
    const deck = document.createElement('div'), canvas = document.getElementById('glcanvas');
    document.body.appendChild(deck);
    const r = window.rig = { deck, bat: 0.5, held: 0, keys: [], speed: 0.01 };
    for (const type of ['keydown', 'keyup']) window.addEventListener(type, (e) => {
      if (e.target !== canvas || !['KeyI', 'KeyK', 'KeyP'].includes(e.code)) return;
      r.keys.push((type === 'keydown' ? '+' : '-') + e.code);
      if (e.code !== 'KeyP') r.held = type === 'keyup' ? 0 : e.code === 'KeyK' ? 1 : -1;
    }, true);
    (function move() { r.bat = Math.min(1, Math.max(0, r.bat + r.held * r.speed)); requestAnimationFrame(move); }());
    BlipController.bindDial(deck, {
      up: { key: 'i', code: 'KeyI' }, down: { key: 'k', code: 'KeyK' }, tap: { key: 'p', code: 'KeyP' },
      sweep: SWEEP, position: () => r.bat,
    });
    const fire = (type, detail) => deck.dispatchEvent(new CustomEvent(type, { detail }));
    r.grab = (name = 'dial') => fire('blip-input', { name, down: true });
    r.lift = (name = 'dial') => fire('blip-input', { name, down: false });
    r.turn = (turn, steps = 1, name = 'dial') => { for (let i = 0; i < steps; i++) fire('blip-turn', { name, turn: turn / steps }); };
  }, SWEEP);
  // the bat has come to rest: no key held and the same place for 300ms
  const settle = async () => {
    for (let last = null, still = 0, waited = 0; still < 3 && waited < 8000; waited += 100) {
      await page.waitForTimeout(100);
      const now = await page.evaluate(() => rig.held + ':' + rig.bat);
      still = now === last && now.startsWith('0:') ? still + 1 : 0;
      last = now;
    }
  };
  const keys = () => page.evaluate(() => rig.keys.splice(0).join(' '));
  return { page, settle, keys, bat: () => page.evaluate(() => rig.bat), run: (fn, ...a) => page.evaluate(fn, ...a) };
}

const near = (a, b, d = 0.03) => Math.abs(a - b) <= d;

test('the deck\'s dial steers the bat', async (t) => {
  const r = await rig(t);
  // Two frames, for the last turn to be over: a grab before that goes on with it.
  t.beforeEach(() => r.page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))));

  await t.test('a turn clockwise holds down until the bat is a turn\'s share of its travel lower, then lets go', async () => {
    await r.run(() => { rig.grab(); rig.turn(Math.PI, 10); });
    await r.settle();
    assert.equal(await r.keys(), '+KeyK -KeyK');
    assert.ok(near(await r.bat(), 0.5 + 1 / 3), `half a turn is a third of the travel: ${await r.bat()}`);
    await r.run(() => rig.lift());
    assert.equal(await r.keys(), '', 'letting go of a turned dial is no tap');
  });

  await t.test('back the other way it holds up, and the bat comes back to where it was', async () => {
    await r.run(() => { rig.grab(); rig.turn(-Math.PI, 10); });
    await r.settle();
    assert.equal(await r.keys(), '+KeyI -KeyI');
    assert.ok(near(await r.bat(), 0.5), String(await r.bat()));
    await r.run(() => rig.lift());
  });

  await t.test('a slow, careful turn of many small steps moves it as far as one quick step', async () => {
    const from = await r.bat();
    await r.run(() => { rig.grab(); rig.turn(0.6, 100); });
    await r.settle();
    assert.equal(await r.keys(), '+KeyK -KeyK');
    assert.ok(near(await r.bat(), from + 0.6 / (3 * Math.PI), 0.02), String(await r.bat()));
    await r.run(() => rig.lift());
  });

  await t.test('a turn too small to matter moves nothing and is no tap while held', async () => {
    await r.run(() => { rig.grab(); rig.turn(0.02); });
    await r.page.waitForTimeout(300);
    assert.equal(await r.keys(), '');
    await r.run(() => rig.lift());
    assert.equal(await r.keys(), '+KeyP -KeyP', 'a grab that hardly turned is a tap: it serves');
  });

  await t.test('a grab and a lift with no turn is a tap', async () => {
    await r.run(() => { rig.grab(); rig.lift(); });
    assert.equal(await r.keys(), '+KeyP -KeyP');
  });

  await t.test('a turn past the end of the travel stops the bat at the end and lets go', async () => {
    await r.run(() => { rig.grab(); rig.turn(4 * Math.PI, 20); });
    await r.settle();
    assert.equal(await r.bat(), 1);
    assert.equal(await r.keys(), '+KeyK -KeyK');
    // and the target stayed at the end: a small turn back moves the bat from there at once
    await r.run(() => rig.turn(-0.6));
    await r.settle();
    assert.equal(await r.keys(), '+KeyI -KeyI');
    assert.ok(near(await r.bat(), 1 - 0.6 / (3 * Math.PI), 0.02), String(await r.bat()));
    await r.run(() => rig.lift());
  });

  await t.test('lifting mid-way lets the bat finish the turn, then lets go', async () => {
    await r.run(() => { rig.bat = 0.2; rig.grab(); rig.turn(Math.PI, 5); rig.lift(); });
    await r.settle();
    assert.equal(await r.keys(), '+KeyK -KeyK');
    assert.ok(near(await r.bat(), 0.2 + 1 / 3), String(await r.bat()));
  });

  await t.test('grabbed again while the bat still runs, the first turn goes on and the second adds to it', async () => {
    await r.run(() => { rig.speed = 0.004; rig.bat = 0.1; rig.grab(); rig.turn(Math.PI / 2, 5); rig.lift(); rig.grab(); rig.turn(Math.PI / 2, 5); });
    await r.settle();
    assert.ok(near(await r.bat(), 0.1 + 1 / 3), String(await r.bat()));
    await r.run(() => { rig.lift(); rig.speed = 0.01; });
    await r.keys();
  });

  await t.test('when the game puts the bat back (a point), the target moves with it: no run to the old place', async () => {
    await r.run(() => { rig.speed = 0.003; rig.bat = 0.2; rig.grab(); rig.turn(Math.PI, 5); });
    await r.page.waitForTimeout(150);
    await r.run(() => { rig.bat = 0.5; }); // the game re-centres it
    await r.settle();
    const bat = await r.bat();
    assert.ok(bat > 0.5 && bat < 0.5 + 1 / 3 + 0.03, `followed the jump, not the old target 0.53: ${bat}`);
    await r.run(() => { rig.lift(); rig.speed = 0.01; });
    await r.keys();
  });

  await t.test('releaseAll lets go of a dial mid-turn, with no tap', async () => {
    await r.run(() => { rig.speed = 0.002; rig.bat = 0.1; rig.grab(); rig.turn(Math.PI, 5); });
    await r.page.waitForTimeout(100);
    await r.run(() => { BlipController.releaseAll(); rig.lift(); });
    await r.settle();
    assert.equal(await r.keys(), '+KeyK -KeyK');
    const at = await r.bat();
    await r.page.waitForTimeout(300);
    assert.equal(await r.bat(), at, 'the bat stopped where it was');
    await r.run(() => { rig.speed = 0.01; });
  });

  await t.test('let go, a bat that stops short (a paused game) is given up on: its key goes up', async () => {
    await r.run(() => { rig.bat = 0.1; rig.grab(); rig.turn(Math.PI, 5); rig.lift(); });
    await r.page.waitForFunction(() => rig.held === 1);
    await r.run(() => { rig.speed = 0; });
    await r.page.waitForFunction(() => rig.held === 0, null, { timeout: 2000 });
    assert.equal(await r.keys(), '+KeyK -KeyK');
    await r.run(() => { rig.speed = 0.01; });
  });

  await t.test('a page that stalls for half a second mid-turn loses nothing of it', async () => {
    await r.run(() => { rig.speed = 0.004; rig.bat = 0.2; rig.grab(); rig.turn(Math.PI, 5); rig.lift(); });
    await r.page.waitForFunction(() => rig.held === 1);
    // The dial's frame comes before the game's: the bat has not moved yet when it looks.
    await r.run(() => {
      rig.speed = 0;
      for (const end = performance.now() + 500; performance.now() < end;);
      requestAnimationFrame(() => requestAnimationFrame(() => { rig.speed = 0.004; }));
    });
    await r.settle();
    assert.ok(near(await r.bat(), 0.2 + 1 / 3), String(await r.bat()));
    await r.run(() => { rig.speed = 0.01; });
    await r.keys();
  });

  await t.test('turned on against a bat that will not move (the end screen), the key is pressed afresh', async () => {
    await r.run(() => { rig.speed = 0; rig.bat = 0.1; rig.grab(); rig.turn(Math.PI, 5); });
    await r.page.waitForFunction(() => rig.held === 1);
    await r.run(() => rig.turn(0.1));
    await r.page.waitForTimeout(700);
    assert.equal(await r.keys(), '+KeyK -KeyK +KeyK', 'once for the turn, not over and over while the knob is still');
    await r.run(() => { rig.speed = 0.01; });
    await r.settle();
    assert.equal(await r.keys(), '-KeyK');
    assert.ok(near(await r.bat(), 0.1 + 1 / 3, 0.03), String(await r.bat()));
    await r.run(() => rig.lift());
  });

  await t.test('station two\'s dial and turns with no grab are not this bat\'s', async () => {
    await r.run(() => { rig.grab('p2dial'); rig.turn(Math.PI, 5, 'p2dial'); rig.lift('p2dial'); rig.turn(Math.PI, 5); });
    await r.page.waitForTimeout(300);
    assert.equal(await r.keys(), '');
  });

  await t.test('a bat the game has not drawn yet holds nothing', async () => {
    await r.run(() => { rig.bat = null; rig.grab(); rig.turn(Math.PI, 5); });
    await r.page.waitForTimeout(300);
    assert.equal(await r.keys(), '');
    await r.run(() => { rig.lift(); rig.bat = 0.5; });
    await r.keys();
  });
});

test('the real deck on Rally\'s page is a dial, and the game turns its hand', async (t) => {
  const { page, origin } = await openPage(t);
  await page.goto(`${origin}/rally/index.html`);
  await page.waitForFunction(() => document.querySelector('blip-deck')?.shadowRoot?.querySelector('.dial'));
  assert.equal(await page.evaluate(() => document.querySelector('blip-deck').getAttribute('controls')), 'dial');
  assert.ok(await page.locator('blip-deck [part~="dial"]').isVisible());
  assert.deepEqual(await page.evaluate(() => JSON.parse(document.querySelector('blip-deck').getAttribute('buttons'))), ['SERVE']);
  // In one go: the running game sets its own bats every frame.
  const turn = await page.evaluate(() => {
    window.blipPaddles(1, 0.5);
    return document.querySelector('blip-deck').shadowRoot.querySelector('.station').style.getPropertyValue('--turn');
  });
  assert.ok(Math.abs(parseFloat(turn) - 1.5 * Math.PI) < 1e-6, turn);
});
