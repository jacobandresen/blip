// The home screen: games as apps, the switch to and from the cabinet, free
// play, and each game saved as its own home-screen app.
//
//   node --test test/home.mjs        (after npm run build:web and node tools/make_game_icons.mjs)

import { GAME_SLUGS } from './lib/games.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { chromium } from 'playwright';
import { createFileServer, openPage, WEB_DIR, listenOn, arrivedAt, gameReady, PHONE, DESKTOP, playAnimationsAt } from './lib/harness.mjs';
import { chromiumBinary } from './lib/chromium-binary.mjs';

// The shell's transitions four times as fast: these tests check where things go, not how long it takes.
playAnimationsAt(4);


/** A phone with the games' wasm held back: these tests read the pages, not play them. */
async function phone(t, opts = {}) {
  const handle = await openPage(t, { hasTouch: true, viewport: PHONE, ...opts });
  await handle.page.route('**/*.wasm', () => {});
  return handle;
}

/** Pretend to be a game launched from its own home-screen icon. */
const STANDALONE = () => {
  const real = window.matchMedia.bind(window);
  window.matchMedia = (q) => (/display-mode: (standalone|fullscreen)/.test(q)
    ? { matches: true, media: q, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} } : real(q));
};

const coinWall = (page) => page.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible'));

test('the medals won show wherever a game is picked: on its icon and on its cabinet', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.evaluate(() => {
    const m = BLIP_GAMES.serpent.medals;
    [['serpent', m[0] - 1], ['bouncer', BLIP_GAMES.bouncer.medals[0]], ['orbit', BLIP_GAMES.orbit.medals[2]], ['rally', 7]]
      .forEach(([slug, best]) => localStorage.setItem('blip-best-' + slug, best));
  });
  await page.reload();
  const icons = await page.evaluate(() => [...document.querySelectorAll('#app-grid .medal-dots')].map((d) => [d.parentElement.dataset.slug, d.dataset.won]));
  assert.deepEqual(icons, [['bouncer', '1'], ['orbit', '3']]);
  assert.match(await page.getAttribute('#app-grid [data-slug="orbit"]', 'aria-label'), /, gold medal$/);
  await page.goto(`${origin}/index.html`);
  const machines = await page.evaluate(() => [...document.querySelectorAll('.card')].map((c) => [c.dataset.machine, c.querySelector('.machine-best')])
    .filter(([, best]) => best && !best.hidden).map(([slug, best]) => [slug, best.textContent, (best.querySelector('.medal-dots') || { dataset: {} }).dataset.won]));
  assert.equal(machines.length, 4);
  assert.deepEqual(machines.find(([s]) => s === 'serpent'), ['serpent', 'HI 299', undefined]);
  assert.deepEqual(machines.find(([s]) => s === 'bouncer'), ['bouncer', 'HI 1000', '1']);
});

