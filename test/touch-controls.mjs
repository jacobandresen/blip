// Controls on a touchscreen and on a desktop: which deck shows, how touches steer and fire, and the picture's size.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage, gameReady, openPhone, PHONE, DESKTOP, insertCoins, playAnimationsAt } from './lib/harness.mjs';

// The shell's transitions four times as fast: these tests check where things go, not how long it takes.
playAnimationsAt(4);

/** Pages opened from here on are the Home Screen's, not the arcade's. */
const fromHome = (page) => page.addInitScript(() => { sessionStorage.removeItem('blip-freeplay'); localStorage.setItem('blip-frontend', 'home'); for (const s of ['meteors', 'brawler', 'raider', 'bouncer', 'rally']) localStorage.setItem('blip-seen-' + s, '1'); });

test('the arcade plays with its joystick, the Home Screen with a touch strip, Rally with its dial', async (t) => {
  const { page, origin } = await openPage(t, { hasTouch: true, viewport: PHONE });
  await page.goto(`${origin}/bouncer/index.html`);
  await page.waitForSelector('blip-deck [part~="stick"]');
  assert.equal(await page.locator('blip-deck [part~="stick"]').first().isVisible(), true, 'the arcade has its joystick on a phone too');
  assert.equal(await page.locator('#touch-strip').isVisible(), false, 'and no strip');

  // Exercise the shared first-paint policy over every game, front end and `?controls=` override.
  const policies = await page.evaluate(() => {
    const results = [];
    for (const frontend of ['home', 'cabinet']) {
      blipSetFrontend(frontend);
      for (const slug of Object.keys(BLIP_GAMES)) {
        for (const query of ['', '?controls=stick', '?controls=pad']) {
          history.replaceState(null, '', `/${slug}/index.html${query}`);
          blipApplyControls();
          results.push({ slug, query, frontend, selected: blipFrontendControls(), effective: blipControls(),
            touch: document.documentElement.getAttribute('data-touch'), kind: BLIP_GAMES[slug].touch?.kind || null });
        }
      }
    }
    return results;
  });
  for (const state of policies) {
    if (state.slug === 'rally') {
      if (state.query === '') assert.equal(state.selected, { cabinet: 'stick', home: 'touch' }[state.frontend], 'Rally retains its front-end selection');
      if (state.query === '?controls=pad') assert.equal(state.selected, 'pad');
      continue;
    }
    const choice = state.query === '?controls=stick' ? 'stick' : state.query === '?controls=pad' ? 'pad' : state.frontend === 'home' ? 'touch' : 'stick';
    assert.equal(state.selected, choice, JSON.stringify(state));
    assert.equal(state.touch, choice === 'touch' ? state.kind : null, JSON.stringify(state));
    assert.equal(state.effective, choice, JSON.stringify(state));
  }

  await fromHome(page);
  await page.goto(`${origin}/meteors/index.html`);
  await page.waitForSelector('#touch-strip');
  assert.equal(await page.locator('#touch-strip').isVisible(), true, 'action games use touch controls');
  assert.equal(await page.locator('.ts-action').count(), 2, 'fire and hyperspace have touch zones');
  assert.equal(await page.locator('blip-deck [part~="dpad"]').first().isVisible(), false, 'the pad is hidden');
  assert.equal(await page.locator('blip-deck [part~="stick"]').first().isVisible(), false);
  await page.goto(`${origin}/rally/index.html`);
  await page.waitForSelector('blip-deck [part~="dial"]');
  assert.equal(await page.locator('blip-deck [part~="dial"]').isVisible(), true, 'Rally keeps its dial');
});

test('a desktop keeps the arcade controls and explicit deck choices', async (t) => {
  const { page, origin } = await openPage(t, { viewport: DESKTOP });
  await page.goto(`${origin}/bouncer/index.html`);
  assert.equal(await page.evaluate(() => blipControls()), 'stick');
  await page.goto(`${origin}/bouncer/index.html?controls=pad`);
  assert.equal(await page.evaluate(() => blipControls()), 'pad');
});

