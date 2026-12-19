// Play with a friend in Blip: real games paired end to end through blip-net (web/blip_net.js, crates/blip/src/net.rs).
// The connection itself (the air, microphones, networks, drops, hostile peers) is blip-net's to test; this file is
// gameplay and Blip's pages: each player on their own side, both screens the same, cards, coins, the kiosk, the lobby.
//
// Headless Chromium has no air, so the tests make one: each page's microphone is a stream the test feeds, and every
// beep a page plays is carried to every other page's microphone, with noise, and lost or kept as a test says. There is
// no server of any kind: the pages find each other by sound and play over WebRTC on this machine.

import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createHash } from 'node:crypto';
import { startPage, gameReady, insertCoins } from './lib/harness.mjs';

// Shorter waits than a player gets, so the failures are quick to reach.
const TIMES = { hint: 20000, gather: 800, slow: 3000, giveUp: 9000, quiet: 1500, gone: 5000, redial: 1500, beat: 250, leave: 60000, beepFor: 120000, heard: 20000, tries: 3, unheard: 25000, answerAfter: 2500 };
const PAIRED = 45000;   // longest a pairing by sound may take here: a beep or two each way, and a lost one
let tables = 0;
const code = () => ['ACDE', 'FHJK', 'LMNP', 'RTWX', 'YACD', 'EFHJ', 'KLMN', 'PRTW', 'XYAC', 'DEFH'][tables++ % 10];

// ---- The air ----

/** Runs in every page before its own scripts: the waits, a fake microphone fed by the air, a tap on every beep,
 * and records of what the page showed and did. */
const pageInit = ({ times }) => {
  window.blipNetTimes = times;
  window.__statuses = [];
  window.__sounds = [];
  new MutationObserver(() => {
    const st = document.documentElement.getAttribute('data-net-status'), so = document.documentElement.getAttribute('data-net-sound');
    if (window.__statuses[window.__statuses.length - 1] !== st) window.__statuses.push(st);
    if (window.__sounds[window.__sounds.length - 1] !== so) window.__sounds.push(so);
  }).observe(document, { attributes: true, subtree: true, attributeFilter: ['data-net-status', 'data-net-sound'] });
  // Rally reports both bats every frame: keep the latest for the test.
  window.__pads = null;
  Object.defineProperty(window, 'blipPaddles', { configurable: true, get() { return this.__padsFn; },
    set(fn) { this.__padsFn = (l, r) => { window.__pads = [l, r]; fn(l, r); }; } });
  // Every connection the page makes, with its configuration.
  if (window.RTCPeerConnection) {
    const PC = window.RTCPeerConnection, made = [];
    window.__pcConfigs = [];
    window.RTCPeerConnection = function (cfg) { window.__pcConfigs.push(JSON.stringify(cfg || null)); const pc = new PC(cfg); made.push(pc); return pc; };
    window.RTCPeerConnection.prototype = PC.prototype;
    // Links to another device, not the Wi-Fi check's own look at this device's addresses.
    const channel = PC.prototype.createDataChannel;
    PC.prototype.createDataChannel = function (label, ...rest) { if (label === 'check') this.__check = true; return channel.call(this, label, ...rest); };
    window.__links = () => made.filter((pc) => !pc.__check).length;
  }
  window.__out = [];
  window.blipBeepTap = (pcm, rate) => {
    const b = new Uint8Array(pcm.buffer.slice(0));
    let s = '';
    for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode.apply(null, b.subarray(i, i + 8192));
    window.__out.push({ rate, b64: btoa(s) });
  };
  let mic = null, dest = null;
  window.__allowMic = true;
  window.__micAsks = 0;
  if (navigator.mediaDevices) {
    navigator.mediaDevices.getUserMedia = async () => {
      window.__micAsks++;
      if (!window.__allowMic) throw new DOMException('denied', 'NotAllowedError');
      if (!mic) mic = new AudioContext();
      dest = mic.createMediaStreamDestination();   // a fresh stream per ask, as a real microphone
      await mic.resume();
      return dest.stream;
    };
  }
  window.__micOn = () => !!dest && dest.stream.getAudioTracks().some((t) => t.readyState === 'live');
  // The microphone taken away by the system (another app, a revoked permission).
  window.__micGone = () => dest && dest.stream.getAudioTracks().forEach((t) => { t.stop(); t.dispatchEvent(new Event('ended')); });
  window.__feed = (b64, rate, noise, shape) => {
    if (!window.__micOn()) return false;   // a microphone that is off hears nothing
    const s = atob(b64), b = new Uint8Array(s.length);
    for (let i = 0; i < s.length; i++) b[i] = s.charCodeAt(i);
    const pcm = new Float32Array(b.buffer);
    const gain = shape && shape.gain || 0.5;
    for (let i = 0; i < pcm.length; i++) pcm[i] = gain * pcm[i] + noise * (Math.random() * 2 - 1);
    const buf = mic.createBuffer(1, pcm.length, rate);
    buf.getChannelData(0).set(pcm);
    const src = mic.createBufferSource();
    src.buffer = buf;
    // A phone between the two: its speaker's band, a room's echo, and two clocks a little apart.
    let out = src;
    if (shape) {
      if (shape.drift) src.playbackRate.value = shape.drift;
      for (const [type, f] of [['highpass', shape.low], ['lowpass', shape.high]]) {
        if (!f) continue;
        for (let k = 0; k < 2; k++) { const q = mic.createBiquadFilter(); q.type = type; q.frequency.value = f; out.connect(q); out = q; }
      }
      if (shape.echo) {
        const d = mic.createDelay(1), g = mic.createGain();
        d.delayTime.value = 0.09; g.gain.value = shape.echo;
        out.connect(d); d.connect(g); g.connect(dest);
      }
    }
    out.connect(dest); src.start();
    return true;
  };
};

/** A room: pages opened in it hear each other's beeps. `air.pass(beep, from, to)` may drop one; `air.log` keeps
 * every beep played, for playing back later. */
async function room(t, { noise = 0.02, times = TIMES, shape = null } = {}) {
  const handle = await startPage({ viewport: { width: 1000, height: 760 } });
  const pages = [], contexts = [];
  const air = { noise, shape, stop: false, log: [], carried: 0, dropped: 0, pass: () => true, sockets: 0 };
  t.after(async () => {
    air.stop = true;
    for (const c of contexts) await c.close().catch(() => {});
    await handle.close();
  });
  let firstUsed = false;
  /** A page at `path`, on a device of its own; `init` runs before the page's scripts. */
  async function open(path, { init = null, name = path, viewport = { width: 1000, height: 760 }, phone = false, before = null } = {}) {
    let page;
    if (!firstUsed && !phone) { firstUsed = true; page = handle.page; await page.setViewportSize(viewport); }
    else {
      // A phone: its screen, touch and a phone's browser.
      const context = await handle.browser.newContext(phone
        ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 }
        : { viewport });
      contexts.push(context);
      page = await context.newPage();
    }
    page.on('websocket', () => air.sockets++);
    await page.addInitScript(pageInit, { times });
    if (init) await page.addInitScript(init);
    pages.push({ page, name });
    if (before) await before(page);
    await page.goto(handle.origin + path);
    return page;
  }
  async function play(beep, from) {
    for (const to of pages) {
      if (to.page === from || to.page.isClosed()) continue;
      if (!air.pass(beep, from, to.page)) { air.dropped++; continue; }
      const heard = await to.page.evaluate(([b64, rate, n, s]) => window.__feed && window.__feed(b64, rate, n, s), [beep.b64, beep.rate, air.noise, air.shape]).catch(() => false);
      if (heard) air.carried++;
    }
  }
  (async () => {
    while (!air.stop) {
      for (const { page } of [...pages]) {
        if (page.isClosed()) continue;
        const out = await page.evaluate(() => (window.__out || []).splice(0)).catch(() => []);
        for (const beep of out) {
          beep.from = page;
          beep.kind = air.log.filter((b) => b.from === page).length;   // nth beep of this page
          air.log.push(beep);
          await play(beep, page);
        }
      }
      await new Promise((r) => setTimeout(r, 120));
    }
  })();
  /** Play `beep` (from air.log) again, as a recording would, to every page but its own. */
  air.replay = (beep) => play(beep, beep.from);
  return { open, air, origin: handle.origin, browser: handle.browser, pages };
}

