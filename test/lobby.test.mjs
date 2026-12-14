// Comprehensive DOM and interaction tests for web/blip_net.js and web/lobby.html:
// playWithFriend, Lobby code mode (pageMatch), Blip-Beep fallback, lobby.html health checks,
// wrong-game redirects, handoffs, clipboard/share, coins, and every failure state.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { webcrypto } from 'node:crypto';
import { blipNetSource } from './lib/blip-net.mjs';

const blipNetLibSrc = await blipNetSource();
const blipNetPageSrc = readFileSync(new URL('../web/blip_net.js', import.meta.url), 'utf8');
const lobbyHtml = readFileSync(new URL('../web/lobby.html', import.meta.url), 'utf8');

const GAMES = {
  rally: { slug: 'rally', name: 'RALLY', net: true, accent: '#ff3d9a' },
  warlock: { slug: 'warlock', name: 'WARLOCK', net: true, accent: '#2de1ff' },
  kubo: { slug: 'kubo', name: 'KUBO', net: true, accent: '#fac43c' },
  adder: { slug: 'adder', name: 'ADDER', net: true, accent: '#6be35d' },
  brawler: { slug: 'brawler', name: 'BRAWLER', net: true, accent: '#ff6644' },
  bubbler: { slug: 'bubbler', name: 'BUBBLER', net: true, accent: '#55bbff' },
  rounds: { slug: 'rounds', name: 'ROUNDS', net: true, accent: '#ffaa33' },
  bouncer: { slug: 'bouncer', name: 'BOUNCER', net: false, accent: '#cccccc' },
};

// ---- Minimal DOM engine sufficient for web/blip_net.js and web/lobby.html ----