test('the home screen shows every game as an app with its own icon, and nothing from the cabinet', async (t) => {
  const { page, origin } = await phone(t);
  const requested = [];
  page.on('request', (r) => requested.push(new URL(r.url()).pathname));
  await page.goto(`${origin}/home.html`);
  await page.waitForFunction(() => [...document.querySelectorAll('#app-grid img')].every((i) => i.complete && i.naturalWidth > 0));
  const apps = await page.evaluate(() => [...document.querySelectorAll('#app-grid .app-button')].map((b) => ({
    slug: b.dataset.slug, label: b.querySelector('.app-label').textContent, src: b.querySelector('img').getAttribute('src'),
    // Today's game wears its own badge instead.
    badge: b.dataset.slug === blipToday().slug ? !!BLIP_GAMES[b.dataset.slug].net : !!b.parentElement.querySelector('.app-badge'),
  })));
  assert.deepEqual(apps.map((a) => a.slug).sort(), [...GAME_SLUGS].sort());
  for (const a of apps) assert.match(a.src, new RegExp(`^${a.slug}/icon-192\\.png`));
  assert.deepEqual(apps.filter((a) => a.badge).map((a) => a.slug).sort(), ['adder', 'brawler', 'bubbler', 'kubo', 'orbit', 'raider', 'rally', 'rounds', 'warlock']);
  assert.ok(await page.locator('#dock-arcade').isVisible(), 'the dock has the way back to BLIP Home');
  assert.equal(await page.locator('#dock-arcade').getAttribute('aria-label'), 'BLIP Home');
  assert.match(await page.locator('#dock-arcade img').getAttribute('src'), /^icon\.svg/);
  const cabinet = requested.filter((p) => /cabinet\.js|blip\.css|deck\.js|manual|howler|game\.js/.test(p));
  assert.deepEqual(cabinet, [], 'the home screen loads none of the cabinet');
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  assert.equal(sideways, 0);
  await page.setViewportSize({ width: 320, height: 568 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0, 'the dock icons fit a small phone');
  const dockBounds = await page.locator('#dock-row .app-icon').evaluateAll(icons => icons.map(icon => {
    const r = icon.getBoundingClientRect(); return [r.left, r.right];
  }));
  assert.ok(dockBounds.every(([left, right]) => left >= 0 && right <= 320), 'every dock icon stays on screen');
});

test('API examples return to the API after opening a game', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/api.html`);
  const games = await page.locator('a[href*="/index.html?from=api"]').evaluateAll((links) =>
    [...new Set(links.map((link) => link.getAttribute('href').split('/')[0]))].sort());
  assert.deepEqual(games, ['bouncer', 'bubbler', 'meteors', 'serpent']);
  await page.getByRole('link', { name: 'Play Serpent' }).click();
  await arrivedAt(page, `${origin}/serpent/index.html?from=api`);
  const back = page.locator('.app-back');
  assert.equal(await back.getAttribute('href'), '../api.html');
  assert.match(await back.textContent(), /API/);
  await back.click();
  await arrivedAt(page, `${origin}/api.html`);
});

test('the Guide can open the API and return to its source chapter', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/guide.html#/t/learn-more`);
  await page.locator('#guide[data-ready]').waitFor();
  const link = page.locator('#pane-detail a[href="api.html?from=guide"]');
  await link.waitFor();
  await link.click();
  await arrivedAt(page, `${origin}/api.html?from=guide`);
  const back = page.locator('.api-bar a').first();
  assert.match(await back.textContent(), /Guide/);
  await back.click();
  await arrivedAt(page, `${origin}/guide.html#/t/learn-more`);
  await page.locator('#guide[data-ready]').waitFor();

  await page.goto(`${origin}/guide.html?embed#/t/learn-more`);
  await page.locator('#guide[data-ready]').waitFor();
  assert.equal(await page.locator('#pane-detail a[href="api.html?from=guide"]').getAttribute('target'), '_blank',
    'a Guide sheet keeps its game open when visiting the API');
});

// The guide builds its Games chapters from the manual spreads; their meta line
// says who can play, from blipTwoPlayer.
test('the Guide says who can play a game, one or two, in its chapter', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/guide.html?embed#/t/game-brawler`);
  await page.locator('#guide[data-ready]').waitFor();
  const meta = page.locator('#pane-detail .hero-meta .row-sub');
  await meta.waitFor();
  assert.match(await meta.textContent(), /1 or 2 players/);
  await page.goto(`${origin}/guide.html?embed#/t/game-serpent`);
  await page.locator('#guide[data-ready]').waitFor();
  await meta.waitFor();
  assert.match(await meta.textContent(), /^1 player$/);
});

test('Search finds a game by name, and Enter opens it', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.locator('#search-pill').click();
  await page.locator('#search-input').fill('bub');
  assert.deepEqual(await page.locator('#search-results button').evaluateAll((bs) => bs.map((b) => b.dataset.slug)), ['bubbler']);
  await page.locator('#search-input').fill('zzz');
  assert.match(await page.locator('#search-results').textContent(), /No games match/);
  await page.locator('#search-cancel').click();
  assert.ok(await page.locator('#search-sheet').isHidden());
  await page.keyboard.press('r');   // typing on the home screen searches
  await page.locator('#search-sheet').waitFor();
  assert.equal(await page.locator('#search-input').inputValue(), 'r');
  await page.locator('#search-input').fill('raid');
  await page.locator('#search-input').press('Enter');
  await arrivedAt(page, `${origin}/raider/`);
});

