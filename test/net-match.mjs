// Two devices, one game, paired by the blip-beep alone (web/blip_net.js, web/blip_beep.js, crates/blip/src/net.rs).
//
// Headless Chromium has no air, so the tests make one: each page's microphone is a stream the test feeds, and every
// beep a page plays is carried to every other page's microphone, with noise, and lost or kept as a test says. There is
// no server of any kind: the pages find each other by sound and play over WebRTC on this machine.

import test from 'node:test';
import assert from 'node:assert/strict';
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
  const handle = await startPage('chromium', { viewport: { width: 1000, height: 760 } });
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
async function jackIn(page) {
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  const act = page.locator('#net-card .net-act');
  if (await act.isVisible()) await act.click();
  await page.waitForFunction(() => /beeping|listening|heard/.test(document.documentElement.getAttribute('data-net-sound')), null, { timeout: 10000 });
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
 * listens first unless `hostFirst`. Resolves once both have jacked in, before they are playing. */
async function table(t, { game = 'rally', guestGame = game, guestQuery = '', coin = true, hostFirst = false, hostInit = null, guestInit = null, guestBefore = null, noise, times, shape, wait = true } = {}) {
  const r = await room(t, { noise, times, shape });
  const c = code();
  let host, guest;
  const openHost = async () => { host = await r.open(`/${game}/index.html?table=${c}&seat=1`, { init: hostInit, name: 'host' }); await jackIn(host); };
  const openGuest = async () => { guest = await r.open(`/${guestGame}/index.html?seat=2${guestQuery}`, { init: guestInit, name: 'guest', before: guestBefore }); await jackIn(guest); };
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

// ---- Jacking in ----

test('host and guest jack in by beep alone and each moves only their own bat on both screens', async (t) => {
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

test('the card is a terminal while jacking in: JACKING IN, a live scope, then JACKED IN, then the game', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  const card = host.locator('#net-card');
  assert.match(await card.locator('.net-msg').textContent(), /JACKING IN|SIGNAL HEARD/);
  assert.equal(await card.locator('.net-head').textContent(), 'BLIP-BEEP');
  assert.ok(await card.evaluate((c) => c.classList.contains('jacking')));
  // The scope draws the beep: green on black.
  await host.waitForFunction(() => {
    const cv = document.querySelector('#net-card .net-scope'), d = cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
    for (let i = 0; i < d.length; i += 4) if (d[i + 1] > 150 && d[i] < 120) return true;
    return false;
  }, null, { timeout: 15000 });
  assert.equal(await card.evaluate((c) => getComputedStyle(c.querySelector('.net-panel')).backgroundColor), 'rgb(2, 10, 4)');
  await statusIs(guest, 'playing', PAIRED);
  await guest.waitForFunction(() => document.querySelector('#net-card .net-msg').textContent === 'JACKED IN', null, { timeout: 3000 }).catch(() => {});
  await guest.waitForFunction(() => !document.getElementById('net-card').classList.contains('visible'), null, { timeout: 6000 });
  assert.ok(await guest.evaluate(() => window.__statuses.includes('playing')));
});

test('a host that beeps before anyone listens is heard on a later beep', async (t) => {
  const { host, guest, air } = await table(t, { hostFirst: true, wait: false });
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.ok(air.log.filter((b) => b.from === host).length >= 1);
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

test('a host nobody answers stops beeping after a while, holds nothing, and beeps again on a tap', async (t) => {
  const r = await room(t, { times: { ...TIMES, beepFor: 7000 } });
  const host = await r.open('/rally/index.html?seat=1');
  await jackIn(host);
  assert.match(await host.evaluate(() => blipNetMatch.code), /^[ACDEFHJKLMNPRTWXY]{4}$/, 'a host opened without a code makes one');
  assert.equal(await host.evaluate(() => blipNetMatch.busy()), true, 'a beeping host holds the kiosk (for as long as it beeps)');
  await soundIs(host, 'idle', 25000);
  assert.equal(await host.evaluate(() => blipNetMatch.busy()), false, 'one that stopped beeping does not');
  const beeps = r.air.log.length;
  assert.ok(beeps >= 1);
  assert.equal(await host.evaluate(() => window.__micOn()), false, 'the microphone goes off with the beeping');
  await host.waitForTimeout(4000);
  assert.equal(r.air.log.length, beeps, 'quiet');
  assert.ok(await host.locator('#net-card .net-act').isVisible());
  assert.equal(await host.locator('#net-card .net-act').textContent(), 'BEEP');
  await host.locator('#net-card .net-act').click();
  await soundIs(host, 'beeping');
  await host.waitForFunction((n) => window.__out.length > 0 || true, beeps);
  await host.waitForTimeout(3000);
  assert.ok(r.air.log.length > beeps, 'beeping again');
  assert.equal(await status(host), 'looking');
});

// ---- The air: noise, loss, crowds, recordings ----

test('a noisy room still pairs', async (t) => {
  const { host, guest } = await table(t, { noise: 0.12, wait: false });
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('an answer the host never hears is said again when the offer comes round again, on the same link', async (t) => {
  let lost = 0;
  const { host, guest, air } = await table(t, { wait: false });
  air.pass = (beep, from, to) => !(to === host && lost++ < 1);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.equal(lost >= 1, true);
  assert.equal(await guest.evaluate(() => window.__links()), 1, 'the same answer again, not a new connection');
});

test('offers lost in the air are beeped again until one is heard', async (t) => {
  let lost = 0;
  const r = await room(t);
  r.air.pass = (beep, from, to) => !(from === host && lost++ < 2);
  const guest = await r.open('/rally/index.html?seat=2');
  await jackIn(guest);
  const host = await r.open('/rally/index.html?table=KLMN&seat=1');
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', 60000), statusIs(guest, 'playing', 60000)]);
  assert.ok(lost >= 2);
});

test('two listeners at once: one plays with the host, the other is told no link came', async (t) => {
  const r = await room(t);
  const a = await r.open('/rally/index.html?seat=2', { name: 'a' });
  const b = await r.open('/rally/index.html?seat=2', { name: 'b' });
  await jackIn(a); await jackIn(b);
  const host = await r.open('/rally/index.html?table=PRTW&seat=1', { name: 'host' });
  await jackIn(host);
  await statusIs(host, 'playing', PAIRED).catch(async (e) => {
    const seen = await Promise.all([a, b].map((p) => p.evaluate(() => [window.__statuses, window.__sounds])));
    throw new Error(e.message + '; guests saw ' + JSON.stringify(seen));
  });
  const which = await Promise.all([a, b].map(status));
  const loser = which[0] === 'playing' ? b : a;
  assert.ok(which.includes('playing'), JSON.stringify(which));
  await statusIs(loser, 'unheard', TIMES.unheard + 30000);
  assert.match(await loser.locator('#net-card .net-msg').textContent(), /NO LINK/);
  assert.equal(await status(host), 'playing', 'the match goes on');
});

test('two games in one room pair each guest with its own host, beeps over each other and all', async (t) => {
  const r = await room(t);
  const ga = await r.open('/rally/index.html?table=ACDE&seat=2', { name: 'ga' });
  const gb = await r.open('/kubo/index.html?table=FHJK&seat=2', { name: 'gb' });
  await jackIn(ga); await jackIn(gb);
  const ha = await r.open('/rally/index.html?table=ACDE&seat=1', { name: 'ha' });
  const hb = await r.open('/kubo/index.html?table=FHJK&seat=1', { name: 'hb' });
  await Promise.all([jackIn(ha), jackIn(hb)]);
  await Promise.all([ha, hb, ga, gb].map((p) => statusIs(p, 'playing', 60000)));
  assert.equal(await ga.evaluate(() => blipNetMatch.seed), await ha.evaluate(() => blipNetMatch.seed));
  assert.equal(await gb.evaluate(() => blipNetMatch.seed), await hb.evaluate(() => blipNetMatch.seed));
});

test('a listener who comes late hears nothing of a match under way, which goes on', async (t) => {
  const { host, guest, open } = await table(t);
  await playing(host, guest);
  const late = await open('/rally/index.html?seat=2', { name: 'late' });
  await jackIn(late);
  await late.waitForTimeout(6000);
  assert.equal(await status(late), 'looking');
  assert.equal(await sound(late), 'listening');
  assert.equal(await status(host), 'playing');
  await moves([host, guest], guest, 'w', 1, -1);
});

test('a recording of the beeps played back mid-match changes nothing', async (t) => {
  const { host, guest, air } = await table(t);
  await playing(host, guest);
  // The microphones are off while playing; turn them on, as a page that kept listening would, and play back every
  // beep of the pairing.
  for (const p of [host, guest]) await p.evaluate(() => navigator.mediaDevices.getUserMedia({ audio: true }));
  const [before] = await ticks(host);
  for (const beep of [...air.log]) await air.replay(beep);
  await host.waitForTimeout(5000);
  assert.deepEqual([await status(host), await status(guest)], ['playing', 'playing']);
  assert.equal(await guest.evaluate(() => window.__links()), 1, 'no new connection from an old offer');
  const [after] = await ticks(host);
  assert.ok(after > before + 120, 'play went on');
  await moves([host, guest], host, 's', 0, 1);
});

test('a host that never hears the answer stops beeping, and the guest says no link came', async (t) => {
  const { host, guest, air } = await table(t, { wait: false, times: { ...TIMES, beepFor: 9000 } });
  air.pass = (beep, from, to) => to !== host;   // the host's microphone hears nothing of the guest
  await soundIs(host, 'idle', 30000);
  await statusIs(guest, 'unheard', TIMES.unheard + 20000);
  assert.equal(await status(host), 'looking', 'the host may beep again');
});

test('a host whose page closes after its beep leaves the guest told, not waiting for ever', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  await soundIs(guest, 'heard', PAIRED);
  await host.close();
  await statusIs(guest, 'unheard', TIMES.unheard + 15000);
});

// ---- Pages and microphones ----

test('a microphone refused says so, and a second tap once allowed pairs', async (t) => {
  const r = await room(t, { noise: 0.06 });
  const guest = await r.open('/rally/index.html?seat=2', { init: () => { window.__allowMic = false; } });
  await guest.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  if (await guest.locator('#net-card .net-act').isVisible()) await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'nomic');
  assert.match(await guest.locator('#net-card .net-msg').textContent(), /NO MICROPHONE/);
  assert.ok(await guest.locator('#net-card .net-act').isVisible());
  await guest.evaluate(() => { window.__allowMic = true; });
  await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'listening');
  const host = await r.open('/rally/index.html?table=LMNP&seat=1');
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('a device with no Wi-Fi says so before it beeps, and jacks in once it has one', async (t) => {
  // No address on any network: what WebRTC names for this device is emptied.
  const offline = () => {
    window.__offline = true;
    window.blipNetMangle = (sdp) => window.__offline ? sdp.replace(/^a=candidate:.+\r?\n/gm, '') : sdp;
  };
  const r = await room(t);
  const guest = await r.open('/rally/index.html?seat=2', { init: offline });
  await guest.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  if (await guest.locator('#net-card .net-act').isVisible()) await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'nonet');
  assert.match(await guest.locator('#net-card .net-msg').textContent(), /NO WI-FI/);
  assert.equal(await guest.evaluate(() => window.__micAsks), 0, 'no microphone asked for while there is nothing to pair over');
  assert.ok(await guest.locator('#net-card .net-act').isVisible());
  await guest.evaluate(() => { window.__offline = false; });
  await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'listening');
  const host = await r.open('/rally/index.html?table=WXYA&seat=1'.replace('WXYA', 'RTWX'));
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('jacked in, the card shows the link time the Wi-Fi gives', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  await statusIs(guest, 'playing', PAIRED);
  await guest.waitForFunction(() => /^BLIP-BEEP · LINK \d+ MS$/.test(document.querySelector('#net-card .net-head').textContent), null, { timeout: 3000 });
  // Who does what next: nobody picks "two players" in a match.
  assert.equal(await host.locator('#net-card .net-sub').textContent(), 'PRESS START');
  assert.equal(await guest.locator('#net-card .net-sub').textContent(), 'THE HOST PRESSES START');
  assert.ok(await host.evaluate(() => blipNetMatch.linkMs()) >= 1);
});

test('the lobby with no Wi-Fi says so', async (t) => {
  const r = await room(t);
  const lobby = await r.open('/lobby.html', { init: () => { window.blipNetMangle = (sdp) => sdp.replace(/^a=candidate:.+\r?\n/gm, ''); } });
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'nonet');
  assert.match(await lobby.locator('.lobby-note').textContent(), /NO WI-FI/);
  assert.ok(await lobby.locator('.lobby-listen').isVisible());
});

test('a microphone taken away while listening says so, and a tap listens again', async (t) => {
  const r = await room(t);
  const guest = await r.open('/rally/index.html?seat=2');
  await jackIn(guest);
  await guest.evaluate(() => window.__micGone());
  await soundIs(guest, 'nomic');
  await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'listening');
  const host = await r.open('/rally/index.html?table=XYAC&seat=1');
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('a browser with no microphone at all says so; one with no WebRTC says it can\'t jack in', async (t) => {
  const r = await room(t);
  const deaf = await r.open('/rally/index.html?seat=2', { init: () => { delete Navigator.prototype.mediaDevices; Object.defineProperty(navigator, 'mediaDevices', { value: undefined }); } });
  await deaf.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  if (await deaf.locator('#net-card .net-act').isVisible()) await deaf.locator('#net-card .net-act').click();
  await soundIs(deaf, 'nomic');
  const old = await r.open('/rally/index.html?seat=1', { init: () => { delete window.RTCPeerConnection; } });
  await old.waitForFunction(() => document.documentElement.getAttribute('data-net-status') === 'unsupported');
  assert.match(await old.locator('#net-card .net-msg').textContent(), /CAN'T JACK IN/);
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
  await jackIn(guest);
  const host = await r.open('/rally/index.html?table=FHJK&seat=1');
  await jackIn(host);
  await guest.waitForURL(/\/rally\/index\.html\?table=FHJK&seat=2$/, { timeout: 30000 });
  // Sound may play here without a tap (a tap on the page before); if not, ANSWER asks for one.
  await guest.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  const act = guest.locator('#net-card .net-act');
  if (await act.isVisible()) { assert.equal(await act.textContent(), 'ANSWER'); await act.click(); }
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('an offer handed over too late, or for another game, is not answered: the page listens afresh', async (t) => {
  const r = await room(t, { times: { ...TIMES, heard: 2000 } });
  const host = await r.open('/rally/index.html?table=DEFH&seat=1');
  await jackIn(host);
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
  await jackIn(guest);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('different versions refuse to play', async (t) => {
  const { host, guest } = await table(t, { wait: false, guestInit: () => { window.blipNetBuild = 'someotherbuild'; } });
  await Promise.all([statusIs(host, 'mismatch', PAIRED), statusIs(guest, 'mismatch', PAIRED)]);
  assert.match(await host.locator('#net-card .net-msg').textContent(), /ANOTHER VERSION/);
});

// ---- The link ----

test('a guest who leaves mid-handshake leaves the host beeping again, and another guest pairs', async (t) => {
  // Both devices' addresses lead nowhere until the guest has left, so the handshake is still under way then.
  const apart = () => {
    window.__apart = true;
    window.blipNetMangle = (sdp) => window.__apart ? sdp.replace(/^a=candidate:(\S+ \d+ \S+ \d+) \S+ (\d+)/gm, 'a=candidate:$1 192.0.2.1 $2') : sdp;
  };
  const { host, guest, open } = await table(t, { wait: false, guestInit: apart, hostInit: apart });
  await statusIs(host, 'connecting', PAIRED);
  await guest.close();
  await host.evaluate(() => { window.__apart = false; });
  await soundIs(host, 'beeping', TIMES.giveUp + 10000);
  assert.equal(await status(host), 'looking');
  const next = await open('/rally/index.html?seat=2', { name: 'next' });
  await jackIn(next);
  await Promise.all([statusIs(host, 'playing', PAIRED + 15000), statusIs(next, 'playing', PAIRED + 15000)]);
});

test('a guest who leaves before jacking in is back at the game alone; the host beeps on', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  await guest.locator('#net-card .net-leave').click();
  await guest.waitForURL(/\/rally\/index\.html$/);
  await guest.waitForFunction(() => !document.documentElement.hasAttribute('data-net'));
  await host.waitForTimeout(2000);
  assert.equal(await status(host), 'looking');
  assert.ok(['beeping', 'heard'].includes(await sound(host)));
});

test('a host who reloads mid-match has left: the guest is told at once', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await host.reload();
  await statusIs(guest, 'left', 5000);
});

test('sound stopped by the system while listening comes back by itself, and the pairing goes on', async (t) => {
  const r = await room(t);
  const guest = await r.open('/rally/index.html?seat=2');
  await jackIn(guest);
  await guest.evaluate(() => blipNetMatch.debug.signal().ctx.suspend());
  await guest.waitForFunction(() => blipNetMatch.debug.signal().ctx.state === 'running', null, { timeout: 5000 });
  assert.equal(await sound(guest), 'listening');
  const host = await r.open('/rally/index.html?table=EFHJ&seat=1');
  await jackIn(host);
  await host.evaluate(() => blipNetMatch.debug.signal().ctx.suspend());
  await host.waitForFunction(() => blipNetMatch.debug.signal().ctx.state === 'running', null, { timeout: 5000 });
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('sound the system will not give back shows the button again, and a tap carries on', async (t) => {
  const r = await room(t);
  const guest = await r.open('/rally/index.html?seat=2');
  await jackIn(guest);
  await guest.evaluate(() => {
    const ctx = blipNetMatch.debug.signal().ctx, resume = ctx.resume.bind(ctx);
    ctx.resume = () => Promise.reject(new Error('interrupted'));
    window.__giveBack = () => { ctx.resume = resume; };
    return ctx.suspend();
  });
  await soundIs(guest, 'idle', 5000);
  assert.ok(await guest.locator('#net-card .net-act').isVisible());
  await guest.evaluate(() => window.__giveBack());
  await guest.locator('#net-card .net-act').click();
  await soundIs(guest, 'listening');
  const host = await r.open('/rally/index.html?table=KLMN&seat=1');
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('a guest who leaves ends the match at once on the host, and both are back at the game alone', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.locator('#net-card .net-leave').evaluate((b) => b.click());
  await statusIs(host, 'left', 4000);
  assert.match(await host.locator('#net-card .net-msg').textContent(), /LEFT/);
  await guest.waitForURL(/\/rally\/index\.html$/);
  await host.locator('#net-card .net-leave').evaluate((b) => b.click());
  await host.waitForURL(/\/rally\/index\.html$/);
});

test('a guest whose page dies without a word is noticed as gone', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  const cdp = await guest.context().newCDPSession(guest);
  cdp.send('Page.crash').catch(() => {});
  await statusIs(host, 'redialing', 10000);
  assert.equal(await host.evaluate(() => window.__micOn()), true, 'the host listens again, to mend the link by beep');
  await statusIs(host, 'left', TIMES.gone + TIMES.giveUp + 8000);
});

test('a guest who reloads mid-match has left: the host is told at once', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.reload();
  await statusIs(host, 'left', 5000);
});

test('a guest page that dies and comes back as a new page is told the game is taken; the host waits, then leaves', async (t) => {
  const { host, guest, open } = await table(t);
  await playing(host, guest);
  const cdp = await guest.context().newCDPSession(guest);
  cdp.send('Page.crash').catch(() => {});
  await statusIs(host, 'redialing', 10000);
  const again = await open('/rally/index.html?seat=2', { name: 'again' });
  await jackIn(again);
  await statusIs(again, 'busy', PAIRED + 15000);
  assert.match(await again.locator('#net-card .net-msg').textContent(), /ANOTHER MATCH/);
  await statusIs(host, 'left', TIMES.gone + TIMES.giveUp + 15000);
});

test('a game that stops drawing (a hidden tab) shows the other side it is waiting, and play goes on after', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.evaluate(() => { window.__raf = window.requestAnimationFrame; window.requestAnimationFrame = () => 0; });
  await statusIs(host, 'waiting', 6000);
  await guest.evaluate(() => { window.requestAnimationFrame = window.__raf; window.requestAnimationFrame(animation); });
  await statusIs(host, 'playing', 6000);
  await moves([host, guest], host, 's', 0, 1);
});

test('a dropped link turns the microphones on, pairs again by beep, and the match carries on in step', async (t) => {
  const { host, guest, air } = await table(t);
  await playing(host, guest);
  const oldAnswer = air.log.filter((b) => b.from === guest).pop();
  await host.evaluate(() => blipNetMatch.debug.drop());
  await statusIs(host, 'redialing', 3000);
  await host.waitForFunction(() => window.__micOn(), null, { timeout: 5000 });
  // The old answer played back now is for an offer that is gone: it is passed over.
  await air.replay(oldAnswer);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  await host.waitForFunction(() => !window.__micOn(), null, { timeout: 5000 });
  await moves([host, guest], guest, 's', 1, 1);
  await moves([host, guest], host, 'w', 0, -1);
  // And from the guest's side.
  await guest.evaluate(() => blipNetMatch.debug.drop());
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  await moves([host, guest], guest, 'w', 1, -1);
});

test('a network that keeps devices apart is named, not beeped at for ever', async (t) => {
  // Every candidate points at a reserved address nothing answers.
  const unreachable = () => { window.blipNetMangle = (sdp) => sdp.replace(/^a=candidate:(\S+ \d+ \S+ \d+) \S+ (\d+)/gm, 'a=candidate:$1 192.0.2.1 $2'); };
  const { host, guest } = await table(t, { wait: false, guestInit: unreachable, hostInit: unreachable, times: { ...TIMES, tries: 2 } });
  await statusIs(host, 'blocked', 90000);
  assert.ok((await host.evaluate(() => window.__sounds)).filter((s) => s === 'beeping').length >= 2, 'it beeped again before naming the network');
  assert.match(await host.locator('#net-card .net-msg').textContent(), /KEEPS DEVICES APART/);
  await statusIs(guest, 'unheard', TIMES.unheard + 20000);
});

test('junk from a hostile peer is refused and counted, and the match goes on', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  const before = await host.evaluate(() => blipNetMatch.refused);
  await guest.evaluate(() => {
    const play = blipNetMatch.debug.play(), ctl = blipNetMatch.debug.ctl();
    play.send('a string on the play channel');
    play.send(new Uint8Array(4000));
    for (const junk of [[9, 1, 2, 3], [1, 255, 255, 255, 255, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], [1, 5, 0, 0, 0, 9], [2, 7, 0, 0, 0]]) {
      play.send(new Uint8Array(junk));
    }
    ctl.send('{not json');
    ctl.send('x'.repeat(5000));
    ctl.send(JSON.stringify({ t: 'hi', session: 'forged', build: 'x', game: 'rally', seat: 1 }));
    ctl.send(JSON.stringify({ t: 'offer', sdp: 'v=0' }));
  });
  await host.waitForFunction((b) => blipNetMatch.refused >= b + 4 && blipNetMatch.refusedByGame >= 4, before, { timeout: 5000 });
  assert.equal(await status(host), 'playing');
  await moves([host, guest], guest, 'w', 1, -1);
});

test('a match whose two sides differ is stopped, not played on', async (t) => {
  const { host, guest } = await table(t);
  await playing(host, guest);
  await guest.evaluate(() => {
    const m = blipNetMatch, send = m.send;
    m.send = (b) => { if (b[0] === 2) b[5] ^= 1; send(b); };
  });
  await statusIs(host, 'desync', 5000);
  assert.match(await host.locator('#net-card .net-msg').textContent(), /OUT OF STEP/);
  await statusIs(guest, 'left', 5000);
});

// ---- Real devices, mocked: speakers, clocks, music, people ----

/** A device whose sound runs at `rate` Hz (its microphone too). */
const soundAt = (rate) => `(() => { const AC = window.AudioContext; window.AudioContext = function (o) { return new AC({ ...(o || {}), sampleRate: ${rate} }); };
  window.AudioContext.prototype = AC.prototype; })()`;

test('phones in the air: a quiet earpiece, a tinny band, a room echo and clocks apart still jack in and play', async (t) => {
  const { host, guest } = await table(t, { shape: { gain: 0.12, low: 1200, high: 6000, echo: 0.3, drift: 1.002 }, noise: 0.015 });
  await playing(host, guest);
  await moves([host, guest], guest, 'w', 1, -1);
});

test('a 44.1 kHz laptop and a 16 kHz headset microphone jack in', async (t) => {
  const r = await room(t);
  const guest = await r.open('/rally/index.html?seat=2', { name: 'guest', before: (p) => p.addInitScript(soundAt(16000)) });
  await jackIn(guest);
  const host = await r.open('/rally/index.html?table=WXYA&seat=1', { name: 'host', before: (p) => p.addInitScript(soundAt(44100)) });
  await jackIn(host);
  assert.equal(await guest.evaluate(() => blipNetMatch.debug.signal().ctx.sampleRate), 16000);
  assert.equal(await host.evaluate(() => blipNetMatch.debug.signal().ctx.sampleRate), 44100);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('the game is hushed while jacking in (its music would drown the beep) and sounds again once jacked in', async (t) => {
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
  await jackIn(lone);
  await lone.waitForFunction(() => document.documentElement.hasAttribute('data-net-hush'));
  await lone.locator('#net-card .net-leave').click();
  await lone.waitForURL(/\/rally\/index\.html$/);
  await lone.waitForFunction(() => typeof Howler !== 'undefined');
  assert.equal(await lone.evaluate(() => Howler.volume()), 1);
});

test('both devices beeping are told one must listen; once one does, they jack in', async (t) => {
  const r = await room(t);
  const a = await r.open('/kubo/index.html?seat=1', { name: 'a' });
  const b = await r.open('/kubo/index.html?seat=1', { name: 'b' });
  await jackIn(a); await jackIn(b);
  const told = (p) => p.waitForFunction(() => /BOTH DEVICES ARE BEEPING/.test(document.querySelector('#net-card .net-msg').textContent), null, { timeout: 30000 });
  await Promise.race([told(a), told(b)]);
  // B does as told: LEAVE, JACK IN, LISTEN.
  await b.locator('#net-card .net-leave').click();
  await b.waitForURL(/\/kubo\/index\.html$/);
  await gameReady(b);
  await b.locator('.jack-tab').click();
  await b.locator('#net-card .net-act[data-seat="2"]').click();
  await b.waitForURL(/seat=2$/);
  await jackIn(b);
  await Promise.all([statusIs(a, 'playing', PAIRED), statusIs(b, 'playing', PAIRED)]);
});

test('a listener that hears nothing for a while is told what the other device should do, and still pairs after', async (t) => {
  const r = await room(t, { times: { ...TIMES, hint: 3000 } });
  const guest = await r.open('/rally/index.html?seat=2', { name: 'guest' });
  await jackIn(guest);
  assert.match(await guest.locator('#net-card .net-sub').textContent(), /LISTENING/);
  await guest.waitForFunction(() => /NOTHING HEARD YET/.test(document.querySelector('#net-card .net-msg').textContent), null, { timeout: 6000 });
  const host = await r.open('/rally/index.html?table=CDEF&seat=1', { name: 'host' });
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
});

test('a kiosk does not walk away while two people jack in or play; alone again it may', async (t) => {
  const { host, guest } = await table(t, { wait: false });
  const busy = (p) => p.evaluate(() => blipNetMatch.busy());
  assert.deepEqual(await Promise.all([busy(host), busy(guest)]), [true, true], 'beeping and listening');
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.deepEqual(await Promise.all([busy(host), busy(guest)]), [true, true], 'playing');
  await guest.locator('#net-card .net-leave').evaluate((b) => b.click());
  await statusIs(host, 'left', 5000);
  assert.equal(await busy(host), false, 'the match over');
});

test('the JACK IN choice by keyboard: it opens on BEEP, Escape puts it away, Space beeps without a coin or a start', async (t) => {
  const r = await room(t);
  const page = await r.open('/kubo/index.html', { name: 'kbd', init: playersInit });
  await gameReady(page);
  const before = await coins(page);
  await page.locator('.jack-tab').focus();
  await page.keyboard.press('Enter');
  await page.locator('#net-card').waitFor();
  assert.equal(await page.evaluate(() => document.activeElement.dataset.seat), '1');
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#net-card').count(), 0);
  await page.locator('.jack-tab').click();
  const reported = await page.evaluate(() => window.__players.join());
  await page.keyboard.down('Space');
  assert.equal(await page.evaluate(() => window.__players.join()), reported, 'the game did not start');
  await page.keyboard.up('Space');
  await page.waitForURL(/seat=1$/);
  assert.equal(await coins(page), before, 'no coin went in');
});

test('a phone slow to load its game still jacks in and plays', async (t) => {
  const { host, guest } = await table(t, { guestBefore: (p) => p.route('**/rally/index.wasm*', async (route) => { await new Promise((r) => setTimeout(r, 8000)); await route.continue(); }) });
  await playing(host, guest);
  await moves([host, guest], host, 's', 0, 1);
});

test('?jack on a game not offered for two devices opens nothing', async (t) => {
  const r = await room(t);
  const page = await r.open('/bouncer/index.html?jack=1', { name: 'bouncer' });
  await gameReady(page);
  assert.equal(await page.locator('#net-card').count(), 0);
});

// ---- The whole way: two players jack in and play ----

/** Every players code a game gives the page (0 one, 1 two, 2 a title waiting for player two), outermost call only. */
const playersInit = () => {
  window.__players = [];
  let fn, depth = 0;
  Object.defineProperty(window, 'blipSetMode', { configurable: true, get() { return fn; }, set(f) {
    fn = function (m) { if (!depth) window.__players.push(m); depth++; try { return f.call(this, m); } finally { depth--; } };
  } });
};
const players = (page) => page.evaluate(() => window.__players.at(-1));

test('only a two-device game has JACK IN; it names the game, BACK puts it away, and in a match it is gone', async (t) => {
  const r = await room(t);
  const solo = await r.open('/bouncer/index.html', { name: 'solo' });
  await gameReady(solo);
  assert.equal(await solo.locator('.jack-tab').count(), 0, 'Bouncer is one player: no JACK IN');
  const page = await r.open('/rounds/index.html', { name: 'rounds', phone: true });
  await gameReady(page);
  assert.ok(await page.locator('.jack-tab').isVisible());
  await page.locator('.jack-tab').tap();
  assert.equal(await page.locator('#net-card .net-msg').textContent(), 'JACK IN: ROUNDS');
  await page.locator('#net-card .net-leave').tap();
  assert.equal(await page.locator('#net-card').count(), 0);
  await page.goto(r.origin + '/rounds/index.html?seat=1');
  await page.waitForFunction(() => document.documentElement.hasAttribute('data-net'));
  assert.ok(!await page.locator('.jack-tab').isVisible(), 'in a match: no JACK IN');
});

test('two players jack in from their game, a desktop and a phone, start a two-player game and play it, the same on both', async (t) => {
  const r = await room(t);
  const host = await r.open('/kubo/index.html', { name: 'host', init: playersInit });
  const guest = await r.open('/kubo/index.html', { name: 'guest', init: playersInit, phone: true });
  await Promise.all([gameReady(host), gameReady(guest)]);
  // The phone listens; the desktop beeps. Each from the JACK IN on its own game.
  await guest.locator('.jack-tab').tap();
  await guest.locator('#net-card .net-act[data-seat="2"]').tap();
  await guest.waitForURL(/\/kubo\/index\.html\?seat=2$/);
  await jackIn(guest);
  await host.locator('.jack-tab').click();
  await host.locator('#net-card .net-act[data-seat="1"]').click();
  await host.waitForURL(/\/kubo\/index\.html\?seat=1$/);
  await jackIn(host);
  await Promise.all([statusIs(host, 'playing', PAIRED), statusIs(guest, 'playing', PAIRED)]);
  assert.equal(await guest.evaluate(() => blipNetMatch.seed), await host.evaluate(() => blipNetMatch.seed), 'one game: the same seed');
  // Each is told what comes next.
  assert.equal(await host.locator('#net-card .net-sub').textContent(), 'PRESS START');
  assert.match(await guest.locator('#net-card .net-sub').textContent(), /PRESS A BUTTON TO JOIN/);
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

// ---- The lobby ----

test('the lobby: JACK IN, every two-device game to host, and LISTEN takes the guest to the game it hears', async (t) => {
  const r = await room(t);
  const lobby = await r.open('/lobby.html', { name: 'lobby' });
  assert.equal(await lobby.locator('h1').textContent(), 'JACK IN');
  const games = await lobby.locator('.lobby-game').evaluateAll((bs) => bs.map((b) => b.dataset.game));
  assert.deepEqual(games.sort(), ['adder', 'brawler', 'bubbler', 'kubo', 'rally', 'rounds', 'warlock']);
  assert.equal(await lobby.locator('input, select, .lobby-tables').count(), 0, 'no codes to type, no list of tables');
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'listening');
  assert.match(await lobby.locator('.lobby-note').textContent(), /LISTENING/);
  const hostLobby = await r.open('/lobby.html', { name: 'hostLobby' });
  await hostLobby.locator('.lobby-game[data-game="warlock"]').click();
  await hostLobby.waitForURL(/\/warlock\/index\.html\?seat=1$/);
  await jackIn(hostLobby);
  await lobby.waitForURL(/\/warlock\/index\.html\?table=[A-Z]{4}&seat=2$/, { timeout: 30000 });
  await lobby.waitForFunction(() => document.documentElement.hasAttribute('data-net-sound'));
  const act = lobby.locator('#net-card .net-act');
  if (await act.isVisible()) await act.click();
  await Promise.all([statusIs(hostLobby, 'playing', PAIRED), statusIs(lobby, 'playing', PAIRED)]);
});

test('the lobby without a microphone says so and listens on a second tap', async (t) => {
  const r = await room(t);
  const lobby = await r.open('/lobby.html', { init: () => { window.__allowMic = false; } });
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'nomic');
  assert.match(await lobby.locator('.lobby-note').textContent(), /NO MICROPHONE/);
  assert.ok(await lobby.locator('.lobby-listen').isVisible());
  await lobby.evaluate(() => { window.__allowMic = true; });
  await lobby.locator('.lobby-listen').click();
  await lobby.waitForFunction(() => document.querySelector('.lobby').getAttribute('data-beep') === 'listening');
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

for (const game of ['adder', 'brawler', 'bubbler', 'warlock', 'rounds', 'kubo']) {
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