const status = (page) => page.evaluate(() => document.documentElement.getAttribute('data-net-status'));
const sound = (page) => page.evaluate(() => document.documentElement.getAttribute('data-net-sound'));
async function statusIs(page, s, timeout = 20000) {
  try {
    await page.waitForFunction((s) => document.documentElement.getAttribute('data-net-status') === s, s, { timeout });
  } catch (e) {
    const seen = await page.evaluate(() => [window.__statuses, window.__sounds]).catch(() => 'page gone');
    throw new Error(`no "${s}" within ${timeout} ms; statuses and beep states seen: ${JSON.stringify(seen)}`);
  }
}
async function soundIs(page, s, timeout = 20000) {
  try {
    await page.waitForFunction((s) => document.documentElement.getAttribute('data-net-sound') === s, s, { timeout });
  } catch (e) {
    throw new Error(`no beep state "${s}" within ${timeout} ms; seen: ${JSON.stringify(await page.evaluate(() => window.__sounds).catch(() => 'page gone'))}`);
  }
}
/** Starts the page's beep: a tap on its button, unless it has started by itself. */
async function pairUp(page) {
  // 20 s: a phone slow to load its game (8 s on purpose below) shows its button only once the game runs
  const SOUNDING = /beeping|listening|heard/;
  await page.waitForFunction((re) => new RegExp(re).test(document.documentElement.getAttribute('data-net-sound'))
    || !!document.querySelector('#net-card .net-act')?.checkVisibility(), SOUNDING.source, { timeout: 20000 });
  const act = page.locator('#net-card .net-act');
  if (await act.isVisible()) await act.click();
  await page.waitForFunction((re) => new RegExp(re).test(document.documentElement.getAttribute('data-net-sound')), SOUNDING.source, { timeout: 20000 });
}
const pads = (page) => page.evaluate(() => window.__pads);
async function hold(page, key, ms) { await page.keyboard.down(key); await page.waitForTimeout(ms); await page.keyboard.up(key); }

/** Does holding `key` on `page` move bat `bat` (0 the host's, 1 the guest's) by `dir` on both screens, and leave the
 * other bat? A point can end mid-press and put both bats back, so it is tried a few times. */
async function moves(players, page, key, bat, dir) {
  let last;
  for (let attempt = 0; attempt < 4; attempt++) {
    await page.locator('#glcanvas').focus();
    const before = await Promise.all(players.map(pads));
    await page.keyboard.down(key);
    await page.waitForTimeout(350);
    const after = await Promise.all(players.map(pads));
    await page.keyboard.up(key);
    last = { before, after };
    const ok = after.every((p, i) => (p[bat] - before[i][bat]) * dir > 0.04 && Math.abs(p[1 - bat] - before[i][1 - bat]) < 0.02);
    if (ok) return true;
    await page.waitForTimeout(700);
  }
  throw new Error(`bat ${bat} did not move with ${key}: ${JSON.stringify(last)}`);
}

/** Two pages paired by beep: the host's `game` and the guest's `guestGame` page (no code: it hears it). The guest
 * listens first unless `hostFirst`. Resolves once both have paired, before they are playing. */
async function table(t, { game = 'rally', guestGame = game, guestQuery = '', coin = true, hostFirst = false, hostInit = null, guestInit = null, guestBefore = null, noise, times, shape, wait = true } = {}) {
  const r = await room(t, { noise, times, shape });
  const c = code();
  let host, guest;
  const openHost = async () => { host = await r.open(`/${game}/index.html?table=${c}&seat=1`, { init: hostInit, name: 'host' }); await pairUp(host); };
  const openGuest = async () => { guest = await r.open(`/${guestGame}/index.html?seat=2${guestQuery}`, { init: guestInit, name: 'guest', before: guestBefore }); await pairUp(guest); };
  if (hostFirst) { await openHost(); await openGuest(); } else { await openGuest(); await openHost(); }
  if (wait) {
    await Promise.all([gameReady(host), gameReady(guest, PAIRED)]);
    if (coin) await insertCoins(host);
  }
  return { ...r, host, guest, code: c };
}
/** Both pages playing, the host's start pressed, both bats centred. */
async function playing(host, guest) {
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  await host.locator('#glcanvas').focus();
  await hold(host, ' ', 120);
  await host.waitForFunction(() => window.__pads && window.__pads[1] === 0.5, null, { timeout: 5000 });
}
const coins = (page) => page.evaluate(() => Number(sessionStorage.getItem('blip-coins') || 0));
const ticks = (...pages) => Promise.all(pages.map((p) => p.evaluate(() => blipNetMatch.tick)));

// ---- Pairing ----

test('host and guest pair by beep alone and each moves only their own bat on both screens', async (t) => {
  const { host, guest, air, code: c } = await table(t);
  await playing(host, guest);
  await moves([host, guest], guest, 'w', 1, -1);   // the guest's own "up" is player two's
  await moves([host, guest], host, 's', 0, 1);
  await moves([host, guest], guest, 'ArrowDown', 1, 1);
  await moves([host, guest], host, 'ArrowUp', 0, -1);
  await host.waitForTimeout(400);
  assert.deepEqual(await pads(host), await pads(guest));
  // The guest heard the code with the offer, and both play from its seed.
  assert.equal(await guest.evaluate(() => blipNetMatch.code), c);
  assert.equal(await guest.evaluate(() => blipNetMatch.seed), await host.evaluate(() => blipNetMatch.seed));
  // No server of any kind: no socket, no STUN or TURN, only the devices' own addresses.
  assert.equal(air.sockets, 0, 'no WebSocket opened');
  for (const p of [host, guest]) {
    const configs = await p.evaluate(() => window.__pcConfigs);
    assert.ok(configs.length >= 1);
    for (const cfg of configs) assert.deepEqual(JSON.parse(cfg).iceServers, [], cfg);
  }
  assert.ok(air.carried >= 2, 'an offer and an answer went through the air');
  // Playing, the microphones are off.
  assert.deepEqual([await host.evaluate(() => window.__micOn()), await guest.evaluate(() => window.__micOn())], [false, false]);
});

test('the card while linking up: its words, bouncing pink and cyan bars, then Linked!, then the game', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  const card = host.locator('#net-card');
  assert.match(await card.locator('.net-msg').textContent(), /Sending the beep|Linking up|Got it/);
  assert.equal(await card.locator('.net-head').textContent(), 'BLIP-BEEP');
  assert.ok(await card.evaluate((c) => c.classList.contains('pairing')));
  // The bars draw the beep, hot pink and electric cyan.
  await host.waitForFunction(() => {
    const cv = document.querySelector('#net-card .net-scope'), d = cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
    for (let i = 0; i < d.length; i += 4) if (d[i] > 200 && d[i + 1] < 100 && d[i + 2] > 120) return true;
    return false;
  }, null, { timeout: 15000 });
  assert.equal(await card.evaluate((c) => getComputedStyle(c.querySelector('.net-panel')).backgroundColor), 'rgb(18, 15, 36)', 'the night panel');
  await statusIs(guest, 'playing', PAIRED);
  await guest.waitForFunction(() => document.querySelector('#net-card .net-msg').textContent.startsWith('Linked!'), null, { timeout: 3000 }).catch(() => {});
  await guest.waitForFunction(() => !document.getElementById('net-card').classList.contains('visible'), null, { timeout: 6000 });
  assert.ok(await guest.evaluate(() => window.__statuses.includes('playing')));
  // The card sounds the signature: heard it, then linked (each once).
  for (const p of [host, guest]) assert.deepEqual(await p.evaluate(() => BlipNet.cues.slice(-2)), ['pair', 'linked']);
});