test('the context menu sits beside its icon and inside the screen', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  for (const slug of ['serpent', 'rally', 'adder']) {
    await page.locator(`#app-grid [data-slug="${slug}"]`).dispatchEvent('contextmenu');
    await page.locator('#action-sheet').waitFor();
    const [menu, icon] = await Promise.all([page.locator('#action-sheet').boundingBox(), page.locator(`#app-grid [data-slug="${slug}"] .app-icon`).boundingBox()]);
    assert.ok(menu.x >= 0 && menu.x + menu.width <= 390 && menu.y >= 0 && menu.y + menu.height <= 844, `${slug}: the menu is on screen`);
    assert.ok(menu.y >= icon.y + icon.height || menu.y + menu.height <= icon.y, `${slug}: the menu leaves the icon in view`);
    await page.keyboard.press('Escape');
    assert.ok(await page.locator('#action-sheet').isHidden());
  }
});

test('in edit mode an icon is dragged to a new place, which is kept', async (t) => {
  const { page, origin } = await openPage(t, { viewport: PHONE });
  await page.goto(`${origin}/home.html`);
  await page.locator('#app-grid [data-slug="adder"]').dispatchEvent('contextmenu');
  await page.locator('[data-action="edit"]').click();
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-editing')), true);
  const box = (slug) => page.locator(`#app-grid [data-slug="${slug}"] .app-icon`).boundingBox();
  const from = await box('adder'), to = await box('serpent');
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  for (let i = 1; i <= 12; i++) await page.mouse.move(from.x + from.width / 2 + (to.x - from.x) * i / 12, from.y + from.height / 2 + (to.y - from.y) * i / 12, { steps: 2 });
  await page.mouse.up();
  await page.locator('#edit-done').click();
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-editing')), false);
  await page.reload();
  const order = await page.locator('#app-grid .app-button').evaluateAll((bs) => bs.map((b) => b.dataset.slug));
  assert.deepEqual(order.slice(0, 2), ['adder', 'serpent']);
  // A tap while editing does not open a game.
  await page.locator('#app-grid [data-slug="rally"]').dispatchEvent('contextmenu');
  await page.locator('[data-action="edit"]').click();
  await page.locator('#app-grid [data-slug="rally"]').click({ force: true });   // it jiggles, so it is never "stable"
  assert.equal(new URL(page.url()).pathname, '/home.html');
});

test('a tap on an icon starts the game on free play, and the logo brings it back home', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.locator('[data-slug="serpent"]').first().tap();
  await arrivedAt(page, `${origin}/serpent/`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await coinWall(page), false, 'no coin wall');
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-freeplay')), true);
  assert.equal(await page.evaluate(() => !!document.querySelector('.deck-coin-slot')), false, 'no coin slot');
  assert.equal(await page.evaluate(() => blipSpendCoin()), 1, 'a start costs nothing');
  assert.equal(await coinWall(page), false);
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-appstyle')), true, 'an app\'s look, not the cabinet\'s');
  assert.equal(await page.locator('.blip-logo').isVisible(), false);
  // The title bar wears the arcade's marquee: the name in pixel letters.
  assert.equal(await page.locator('#marquee-name .machine-marquee-name').evaluate((el) => getComputedStyle(el).display !== 'none' && el.textContent), 'SERPENT');
  await page.locator('.app-back').click();
  await arrivedAt(page, `${origin}/home.html`);
  assert.equal(await page.evaluate(() => sessionStorage.getItem('blip-cabinet-return')), null, 'no handoff to the cabinet');
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.getItem('blip-recent'))[0]), 'serpent');
  assert.equal(await page.locator('#dock-row [data-slug="serpent"]').count(), 1, 'the game just played is in the dock');
});