test(`a touch player can choose joystick or D-pad and keep that choice`, async (t) => {
  const { page, origin } = await openPage(t, { hasTouch: true, viewport: { width: 810, height: 1080 } });
  await fromHome(page);
  await page.goto(`${origin}/meteors/index.html`);
  assert.equal(await page.evaluate(() => blipControls()), 'touch');
  await page.locator('#card-button').click();
  for (const [choice, selector] of [['pad', 'blip-deck [part~="dpad"]'], ['stick', 'blip-deck [part~="stick"]'], ['touch', '#touch-strip'], ['pad', 'blip-deck [part~="dpad"]']]) {
    await page.locator(`[data-control-choice="${choice}"]`).click();
    assert.equal(await page.evaluate(() => blipControls()), choice);
    assert.equal(await page.locator(selector).first().isVisible(), true, `${choice} is visible`);
    assert.equal(await page.locator('#controls-card').isVisible(), true, 'the card stays open while choosing');
    if (choice !== 'touch') assert.match(await page.locator('#controls-card .pc-legend').textContent(), /RED BUTTON/);
  }
  await page.reload();
  assert.equal(await page.evaluate(() => blipControls()), 'pad', 'the choice survives a new page load');
  await page.goto(`${origin}/raider/index.html`);
  assert.equal(await page.evaluate(() => blipControls()), 'pad', 'the choice applies to the next game');
  await page.goto(`${origin}/bouncer/index.html?controls=stick`);
  assert.equal(await page.evaluate(() => blipControls()), 'stick', 'an explicit link takes precedence');
  await page.locator('#card-button').click();
  await page.locator('[data-control-choice="touch"]').click();
  assert.equal(new URL(page.url()).searchParams.has('controls'), false, 'a new choice clears the link override');
  await page.reload();
  assert.equal(await page.evaluate(() => blipControls()), 'touch');
});

test('two real touch contacts keep Brawler steering and attacking together', async (t) => {
  const { page, origin, cdp } = await openPhone(t, { width: 810, height: 1080 });
  await page.goto(`${origin}/brawler/index.html?controls=touch`);
  await gameReady(page);
  await page.evaluate(() => {
    document.getElementById('insert-coin-btn').click();
    blipSetMode(1);
    window.__touchKeys = [];
    const canvas = document.querySelector('canvas');
    canvas.addEventListener('keydown', (e) => window.__touchKeys.push(['down', e.key]));
    canvas.addEventListener('keyup', (e) => window.__touchKeys.push(['up', e.key]));
  });
  const glass = await page.locator('.ts-glass').boundingBox();
  const steer = { id: 1, x: glass.x + glass.width * .2, y: glass.y + glass.height * .45 };
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [steer] });
  await page.waitForTimeout(100);
  // measured with the finger down: the strip settles into its touch layout on the first contact
  const kick = await page.locator('.ts-action[data-button="2"]').first().boundingBox();
  const attack = { id: 2, x: kick.x + kick.width / 2, y: kick.y + kick.height / 2 };
  steer.x += 45;
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [steer] });
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [steer, attack] });
  const held = await page.evaluate(() => window.__touchKeys);
  assert.ok(held.some(([type, key]) => type === 'down' && key === 'd'));
  assert.ok(held.some(([type, key]) => type === 'down' && key === 'g'));
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  const released = await page.evaluate(() => window.__touchKeys);
  assert.ok(released.some(([type, key]) => type === 'up' && key === 'd'));
  assert.ok(released.some(([type, key]) => type === 'up' && key === 'g'));
});

test('changing controller style releases a held touch direction', async (t) => {
  const { page, origin } = await openPage(t, { hasTouch: true, viewport: { width: 810, height: 1080 } });
  await page.goto(`${origin}/raider/index.html?controls=touch`);
  await insertCoins(page);
  const result = await page.evaluate(() => {
    const canvas = document.querySelector('canvas'), steer = document.querySelector('.ts-half');
    const events = [];
    canvas.addEventListener('keydown', (e) => events.push(['down', e.key]));
    canvas.addEventListener('keyup', (e) => events.push(['up', e.key]));
    const send = (type, x) => steer.dispatchEvent(new PointerEvent(type, {
      bubbles: true, cancelable: true, pointerId: 7, pointerType: 'mouse', clientX: x, clientY: 100,
    }));
    send('pointerdown', 100);
    send('pointermove', 150);
    blipSetControls('pad');
    return { events, controls: blipControls() };
  });
  assert.equal(result.controls, 'pad');
  assert.ok(result.events.some(([type, key]) => type === 'down' && key === 'ArrowRight'));
  assert.ok(result.events.some(([type, key]) => type === 'up' && key === 'ArrowRight'));
});

test('control choices and card fit an iPhone landscape safe area', async (t) => {
  const { page, origin } = await openPhone(t, { width: 844, height: 390 }, { insets: { top: 0, bottom: 21, left: 47, right: 47 } });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await fromHome(page);
  for (const slug of ['meteors', 'brawler']) {
    await page.goto(`${origin}/${slug}/index.html`);
    await page.locator('#card-button').click();
    for (const [choice, selector] of [['touch', '.ts-glass'], ['stick', 'blip-deck [part~="stick"]'], ['pad', 'blip-deck [part~="dpad"]']]) {
      await page.locator(`[data-control-choice="${choice}"]`).click();
      const box = await page.locator(selector).first().boundingBox();
      const card = await page.locator('#controls-card').boundingBox();
      assert.ok(box && box.x >= 46 && box.x + box.width <= 798 && box.y + box.height <= 371, `${slug} ${choice} fits: ${JSON.stringify(box)}`);
      assert.ok(card && card.x >= 46 && card.x + card.width <= 798 && card.y + card.height <= 391, `${slug} card fits: ${JSON.stringify(card)}`);
    }
  }
});