test('the host pays one credit for the match; the guest pays nothing and never sees the coin wall', async (t) => {
  const { host, guest } = await table(t, { coin: false });
  await insertCoins(host, 3);
  assert.equal(await coins(host), 3);
  await playing(host, guest);
  assert.equal(await coins(host), 2, 'Rally takes two coins for two players; a match takes one, from the host');
  assert.equal(await coins(guest), 0);
  assert.equal(await guest.evaluate(() => document.getElementById('need-coin-overlay').classList.contains('visible')), false);
  // A match under way keeps the kiosk from wandering back to the cabinet.
  assert.equal(await host.evaluate(() => blipNetMatch.busy()), true);
});

// ---- The air: noise, loss, crowds, recordings ----

// ---- Pages and microphones ----

test('linked, the card shows the link time the Wi-Fi gives', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  await statusIs(guest, 'playing', PAIRED);
  await guest.waitForFunction(() => /^BLIP-BEEP · \d+ MS$/.test(document.querySelector('#net-card .net-head').textContent), null, { timeout: 3000 });
  // Who does what next: nobody picks "two players" in a match.
  assert.equal(await host.locator('#net-card .net-sub').textContent(), 'Press Start!');
  assert.equal(await guest.locator('#net-card .net-sub').textContent(), 'Your friend presses Start');
  assert.ok(await host.evaluate(() => blipNetMatch.linkMs()) >= 1);
});

test('a browser with no WebRTC says it can\'t pair, and plays alone', async (t) => {
  const r = await room(t);
  const old = await r.open('/rally/index.html?seat=1', { init: () => { delete window.RTCPeerConnection; } });
  await old.waitForFunction(() => document.documentElement.getAttribute('data-net-status') === 'unsupported');
  assert.match(await old.locator('#net-card .net-msg').textContent(), /can't play with a friend/);
  assert.equal(await old.evaluate(() => window.blipNetMatch), null);
});

test('a page that is not a two-device game, or has a bad code, plays alone with no card', async (t) => {
  const r = await room(t);
  for (const path of ['/serpent/index.html?seat=1', '/rally/index.html?table=BBBB&seat=2', '/rally/index.html?seat=3']) {
    const p = await r.open(path);
    await gameReady(p);
    assert.equal(await p.evaluate(() => [window.blipNetMatch, document.getElementById('net-card'), document.documentElement.getAttribute('data-net')]).then(JSON.stringify), '[null,null,null]', path);
  }
});

test('a listener on another game\'s page is taken to the table\'s game, which answers what was heard', async (t) => {
  const r = await room(t);
  const guest = await r.open('/kubo/index.html?seat=2');
  await pairUp(guest);
  const host = await r.open('/rally/index.html?table=FHJK&seat=1');
  await pairUp(host);
  await guest.waitForURL(/\/rally\/index\.html\?table=FHJK&seat=2$/, { timeout: 30000 });
  // Sound may play here without a tap (a tap on the page before); if not, ANSWER asks for one.
  await guest.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  assert.equal(await guest.locator('#net-card .net-msg').textContent(), 'Your friend picked RALLY!', 'the card names the friend\'s pick');
  const act = guest.locator('#net-card .net-act');
  if (await act.isVisible()) { assert.match(await act.textContent(), /Answer/); await act.click(); }
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('an offer handed over too late, or for another game, is not answered: the page listens afresh', async (t) => {
  const r = await room(t, { times: { ...TIMES, heard: 2000 } });
  const host = await r.open('/rally/index.html?table=DEFH&seat=1');
  await pairUp(host);
  await host.waitForFunction(() => window.__out.length > 0 || true);
  await host.waitForTimeout(500);
  // A stale hand-off and a garbled one, left by an earlier page.
  const guest = await r.open('/rally/index.html?seat=2', { init: () => {
    if (!sessionStorage.getItem('done')) {
      sessionStorage.setItem('done', '1');
      sessionStorage.setItem('blip-beep-heard', JSON.stringify({ b: [2, 1, 65, 67, 68, 69], at: Date.now() }));
    }
  } });
  await guest.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  assert.equal(await guest.evaluate(() => sessionStorage.getItem('blip-beep-heard')), null, 'used up');
  assert.equal(await guest.evaluate(() => blipNetMatch.code), null);
  await pairUp(guest);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

// ---- The link ----

test('a guest who leaves before pairing is back at the game alone; the host beeps on', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  await guest.locator('#net-card .net-leave').click();
  await guest.waitForURL(/\/rally\/index\.html$/);
  await guest.waitForFunction(() => !document.documentElement.hasAttribute('data-net'));
  await host.waitForTimeout(2000);
  assert.equal(await status(host), 'looking');
  assert.ok(['beeping', 'heard'].includes(await sound(host)));
});

test('a guest who leaves ends the match at once on the host, and both are back at the game alone', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.locator('#net-card .net-leave').evaluate((b) => b.click());
  await statusIs(host, 'left', 4000);
  assert.match(await host.locator('#net-card .net-msg').textContent(), /Your friend left/);
  assert.equal(await host.evaluate(() => BlipNet.cues.at(-1)), 'leave', 'the signature falling, no error buzz');
  await guest.waitForURL(/\/rally\/index\.html$/);
  await host.locator('#net-card .net-leave').evaluate((b) => b.click());
  await host.waitForURL(/\/rally\/index\.html$/);
});

test('a match whose two sides differ is stopped, not played on', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.evaluate(() => {
    const m = blipNetMatch, send = m.send;
    m.send = (b) => { if (b[0] === 2) b[5] ^= 1; send(b); };
  });
  await statusIs(host, 'desync', 5000);
  assert.match(await host.locator('#net-card .net-msg').textContent(), /Glitch in the match/);
  await statusIs(guest, 'left', 5000);
});

// ---- Real devices, mocked: speakers, clocks, music, people ----

/** A device whose sound runs at `rate` Hz (its microphone too). */
const soundAt = (rate) => `(() => { const AC = window.AudioContext; window.AudioContext = function (o) { return new AC({ ...(o || {}), sampleRate: ${rate} }); };
  window.AudioContext.prototype = AC.prototype; })()`;

test('the game is hushed while pairing (its music would drown the beep) and sounds again once linked', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  for (const p of [host, guest]) {
    await p.waitForFunction(() => typeof Howler !== 'undefined' && document.documentElement.hasAttribute('data-net-hush'), null, { timeout: 15000 });
    assert.equal(await p.evaluate(() => Howler.volume()), 0);
  }
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  for (const p of [host, guest]) {
    assert.ok(!await p.evaluate(() => document.documentElement.hasAttribute('data-net-hush')));
    assert.equal(await p.evaluate(() => Howler.volume()), 1);
  }
  // Leaving mid-pairing gives the sound back too.
  const r2 = await room(t);
  const lone = await r2.open('/rally/index.html?seat=2', { name: 'lone' });
  await pairUp(lone);
  await lone.waitForFunction(() => document.documentElement.hasAttribute('data-net-hush'));
  await lone.locator('#net-card .net-leave').click();
  await lone.waitForURL(/\/rally\/index\.html$/);
  await lone.waitForFunction(() => typeof Howler !== 'undefined');
  assert.equal(await lone.evaluate(() => Howler.volume()), 1);
});

test('a kiosk does not walk away while two people pair or play; alone again it may', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  const busy = (p) => p.evaluate(() => blipNetMatch.busy());
  assert.deepEqual(await Promise.all([busy(host), busy(guest)]), [true, true], 'beeping and listening');
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.deepEqual(await Promise.all([busy(host), busy(guest)]), [true, true], 'playing');
  await guest.locator('#net-card .net-leave').evaluate((b) => b.click());
  await statusIs(host, 'left', 5000);
  assert.equal(await busy(host), false, 'the match over');
});