test('the cabinet switches to the home screen, BLIP still opens in the arcade, and the BLIP Home icon switches back', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/index.html`);
  await page.locator('#home-switch-btn').click();
  await arrivedAt(page, `${origin}/home.html`);
  await page.goto(`${origin}/index.html`);
  assert.equal(new URL(page.url()).pathname, '/index.html', 'every visit starts in the arcade');

  await page.goto(`${origin}/home.html`);
  await page.locator('#dock-arcade').click();
  await arrivedAt(page, `${origin}/index.html?cabinet`);
  await page.goto(`${origin}/index.html`);
  assert.equal(new URL(page.url()).pathname, '/index.html', 'the cabinet is the choice again');
  await page.goto(`${origin}/rally/index.html`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await coinWall(page), true, 'off the home screen the games want coins again');
  assert.equal(await page.evaluate(() => document.querySelector('#marquee-name').getAttribute('href')), '../index.html');
});

test('a long press offers Add to Home Screen, which shows how on the game page', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.locator('[data-slug="brawler"]').first().dispatchEvent('contextmenu');
  await page.locator('#action-sheet').waitFor();
  assert.match(await page.locator('#action-title').textContent(), /^Brawler · 1 or 2 players$/);
  await page.locator('#action-sheet [data-action="install"]').click();
  await arrivedAt(page, /\/brawler\/\?app$/);
  await page.locator('#install-sheet').waitFor();
  assert.match(await page.locator('#install-title').textContent(), /Add Brawler to your Home Screen/);
  await page.locator('#install-sheet .install-close').click();
  assert.equal(await page.locator('#install-sheet').count(), 0);
});

test('Safari is shown the Share steps; Chrome gets its own Install button', async (t) => {
  const ios = await openPage(t, { hasTouch: true, viewport: PHONE });
  await ios.page.route('**/*.wasm', () => {});
  await ios.page.addInitScript(() => Object.defineProperty(navigator, 'userAgent', { get: () => 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Version/18.0 Mobile/15E148 Safari/604.1' }));
  await ios.page.goto(`${ios.origin}/adder/?install`);
  await ios.page.locator('.install-steps').waitFor();
  assert.ok(await ios.page.locator('.install-go').isHidden());

  const { page, origin } = await phone(t);
  await page.addInitScript(() => {
    window.__prompted = 0;
    addEventListener('load', () => {
      const e = new Event('beforeinstallprompt', { cancelable: true });
      e.prompt = () => { window.__prompted++; };
      e.userChoice = Promise.resolve({ outcome: 'accepted' });
      dispatchEvent(e);
    });
  });
  await page.goto(`${origin}/adder/?install`);
  await page.locator('.install-go').waitFor({ state: 'visible' });
  await page.locator('.install-go').click();
  await page.waitForFunction(() => window.__prompted === 1 && !document.getElementById('install-sheet'));
});

test('any game can start in app mode: from a link with ?app, or once the home screen is chosen', async (t) => {
  const { page, origin } = await phone(t);
  const appStyle = () => page.evaluate(() => document.documentElement.hasAttribute('data-appstyle'));
  for (const slug of ['rally', 'brawler']) {
    await page.goto(`${origin}/${slug}/?app`);   // a fresh browser, no front end chosen
    await page.waitForFunction(() => typeof BlipController === 'object');
    assert.equal(await appStyle(), true, `${slug}: app style`);
    assert.equal(await coinWall(page), false, `${slug}: free to play`);
  }
  await page.locator('.app-back').click();
  await arrivedAt(page, `${origin}/home.html`);

  // A new session, straight to a game: the home screen is the choice, so app mode.
  await page.evaluate(() => sessionStorage.clear());
  await page.goto(`${origin}/meteors/`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await appStyle(), true);
});

test('opened from its own icon, a game plays free and stays itself', async (t) => {
  const { page, origin } = await phone(t);
  await page.addInitScript(STANDALONE);
  await page.goto(`${origin}/meteors/?app`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-app')), true);
  assert.equal(await coinWall(page), false);
  assert.equal(await page.evaluate(() => blipFrontendUrl()), './?app');
  assert.equal(await page.locator('.app-back').count(), 0, 'its own app has no Home to go back to');
  await page.locator('#glcanvas').focus();
  // Back to its own title: the page loads again, at the same address.
  await Promise.all([page.waitForEvent('load'), page.keyboard.press('Backspace')]);
  assert.equal(page.url(), `${origin}/meteors/?app`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await page.evaluate(() => sessionStorage.getItem('blip-cabinet-return')), null);
  assert.equal(await page.locator('#cc-install').count(), 0, 'an installed game does not offer to install itself');

  // The full BLIP app opens the same page from the cabinet, and that is no game app.
  await page.goto(`${origin}/index.html`);
  await page.goto(`${origin}/meteors/`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-app')), false);
  assert.equal(await coinWall(page), true);
});

test('a game opened as an app draws a clean, sharp picture: no CRT, full pixel density', async (t) => {
  const { page, origin } = await openPage(t, { viewport: PHONE });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 3, mobile: false });
  // Record what the game is told when it asks, through the bridge's own import.
  await page.addInitScript(() => {
    let plugin;
    Object.defineProperty(window, 'register_plugin', {
      configurable: true,
      get: () => plugin,
      set: (fn) => { plugin = (imports) => { fn(imports); const ask = imports.env.blip_crt; imports.env.blip_crt = () => (window.__crt = ask()); }; },
    });
  });
  await page.goto(`${origin}/serpent/index.html`);
  await page.waitForFunction(() => window.__crt !== undefined, null, { timeout: 30000 });
  assert.equal(await page.evaluate(() => window.__crt), 1, 'the cabinet keeps its CRT');
  await page.waitForFunction(() => document.getElementById('glcanvas').width > 0);
  assert.equal(await page.evaluate(() => document.getElementById('glcanvas').width === document.getElementById('glcanvas').clientWidth), true, 'the cabinet draws at CSS pixels');

  await page.goto(`${origin}/home.html`);
  await page.locator('[data-slug="serpent"]').first().click();
  await arrivedAt(page, `${origin}/serpent/`);
  await page.waitForFunction(() => window.__crt !== undefined, null, { timeout: 30000 });
  assert.equal(await page.evaluate(() => window.__crt), 0);
  await page.waitForFunction(() => { const c = document.getElementById('glcanvas'); return c.width === Math.floor(c.clientWidth * 3); }, null, { timeout: 10000 });
});

test('the Guide sets the manual\'s own chapters as an iOS guide, without the cabinet\'s parts', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/guide.html`);
  await page.locator('#guide[data-ready]').waitFor();
  const groups = await page.locator('#toc .group-title').allTextContents();
  assert.deepEqual(groups, ['Getting started', 'Games', 'History', 'Make your own', 'About', 'This guide']);
  assert.equal(await page.locator('#toc a[href^="#/t/game-"]').count(), GAME_SLUGS.length);
  const titles = await page.locator('#toc .row').allTextContents();
  assert.ok(titles.some((x) => /Play on iPhone and iPad/.test(x)), 'the app\'s own section');
  assert.ok(!titles.some((x) => /Choosing a game/.test(x)), 'the cabinet\'s card rack is left out');
  await page.locator('#toc a[href="#/t/keyboard"]').click();
  assert.ok(!/Insert coin/.test(await page.locator('#article').textContent()), 'no coins in the app');
  await page.locator('#pane-detail .nav-back').click();
  await page.locator('#toc a[href="#/t/game-rally"]').click();
  const article = page.locator('#article');
  assert.match(await article.locator('.hero-meta b').textContent(), /Pong/, 'History\'s origin line');
  assert.ok(await article.locator('.prose .group .info').count() >= 2, 'controls as info rows');
  assert.equal(await article.locator('.tip').count(), 1, 'the operator\'s tip as a Tips card');
  await page.locator('#pane-detail .nav-back').click();
  await page.locator('#guide-search').fill('hyperspace');
  const hits = await page.locator('#toc .row').evaluateAll((rows) => rows.map((r) => r.dataset.topic));
  assert.ok(hits.includes('game-meteors'));
});