function createDom({ html = '', docClasses = [], url = 'https://example.com/rally/index.html' } = {}) {
  const doc = { activeElement: null, readyState: 'complete', visibilityState: 'visible', _listeners: {} };

  function makeClassList(el) {
    const set = new Set();
    return {
      _set: set,
      add(...cs) { for (const c of cs) if (c) set.add(c); },
      remove(...cs) { for (const c of cs) set.delete(c); },
      toggle(c, force) { const on = force === undefined ? !set.has(c) : !!force; if (on) set.add(c); else set.delete(c); return on; },
      contains(c) { return set.has(c); },
      toString() { return [...set].join(' '); },
      setFrom(str) { set.clear(); for (const c of String(str || '').trim().split(/\s+/)) if (c) set.add(c); },
    };
  }

  function createElement(tag) {
    const el = {
      tagName: String(tag).toUpperCase(),
      children: [],
      parentNode: null,
      attrs: new Map(),
      style: { _vars: {}, setProperty(k, v) { this._vars[k] = v; } },
      value: '',
      selectionStart: 0,
      setSelectionRange() {},
      disabled: false,
      _hidden: false,
      _text: '',
      _listeners: {},
      classList: null,
      dataset: null,
      get isConnected() {
        let p = this;
        while (p) { if (p === doc.documentElement) return true; p = p.parentNode; }
        return false;
      },
      get id() { return this.attrs.get('id') || ''; },
      set id(v) { this.attrs.set('id', String(v)); },
      get href() { return this.attrs.get('href') || ''; },
      set href(v) { this.attrs.set('href', String(v)); },
      get className() { return this.classList.toString(); },
      set className(v) { this.classList.setFrom(v); },
      get hidden() { return this._hidden; },
      set hidden(v) { this._hidden = !!v; if (v) this.attrs.set('hidden', ''); else this.attrs.delete('hidden'); },
      get textContent() {
        if (!this.children.length) return this._text;
        return this.children.map((c) => c.textContent).join('');
      },
      set textContent(v) {
        this.children = [];
        this._text = String(v ?? '');
      },
      set innerHTML(markup) {
        this.children = [];
        this._text = '';
        parseHtmlInto(this, markup);
      },
      setAttribute(k, v) {
        if (k === 'class') this.className = v;
        else if (k === 'hidden') this._hidden = true;
        this.attrs.set(k, String(v));
      },
      getAttribute(k) {
        if (k === 'class') return this.className;
        return this.attrs.has(k) ? this.attrs.get(k) : null;
      },
      removeAttribute(k) {
        if (k === 'hidden') this._hidden = false;
        this.attrs.delete(k);
      },
      hasAttribute(k) { return this.attrs.has(k); },
      toggleAttribute(k, force) {
        const on = force === undefined ? !this.attrs.has(k) : !!force;
        if (on) this.attrs.set(k, ''); else this.attrs.delete(k);
        return on;
      },
      appendChild(child) {
        if (child.parentNode) child.parentNode.removeChild(child);
        child.parentNode = this;
        this.children.push(child);
        return child;
      },
      prepend(child) {
        if (child.parentNode) child.parentNode.removeChild(child);
        child.parentNode = this;
        this.children.unshift(child);
      },
      removeChild(child) {
        const i = this.children.indexOf(child);
        if (i >= 0) { this.children.splice(i, 1); child.parentNode = null; }
      },
      remove() { if (this.parentNode) this.parentNode.removeChild(this); },
      addEventListener(type, fn) { (this._listeners[type] = this._listeners[type] || []).push(fn); },
      dispatchEvent(ev) {
        ev.target = ev.target || this;
        let cur = this;
        while (cur) {
          ev.currentTarget = cur;
          for (const fn of (cur._listeners[ev.type] || []).slice()) fn.call(cur, ev);
          if (ev._stopped) break;
          cur = cur.parentNode;
        }
        return !ev.defaultPrevented;
      },
      click() {
        const ev = makeEvent('click');
        this.dispatchEvent(ev);
        if (this.tagName === 'BUTTON' && this.getAttribute('type') === 'submit') {
          let f = this.parentNode;
          while (f && f.tagName !== 'FORM') f = f.parentNode;
          if (f) f.dispatchEvent(makeEvent('submit'));
        }
      },
      focus() { doc.activeElement = this; },
      querySelector(sel) { return findAll(this, sel)[0] || null; },
      querySelectorAll(sel) { return findAll(this, sel); },
      getContext() { return null; },
    };
    el.classList = makeClassList(el);
    el.dataset = new Proxy({}, {
      get(_, prop) { return el.attrs.get('data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase())); },
      set(_, prop, val) { el.attrs.set('data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase()), String(val)); return true; },
    });
    return el;
  }

  function makeEvent(type, extra = {}) {
    return {
      type, defaultPrevented: false, _stopped: false, ...extra,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { this._stopped = true; },
    };
  }

  function decodeEntities(s) {
    return s.replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'");
  }

  function parseHtmlInto(rootEl, markup) {
    const VOID = new Set(['INPUT', 'IMG', 'BR', 'HR', 'META', 'LINK']);
    const stack = [rootEl];
    const re = /<!--[\s\S]*?-->|<\/([a-zA-Z0-9-]+)\s*>|<([a-zA-Z0-9-]+)([^>]*)>|([^<]+)/g;
    let m;
    while ((m = re.exec(markup))) {
      const parent = stack[stack.length - 1];
      if (m[1]) {
        const closeTag = m[1].toUpperCase();
        for (let i = stack.length - 1; i >= 1; i--) {
          if (stack[i].tagName === closeTag) { stack.length = i; break; }
        }
      } else if (m[2]) {
        const el = createElement(m[2]);
        const attrStr = m[3] || '';
        const are = /([a-zA-Z0-9_-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
        let am;
        while ((am = are.exec(attrStr))) {
          if (am[1] === '/') continue;
          const k = am[1], v = am[2] ?? am[3] ?? am[4] ?? '';
          el.setAttribute(k, decodeEntities(v));
        }
        parent.appendChild(el);
        if (!VOID.has(el.tagName) && !/\/\s*$/.test(attrStr)) stack.push(el);
      } else if (m[4]) {
        const txt = decodeEntities(m[4]);
        if (txt.trim()) {
          if (!parent.children.length) parent._text += txt;
          else { const sp = createElement('span'); sp._text = txt; parent.appendChild(sp); }
        }
      }
    }
  }

  function matchesSimple(el, part) {
    const m = part.match(/^[a-zA-Z0-9-]+|#[^.#[\]]+|\.[^.#[\]]+|\[[^\]]+\]/g);
    if (!m) return false;
    for (const tok of m) {
      if (tok[0] === '#') { if (el.id !== tok.slice(1)) return false; }
      else if (tok[0] === '.') { if (!el.classList.contains(tok.slice(1))) return false; }
      else if (tok[0] === '[') {
        const bm = tok.slice(1, -1).match(/^([^=]+)(?:="([^"]*)"|='([^']*)'|=([^\]]+))?$/);
        if (!bm) return false;
        const k = bm[1], v = bm[2] ?? bm[3] ?? bm[4];
        if (v === undefined) { if (!el.hasAttribute(k)) return false; }
        else if (el.getAttribute(k) !== v) return false;
      } else {
        if (el.tagName !== tok.toUpperCase()) return false;
      }
    }
    return true;
  }

  function matchesSelector(el, selector) {
    for (const group of selector.split(',')) {
      const parts = group.trim().split(/\s+/);
      if (!matchesSimple(el, parts[parts.length - 1])) continue;
      let cur = el.parentNode, idx = parts.length - 2;
      while (idx >= 0 && cur) {
        if (matchesSimple(cur, parts[idx])) idx--;
        cur = cur.parentNode;
      }
      if (idx < 0) return true;
    }
    return false;
  }

  function findAll(rootEl, sel) {
    const out = [];
    (function walk(node) {
      for (const c of node.children) {
        if (matchesSelector(c, sel)) out.push(c);
        walk(c);
      }
    }(rootEl));
    return out;
  }

  const documentElement = createElement('html');
  for (const c of docClasses) documentElement.classList.add(c);
  const body = createElement('body');
  documentElement.appendChild(body);
  if (html) parseHtmlInto(body, html);

  doc.documentElement = documentElement;
  doc.body = body;
  doc.createElement = createElement;
  doc.getElementById = (id) => findAll(documentElement, '#' + id)[0] || null;
  doc.querySelector = (s) => findAll(documentElement, s)[0] || null;
  doc.querySelectorAll = (s) => findAll(documentElement, s);
  doc.addEventListener = (t, fn) => { (doc._listeners[t] = doc._listeners[t] || []).push(fn); };

  const u = new URL(url);
  const navLog = [];
  const location = {
    get pathname() { return u.pathname; },
    get search() { return u.search; },
    get href() { return u.href; },
    set href(next) { navLog.push({ kind: 'href', to: String(next) }); },
    replace(next) { navLog.push({ kind: 'replace', to: String(next) }); },
    reload() { navLog.push({ kind: 'reload' }); },
  };
  const historyLog = [];
  const history = {
    replaceState(_, __, next) {
      historyLog.push(String(next));
      const updated = new URL(String(next), u.origin + u.pathname);
      u.pathname = updated.pathname;
      u.search = updated.search;
    },
  };
  return { doc, location, history, navLog, historyLog, makeEvent };
}

function bootPage({
  url = 'https://example.com/rally/index.html',
  docClasses = ['game-page'],
  html = '',
  checkLobbyResult = { ok: true, relay: true, stun: true, turn: false, reason: null },
  hasRelay = true,
  hasRTC = true,
  hasShare = false,
  storageInit = {},
  times = { hint: 60, leave: 80, probe: 30, gather: 20, gatherRelay: 20, beat: 50, heard: 20000 },
} = {}) {
  const { doc, location, history, navLog, historyLog, makeEvent } = createDom({ html, docClasses, url });
  const store = new Map(Object.entries(storageInit));
  const sessionStorage = {
    getItem: (k) => store.has(k) ? store.get(k) : null,
    setItem: (k, v) => store.set(k, String(v)),
    removeItem: (k) => store.delete(k),
  };
  const copied = [], shared = [], howlerVolumes = [];
  const navigator = {
    clipboard: { writeText: async (txt) => { copied.push(txt); } },
    ...(hasShare ? { share: async (data) => { shared.push(data); } } : {}),
  };
  const Howler = { volume(v) { howlerVolumes.push(v); } };
  const windowListeners = {};

  const createdSignals = { beep: [], relay: [] };
  const createdMatches = [];
  let checkCalls = 0;

  const ctx = {
    document: doc, location, history, sessionStorage, navigator, Howler,
    BLIP_GAMES: GAMES,
    blipGameFromPath: (p) => {
      const m = /\/([a-z]+)\/index\.html/.exec(p);
      return m && GAMES[m[1]] ? GAMES[m[1]] : null;
    },
    blipNetBuild: 'test-build-1',
    blipNetTimes: times,
    TextEncoder, TextDecoder, crypto: webcrypto, setTimeout, clearTimeout, setInterval, clearInterval,
    URLSearchParams, Uint8Array, ArrayBuffer, Promise, Math, JSON, Set, Date, Object, Array, Number, String, Error,
    requestAnimationFrame: () => 0,
    MutationObserver: class { observe() {} },
    addEventListener(t, fn) { (windowListeners[t] = windowListeners[t] || []).push(fn); },
    ...(hasRTC ? { RTCPeerConnection: function () {} } : {}),
  };
  ctx.window = ctx;
  ctx.globalThis = ctx;

  // Load real blip-net first, then instrument its signal/match factories for deterministic page-level tests.
  vm.runInNewContext(blipNetLibSrc, ctx);
  const realNet = ctx.BlipNet;

  ctx.BlipNet = Object.assign({}, realNet, {
    checkLobby: hasRelay ? (opts) => {
      checkCalls++;
      const res = typeof checkLobbyResult === 'function' ? checkLobbyResult(opts, checkCalls) : checkLobbyResult;
      return Promise.resolve(res);
    } : undefined,
    RelaySignal: hasRelay ? (opts) => {
      let state = 'idle', onState = () => {}, pending = null, beginCount = 0, closed = false, quieted = false;
      const sig = {
        opts,
        get state() { return state; },
        since: Date.now(),
        get pending() { return !!pending; },
        get beginCount() { return beginCount; },
        get closed() { return closed; },
        get quieted() { return quieted; },
        iceServers: Promise.resolve([]),
        set onState(f) { onState = f; },
        start() {},
        hand(o) { pending = o; },
        begin() { beginCount++; },
        send() {},
        quiet() { quieted = true; },
        wake() {},
        close() { closed = true; },
        _setState(s) { state = s; onState(s); },
        _emitOther(o) { opts.onOther?.(o); },
      };
      createdSignals.relay.push(sig);
      return sig;
    } : undefined,
    BeepSignal: (seat, game, code, onCode, onOther) => {
      let state = 'idle', onState = () => {}, pending = null, quieted = false, closed = false;
      const sig = {
        seat, game, code,
        get state() { return state; },
        since: Date.now(),
        get pending() { return !!pending; },
        get quieted() { return quieted; },
        get closed() { return closed; },
        set onState(f) { onState = f; },
        start() {},
        hand(b) { pending = b; },
        begin() { state = seat === 1 ? 'beeping' : 'listening'; onState(state); },
        auto() {},
        send() {},
        quiet() { quieted = true; },
        wake() {},
        close() { closed = true; },
        _setState(s) { state = s; onState(s); },
      };
      createdSignals.beep.push(sig);
      return sig;
    },
    Match: (opts) => {
      let status = 'looking', why = null, closed = false;
      const m = {
        opts,
        seat: opts.seat,
        code: opts.code,
        get status() { return status; },
        get why() { return why; },
        get closed() { return closed; },
        linkMs: async () => 24,
        close() { closed = true; },
        _setStatus(s, w) { status = s; if (w !== undefined) why = w; opts.onStatus?.(s, w); },
      };
      createdMatches.push(m);
      return m;
    },
  });

  vm.runInNewContext(blipNetPageSrc, ctx);
  return {
    ctx, doc, navLog, historyLog, store, copied, shared, howlerVolumes,
    createdSignals, createdMatches, makeEvent,
    getCheckCalls: () => checkCalls,
    firePageHide: () => (windowListeners.pagehide || []).forEach((fn) => fn()),
  };
}

const tick = (ms = 15) => new Promise((r) => setTimeout(r, ms));

// ---- 1. playWithFriend(slug) ----

test('playWithFriend: defaults to Lobby (Start a game focused), validates & cleans 4-letter codes, preserves ?app, and protects keyboard', async () => {
  const b = bootPage({ url: 'https://example.com/rally/index.html?app' });
  // Non-net game opens nothing.
  b.ctx.BlipNet.playWithFriend('bouncer');
  assert.equal(b.doc.getElementById('net-card'), null);

  // Net game opens dialog with Start a game focused by default, and Blip-Beep hidden until fallback is needed.
  b.ctx.BlipNet.playWithFriend('rally');
  const card = b.doc.getElementById('net-card');
  assert.ok(card && card.classList.contains('friend-choice'));
  assert.equal(b.doc.activeElement.className, 'net-code-host');
  assert.equal(card.querySelector('.net-beep-fallback').hidden, true, 'Blip-Beep not offered upfront when WebRTC works');

  // Typing dirty/lowercase characters cleans to uppercase 4 letters and stops propagation (except Escape).
  const input = card.querySelector('.net-code-input');
  input.value = 'a c!d e z';
  input.dispatchEvent(b.makeEvent('input'));
  assert.equal(input.value, 'ACDE');
  const keyEv = b.makeEvent('keydown', { key: 'a' });
  input.dispatchEvent(keyEv);
  assert.equal(keyEv._stopped, true, 'typing in code input never triggers game keys');

  // Short code & invalid-alphabet code show friendly errors without navigating.
  const form = card.querySelector('.net-code-form');
  const err = card.querySelector('.net-code-err');
  input.value = 'AC';
  form.dispatchEvent(b.makeEvent('submit'));
  assert.match(err.textContent, /4 letters/);
  assert.equal(b.navLog.length, 0);

  input.value = 'ABCD';
  form.dispatchEvent(b.makeEvent('submit'));
  assert.match(err.textContent, /double-check/i);
  assert.equal(b.navLog.length, 0);

  // Valid code waits for WebRTC check then navigates to guest lobby URL, preserving ?app!
  input.value = 'FHJK';
  form.dispatchEvent(b.makeEvent('submit'));
  await tick();
  assert.equal(b.navLog.length, 1);
  assert.match(b.navLog[0].to, /\/rally\/index\.html\?app&seat=2&mode=code&table=FHJK$/);

  // Clicking Start a game navigates to host lobby URL with a fresh valid 4-letter code.
  card.querySelector('.net-code-host').click();
  await tick();
  assert.match(b.navLog[1].to, /\/rally\/index\.html\?app&seat=1&mode=code&table=[ACDEFHJKLMNPRTWXY]{4}$/);

  // Escape dismisses the dialog cleanly.
  card.dispatchEvent(b.makeEvent('keydown', { key: 'Escape' }));
  assert.equal(b.doc.getElementById('net-card'), null);
});

test('playWithFriend: when checkLobby fails, shows unmistakable alert, dims lobby row, and reveals Blip-Beep fallback', async () => {
  for (const reason of ['offline', 'norelay', 'noice', 'unsupported']) {
    const b = bootPage({ checkLobbyResult: { ok: false, relay: false, stun: false, turn: false, reason } });
    b.ctx.BlipNet.playWithFriend('rally');
    await tick();
    const card = b.doc.getElementById('net-card');
    const health = card.querySelector('.net-health');
    assert.equal(health.hidden, false, reason);
    assert.match(health.textContent, /⚠️/, reason);
    assert.ok(card.classList.contains('lobby-down'), reason);
    assert.equal(card.querySelector('.net-beep-fallback').hidden, false, `${reason}: Blip-Beep fallback revealed`);
    assert.equal(b.doc.activeElement.dataset.seat, '1', `${reason}: focus shifts to Send the beep`);
  }

  // Fallback when running against older blip-net without RelaySignal.
  const old = bootPage({ hasRelay: false });
  old.ctx.BlipNet.playWithFriend('rally');
  assert.equal(old.doc.querySelector('.net-code-host'), null);
  assert.equal(old.doc.activeElement.dataset.seat, '1');
});

// ---- 2. pageMatch() in Lobby mode (?mode=code) ----

test('pageMatch (host lobby): auto-generates code, renders 4 arcade tiles, copy/share work, never hushes audio, and celebrates linked', async () => {
  const b = bootPage({ url: 'https://example.com/rally/index.html?seat=1&mode=code', hasShare: true });
  await tick();
  assert.equal(b.createdSignals.relay.length, 1);
  assert.equal(b.createdSignals.beep.length, 0);
  assert.equal(b.doc.documentElement.getAttribute('data-net-mode'), 'code');

  // Generated a valid 4-letter code and updated browser URL via replaceState.
  assert.equal(b.historyLog.length, 1);
  const code = b.createdMatches[0].code;
  assert.match(code, /^[ACDEFHJKLMNPRTWXY]{4}$/);
  assert.match(b.historyLog[0], new RegExp(`table=${code}$`));

  // 4 distinct .net-tile spans whose combined textContent is exact code.
  const card = b.doc.getElementById('net-card');
  const tiles = card.querySelectorAll('.net-tile');
  assert.equal(tiles.length, 4);
  assert.equal(card.querySelector('.net-token').textContent, code);

  const expectedUrl = `https://example.com/rally/index.html?seat=2&mode=code&table=${code}`;

  // Copy button copies full guest join URL and changes to 🙌 Copied!
  const copyBtn = card.querySelector('.net-copy');
  copyBtn.click();
  await tick();
  assert.deepEqual(b.copied, [expectedUrl]);
  assert.equal(copyBtn.textContent, '🙌 Copied!');

  // SMS button visible on host with full guest join link in body.
  const smsBtn = card.querySelector('.net-sms');
  assert.equal(smsBtn.hidden, false);
  assert.ok(smsBtn.href.startsWith('sms:?&body='));
  const smsBody = decodeURIComponent(smsBtn.href.slice('sms:?&body='.length));
  assert.ok(smsBody.includes(expectedUrl), `expected full URL in SMS body, got: ${smsBody}`);
  assert.ok(smsBody.includes(code), `expected code in SMS body, got: ${smsBody}`);

  // Share button visible on host when navigator.share exists and passes full guest join URL.
  const shareBtn = card.querySelector('.net-share');
  assert.equal(shareBtn.hidden, false);
  shareBtn.click();
  await tick();
  assert.equal(b.shared.length, 1);
  assert.match(b.shared[0].text, new RegExp(code));
  assert.equal(b.shared[0].url, expectedUrl);

  // Relay waiting -> friendly open message, never hushes Howler!
  b.createdSignals.relay[0]._setState('waiting');
  assert.match(card.querySelector('.net-msg').textContent, /Share this code!/);
  assert.equal(b.howlerVolumes.length, 0, 'lobby mode never hushes game audio');

  // Playing -> Linked! + ms in header, hides action/alt buttons.
  b.createdMatches[0]._setStatus('playing');
  await tick();
  assert.match(card.querySelector('.net-msg').textContent, /Linked! Game on/);
  assert.equal(card.querySelector('.net-head').textContent, 'LOBBY \u00b7 24 MS');
  assert.equal(card.querySelector('.net-act').hidden, true);
  assert.equal(card.querySelector('.net-alt').hidden, true);
});

test('pageMatch (invite links): strips host-only query params from shared full link and hides SMS/Share for guests', async () => {
  const host = bootPage({ url: 'https://example.com/bubbler/index.html?app&from=home&seat=1&mode=code&table=ACDE', hasShare: true });
  await tick();
  const hCard = host.doc.getElementById('net-card');
  const full = 'https://example.com/bubbler/index.html?seat=2&mode=code&table=ACDE';
  hCard.querySelector('.net-copy').click();
  await tick();
  assert.deepEqual(host.copied, [full]);
  assert.equal(hCard.querySelector('.net-sms').hidden, false);
  assert.equal(
    decodeURIComponent(hCard.querySelector('.net-sms').href.slice('sms:?&body='.length)),
    `Join my BUBBLER game on BLIP! Code: ACDE\n${full}`
  );
  hCard.querySelector('.net-share').click();
  await tick();
  assert.equal(host.shared[0].url, full);

  const guest = bootPage({ url: full, hasShare: true });
  await tick();
  const gCard = guest.doc.getElementById('net-card');
  assert.equal(gCard.querySelector('.net-sms').hidden, true);
  assert.equal(gCard.querySelector('.net-share').hidden, true);
});

test('pageMatch (lobby failures): every failure shows .trouble, Switch to Blip-Beep, Try again, and never auto-leaves on blocked/unheard', async () => {
  // 1. Relay offline -> .trouble, Switch to Blip-Beep, Try again calls signal.begin().
  const b1 = bootPage({ url: 'https://example.com/rally/index.html?seat=1&mode=code&table=ACDE' });
  await tick();
  const c1 = b1.doc.getElementById('net-card');
  b1.createdSignals.relay[0]._setState('offline');
  assert.ok(c1.classList.contains('trouble'));
  assert.match(c1.querySelector('.net-head').textContent, /⚠️ LOBBY/);
  assert.equal(c1.querySelector('.net-alt').hidden, false);
  assert.equal(c1.querySelector('.net-alt').href, '/rally/index.html?seat=1');
  assert.equal(c1.querySelector('.net-act').hidden, false);
  c1.querySelector('.net-act').click();
  assert.equal(b1.createdSignals.relay[0].beginCount, 1);

  // 2. WebRTC blocked -> .trouble, stays up past T.leave (no auto-dismiss!), Try again reloads, Switch to Blip-Beep + Share Wi-Fi visible.
  const b2 = bootPage({ url: 'https://example.com/rally/index.html?seat=2&mode=code&table=ACDE', times: { leave: 40, hint: 40, heard: 20000 } });
  await tick();
  const c2 = b2.doc.getElementById('net-card');
  b2.createdMatches[0]._setStatus('blocked', 'relay');
  assert.ok(c2.classList.contains('trouble'));
  assert.equal(c2.querySelector('.net-alt').hidden, false);
  assert.equal(c2.querySelector('.net-alt').href, '/rally/index.html?seat=2');
  assert.equal(c2.querySelector('.net-wifi').hidden, false);
  assert.equal(c2.querySelector('.net-act').hidden, false);
  await tick(70);
  assert.equal(b2.navLog.length, 0, 'blocked error screen stays visible so player can switch to Blip-Beep');
  c2.querySelector('.net-act').click();
  assert.deepEqual(b2.navLog[0], { kind: 'reload' });

  // 3. Guest waiting past T.hint (guest-quiet) -> names code, shows Try another code + Switch to Blip-Beep!
  const b3 = bootPage({ url: 'https://example.com/rally/index.html?seat=2&mode=code&table=ACDE', times: { hint: 30, leave: 100, heard: 20000 } });
  await tick();
  const c3 = b3.doc.getElementById('net-card');
  b3.createdSignals.relay[0]._setState('waiting');
  await tick(90);
  assert.match(c3.querySelector('.net-msg').textContent, /No game found for ACDE yet/);
  assert.equal(c3.querySelector('.net-alt').hidden, false);
  assert.equal(c3.querySelector('.net-code-other').hidden, false);

  // 4. Unsupported browser (no RTCPeerConnection) -> .trouble, plain browser advice, does NOT falsely offer Blip-Beep!
  const b4 = bootPage({ url: 'https://example.com/rally/index.html?seat=1&mode=code&table=ACDE', hasRTC: false });
  const c4 = b4.doc.getElementById('net-card');
  assert.ok(c4.classList.contains('trouble'));
  assert.equal(b4.doc.documentElement.getAttribute('data-net-status'), 'unsupported');
  assert.match(c4.querySelector('.net-sub').textContent, /Chrome, Safari, or Firefox/);
  assert.equal(c4.querySelector('.net-alt').hidden, true, 'no false Blip-Beep button when RTCPeerConnection is missing');

  // 5. Friend left DOES schedule auto-leave as before.
  const b5 = bootPage({ url: 'https://example.com/rally/index.html?seat=1&mode=code&table=ACDE', times: { leave: 35, hint: 200, heard: 20000 } });
  await tick();
  b5.createdMatches[0]._setStatus('left');
  await tick(60);
  assert.equal(b5.navLog.length, 1);
  assert.equal(b5.navLog[0].to, '/rally/index.html');
});

test('pageMatch (lobby guest): wrong-game offer redirects with handoff, target page consumes handoff, and guest plays free', async () => {
  // Guest opens Rally with code ACDE, but host opened Warlock on ACDE -> redirects with handoff!
  const b1 = bootPage({ url: 'https://example.com/rally/index.html?seat=2&mode=code&table=ACDE' });
  await tick();
  b1.createdSignals.relay[0]._emitOther({ game: 'warlock', code: 'ACDE', sdp: 'v=0', re: 42, from: '-BN0140-host' });
  assert.equal(b1.createdMatches[0].closed, true);
  assert.equal(b1.navLog[0].kind, 'replace');
  assert.equal(b1.navLog[0].to, '../warlock/index.html?table=ACDE&seat=2&mode=code');
  const saved = b1.store.get('blip-code-heard');
  assert.ok(saved, 'handoff saved in sessionStorage');

  // Target page (Warlock) consumes the handoff and shows "Your friend picked WARLOCK!".
  const b2 = bootPage({
    url: 'https://example.com/warlock/index.html?table=ACDE&seat=2&mode=code',
    storageInit: { 'blip-code-heard': saved },
  });
  await tick();
  assert.equal(b2.store.has('blip-code-heard'), false, 'handoff consumed once');
  assert.equal(b2.createdSignals.relay[0].pending, true, 'handed off to RelaySignal');
  assert.match(b2.doc.getElementById('net-card').querySelector('.net-msg').textContent, /Your friend picked WARLOCK!/);
  // Guest plays free (blipSpendCoin returns 1 without spending).
  assert.equal(b2.ctx.blipSpendCoin(), 1);
});

test('pageMatch (Blip-Beep mode): offers Start a game with a code as an alternative when LAN Wi-Fi is blocked', () => {
  const b = bootPage({ url: 'https://example.com/rally/index.html?seat=1' });
  assert.equal(b.createdSignals.beep.length, 1);
  assert.equal(b.createdSignals.relay.length, 0);
  const card = b.doc.getElementById('net-card');
  b.createdMatches[0]._setStatus('blocked', 'apart');
  assert.equal(card.querySelector('.net-wifi').hidden, false);
  assert.equal(card.querySelector('.net-alt').hidden, false);
  assert.match(card.querySelector('.net-alt').textContent, /Start a game with a code/);
  assert.match(card.querySelector('.net-alt').href, /mode=code&table=[ACDEFHJKLMNPRTWXY]{4}$/);
});

// ---- 3. lobby.html ----

function extractLobbyBody() {
  return lobbyHtml.match(/<body[^>]*>([\s\S]*)<\/body>/)[1];
}

test('lobby.html: defaults to Game lobby (no game list — hosting starts from a game), runs health check, and joins by 4-letter code', async () => {
  const b = bootPage({
    url: 'https://example.com/lobby.html?game=kubo',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
    checkLobbyResult: { ok: true, relay: true, stun: true, turn: false, reason: null },
  });
  await tick();
  const main = b.doc.querySelector('.lobby');
  assert.equal(main.getAttribute('data-mode'), 'code');
  assert.equal(main.getAttribute('data-lobby-health'), 'ok');
  assert.equal(b.doc.querySelector('.lobby-alert').hidden, true);
  assert.match(b.doc.querySelector('.lobby-health').textContent, /Ready!/);

  // Game lobby mode has no game list and does NOT offer Blip-Beep upfront while healthy.
  assert.equal(b.doc.querySelectorAll('.lobby-panel[data-panel="code"] .lobby-game').length, 0);
  assert.equal(b.doc.querySelector('.lobby-panel[data-panel="beep"]').hidden, true);
  assert.equal(b.doc.querySelector('.lobby-modes'), null, 'no upfront Blip-Beep switcher');
  assert.equal(b.doc.querySelector('.lobby-arcade-link').href, 'index.html');

  // Blip-Beep tab keeps all 7 net games with ?game picked first.
  const beepBtns = b.doc.querySelectorAll('.lobby-beep-host .lobby-game');
  assert.equal(beepBtns.length, 7);
  assert.equal(beepBtns[0].dataset.game, 'kubo');
  assert.ok(beepBtns[0].classList.contains('picked'));

  // Entering an invalid code shows error and opens no relay.
  const input = b.doc.querySelector('.lobby-code-input');
  const form = b.doc.querySelector('.lobby-code-form');
  input.value = 'AB';
  form.dispatchEvent(b.makeEvent('submit'));
  assert.match(b.doc.querySelector('.lobby-code-note').textContent, /4 letters/);
  assert.equal(b.createdSignals.relay.length, 0);

  // Entering valid 4-letter code checks connectivity then starts game-agnostic RelaySignal and hands off when host offer arrives.
  input.value = 'acde';
  input.dispatchEvent(b.makeEvent('input'));
  assert.equal(input.value, 'ACDE');
  form.dispatchEvent(b.makeEvent('submit'));
  await tick();
  assert.equal(b.createdSignals.relay.length, 1);
  assert.equal(b.createdSignals.relay[0].opts.app, null);
  assert.equal(b.createdSignals.relay[0].opts.code, 'ACDE');

  b.createdSignals.relay[0]._emitOther({ game: 'adder', code: 'ACDE', sdp: 'v=0', re: 9, from: '-BN0140-h' });
  assert.equal(b.navLog[0].to, 'adder/index.html?table=ACDE&seat=2&mode=code');
  assert.ok(b.store.has('blip-code-heard'));
});

test('lobby.html: when WebRTC/lobby check fails, shows unmistakable alert, switches to Blip-Beep, and recovers on Try again', async () => {
  let healthy = false;
  const b = bootPage({
    url: 'https://example.com/lobby.html',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
    checkLobbyResult: () => healthy
      ? { ok: true, relay: true, stun: true, turn: false, reason: null }
      : { ok: false, relay: false, stun: false, turn: false, reason: 'norelay' },
  });
  await tick();
  const main = b.doc.querySelector('.lobby');
  const alertBox = b.doc.querySelector('.lobby-alert');
  assert.equal(main.getAttribute('data-lobby-health'), 'down');
  assert.equal(alertBox.hidden, false);
  assert.match(b.doc.querySelector('.lobby-alert-msg').textContent, /⚠️/);

  // Clicking Switch to Blip-Beep moves cleanly into Blip-Beep fallback mode.
  b.doc.querySelector('.lobby-use-beep').click();
  assert.equal(main.getAttribute('data-mode'), 'beep');
  assert.equal(alertBox.hidden, true);
  assert.equal(b.doc.querySelector('.lobby-panel[data-panel="beep"]').hidden, false);
  assert.equal(b.doc.querySelector('.lobby-panel[data-panel="code"]').hidden, true);

  // Clicking Back to Game lobby returns to Game lobby (alert still visible until Try again succeeds).
  b.doc.querySelector('.lobby-use-code').click();
  assert.equal(main.getAttribute('data-mode'), 'code');
  assert.equal(alertBox.hidden, false);

  // Network recovers -> clicking Try again clears alert and marks lobby ready!
  healthy = true;
  b.doc.querySelector('.lobby-recheck').click();
  await tick();
  assert.equal(main.getAttribute('data-lobby-health'), 'ok');
  assert.equal(alertBox.hidden, true);
  assert.match(b.doc.querySelector('.lobby-health').textContent, /Ready!/);
});

test('lobby.html?mode=beep opens directly in Blip-Beep mode without running lobby health check and cleans up on Back to Game lobby', async () => {
  const b = bootPage({
    url: 'https://example.com/lobby.html?mode=beep',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
  });
  await tick();
  assert.equal(b.doc.querySelector('.lobby').getAttribute('data-mode'), 'beep');
  assert.equal(b.getCheckCalls(), 0, 'opening ?mode=beep skips network probe');

  // Listening in Blip-Beep, then clicking Back to Game lobby quiets BeepSignal and runs health check once.
  b.doc.querySelector('.lobby-listen').click();
  assert.equal(b.doc.querySelector('.lobby').getAttribute('data-beep'), 'listening');
  b.doc.querySelector('.lobby-use-code').click();
  await tick();
  assert.equal(b.createdSignals.beep[0].quieted, true);
  assert.equal(b.getCheckCalls(), 1, 'switching to Game lobby runs health check');
  assert.equal(b.doc.querySelector('.lobby').getAttribute('data-lobby-health'), 'ok');
});

// ---- 4. Airtight Kid-Friendly Failure & Combination Matrix ----

function assertKidFriendly(msg, sub, label) {
  assert.ok(msg && msg.trim().length > 0, `${label}: missing headline`);
  assert.ok(msg.length <= 48, `${label}: headline too long (${msg})`);
  assert.ok(sub.length <= 78, `${label}: subtitle too long (${sub})`);
  const both = `${msg} ${sub}`;
  assert.doesNotMatch(both, /webrtc|relay|server|broker|stun|turn|sdp|nat|socket|timeout|timed out|protocol|exception|error|undefined|null|adult|grown|parent|teacher/i,
    `${label}: jargon or non-kid-friendly text in "${both}"`);
}

test('Failure & way-forward matrix: EVERY WebRTC/lobby failure on BOTH seats has simple kid-friendly copy and an actionable button', async () => {
  const scenarios = [
    { name: 'offline', trigger: (b) => b.createdSignals.relay[0]._setState('offline'), wantAct: /Try again/, wantBeep: true, wantWifi: false, actEffect: 'begin' },
    { name: 'idle', trigger: (b) => b.createdSignals.relay[0]._setState('idle'), wantAct: /Start again/, wantBeep: true, wantWifi: false, actEffect: 'begin' },
    { name: 'blocked-relay', trigger: (b) => b.createdMatches[0]._setStatus('blocked', 'relay'), wantAct: /Try again/, wantBeep: true, wantWifi: true, actEffect: 'reload' },
    { name: 'blocked-webrtc', trigger: (b) => b.createdMatches[0]._setStatus('blocked', 'webrtc'), wantAct: /Try again/, wantBeep: true, wantWifi: false, actEffect: 'reload' },
    { name: 'unheard', trigger: (b) => b.createdMatches[0]._setStatus('unheard'), wantAct: /Try again/, wantBeep: true, wantWifi: false, actEffect: 'reload' },
    { name: 'mismatch', trigger: (b) => b.createdMatches[0]._setStatus('mismatch'), wantAct: /Reload/, wantBeep: false, wantWifi: false, actEffect: 'reload' },
    { name: 'busy', trigger: (b) => b.createdMatches[0]._setStatus('busy'), wantAct: /New game|Enter a code/, wantBeep: false, wantWifi: false, actEffect: 'href' },
    { name: 'desync', trigger: (b) => b.createdMatches[0]._setStatus('desync'), wantAct: /Play again/, wantBeep: false, wantWifi: false, actEffect: 'href' },
    { name: 'slow', trigger: (b) => b.createdMatches[0]._setStatus('slow'), wantAct: null, wantBeep: true, wantWifi: false, actEffect: null },
    { name: 'waiting', trigger: (b) => b.createdMatches[0]._setStatus('waiting'), wantAct: null, wantBeep: false, wantWifi: false, actEffect: null },
    { name: 'redialing', trigger: (b) => b.createdMatches[0]._setStatus('redialing'), wantAct: null, wantBeep: false, wantWifi: false, actEffect: null },
  ];

  for (const seat of [1, 2]) {
    for (const sc of scenarios) {
      const label = `seat=${seat}/${sc.name}`;
      const b = bootPage({
        url: `https://example.com/rally/index.html?seat=${seat}&mode=code&table=ACDE`,
        times: { leave: 35, hint: 200, heard: 20000 },
      });
      await tick();
      const card = b.doc.getElementById('net-card');
      sc.trigger(b);
      assert.ok(card.classList.contains('visible'), `${label}: card visible`);
      const msg = card.querySelector('.net-msg').textContent;
      const sub = card.querySelector('.net-sub').textContent;
      assertKidFriendly(msg, sub, label);

      const act = card.querySelector('.net-act');
      const alt = card.querySelector('.net-alt');
      const wifi = card.querySelector('.net-wifi');

      if (sc.wantAct) {
        assert.equal(act.hidden, false, `${label}: action button visible`);
        assert.match(act.textContent, sc.wantAct, label);
      } else {
        assert.equal(act.hidden, true, `${label}: no action button needed`);
      }
      assert.equal(alt.hidden, !sc.wantBeep, `${label}: Blip-Beep alternative`);
      if (sc.wantBeep) assert.equal(alt.href, `/rally/index.html?seat=${seat}`, `${label}: Blip-Beep keeps game & seat`);
      assert.equal(wifi.hidden, !sc.wantWifi, `${label}: Share Wi-Fi help`);

      // Actionable failure screens never auto-dismiss before a kid can tap the button.
      if (sc.wantAct) {
        await tick(55);
        assert.equal(b.navLog.length, 0, `${label}: did not auto-dismiss`);
        act.click();
        if (sc.actEffect === 'begin') assert.equal(b.createdSignals.relay[0].beginCount, 1, label);
        else if (sc.actEffect === 'reload') assert.deepEqual(b.navLog[0], { kind: 'reload' }, label);
        else if (sc.actEffect === 'href') {
          assert.equal(b.navLog[0].kind, 'href', label);
          if (seat === 1) assert.match(b.navLog[0].to, /seat=1&mode=code&table=[ACDEFHJKLMNPRTWXY]{4}$/, label);
          else assert.equal(b.navLog[0].to, '../lobby.html?mode=code', label);
        }
      }
    }
  }
});

test('Broken or missing code in lobby URL opens Play with a friend cleanly instead of silently failing', () => {
  for (const badUrl of [
    'https://example.com/rally/index.html?seat=2&mode=code',
    'https://example.com/rally/index.html?seat=2&mode=code&table=AB',
    'https://example.com/rally/index.html?seat=2&mode=code&table=ABCD',
  ]) {
    const b = bootPage({ url: badUrl });
    const card = b.doc.getElementById('net-card');
    assert.ok(card && card.classList.contains('friend-choice'), `${badUrl}: opens choice dialog`);
    const err = card.querySelector('.net-code-err').textContent;
    assertKidFriendly(err, '', badUrl);
    assert.equal(b.doc.activeElement, card.querySelector('.net-code-input'), `${badUrl}: focuses code input`);
  }
});

test('All 7 two-player games work in Lobby mode (host creation, guest join, and cross-game redirect)', async () => {
  const netSlugs = Object.keys(GAMES).filter((s) => GAMES[s].net);
  assert.equal(netSlugs.length, 7);
  for (const slug of netSlugs) {
    const h = bootPage({ url: `https://example.com/${slug}/index.html?seat=1&mode=code` });
    await tick();
    const code = h.createdMatches[0].code;
    assert.match(code, /^[ACDEFHJKLMNPRTWXY]{4}$/, slug);
    assert.equal(h.doc.querySelector('#net-card .net-token').textContent, code, slug);

    const g = bootPage({ url: `https://example.com/${slug}/index.html?seat=2&mode=code&table=${code}` });
    await tick();
    assert.equal(g.createdSignals.relay[0].opts.app, slug);
    assert.equal(g.createdSignals.relay[0].opts.code, code);
  }
});

// ---- 5. Pre-flight WebRTC connectivity gating before starting or joining ----

test('Pre-flight check (playWithFriend): waits while check is pending, blocks Start/Join when servers fail, and retries freshly on recovery', async () => {
  let resolveProbe;
  const freshCalls = [];
  let mode = 'pending';
  const b = bootPage({
    url: 'https://example.com/rally/index.html',
    checkLobbyResult: (opts) => {
      freshCalls.push(!!opts?.fresh);
      if (mode === 'pending') return new Promise((r) => { resolveProbe = r; });
      if (mode === 'down') return { ok: false, relay: false, stun: false, turn: false, reason: 'norelay' };
      return { ok: true, relay: true, stun: true, turn: false, reason: null };
    },
  });
  b.ctx.BlipNet.playWithFriend('rally');
  const card = b.doc.getElementById('net-card');
  const hostBtn = card.querySelector('.net-code-host');
  const joinBtn = card.querySelector('.net-code-join');
  const input = card.querySelector('.net-code-input');
  const form = card.querySelector('.net-code-form');
  const err = card.querySelector('.net-code-err');

  // Clicking Start a game while initial check is still pending disables buttons, shows Checking…, and waits.
  hostBtn.click();
  assert.equal(hostBtn.disabled, true);
  assert.equal(joinBtn.disabled, true);
  assert.equal(err.textContent, 'Checking…');
  assert.equal(b.navLog.length, 0, 'does not navigate while connectivity check is pending');

  // Initial check fails -> blocks navigation, shows warning + Blip-Beep fallback (prominently named) and focuses Send the beep.
  resolveProbe({ ok: false, relay: false, stun: false, turn: false, reason: 'norelay' });
  await tick();
  assert.equal(b.navLog.length, 0, 'Start a game blocked when WebRTC check fails');
  assert.equal(hostBtn.disabled, false);
  assert.equal(joinBtn.disabled, false);
  assert.equal(card.querySelector('.net-health').hidden, false);
  assert.equal(card.querySelector('.net-beep-fallback').hidden, false);
  assert.match(card.querySelector('.net-beep-fallback').textContent, /Blip-Beep/);
  assert.equal(b.doc.activeElement.dataset.seat, '1', 'Start failure focuses Send the beep');

  // Attempting to Join while still down re-runs checkLobby({ fresh: true }), blocks navigation, and focuses Catch the beep.
  mode = 'down';
  input.value = 'ACDE';
  form.dispatchEvent(b.makeEvent('submit'));
  await tick();
  assert.deepEqual(freshCalls, [false, true], 're-probes with fresh: true after a failed check');
  assert.equal(b.navLog.length, 0, 'Join blocked when WebRTC check fails');
  assert.equal(b.doc.activeElement.dataset.seat, '2', 'Join failure focuses Catch the beep');

  // Servers recover -> clicking Start a game re-probes freshly, clears warning, and navigates!
  mode = 'ok';
  hostBtn.click();
  await tick();
  assert.deepEqual(freshCalls, [false, true, true]);
  assert.equal(b.navLog.length, 1);
  assert.match(b.navLog[0].to, /\/rally\/index\.html\?seat=1&mode=code&table=[ACDEFHJKLMNPRTWXY]{4}$/);

  // Unexpected checkLobby() rejection also offers Blip-Beep instead of hanging.
  const bErr = bootPage({
    url: 'https://example.com/rally/index.html',
    checkLobbyResult: () => Promise.reject(new Error('boom')),
  });
  bErr.ctx.BlipNet.playWithFriend('rally');
  await tick();
  const cErr = bErr.doc.getElementById('net-card');
  assert.equal(cErr.querySelector('.net-beep-fallback').hidden, false, 'rejection still offers Blip-Beep');
  cErr.querySelector('.net-act[data-seat="1"]').click();
  assert.equal(bErr.navLog[0].to, '/rally/index.html?seat=1');
});

test('Pre-flight check (lobby.html): waits before joining, opens zero relays when WebRTC servers fail, and succeeds on recovery', async () => {
  let resolveProbe;
  let state = 'pending';
  const freshCalls = [];
  const b = bootPage({
    url: 'https://example.com/lobby.html',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
    checkLobbyResult: (opts) => {
      freshCalls.push(!!opts?.fresh);
      if (state === 'pending') return new Promise((r) => { resolveProbe = r; });
      if (state === 'down') return { ok: false, relay: false, stun: false, turn: false, reason: 'noice' };
      return { ok: true, relay: true, stun: true, turn: false, reason: null };
    },
  });
  const input = b.doc.querySelector('.lobby-code-input');
  const form = b.doc.querySelector('.lobby-code-form');
  const joinBtn = b.doc.querySelector('.lobby-join');
  const note = b.doc.querySelector('.lobby-code-note');

  // Submit code while initial health check is pending -> waits, does NOT open RelaySignal yet.
  input.value = 'FHJK';
  form.dispatchEvent(b.makeEvent('submit'));
  assert.equal(joinBtn.disabled, true);
  assert.equal(note.textContent, 'Checking…');
  assert.equal(b.createdSignals.relay.length, 0, 'no relay opened before connectivity check finishes');

  // Check resolves failed -> still zero relays opened, alert shown with Blip-Beep focused.
  resolveProbe({ ok: false, relay: false, stun: false, turn: false, reason: 'noice' });
  await tick();
  assert.equal(b.createdSignals.relay.length, 0, 'no relay opened when check fails');
  assert.equal(joinBtn.disabled, false);
  assert.equal(b.doc.querySelector('.lobby-alert').hidden, false);
  assert.equal(b.doc.querySelector('.lobby-use-beep').hidden, false);
  assert.equal(b.doc.activeElement, b.doc.querySelector('.lobby-use-beep'), 'focuses Use Blip-Beep when join pre-flight fails');

  // Submitting again while still down re-probes fresh and still opens zero relays.
  state = 'down';
  form.dispatchEvent(b.makeEvent('submit'));
  await tick();
  assert.deepEqual(freshCalls, [false, true]);
  assert.equal(b.createdSignals.relay.length, 0);

  // Servers recover -> submitting re-probes fresh, clears alert, and opens RelaySignal!
  state = 'ok';
  form.dispatchEvent(b.makeEvent('submit'));
  await tick();
  assert.deepEqual(freshCalls, [false, true, true]);
  assert.equal(b.doc.querySelector('.lobby-alert').hidden, true);
  assert.equal(b.createdSignals.relay.length, 1);
  assert.equal(b.createdSignals.relay[0].opts.code, 'FHJK');
});

test('Pre-flight check (pageMatch ?mode=code): verifies WebRTC servers before creating RelaySignal/Match or showing code, and recovers on Try again', async () => {
  for (const seat of [1, 2]) {
    for (const reason of ['offline', 'norelay', 'noice']) {
      let resolveFirst;
      let recovered = false;
      const freshCalls = [];
      const url = seat === 1
        ? 'https://example.com/rally/index.html?seat=1&mode=code&table=ACDE'
        : 'https://example.com/rally/index.html?seat=2&mode=code&table=ACDE';
      const b = bootPage({
        url,
        checkLobbyResult: (opts) => {
          freshCalls.push(!!opts?.fresh);
          if (freshCalls.length === 1) return new Promise((r) => { resolveFirst = r; });
          return recovered
            ? { ok: true, relay: true, stun: true, turn: false, reason: null }
            : { ok: false, relay: false, stun: false, turn: false, reason };
        },
      });
      const card = b.doc.getElementById('net-card');
      const tokenBox = card.querySelector('.net-token-box');
      let readyDone = false;
      b.ctx.blipNetReady.then(() => { readyDone = true; });

      // While pre-flight check is in flight: zero RelaySignal/Match, token hidden, card shows Checking.
      assert.equal(b.createdSignals.relay.length, 0, `seat=${seat}/${reason}: no relay before check`);
      assert.equal(b.createdMatches.length, 0, `seat=${seat}/${reason}: no match before check`);
      assert.equal(tokenBox.hidden, true, `seat=${seat}/${reason}: code tiles hidden until reachable`);
      assert.equal(b.doc.documentElement.getAttribute('data-net-relay'), 'checking');
      assertKidFriendly(card.querySelector('.net-msg').textContent, card.querySelector('.net-sub').textContent, `checking/${seat}/${reason}`);
      await tick();
      assert.equal(readyDone, false, 'blipNetReady held during pre-flight check');

      // Pre-flight fails -> stays on .trouble card, zero RelaySignal/Match, Try again + Switch to Blip-Beep visible.
      resolveFirst({ ok: false, relay: false, stun: false, turn: false, reason });
      await tick();
      assert.equal(b.createdSignals.relay.length, 0, `seat=${seat}/${reason}: still zero relays on fail`);
      assert.equal(b.createdMatches.length, 0, `seat=${seat}/${reason}: still zero matches on fail`);
      assert.equal(tokenBox.hidden, true, `seat=${seat}/${reason}: code tiles stay hidden on fail`);
      assert.ok(card.classList.contains('trouble'), `seat=${seat}/${reason}: trouble class set`);
      assert.equal(b.doc.documentElement.getAttribute('data-net-status'), 'blocked');
      assert.equal(card.querySelector('.net-act').hidden, false);
      assert.match(card.querySelector('.net-act').textContent, /Try again/);
      assert.equal(card.querySelector('.net-alt').hidden, false);
      assert.equal(card.querySelector('.net-alt').href, `/rally/index.html?seat=${seat}`);
      assert.equal(b.doc.activeElement, card.querySelector('.net-alt'), `seat=${seat}/${reason}: focuses Switch to Blip-Beep`);
      assert.equal(card.querySelector('.net-wifi').hidden, !(reason === 'norelay' || reason === 'noice'));
      assertKidFriendly(card.querySelector('.net-msg').textContent, card.querySelector('.net-sub').textContent, `precheck-fail/${seat}/${reason}`);

      // Click Try again after network recovers -> fresh check passes, creates RelaySignal + Match, shows code, resolves blipNetReady!
      recovered = true;
      card.querySelector('.net-act').click();
      await tick();
      assert.deepEqual(freshCalls, [false, true]);
      assert.equal(b.createdSignals.relay.length, 1, `seat=${seat}/${reason}: relay created after recovery`);
      assert.equal(b.createdMatches.length, 1, `seat=${seat}/${reason}: match created after recovery`);
      assert.equal(b.ctx.blipNetMatch, b.createdMatches[0]);
      assert.equal(tokenBox.hidden, false, `seat=${seat}/${reason}: code tiles shown after recovery`);
      assert.equal(readyDone, true, `seat=${seat}/${reason}: blipNetReady resolves after recovery`);
    }
  }
});

test('Older cached blip-net (RTCPeerConnection present, RelaySignal absent) offers Switch to Blip-Beep clearly', () => {
  const b = bootPage({ url: 'https://example.com/rally/index.html?seat=1&mode=code&table=ACDE', hasRelay: false, hasRTC: true });
  const card = b.doc.getElementById('net-card');
  assert.ok(card.classList.contains('trouble'));
  assert.equal(card.querySelector('.net-alt').hidden, false);
  assert.equal(card.querySelector('.net-alt').href, '/rally/index.html?seat=1');
});

test('iOS mode (?app): preserves ?app across Back/Start/Join/Blip-Beep, stays inside app scope on retry, and sets iOS-safe input attributes', async () => {
  // 1. Opening with ?app&friend=1 shows Play with a friend and pressing Back keeps ?app!
  const b1 = bootPage({ url: 'https://example.com/kubo/index.html?app&friend=1' });
  const c1 = b1.doc.getElementById('net-card');
  assert.ok(c1 && c1.classList.contains('friend-choice'));
  const inp = c1.querySelector('.net-code-input');
  assert.equal(inp.getAttribute('autocorrect'), 'off');
  assert.equal(inp.getAttribute('enterkeyhint'), 'go');
  c1.querySelector('.net-leave').click();
  assert.equal(b1.doc.getElementById('net-card'), null);
  assert.equal(b1.historyLog.at(-1), '/kubo/index.html?app', 'Back preserves ?app');

  // 2. Guest in ?app lobby mode stays inside the game app on "Try another code" and busy recovery (never leaves PWA scope).
  const b2 = bootPage({ url: 'https://example.com/kubo/index.html?app&seat=2&mode=code&table=ACDE' });
  await tick();
  const c2 = b2.doc.getElementById('net-card');
  assert.equal(c2.querySelector('.net-code-other').href, '/kubo/index.html?app&friend=1');
  b2.createdMatches[0]._setStatus('busy');
  c2.querySelector('.net-act').click();
  assert.equal(b2.navLog[0].to, '/kubo/index.html?app&friend=1');

  // 3. Pre-flight failure in ?app mode offers Switch to Blip-Beep while keeping ?app!
  const b3 = bootPage({
    url: 'https://example.com/kubo/index.html?app&seat=1&mode=code&table=ACDE',
    checkLobbyResult: { ok: false, relay: false, stun: false, turn: false, reason: 'norelay' },
  });
  await tick();
  const c3 = b3.doc.getElementById('net-card');
  assert.equal(c3.querySelector('.net-alt').hidden, false);
  assert.equal(c3.querySelector('.net-alt').href, '/kubo/index.html?app&seat=1');
});

test('Manual Blip-Beep opt-in: players on healthy WebRTC can still switch to Blip-Beep to join a friend using Blip-Beep', async () => {
  // 1. In-game Play with a friend card: even while checkLobby is pending and later resolves ok, manual Blip-Beep stays open.
  let resolveProbe;
  const b1 = bootPage({
    url: 'https://example.com/rally/index.html?app',
    checkLobbyResult: () => new Promise((r) => { resolveProbe = r; }),
  });
  b1.ctx.BlipNet.playWithFriend('rally');
  const card = b1.doc.getElementById('net-card');
  const toggle = card.querySelector('.net-beep-toggle');
  const fallback = card.querySelector('.net-beep-fallback');
  assert.equal(toggle.hidden, false);
  assert.equal(fallback.hidden, true);
  toggle.click();
  assert.equal(fallback.hidden, false, 'manual Blip-Beep opens Send/Catch buttons');
  assert.equal(toggle.hidden, true, 'toggle hides once Blip-Beep is revealed');
  assert.equal(b1.doc.activeElement.dataset.seat, '2', 'focuses Catch the beep for joining a friend');

  // Health check resolving ok afterwards must NOT re-hide the manually opened Blip-Beep controls.
  resolveProbe({ ok: true, relay: true, stun: true, turn: false, reason: null });
  await tick();
  assert.equal(fallback.hidden, false, 'stays open after checkLobby resolves ok');
  card.querySelector('.net-act[data-seat="2"]').click();
  assert.equal(b1.navLog[0].to, '/rally/index.html?app&seat=2');

  // 2. lobby.html: shows quiet toggle when healthy, switches to Blip-Beep and focuses Catch the beep, hides when alert is already shown.
  const b2 = bootPage({
    url: 'https://example.com/lobby.html',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
    checkLobbyResult: { ok: true, relay: true, stun: true, turn: false, reason: null },
  });
  await tick();
  assert.equal(b2.doc.querySelector('.lobby-beep-link-row').hidden, false);
  b2.doc.querySelector('.lobby-beep-toggle').click();
  assert.equal(b2.doc.querySelector('.lobby').getAttribute('data-mode'), 'beep');
  assert.equal(b2.doc.activeElement, b2.doc.querySelector('.lobby-listen'));

  const b3 = bootPage({
    url: 'https://example.com/lobby.html',
    docClasses: ['lobby-page'],
    html: extractLobbyBody(),
    checkLobbyResult: { ok: false, relay: false, stun: false, turn: false, reason: 'norelay' },
  });
  await tick();
  assert.equal(b3.doc.querySelector('.lobby-alert').hidden, false);
  assert.equal(b3.doc.querySelector('.lobby-beep-link-row').hidden, true, 'no duplicate toggle while alert is already visible');
});