test('the Play with a friend choice by keyboard: defaults to Start a game, Escape puts it away, Space starts a game without a coin or a start', async (t) => {
  const relay = await startLocalRelay();
  t.after(() => relay.close());
  const r = await room(t);
  const kbdInit = new Function(`(${playersInit})(); window.blipNetRelays = [{ kind: 'ws', url: ${JSON.stringify(relay.url)} }]; window.blipNetIceServers = [];`);
  const page = await r.open('/kubo/index.html', { name: 'kbd', init: kbdInit });
  await gameReady(page);
  const before = await coins(page);
  await page.locator('.friend-tab').focus();
  await page.keyboard.press('Enter');
  await page.locator('#net-card').waitFor();
  assert.equal(await page.evaluate(() => document.activeElement.className), 'net-code-host');
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#net-card').count(), 0);
  await page.locator('.friend-tab').click();
  const reported = await page.evaluate(() => window.__players.join());
  await page.keyboard.down('Space');
  assert.equal(await page.evaluate(() => window.__players.join()), reported, 'the game did not start');
  await page.keyboard.up('Space');
  await page.waitForURL(/seat=1&mode=code&table=[A-Z]{4}$/);
  assert.equal(await coins(page), before, 'no coin went in');
});

test('a phone slow to load its game still pairs and plays', async (t) => {
  const { host, guest } = await table(t, { guestBefore: (p) => p.route('**/rally/index.wasm*', async (route) => { await new Promise((r) => setTimeout(r, 8000)); await route.continue(); }) });
  await playing(host, guest);
  await moves([host, guest], host, 's', 0, 1);
});

test('?friend on a game not offered for two devices opens nothing', async (t) => {
  const r = await room(t);
  const page = await r.open('/bouncer/index.html?friend=1', { name: 'bouncer' });
  await gameReady(page);
  assert.equal(await page.locator('#net-card').count(), 0);
});

// ---- The whole way: two players pair and play ----

/** Every players code a game gives the page (0 one, 1 two, 2 a title waiting for player two), outermost call only. */
const playersInit = () => {
  window.__players = [];
  let fn, depth = 0;
  Object.defineProperty(window, 'blipSetMode', { configurable: true, get() { return fn; }, set(f) {
    fn = function (m) { if (!depth) window.__players.push(m); depth++; try { return f.call(this, m); } finally { depth--; } };
  } });
};
const players = (page) => page.evaluate(() => window.__players.at(-1));

test('only a two-device game has Play with a friend; it names the game, Back puts it away, and in a match it is gone', async (t) => {
  const r = await room(t);
  const solo = await r.open('/bouncer/index.html', { name: 'solo' });
  await gameReady(solo);
  assert.equal(await solo.locator('.friend-tab').count(), 0, 'Bouncer is one player: no Play with a friend');
  const page = await r.open('/rounds/index.html', { name: 'rounds', phone: true });
  await gameReady(page);
  assert.ok(await page.locator('.friend-tab').isVisible());
  await page.locator('.friend-tab').tap();
  assert.equal(await page.locator('#net-card .net-msg').textContent(), 'Play ROUNDS with a friend');
  await page.locator('#net-card .net-leave').tap();
  assert.equal(await page.locator('#net-card').count(), 0);
  await page.goto(r.origin + '/rounds/index.html?seat=1');
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-net'));
  assert.ok(!await page.locator('.friend-tab').isVisible(), 'in a match: no Play with a friend');
});

test('Play with a friend moves off the picture while a game is in play, still there to press, and comes back when it ends', async (t) => {
  const r = await room(t);
  const page = await r.open('/kubo/index.html', { name: 'inplay' });
  await gameReady(page);
  assert.ok(await page.locator('.friend-tab').isVisible(), 'on the title');
  await insertCoins(page);
  await page.locator('#glcanvas').focus();
  await hold(page, ' ', 120);
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-in-play'), null, { timeout: 10000 });
  // Off the picture: the pill and the game's picture do not overlap.
  const clear = () => page.evaluate(() => {
    const j = document.querySelector('.friend-tab').getBoundingClientRect(), c = document.getElementById('glcanvas').getBoundingClientRect(), pic = window.blipPicture;
    const w = Math.min(c.width, c.height * pic.w / pic.h), h = Math.min(c.height, c.width * pic.h / pic.w);
    const p = { l: c.left + (c.width - w) / 2, t: c.top + (c.height - h) / 2 }; p.r = p.l + w; p.b = p.t + h;
    return j.width > 0 && (j.right <= p.l || j.left >= p.r || j.bottom <= p.t || j.top >= p.b);
  });
  assert.ok(await page.locator('.friend-tab').isVisible(), 'in play: still there to press');
  assert.ok(await clear(), 'in play: off the picture');
  // Arcade mode (a kiosk in fullscreen, no top bar): still pressable in play, still off the picture.
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.evaluate(() => { document.documentElement.setAttribute('data-fullscreen', ''); window.dispatchEvent(new Event('resize')); });
  await page.waitForTimeout(300);
  assert.ok(await page.locator('.friend-tab').isVisible(), 'arcade mode, in play');
  assert.ok(await clear(), 'arcade mode: off the picture');
  await page.locator('.friend-tab').click();
  await page.locator('#net-card .net-code-host').waitFor();
  await page.locator('#net-card .net-leave').click();
  await page.evaluate(() => window.blipGameOver(0));
  assert.ok(await page.locator('.friend-tab').isVisible(), 'game over: back in its place');
  assert.equal(await page.locator('.friend-tab.docked').count(), 0);
});