test('the drawn status bar is for a PC: a phone or tablet has its own', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  assert.equal(await page.locator('.status-time').isVisible(), false);
  const pc = await openPage(t, { viewport: DESKTOP });
  await pc.page.goto(`${pc.origin}/home.html`);
  assert.equal(await pc.page.locator('.status-time').isVisible(), true);
  assert.equal(await pc.page.locator('.status-battery').isVisible(), true);
});

test('the Guide offers itself to the home screen with its own icon', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  assert.match(await page.locator('#dock-guide img').getAttribute('src'), /^guide-icon-192\.png/);
  await page.goto(`${origin}/guide.html`);
  await page.locator('#guide[data-ready]').waitFor();
  assert.match(await page.locator('link[rel=apple-touch-icon]').getAttribute('href'), /^guide-icon-180\.png/);
  await page.locator('.install-row').click();
  await page.locator('#install-sheet').waitFor();
  await page.locator('#install-close').click();
  assert.ok(await page.locator('#install-sheet').isHidden());
});

test('the cabinet\'s manual leaves out what was written for the Guide', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/index.html?manual=controls`);
  await page.waitForFunction(() => document.querySelector('.manual-page-content .manual-leaf-sheet'), null, { timeout: 30000 });
  const book = await page.evaluate(() => manualPages.map((p) => p.html).join(' '));
  assert.ok(!/Play on iPhone and iPad/.test(book));
  assert.ok(/Choosing a game/.test(book));
});

test('over a game, Guide opens a sheet at that game, and Done puts it away', async (t) => {
  const { page, origin } = await phone(t, { reducedMotion: 'reduce' });
  await page.goto(`${origin}/home.html`);
  await page.locator('[data-slug="bouncer"]').first().tap();
  await arrivedAt(page, `${origin}/bouncer/`);
  await page.evaluate(() => document.getElementById('card-button').click());
  await page.locator('#cc-guide').click();
  const frame = page.frameLocator('#guide-sheet iframe');
  await frame.locator('#guide[data-ready]').waitFor();
  assert.equal(await frame.locator('#article .large-title').textContent(), 'Bouncer');
  assert.equal(await frame.locator('.play').count(), 0, 'no Play inside a game');
  await frame.locator('#pane-detail .nav-done').click();
  await page.locator('#guide-sheet').waitFor({ state: 'detached' });
  assert.equal(new URL(page.url()).pathname, '/bouncer/', 'the game stayed where it was');
});

test('app mode on a PC needs no deck; a tablet drops it for a gamepad until touched', async (t) => {
  const pc = await openPage(t, { viewport: DESKTOP });
  await pc.page.route('**/*.wasm', () => {});
  await pc.page.goto(`${pc.origin}/serpent/?app`);
  await pc.page.waitForFunction(() => typeof BlipController === 'object');
  const deck = (page) => page.evaluate(() => ({
    bare: document.documentElement.hasAttribute('data-bare'),
    deck: (() => { const t = document.getElementById('topbar'); return getComputedStyle(t).display !== 'none' && t.getBoundingClientRect().height > 2 && [...t.querySelectorAll('.ts-glass'), ...(t.querySelector('blip-deck')?.shadowRoot.querySelectorAll('[part~="dpad"], [part~="stick"]') || [])].some((c) => c.getBoundingClientRect().height > 2); })(),
    bottom: Math.round(document.getElementById('glcanvas').getBoundingClientRect().bottom),
  }));
  const shown = await deck(pc.page);
  assert.equal(shown.bare, true);
  assert.equal(shown.deck, false, 'no deck on a PC');
  assert.ok(shown.bottom >= 790, `the picture runs to the bottom (${shown.bottom})`);
  await pc.page.goto(`${pc.origin}/serpent/`);   // the cabinet's way keeps its deck
  assert.equal((await deck(pc.page)).deck, true);

  const { page, origin } = await phone(t);
  await page.goto(`${origin}/serpent/?app`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  assert.equal((await deck(page)).deck, true, 'a phone plays on its deck');
  await page.evaluate(() => document.documentElement.setAttribute('data-pad', 'active'));   // as cabinet.js marks a pad
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-bare'));
  assert.equal((await deck(page)).deck, false, 'a gamepad in hand needs no deck');
  await page.touchscreen.tap(195, 300);
  await page.waitForFunction(() => !document.documentElement.hasAttribute('data-bare'));
});

test('in app mode the controls card and the Guide pause the game', async (t) => {
  const { page, origin } = await phone(t, { reducedMotion: 'reduce' });
  await page.goto(`${origin}/rally/?app`);
  await page.waitForFunction(() => typeof BlipController === 'object');
  const paused = () => page.evaluate(() => document.documentElement.hasAttribute('data-paused'));
  await page.evaluate(() => document.getElementById('card-button').click());
  assert.equal(await paused(), true, 'the card pauses');
  await page.locator('#cc-guide').click();
  const frame = page.frameLocator('#guide-sheet iframe');
  await frame.locator('#guide[data-ready]').waitFor();
  assert.equal(await paused(), true, 'the Guide keeps it paused');
  await frame.locator('#pane-detail .nav-done').click();
  await page.locator('#guide-sheet').waitFor({ state: 'detached' });
  if (await page.evaluate(() => document.documentElement.hasAttribute('data-card'))) await page.evaluate(() => document.getElementById('card-button').click());
  await page.waitForFunction(() => !document.documentElement.hasAttribute('data-paused'));
});

test('the first time a game opens in app mode it shows its controls, paused, until a key', async (t) => {
  const { page, origin } = await openPage(t, { viewport: DESKTOP });
  await page.goto(`${origin}/bouncer/?app`);   // the game itself runs here
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-card'), null, { timeout: 30000 });
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-paused')), true);
  assert.match(await page.locator('.cc-paper').evaluate((el) => getComputedStyle(el, '::after').content), /Press any key to play/);
  await page.keyboard.press('Space');
  await page.waitForFunction(() => !document.documentElement.hasAttribute('data-card') && !document.documentElement.hasAttribute('data-paused'));
  await page.reload();
  await gameReady(page);
  assert.equal(await page.evaluate(() => document.documentElement.hasAttribute('data-card')), false, 'only the first time');
});

test('an icon\'s menu opens the game\'s page in the Guide', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.locator('#app-grid [data-slug="adder"]').dispatchEvent('contextmenu');
  await page.locator('[data-action="guide"]').click();
  await arrivedAt(page, `${origin}/guide.html#/t/game-adder`);
  await page.locator('#guide[data-ready]').waitFor();
  assert.equal(await page.locator('#article .large-title').textContent(), 'Adder');
});

test('a two-device game\'s menu pairs up for that game; a one-player game\'s menu has no such item', async (t) => {
  const { page, origin } = await phone(t);
  await page.goto(`${origin}/home.html`);
  await page.locator('#app-grid [data-slug="serpent"]').dispatchEvent('contextmenu');
  assert.ok(await page.locator('[data-action="together"]').isHidden());
  await page.keyboard.press('Escape');
  await page.locator('#sheet-backdrop').click({ force: true }).catch(() => {});
  await page.locator('#app-grid [data-slug="kubo"]').dispatchEvent('contextmenu');
  await page.locator('[data-action="together"]').click();
  await arrivedAt(page, `${origin}/kubo/index.html?friend=1`);
  await page.locator('#net-card .net-msg', { hasText: 'Play KUBO with a friend' }).waitFor();
});

test('each game page names itself and links its own manifest and icon', async (t) => {
  const { page, origin } = await phone(t);
  const seen = new Set();
  for (const slug of GAME_SLUGS) {
    await page.goto(`${origin}/${slug}/`);
    const head = await page.evaluate(() => ({
      title: document.title,
      apple: document.querySelector('meta[name=apple-mobile-web-app-title]').content,
      manifest: document.querySelector('link[rel=manifest]').href,
      icon: document.querySelector('link[rel=apple-touch-icon]').href,
      name: blipGameFromPath(location.pathname).name,
    }));
    assert.equal(head.apple.toUpperCase(), head.name, `${slug}: the saved icon carries the game's name`);
    // Its search title (tools/make_page_info.mjs): the name first, then what kind of game it is.
    assert.match(head.title, new RegExp(`^${head.apple} \u2013 .+ \\| BLIP Arcade$`));
    assert.equal(new URL(head.manifest).pathname, `/${slug}/manifest.json`);
    assert.equal(new URL(head.icon).pathname, `/${slug}/icon-180.png`);

    const manifest = JSON.parse(readFileSync(path.join(WEB_DIR, slug, 'manifest.json'), 'utf8'));
    assert.equal(manifest.id, `blip-${slug}`);
    assert.equal(manifest.scope, './');
    assert.equal(manifest.start_url, './?app');
    assert.equal(manifest.short_name.toUpperCase(), head.name);
    for (const icon of manifest.icons) {
      const [w, h] = pngSize(path.join(WEB_DIR, slug, icon.src));
      assert.equal(`${w}x${h}`, icon.sizes, `${slug}/${icon.src}`);
    }
    const apple = path.join(WEB_DIR, slug, 'icon-180.png');
    assert.deepEqual(pngSize(apple), [180, 180]);
    assert.equal(readFileSync(apple)[25], 2, `${slug}: iOS fills transparency with black, so the touch icon has none`);
    const hash = createHash('sha1').update(readFileSync(path.join(WEB_DIR, slug, 'icon-512.png'))).digest('hex');
    assert.ok(!seen.has(hash), `${slug}: its icon is its own`);
    seen.add(hash);
  }
});