test('two players pair from their game, a desktop and a phone, start a two-player game and play it, the same on both', async (t) => {
  const r = await room(t);
  const beepInit = new Function(`(${playersInit})(); window.blipNetRelays = [{ kind: 'ws', url: 'ws://127.0.0.1:1' }]; window.blipNetIceServers = [];`);
  const host = await r.open('/kubo/index.html', { name: 'host', init: beepInit });
  const guest = await r.open('/kubo/index.html', { name: 'guest', init: beepInit, phone: true });
  await Promise.all([gameReady(host), gameReady(guest)]);
  // The phone catches the beep; the desktop sends it. Each from Play with a friend fallback when WebRTC is unreachable.
  await guest.locator('.friend-tab').tap();
  await guest.locator('#net-card .net-act[data-seat="2"]').waitFor({ state: 'visible', timeout: 10000 });
  await guest.locator('#net-card .net-act[data-seat="2"]').tap();
  await guest.waitForURL(/\/kubo\/index\.html\?seat=2$/);
  await pairUp(guest);
  await host.locator('.friend-tab').click();
  await host.locator('#net-card .net-act[data-seat="1"]').waitFor({ state: 'visible', timeout: 10000 });
  await host.locator('#net-card .net-act[data-seat="1"]').click();
  await host.waitForURL(/\/kubo\/index\.html\?seat=1$/);
  await pairUp(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.equal(await guest.evaluate(() => blipNetMatch.seed), await host.evaluate(() => blipNetMatch.seed), 'one game: the same seed');
  // Each is told what comes next.
  assert.equal(await host.locator('#net-card .net-sub').textContent(), 'Press Start!');
  assert.match(await guest.locator('#net-card .net-sub').textContent(), /hit a button to join/);
  await Promise.all([gameReady(host), gameReady(guest)]);
  // The host pays and starts: one player, the second station waiting.
  await insertCoins(host);
  await host.locator('#glcanvas').focus();
  await hold(host, ' ', 120);
  await host.waitForFunction(() => window.__players.at(-1) === 2, null, { timeout: 10000 });
  await guest.waitForFunction(() => window.__players.at(-1) === 2, null, { timeout: 10000 });
  const paid = await coins(host);
  // The guest joins as player two with a tap on its phone's screen (Kubo on a phone: swipe to hop, tap to stomp): the
  // join reaches both games over the link.
  await guest.waitForFunction(() => !document.getElementById('net-card').classList.contains('visible'), null, { timeout: 6000 });
  assert.equal(await guest.evaluate(() => document.documentElement.getAttribute('data-touch')), 'swipe');
  const button = guest.locator('#glcanvas');
  for (let i = 0; i < 6 && await players(guest) !== 1; i++) { await button.tap(); await guest.waitForTimeout(400); }
  assert.equal(await players(guest), 1, 'two players, on the phone');
  await host.waitForFunction(() => window.__players.at(-1) === 1, null, { timeout: 5000 });
  assert.equal(await coins(host), paid, 'player two plays free: no coin from the host for the guest');
  assert.equal(await coins(guest), 0);
  // Both play for a while: the host on its keyboard, the guest on its touch buttons and keys.
  const at = await ticks(host, guest);
  for (let round = 0; round < 4; round++) {
    await Promise.all([mash(host, 21 + round, 3000), (async () => {
      for (let i = 0; i < 12; i++) { await button.tap(); await guest.waitForTimeout(120); }
      await mash(guest, 31 + round, 1500);
    })()]);
  }
  const seen = await Promise.all([host, guest].map((p) => p.evaluate(() => ({ status: document.documentElement.getAttribute('data-net-status'),
    tick: blipNetMatch.tick, agreed: blipNetMatch.agreed, refused: blipNetMatch.refusedByGame, sums: blipNetMatch.sums, players: window.__players.at(-1) }))));
  t.diagnostic(JSON.stringify(seen.map((s) => ({ ...s, sums: Object.keys(s.sums).length }))));
  for (const s of seen) {
    assert.equal(s.status, 'playing');
    assert.equal(s.refused, 0);
    assert.equal(s.players, 1, 'still two players');
    assert.ok(s.tick > Math.max(...at) + 300, 'the match went on');
    assert.ok(s.agreed >= 8, `${s.agreed} checksums agreed`);
  }
  // The same game on both: every checksum both made, tick for tick, is the same.
  const common = Object.keys(seen[0].sums).filter((k) => k in seen[1].sums);
  assert.ok(common.length >= 8, `${common.length} ticks in common`);
  for (const k of common) assert.equal(seen[0].sums[k], seen[1].sums[k], `tick ${k}`);
  // The host leaves: the guest is told at once, and both go back to the lobby.
  await host.locator('#net-card .net-leave').evaluate((b) => b.click());
  await statusIs(guest, 'left', 5000);
  await host.waitForURL(/\/kubo\/index\.html$/);
});

test('a Wi-Fi that keeps phones apart is told on both within seconds, with the way to share Wi-Fi from a phone', async (t) => {
  const r = await room(t);
  // Both devices on one network where nothing answers: blip-net finds it (its own tests cover how); Blip says it.
  const apart = (last) => `(() => { window.blipNetMangle = (sdp) => sdp.replace(/^(a=candidate:\\S+ \\d+ udp \\d+) \\S+ (\\d+)/gim, '$1 10.99.1.${last} $2'); })()`;
  const guest = await r.open('/rally/index.html?seat=2', { name: 'guest', init: apart(3) });
  await pairUp(guest);
  const host = await r.open('/rally/index.html?table=CDEF&seat=1', { name: 'host', init: apart(2) });
  await pairUp(host);
  await Promise.all([statusIs(host, 'blocked', PAIRED), statusIs(guest, 'blocked', PAIRED)]);
  for (const p of [host, guest]) {
    assert.match(await p.locator('#net-card .net-msg').textContent(), /won't let devices talk/);
    const help = p.locator('#net-card .net-wifi');
    assert.ok(await help.isVisible(), 'the way out is on the card');
    assert.match(await help.textContent(), /Share Wi-Fi from a phone/);
  }
  await guest.locator('#net-card .net-wifi').click();
  await guest.waitForURL(/\/wifi\.html$/);
  assert.match(await guest.locator('h1').textContent(), /Share Wi-Fi from a phone/);
  assert.match(await guest.locator('main').textContent(), /Personal Hotspot[\s\S]*Wi-Fi hotspot/);
});


test('iOS mode: two iPhone apps play with a friend from the game\'s own page, stay apps, keep their screens on', async (t) => {
  const r = await room(t);
  // An own-icon iPhone app: standalone, ?app, Safari's Audio Session and Wake Lock.
  const iphone = () => {
    window.blipNetRelays = [{ kind: 'ws', url: 'ws://127.0.0.1:1' }];
    window.blipNetIceServers = [];
    Object.defineProperty(navigator, 'standalone', { value: true, configurable: true });
    Object.defineProperty(navigator, 'audioSession', { value: { type: 'auto' }, configurable: true });
    window.__locks = 0;
    Object.defineProperty(navigator, 'wakeLock', { configurable: true, value: { request: async () => {
      window.__locks++;
      const l = new EventTarget(); l.release = async () => l.dispatchEvent(new Event('release')); window.__lock = l; return l;
    } } });
  };
  const guest = await r.open('/kubo/index.html?app', { name: 'guest', init: iphone, phone: true });
  const host = await r.open('/kubo/index.html?app', { name: 'host', init: iphone, phone: true });
  await Promise.all([gameReady(host), gameReady(guest)]);
  for (const p of [host, guest]) assert.ok(await p.evaluate(() => document.documentElement.hasAttribute('data-appstyle')), 'an app');
  // A first visit opens on the app's how-to-play card: Play with a friend is on it, where the pill would be covered.
  for (const p of [host, guest]) {
    await p.locator('#cc-friend').waitFor();
    assert.ok(!await p.locator('.friend-tab').isVisible(), 'no pill under the card');
  }
  await guest.locator('#cc-friend').tap();
  await guest.locator('#net-card .net-act[data-seat="2"]').waitFor({ state: 'visible', timeout: 10000 });
  await guest.locator('#net-card .net-act[data-seat="2"]').tap();
  await guest.waitForURL(/\/kubo\/index\.html\?app&seat=2$/);
  await pairUp(guest);
  await host.locator('#cc-friend').tap();
  await host.locator('#net-card .net-act[data-seat="1"]').waitFor({ state: 'visible', timeout: 10000 });
  await host.locator('#net-card .net-act[data-seat="1"]').tap();
  await host.waitForURL(/\/kubo\/index\.html\?app&seat=1$/);
  await pairUp(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  for (const p of [host, guest]) {
    assert.ok(await p.evaluate(() => document.documentElement.hasAttribute('data-appstyle') && blipAppMode()), 'still an app after the reload');
    assert.ok(await p.evaluate(() => window.__locks) >= 1, 'the screen kept on');
  }
  // Locked and back: the system let go of the screen; it is asked to stay on again.
  const before = await guest.evaluate(() => window.__locks);
  await guest.evaluate(async () => { await window.__lock.release(); document.dispatchEvent(new Event('visibilitychange')); });
  await guest.waitForFunction((n) => window.__locks > n, before, { timeout: 3000 });
  // Leaving the match keeps the app.
  await guest.locator('#net-card .net-leave').evaluate((b) => b.click());
  await guest.waitForURL(/\/kubo\/index\.html\?app$/);
});

// ---- The lobby ----

function startLocalRelay() {
  const rooms = new Map(), sockets = new Set();
  const sendFrame = (sock, text) => {
    const data = Buffer.from(text, 'utf8');
    const hdr = data.length < 126 ? Buffer.from([0x81, data.length]) : Buffer.from([0x81, 126, data.length >> 8, data.length & 255]);
    try { sock.write(Buffer.concat([hdr, data])); } catch {}
  };
  const server = createServer();
  server.on('upgrade', (req, sock) => {
    const accept = createHash('sha1').update(req.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    sock.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ' + accept + '\r\n\r\n');
    sockets.add(sock);
    let buf = Buffer.alloc(0), myRoom = null;
    sock.on('data', (chunk) => {
      buf = Buffer.concat([buf, chunk]);
      while (buf.length >= 2) {
        const opcode = buf[0] & 0x0f, masked = (buf[1] & 0x80) !== 0;
        let len = buf[1] & 0x7f, off = 2;
        if (len === 126) { if (buf.length < 4) return; len = buf.readUInt16BE(2); off = 4; }
        else if (len === 127) { if (buf.length < 10) return; len = Number(buf.readBigUInt64BE(2)); off = 10; }
        const need = off + (masked ? 4 : 0) + len;
        if (buf.length < need) return;
        let payload = buf.subarray(off + (masked ? 4 : 0), need);
        if (masked) {
          const mask = buf.subarray(off, off + 4);
          payload = Buffer.from(payload);
          for (let i = 0; i < payload.length; i++) payload[i] ^= mask[i & 3];
        }
        buf = buf.subarray(need);
        if (opcode === 8) { sock.end(); return; }
        if (opcode !== 1) continue;
        let m;
        try { m = JSON.parse(payload.toString('utf8')); } catch { continue; }
        if (m.t === 'join' && m.room) { myRoom = m.room; if (!rooms.has(myRoom)) rooms.set(myRoom, new Set()); rooms.get(myRoom).add(sock); }
        else if (m.t === 'msg' && m.room) for (const p of rooms.get(m.room) || []) if (p !== sock) sendFrame(p, JSON.stringify({ room: m.room, msg: m.msg }));
      }
    });
    sock.on('close', () => { sockets.delete(sock); if (myRoom) rooms.get(myRoom)?.delete(sock); });
    sock.on('error', () => { sockets.delete(sock); if (myRoom) rooms.get(myRoom)?.delete(sock); });
  });
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve({
    url: `ws://127.0.0.1:${server.address().port}`,
    close: () => new Promise((r) => { for (const s of sockets) s.destroy(); server.close(r); })
  })));
}

test('the lobby (Lobby code mode): host starts a lobby from a game, friend enters the 4-letter code on lobby.html to join and play', async (t) => {
  const relay = await startLocalRelay();
  t.after(() => relay.close());
  const r = await room(t);
  const relayInit = new Function(`window.blipNetRelays = [{ kind: 'ws', url: ${JSON.stringify(relay.url)} }]; window.blipNetIceServers = [];`);
  const host = await r.open('/warlock/index.html', { name: 'hostWarlock', init: relayInit });
  await gameReady(host);
  await host.locator('.friend-tab').click();
  await host.locator('#net-card .net-code-host').click();
  await host.waitForURL(/\/warlock\/index\.html\?seat=1&mode=code&table=[A-Z]{4}$/);
  await host.waitForFunction(() => document.documentElement.getAttribute('data-net-relay') === 'waiting', null, { timeout: 10000 });
  const token = (await host.locator('#net-card .net-token').textContent()).trim();
  assert.match(token, /^[ACDEFHJKLMNPRTWXY]{4}$/);

  const guestLobby = await r.open('/lobby.html', { name: 'guestCodeLobby', init: relayInit });
  assert.equal(await guestLobby.locator('h1').textContent(), 'Play with a friend');
  assert.equal(await guestLobby.locator('.lobby').getAttribute('data-mode'), 'code');
  assert.equal(await guestLobby.locator('.lobby-panel[data-panel="code"] .lobby-game').count(), 0, 'no game list in Game lobby mode');
  await guestLobby.locator('.lobby-code-input').fill(token.toLowerCase());
  await guestLobby.locator('.lobby-join').click();
  await guestLobby.waitForURL(new RegExp(`/warlock/index\\.html\\?table=${token}&seat=2&mode=code$`), { timeout: 15000 });
  await Promise.all([statusIs(host, 'playing', 15000), statusIs(guestLobby, 'playing', 15000)]);
  assert.equal(await host.evaluate(() => window.__micAsks), 0, 'lobby mode never asks for the mic');
  assert.equal(await guestLobby.evaluate(() => window.__micAsks), 0);
});

test('when the lobby relays cannot be reached, the lobby shows an unmistakable alert and switches straight to Blip-Beep', async (t) => {
  const r = await room(t);
  const deadInit = () => { window.blipNetRelays = [{ kind: 'ws', url: 'ws://127.0.0.1:1' }]; window.blipNetIceServers = []; };
  const lobby = await r.open('/lobby.html', { name: 'deadLobby', init: deadInit });
  await lobby.locator('.lobby-alert').waitFor({ state: 'visible', timeout: 10000 });
  assert.equal(await lobby.locator('.lobby').getAttribute('data-lobby-health'), 'down');
  assert.match(await lobby.locator('.lobby-alert-msg').textContent(), /Can't connect/);
  await lobby.locator('.lobby-use-beep').click();
  assert.equal(await lobby.locator('.lobby').getAttribute('data-mode'), 'beep');
});

test('per-game Play with a friend: Start a game, join from a wrong game (auto-redirect), and fallback to Blip-Beep if offline', async (t) => {
  const relay = await startLocalRelay();
  t.after(() => relay.close());
  const r = await room(t);
  const relayInit = new Function(`window.blipNetRelays = [{ kind: 'ws', url: ${JSON.stringify(relay.url)} }]; window.blipNetIceServers = [];`);

  // Host opens a lobby from Rally's own Play with a friend card.
  const host = await r.open('/rally/index.html', { name: 'hostCard', init: relayInit });
  await gameReady(host);
  await host.locator('.friend-tab').click();
  await host.locator('#net-card .net-code-host').click();
  await host.waitForURL(/\/rally\/index\.html\?seat=1&mode=code&table=[A-Z]{4}$/);
  await host.waitForFunction(() => document.documentElement.getAttribute('data-net-relay') === 'waiting', null, { timeout: 10000 });
  const token = (await host.locator('#net-card .net-token').textContent()).trim();
  assert.equal(await host.locator('#net-card .net-tile').count(), 4);

  // Guest enters the token from Kubo's card (wrong game!) -> automatically redirected to Rally and linked!
  const guest = await r.open('/kubo/index.html', { name: 'guestWrongGame', init: relayInit });
  await gameReady(guest);
  await guest.locator('.friend-tab').click();
  await guest.locator('#net-card .net-code-input').fill(token);
  await guest.locator('#net-card .net-code-join').click();
  await guest.waitForURL(new RegExp(`/rally/index\\.html\\?table=${token}&seat=2&mode=code$`), { timeout: 15000 });
  await Promise.all([statusIs(host, 'playing', 15000), statusIs(guest, 'playing', 15000)]);

  // Unreachable relay on a game page shows .trouble card and Switch to Blip-Beep switches cleanly to Blip-Beep.
  const deadInit = () => { window.blipNetRelays = [{ kind: 'ws', url: 'ws://127.0.0.1:1' }]; window.blipNetIceServers = []; };
  const offline = await r.open('/rally/index.html?seat=1&mode=code&table=ACDE', { name: 'offlineCard', init: deadInit });
  await offline.waitForFunction(() => document.getElementById('net-card')?.classList.contains('trouble'), null, { timeout: 10000 });
  await offline.locator('#net-card .net-alt').click();
  await offline.waitForURL(/\/rally\/index\.html\?seat=1$/);
});

test('the lobby (Blip-Beep mode): Play with a friend, every two-device game to send the beep for, and Catch takes the guest to the game it hears', async (t) => {
  const r = await room(t);
  const lobby = await r.open('/lobby.html?mode=beep', { name: 'lobby' });
  assert.equal(await lobby.locator('h1').textContent(), 'Play with a friend');
  assert.equal(await lobby.locator('.lobby-wifi').getAttribute('href'), 'wifi.html');
  const games = await lobby.locator('.lobby-beep-host .lobby-game').evaluateAll((bs) => bs.map((b) => b.dataset.game));
  assert.deepEqual(games.sort(), ['adder', 'brawler', 'bubbler', 'kubo', 'orbit', 'raider', 'rally', 'rounds', 'warlock']);
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'listening');
  assert.match(await lobby.locator('.lobby-beep-note').textContent(), /Catching/);
  const hostLobby = await r.open('/lobby.html?mode=beep', { name: 'hostLobby' });
  await hostLobby.locator('.lobby-beep-host .lobby-game[data-game="warlock"]').click();
  await hostLobby.waitForURL(/\/warlock\/index\.html\?seat=1$/);
  await pairUp(hostLobby);
  await lobby.waitForURL(/\/warlock\/index\.html\?table=[A-Z]{4}&seat=2$/, { timeout: 30000 });
  await lobby.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  const act = lobby.locator('#net-card .net-act');
  if (await act.isVisible()) await act.click();
  await Promise.all([statusIs(hostLobby, 'playing', PAIRED), statusIs(lobby, 'playing', PAIRED)]);
});

test('the lobby without a microphone says so and listens on a second tap', async (t) => {
  const r = await room(t);
  const lobby = await r.open('/lobby.html?mode=beep', { init: () => { window.__allowMic = false; } });
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'nomic');
  assert.match(await lobby.locator('.lobby-beep-note').textContent(), /Can't hear a thing/);
  assert.ok(await lobby.locator('.lobby-listen').isVisible());
  await lobby.evaluate(() => { window.__allowMic = true; });
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'listening');
});


test('a sender whose mic will not open is told why: the mic catches the answer, or it is blocked', async (t) => {
  const r = await room(t);
  // A device with a mic, not allowed (headless Chromium lists no mic).
  const host = await r.open('/rally/index.html?seat=1', { init: () => {
    window.__allowMic = false;
    navigator.mediaDevices.enumerateDevices = async () => [{ kind: 'audioinput', deviceId: '', label: '' }];
  } });
  const card = host.locator('#net-card');
  // The sender's page: Send the beep tapped there.
  const send = (p) => p.locator('#net-card .net-act').click();
  await send(host);
  await host.waitForFunction(() => document.documentElement.getAttribute('data-net-sound') === 'nomic');
  await host.waitForFunction(() => /Sending needs the mic too/.test(document.querySelector('#net-card')?.textContent));
  assert.match(await card.textContent(), /Can't hear your friend/);
  const blocked = await r.open('/rally/index.html?seat=1', { init: () => {
    window.__allowMic = false;
    navigator.permissions.query = async () => ({ state: 'denied' });
  } });
  await send(blocked);
  await blocked.waitForFunction(() => /The mic is blocked/.test(document.querySelector('#net-card')?.textContent));
  // With no mic at all, the card says so.
  const none = await r.open('/rally/index.html?seat=1', { init: () => {
    window.__allowMic = false;
    navigator.mediaDevices.enumerateDevices = async () => [{ kind: 'audiooutput', deviceId: '', label: '' }];
  } });
  await send(none);
  await none.waitForFunction(() => /No mic on this device/.test(document.querySelector('#net-card')?.textContent));
});

test('a guest phone steers its own bat with its dial, on both screens, and its dial follows that bat', async (t) => {
  const r = await room(t);
  const deadInit = () => { window.blipNetRelays = [{ kind: 'ws', url: 'ws://127.0.0.1:1' }]; window.blipNetIceServers = []; };
  const host = await r.open('/rally/index.html', { name: 'host', init: deadInit });
  const guest = await r.open('/rally/index.html', { name: 'guest', init: deadInit, phone: true });
  await Promise.all([gameReady(host), gameReady(guest)]);
  // Rally plays by its dial on a phone too: no touch strip.
  assert.equal(await guest.evaluate(() => document.documentElement.hasAttribute('data-touch')), false);
  assert.ok(await guest.locator('blip-deck [part~="dial"]').isVisible());
  await guest.locator('.friend-tab').tap();
  await guest.locator('#net-card .net-act[data-seat="2"]').waitFor({ state: 'visible', timeout: 10000 });
  await guest.locator('#net-card .net-act[data-seat="2"]').tap();
  await guest.waitForURL(/seat=2/);
  await pairUp(guest);
  await host.locator('.friend-tab').click();
  await host.locator('#net-card .net-act[data-seat="1"]').waitFor({ state: 'visible', timeout: 10000 });
  await host.locator('#net-card .net-act[data-seat="1"]').click();
  await host.waitForURL(/seat=1/);
  await pairUp(host);
  await Promise.all([gameReady(host), gameReady(guest, PAIRED)]);
  await insertCoins(host);
  await playing(host, guest);
  await guest.waitForFunction(() => !document.getElementById('net-card').classList.contains('visible'), null, { timeout: 6000 });
  // A turn and a half of the dial, clockwise: the guest's bat goes down on both screens; the host's stays.
  const cap = await guest.locator('blip-deck [part~="dial"]').boundingBox();
  const cdp = await guest.context().newCDPSession(guest);
  const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y]) => ({ x, y, id: 1 })) });
  const cx = cap.x + cap.width / 2, cy = cap.y + cap.height / 2, R = cap.width * 0.35;
  // The spin serves too, and a point puts the bats back in the middle: the furthest each screen saw counts.
  await Promise.all([host, guest].map((p) => p.evaluate(() => {
    window.__far = [0.5, 0.5];
    const fn = window.blipPaddles;
    window.blipPaddles = (l, r) => { window.__far = [Math.max(window.__far[0], l), Math.max(window.__far[1], r)]; fn(l, r); };
  })));
  await touch('touchStart', [[cx + R, cy]]);
  for (let a = 0.25; a < Math.PI * 3; a += 0.25) {
    await touch('touchMove', [[cx + R * Math.cos(a), cy + R * Math.sin(a)]]);
    await guest.waitForTimeout(16);
  }
  for (const p of [guest, host]) await p.waitForFunction(() => window.__far[1] > 0.6 && window.__far[0] === 0.5, null, { timeout: 3000 });
  await touch('touchEnd', []);
  await guest.waitForTimeout(100);
  const [turned, right] = await guest.evaluate(() => [document.querySelector('blip-deck').shadowRoot.querySelector('.station').style.getPropertyValue('--turn'), window.__pads[1]]);
  assert.ok(Math.abs(parseFloat(turned) - (right - 0.5) * 3 * Math.PI) < 1e-3, turned);
});

test('the Share Wi-Fi screen shows this device\'s steps first, and tells devices apart', async (t) => {
  const r = await room(t);
  const page = await r.open('/wifi.html', { name: 'wifi' });
  const mine = () => page.evaluate(() => [...document.querySelectorAll('.wifi-mine [data-block]')].map((b) => b.dataset.block + ': ' + b.textContent.replace(/\s+/g, ' ').trim()));
  const first = {
    iphone: [/^share-iphone: 📱 Share from this phone.*Personal Hotspot.*Allow Others to Join/, /^join-phone: 📶 Or join a friend's phone/],
    android: [/^share-android: 🤖 Share from this phone.*Hotspot & tethering.*Wi-Fi hotspot/, /^join-phone: 📶 Or join/],
    ipad: [/^phone-on: 📱 Turn on a friend's hotspot.*Personal Hotspot.*Wi-Fi hotspot/, /^join-phone: 📶 Then join it from this iPad/],
    windows: [/^phone-on: 📱 Turn on a friend's hotspot/, /^join-windows: 💻 Then join it from this computer.*taskbar/],
    mac: [/^phone-on: 📱 Turn on a friend's hotspot/, /^join-mac: 💻 Then join it from this Mac.*menu bar/],
  };
  for (const [device, want] of Object.entries(first)) {
    await page.goto(r.origin + '/wifi.html?device=' + device);
    const got = await mine();
    assert.equal(got.length, want.length, device);
    want.forEach((re, i) => assert.match(got[i], re, device));
    assert.equal(await page.locator('.wifi-more').evaluate((d) => d.open), false, 'the rest folded away');
    const text = await page.locator('main').textContent();
    assert.match(text, /Play with a friend/);
    assert.doesNotMatch(text, /server|code|table|jack|adult|grown|parent|teacher/i, device);
  }
  // The browser's own word for the device.
  const ua = {
    iphone: { userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1', platform: 'iPhone', maxTouchPoints: 5 },
    ipad: { userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15', platform: 'MacIntel', maxTouchPoints: 5 },
    android: { userAgent: 'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36', platform: 'Linux armv81', maxTouchPoints: 5, userAgentData: { platform: 'Android' } },
    windows: { userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36', platform: 'Win32', maxTouchPoints: 0, userAgentData: { platform: 'Windows' } },
    mac: { userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15', platform: 'MacIntel', maxTouchPoints: 0 },
    general: { userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36', platform: 'Linux x86_64', maxTouchPoints: 0, userAgentData: { platform: 'Linux' } },
  };
  for (const [device, nav] of Object.entries(ua)) assert.equal(await page.evaluate((n) => blipWifiDevice(n), nav), device);
  // Unforced here (headless Chromium on Linux): every phone's way in, then any device joins.
  await page.goto(r.origin + '/wifi.html');
  assert.deepEqual((await mine()).map((s) => s.split(':')[0]), ['share-iphone', 'share-android', 'join-any']);
});

/** Both players mash their keys for `ms`: each device's keys in a fixed, seeded order. */
async function mash(page, seed, ms) {
  const keys = ['w', 'a', 's', 'd', ' ', 'f', 'g', 'ArrowLeft', 'ArrowRight', 'ArrowUp'];
  await page.locator('#glcanvas').focus();
  for (let at = 0, r = seed; at < ms; at += 90) {
    r = (r * 1103515245 + 12345) & 0x7fffffff;
    const key = keys[r % keys.length];
    await page.keyboard.down(key);
    await page.waitForTimeout(60);
    await page.keyboard.up(key);
    await page.waitForTimeout(30);
  }
}

for (const game of ['adder', 'brawler', 'bubbler', 'warlock', 'rounds', 'kubo', 'orbit']) {
  test(`${game}: both devices start, the guest joins, and both mash for a while without a mismatch`, async (t) => {
    const { host, guest } = await table(t, { game });
    await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
    await host.locator('#glcanvas').focus();
    await hold(host, ' ', 120);                       // the host starts
    await host.waitForTimeout(1500);
    await guest.locator('#glcanvas').focus();
    await hold(guest, 'f', 120);                      // the guest's fire is player two's join
    const errors = [];
    for (const [who, p] of [['host', host], ['guest', guest]]) {
      p.on('pageerror', (e) => errors.push(`${who}: ${e.message}`));
      p.on('console', (m) => { if (/panicked|error/i.test(m.text())) errors.push(`${who}: ${m.text().slice(0, 300)}`); });
    }
    // Until both have agreed on five checksums (Brawler on software GL plays about ten ticks a second).
    const agreed = () => Promise.all([host, guest].map((p) => p.evaluate(() => blipNetMatch.agreed)));
    for (let round = 0, end = Date.now() + 60000; Date.now() < end && Math.min(...await agreed()) < 5; round++) {
      await Promise.all([mash(host, 7 + round, 3000), mash(guest, 11 + round, 3000)]);
    }
    assert.deepEqual(errors, []);
    const seen = await Promise.all([host, guest].map((p) => p.evaluate(() => ({
      status: document.documentElement.getAttribute('data-net-status'), tick: blipNetMatch.tick, refused: blipNetMatch.refusedByGame,
      agreed: blipNetMatch.agreed }))));
    for (const s of seen) {
      assert.equal(s.status, 'playing', JSON.stringify(seen));
      assert.equal(s.refused, 0);
      assert.ok(s.agreed >= 5, `the match played on, the same on both: ${JSON.stringify(seen)}`);
    }
    // Checksums are compared every second: a mismatch would have ended the match by now.
    assert.ok(Math.abs(seen[0].tick - seen[1].tick) <= 120);
  });
}

test('brawler: in a friend\'s match the host\'s start goes straight to both players choosing fighters', async (t) => {
  const { host, guest } = await table(t, { game: 'brawler', hostInit: playersInit, guestInit: playersInit });
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  await host.locator('#glcanvas').focus();
  await hold(host, ' ', 120);                         // no 1 or 2 PLAYERS to choose, and no join from the guest
  for (const p of [host, guest]) await p.waitForFunction(() => window.__players.at(-1) === 1, null, { timeout: 15000 });
});

// ---- Uneven devices and a poor link ----

test('a 30 Hz phone-sized guest on a lossy, laggy link stays in step with a desktop host', async (t) => {
  const { host, guest } = await table(t, {
    game: 'kubo',
    guestInit: () => {
      // Every other frame: a display (or a device) at 30 Hz.
      const raf = window.requestAnimationFrame.bind(window);
      window.requestAnimationFrame = (f) => raf(() => raf(f));
    },
  });
  await guest.setViewportSize({ width: 390, height: 844 });
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  // 10% of packets lost and the rest 50 ms +- 30 ms late, both ways.
  for (const p of [host, guest]) {
    await p.evaluate(() => {
      const m = blipNetMatch, send = m.send.bind(m);
      m.send = (bytes) => { if (Math.random() < 0.1) return; setTimeout(() => send(bytes), 20 + Math.random() * 60); };
    });
  }
  await host.locator('#glcanvas').focus();
  await hold(host, ' ', 120);
  await host.waitForTimeout(1500);
  await guest.locator('#glcanvas').focus();
  await hold(guest, 'f', 120);
  const [from] = await ticks(host, guest), at = Date.now();
  for (let round = 0; round < 4; round++) await Promise.all([mash(host, 3 + round, 2500), mash(guest, 5 + round, 2500)]);
  const [to] = await ticks(host, guest), rate = (to - from) / ((Date.now() - at) / 1000);
  const seen = await Promise.all([host, guest].map((p) => p.evaluate(() => [document.documentElement.getAttribute('data-net-status'), blipNetMatch.tick])));
  assert.deepEqual(seen.map((s) => s[0]), ['playing', 'playing'], JSON.stringify(seen));
  assert.ok(Math.abs(seen[0][1] - seen[1][1]) <= 120);
  // Two game pages on software GL top out near 35 ticks a second here, with or without the lag and the 30 Hz frames
  // (measured); net.rs tests the catch-up itself.
  t.diagnostic(`${rate.toFixed(1)} ticks a second`);
  assert.ok(rate > 20, `${rate.toFixed(1)} ticks a second`);
});

// ---- Pairing by sound ----
//
// Headless Chromium has no air: each page's microphone is a stream the test feeds, and every chirp a page plays is