test('Chrome finds each game installable as its own app', async (t) => {
  // The service worker caches /blip/...: serve web/ there, as GitHub Pages does.
  const server = createFileServer({ basePath: '/blip' });
  await listenOn(server, 0);
  const origin = `http://127.0.0.1:${server.address().port}`;
  const context = await chromium.launchPersistentContext('', { executablePath: chromiumBinary(), headless: true, args: ['--mute-audio'] });
  t.after(async () => { await context.close(); await new Promise((r) => server.close(r)); });
  const page = context.pages()[0] || await context.newPage();
  await page.route('**/*.wasm', () => {});
  const cdp = await context.newCDPSession(page);
  for (const slug of ['serpent', 'brawler']) {
    await page.goto(`${origin}/blip/${slug}/`);
    await page.evaluate(() => navigator.serviceWorker.ready);
    const { url, errors } = await cdp.send('Page.getAppManifest');
    assert.equal(new URL(url).pathname, `/blip/${slug}/manifest.json`);
    assert.deepEqual(errors, []);
    const { installabilityErrors } = await cdp.send('Page.getInstallabilityErrors');
    assert.deepEqual(installabilityErrors.map((e) => e.errorId), [], `${slug} installs`);
    const { appId } = await cdp.send('Page.getAppId');
    assert.equal(new URL(appId).pathname, `/blip-${slug}`, 'each game is a separate app');
  }
  // The Guide is an app of its own as well.
  await page.goto(`${origin}/blip/guide.html`);
  await page.evaluate(() => navigator.serviceWorker.ready);
  assert.equal(new URL((await cdp.send('Page.getAppManifest')).url).pathname, '/blip/guide-manifest.json');
  assert.deepEqual((await cdp.send('Page.getInstallabilityErrors')).installabilityErrors.map((e) => e.errorId), [], 'the Guide installs');
  assert.equal(new URL((await cdp.send('Page.getAppId')).appId).pathname, '/blip-guide');
});

/** Width and height from a PNG's header. */
function pngSize(file) {
  const b = readFileSync(file);
  return [b.readUInt32BE(16), b.readUInt32BE(20)];
}
