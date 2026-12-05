/* Play with a friend: the page around a match, on blip-net (github.com/jacobandresen/blip-net, loaded before this:
 * window.BlipBeep and window.BlipNet). blip-net pairs the devices by the blip-beep and carries the bytes; this file is
 * Blip's side: the card and its words, the choice on a game's page, the lobby, the hand-off between pages, the coins,
 * and the build both devices must share.
 *
 * A game page opened as ?seat=1 (the host; ?table=CODE picks its code) or ?seat=2 (the guest) plays a match
 * (window.blipNetMatch). Tests shorten its waits with window.blipNetTimes and carry its beeps through
 * window.blipBeepTap (both read by blip-net).
 */
(function () {
'use strict';
var root = typeof window !== 'undefined' ? window : globalThis;
var BlipNet = root.BlipNet;
if (!BlipNet) return;   // blip-net did not load (offline before it was cached): the game plays alone
var T = BlipNet.T, ENDS = BlipNet.ENDS, Match = BlipNet.Match, BeepSignal = BlipNet.BeepSignal;
var tableCode = BlipNet.tableCode, validCode = BlipNet.validCode, cryptoRandom = BlipNet.cryptoRandom;

function hex(buf) { return Array.from(new Uint8Array(buf), function (b) { return (b < 16 ? '0' : '') + b.toString(16); }).join(''); }
// A page's wasm, by its bytes: two devices play together only on the same build.
function buildId() {
  if (root.blipNetBuild) return Promise.resolve(root.blipNetBuild);
  return fetch('index.wasm').then(function (r) { return r.arrayBuffer(); })
    .then(function (b) { return root.crypto.subtle.digest('SHA-256', b); })
    .then(function (h) { return hex(h).slice(0, 16); }, function () { return 'unknown'; });
}

var HANDOFF = 'blip-beep-heard';

// ---- The game page: the bridge to the game, the status card, the coins ----

var WORDS = {
  playing: ['Linked! Game on 🎮', ''],
  connecting: ['Linking up…', "Keep 'em close"],
  slow: ['Still linking up…', 'Both on the same Wi-Fi?'],
  waiting: ['Waiting for your friend…', ''],
  redialing: ['Signal lost. Relinking…', 'Hold the devices close'],
  left: ['Your friend left. GG!', ''],
  // blip-net says why the devices could not link (match.why): one Wi-Fi that keeps them apart, or two networks.
  blocked: ["This Wi-Fi won't let devices talk", 'Share Wi-Fi from a phone instead'],
  'blocked-networks': ["You're on different Wi-Fi", 'Join the same one, or share Wi-Fi from a phone'],
  unheard: ["Couldn't link up", 'Same Wi-Fi, devices close, and go again'],
  mismatch: ['Different versions', 'Reload both and go again'],
  busy: ["Your friend's in another match", 'Start over on both'],
  desync: ['Glitch in the match. Run it back?', ''],
  moving: ['On to the next one…', '']
};
function picked(name) { return 'Your friend picked ' + name + '!'; }
// While looking, the card tells the beep's own state.
var BEEP_WORDS = {
  'host-idle': ['Play with a friend', 'Send the beep here. Your friend catches it'],
  'guest-idle': ['Play with a friend', 'Catch the beep here, then your friend sends it'],
  'guest-answer': ['Got the beep! 🙌', 'Tap Answer'],
  checking: ['Linking up…', 'Checking the Wi-Fi'],
  nonet: ['No Wi-Fi here', "Join your friend's Wi-Fi, or share Wi-Fi from a phone"],
  beeping: ['Sending the beep 🔊', "Keep 'em close"],
  listening: ['Catching the beep 👂', "Keep 'em close"],
  heard: ['Got it! 🙌', 'Linking up…'],
  nomic: ["Can't hear a thing", 'Allow the mic and tap again'],
  // Sending needs the mic too: it catches the friend's answer.
  'host-nomic': ["Can't hear your friend", 'Sending needs the mic too. Allow it and tap again'],
  // Why the mic would not open (micTrouble), where the browser can tell.
  'mic-blocked': ['The mic is blocked', 'Allow it in the browser settings, then tap again'],
  'mic-none': ['No mic on this device', 'Plug one in, or play on a phone'],
  'mic-unsafe': ['The mic needs a safe page', 'Open the game from an https:// address'],
  'mic-browser': ["This browser can't use the mic", 'Try another browser'],
  // Both devices beep: one has to catch.
  twohosts: ['You both sent the beep', 'One of you: go back and catch it instead'],
  // Catching a while, and nothing.
  quiet: ['Nothing heard yet', 'Turn your sound up 🔊 and send the beep again'],
  toolong: ["This device can't send the beep", 'Try another Wi-Fi, or share Wi-Fi from a phone']
};
var NO_LINK = ["This browser can't play with a friend", 'Try another browser'];
// Where the Wi-Fi is the trouble, the card offers the Share Wi-Fi screen (wifi.html).
var WIFI_HELP = { blocked: 1, 'blocked-networks': 1, unheard: 1, slow: 1, nonet: 1, toolong: 1 };
var WIFI_LABEL = '📶 Share Wi-Fi from a phone';
// Two players, in pixels: the mark of Play with a friend.
var DUO = '<svg viewBox="0 0 10 6" shape-rendering="crispEdges" aria-hidden="true"><path fill="currentColor" d="M1 0h2v2H1zM0 2h4v4H0zM7 0h2v2H7zM6 2h4v4H6z"/></svg>';

// An offer heard here for another page: kept a moment for that page, which answers it.
function handOff(r, bytes) {
  var other = root.BLIP_GAMES && BLIP_GAMES[r.game];
  if (!other || !other.net) return false;
  try { sessionStorage.setItem(HANDOFF, JSON.stringify({ b: Array.from(bytes), at: Date.now() })); } catch (e) {}
  return true;
}
function takeHandOff(slug, code) {
  var h = null;
  try { h = JSON.parse(sessionStorage.getItem(HANDOFF) || 'null'); sessionStorage.removeItem(HANDOFF); } catch (e) {}
  if (!h || !Array.isArray(h.b) || !(Date.now() - h.at < T.heard) || !root.BlipBeep) return null;
  var bytes = Uint8Array.from(h.b), r = BlipBeep.expand(bytes);
  if (!r || r.kind !== 'offer' || r.game !== slug || (code && r.code !== code)) return null;
  return { bytes: bytes, code: r.code };
}

// The beep as equaliser bars bouncing in its band (1875-6375 Hz), pink and cyan, while the card shows it.
function drawScope(canvas, signal, live) {
  var g = canvas.getContext && canvas.getContext('2d'), data = null, BARS = 16, t = 0;
  if (!g) return;
  (function frame() {
    if (!live()) return;
    var a = signal.analyser, w = canvas.width, h = canvas.height, bw = w / BARS;
    g.clearRect(0, 0, w, h);
    if (a && !data) data = new Uint8Array(a.frequencyBinCount);
    if (a) a.getByteFrequencyData(data);
    var hz = a ? a.context.sampleRate / 2 / data.length : 0;
    t++;
    for (var i = 0; i < BARS; i++) {
      var v = 0.08 + 0.04 * Math.sin(t / 9 + i);
      if (a) {
        var lo = Math.floor((1875 + i * 281.25) / hz), hi = Math.max(lo + 1, Math.floor((1875 + (i + 1) * 281.25) / hz));
        for (var k = lo; k < hi && k < data.length; k++) v = Math.max(v, data[k] / 255);
      }
      var bh = Math.max(3, Math.round(v * h));
      g.fillStyle = i % 2 ? '#2de1ff' : '#ff3d9a';
      g.fillRect(Math.round(i * bw + 2), h - bh, Math.round(bw - 4), bh);
    }
    requestAnimationFrame(frame);
  }());
}

/** Play with a friend on a game's own page: this device sends the beep (hosts) or catches it (joins), for this game. */
function playWithFriend(slug) {
  var game = root.BLIP_GAMES && BLIP_GAMES[slug];
  if (!game || !game.net || document.getElementById('net-card')) return;
  var card = document.createElement('div');
  card.id = 'net-card';
  card.className = 'visible friend-choice';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-modal', 'true');   // Escape is BACK here, not the way out of the game
  card.innerHTML = '<div class="net-panel net-term"><div class="net-head">BLIP-BEEP</div><div class="net-msg"></div>' +
    '<div class="net-sub">Same Wi-Fi. One sends the beep, the other catches it</div><div class="net-buttons">' +
    '<button type="button" class="net-act" data-seat="1">🔊 Send the beep</button><button type="button" class="net-act" data-seat="2">👂 Catch the beep</button>' +
    '<button type="button" class="net-leave">Back</button></div></div>';
  card.querySelector('.net-msg').textContent = 'Play ' + game.name + ' with a friend';
  card.querySelectorAll('.net-act').forEach(function (b) {
    b.addEventListener('click', function () { location.href = pageUrl(location.pathname, { seat: b.dataset.seat }); });
  });
  // Escape is Back, for a keyboard or a pad's back button.
  card.addEventListener('keydown', function (e) { if (e.key === 'Escape') { e.stopPropagation(); card.querySelector('.net-leave').click(); } });
  card.querySelector('.net-leave').addEventListener('click', function () {
    card.remove();
    if (new URLSearchParams(location.search).has('friend')) history.replaceState(null, '', location.pathname);
  });
  // On the screen, where game.js placed the coin wall (it places both again on a resize).
  var wall = document.getElementById('need-coin-overlay');
  if (wall) ['left', 'top', 'width', 'height'].forEach(function (k) { card.style[k] = wall.style[k]; });
  document.body.appendChild(card);
  card.querySelector('.net-act').focus();
}

// This page's own way of being opened (?app for an own-icon app, from=, cabinet=), kept across the reloads pairing makes:
// iOS counts a page with a referrer as not an app, and would drop the app's look.
function pageUrl(path, params) {
  var q = new URLSearchParams(location.search);
  ['seat', 'table', 'friend'].forEach(function (k) { q.delete(k); });
  for (var k in params) q.set(k, params[k]);
  var s = q.toString().replace(/(^|&)app=(&|$)/, '$1app$2');
  return path + (s ? '?' + s : '');
}

function pageMatch() {
  var q = new URLSearchParams(location.search);
  var seat = Number(q.get('seat')), code = (q.get('table') || '').toUpperCase();
  var game = typeof blipGameFromPath === 'function' && blipGameFromPath(location.pathname);
  if ((seat !== 1 && seat !== 2) || !game || !game.net || (code && !validCode(code))) return null;
  document.documentElement.setAttribute('data-net', seat === 1 ? 'host' : 'guest');
  var card = document.createElement('div');
  card.id = 'net-card';
  card.innerHTML = '<div class="net-panel net-term"><div class="net-head">BLIP-BEEP</div><div class="net-msg"></div>' +
    '<div class="net-sub"></div><canvas class="net-scope" width="240" height="44" aria-hidden="true"></canvas>' +
    '<div class="net-buttons"><button type="button" class="net-act" hidden></button><a class="net-wifi" href="../wifi.html" hidden></a>' +
    '<button type="button" class="net-leave">Leave</button></div></div>';
  card.dataset.seat = seat;
  card.querySelector('.net-wifi').textContent = WIFI_LABEL;
  document.body.appendChild(card);
  function leave() {
    try { if (match) match.close(); } catch (e) {}
    location.href = pageUrl(location.pathname, {});   // the same game, on this device alone
  }
  card.querySelector('.net-leave').addEventListener('click', leave);
  var msg = card.querySelector('.net-msg'), sub = card.querySelector('.net-sub'), act = card.querySelector('.net-act'), head = card.querySelector('.net-head');
  var wifi = card.querySelector('.net-wifi');
  function words(w) {
    card.classList.toggle('visible', !!w);
    if (!w) return;
    msg.textContent = w[0];
    sub.textContent = w[1];
  }
  if (!root.RTCPeerConnection || !root.BlipBeep) {
    document.documentElement.setAttribute('data-net-status', 'unsupported');
    words(NO_LINK);
    return null;
  }
  // One player at each device: Rally's own dial is the left one, whichever bat it moves.
  var dialLabel = document.getElementById('dial-label');
  if (dialLabel) dialLabel.textContent = 'YOU';
  var handed = seat === 2 ? takeHandOff(game.slug, code) : null;
  if (handed) code = handed.code;
  if (seat === 1 && !code) code = tableCode(cryptoRandom);
  var ready = null, match = null;
  var signal = BeepSignal(seat, game.slug, code || null, function (heardCode) {
    match.code = heardCode;
    if (ready) ready();
  }, function (r, bytes) {
    // Another game's offer: its page answers it.
    if (handOff(r, bytes)) { match.close(); location.replace(pageUrl('../' + r.game + '/index.html', { table: r.code, seat: 2 })); }
  });
  if (handed) signal.hand(handed.bytes);
  // The game starts from the table's seed: a guest without the code waits for the offer before loading it.
  if (!code) root.blipNetReady = new Promise(function (r) { ready = r; });
  act.addEventListener('click', function () { signal.begin(); });
  var leaveTimer = null, flash = null, lastCue = null;
  // The card's sounds are the blip-beep signature itself (BlipBeep.sound): heard it, linked, your friend left.
  var CUES = { heard: 'pair', playing: 'linked', left: 'leave' };
  function cue(s) {
    var kind = CUES[s], ctx = signal.ctx;
    if (!kind || kind === lastCue) return;
    lastCue = kind;
    (BlipNet.cues = BlipNet.cues || []).push(kind);
    if (!ctx || !BlipBeep.sound || ctx.state !== 'running') return;
    var pcm = BlipBeep.sound(kind, ctx.sampleRate), buf = ctx.createBuffer(1, pcm.length, ctx.sampleRate), src = ctx.createBufferSource();
    buf.getChannelData(0).set(pcm);
    src.buffer = buf;
    src.connect(typeof blipOut === 'function' ? blipOut(ctx) : ctx.destination);
    src.start();
  }
  match = Match({
    code: code || null, seat: seat, game: game.slug, signal: signal, build: buildId(),
    onStatus: function (s) {
      document.documentElement.setAttribute('data-net-status', s);
      cue(s);
      show();
      if (ENDS[s] && !leaveTimer) leaveTimer = setTimeout(leave, T.leave);
    }
  });
  signal.onState = function (s) {
    document.documentElement.setAttribute('data-net-sound', s);
    if (s === 'heard') cue(s);
    micWhy = null;
    if (s === 'nomic') micTrouble().then(function (why) { if (signal.state === 'nomic') { micWhy = why; show(); } });
    show();
  };
  document.documentElement.setAttribute('data-net-sound', signal.state);
  var scope = card.querySelector('.net-scope');
  // The game's own music and effects are off while pairing: a listener's own speaker drowns the beep it is
  // listening for (beep.test: music as loud as the beep stops it).
  var hushed = false, hintTimer = null, micWhy = null;
  // The mic would not open: the reason, as far as the browser tells.
  function micTrouble() {
    var md = navigator.mediaDevices;
    if (!window.isSecureContext) return Promise.resolve('mic-unsafe');
    if (!md || !md.getUserMedia) return Promise.resolve('mic-browser');
    var perm = navigator.permissions && navigator.permissions.query
      ? navigator.permissions.query({ name: 'microphone' }).then(function (p) { return p.state; }, function () { return null; })
      : Promise.resolve(null);
    return perm.then(function (state) {
      if (state === 'denied') return 'mic-blocked';
      return md.enumerateDevices ? md.enumerateDevices().then(function (ds) {
        return ds.some(function (d) { return d.kind === 'audioinput'; }) ? null : 'mic-none';
      }, function () { return null; }) : null;
    });
  }
  function hush(on) {
    if (on === hushed || typeof Howler === 'undefined' || !Howler.volume) return;
    hushed = on;
    Howler.volume(on ? 0 : 1);
    document.documentElement.toggleAttribute('data-net-hush', on);
  }
  function show() {
    var s = match.status, st = signal.state;
    var idle = st === 'idle' || st === 'nomic' || st === 'nonet';
    if (s === 'playing') {
      // A moment of "Linked!", then the game.
      if (!flash) {
        // Nobody picks "two players" in a match: the host starts, and the guest joins as player two (Rally's serve
        // starts both).
        words([WORDS.playing[0], seat === 1 ? 'Press Start!' : game.slug === 'rally' ? 'Your friend presses Start'
          : 'Your friend presses Start, then hit a button to join']);
        card.classList.add('linked');
        card.classList.remove('pairing');
        // The Wi-Fi as the link found it: the time there and back between the two devices.
        match.linkMs().then(function (ms) { if (ms !== null && card.classList.contains('linked')) head.textContent = 'BLIP-BEEP \u00b7 ' + ms + ' MS'; });
        flash = setTimeout(function () { card.classList.remove('linked'); head.textContent = 'BLIP-BEEP'; if (match.status === 'playing') words(null); }, 3500);
      }
      act.hidden = true;
      wifi.hidden = true;
      hush(false);
      return;
    }
    clearTimeout(flash); flash = null; card.classList.remove('linked');
    hush(!ENDS[s] && (st === 'checking' || st === 'beeping' || st === 'listening' || st === 'heard' || s === 'connecting' || s === 'slow' || s === 'redialing'));
    var key = st === 'idle' ? (seat === 1 ? 'host-idle' : signal.pending ? 'guest-answer' : 'guest-idle') : st;
    if (signal.otherHost) key = 'twohosts';
    if (st === 'nomic') key = micWhy || (seat === 1 ? 'host-nomic' : 'nomic');
    if (st === 'listening' && s === 'looking') {
      var left = T.hint - (Date.now() - signal.since);
      if (left <= 0) key = 'quiet';
      else if (!hintTimer) hintTimer = setTimeout(function () { hintTimer = null; show(); }, left + 50);
    }
    if (s !== 'looking') key = s === 'blocked' && match.why === 'networks' ? 'blocked-networks' : s;
    var said = s === 'looking' ? BEEP_WORDS[key] : WORDS[key] || null;
    // Going on together: this game was the friend's pick.
    if (handed && said && !ENDS[s]) said = [picked(game.name), said[1]];
    words(said);
    wifi.hidden = !WIFI_HELP[key];
    act.hidden = !(s === 'looking' && idle);
    act.textContent = seat === 1 ? '🔊 Send the beep' : signal.pending ? '🙌 Answer' : '👂 Catch the beep';
    card.classList.toggle('pairing', st === 'checking' || st === 'beeping' || st === 'listening' || st === 'heard' || s === 'connecting' || s === 'redialing');
    if (card.classList.contains('visible') && !scope.live) {
      scope.live = true;
      drawScope(scope, signal, function () { return (scope.live = card.classList.contains('visible') && !card.classList.contains('linked')); });
    }
  }
  show();
  // The screen stays on while pairing and playing (a phone that locks drops the link); asked again on coming back.
  var lock = null;
  function wake() {
    if (lock || document.visibilityState !== 'visible' || !navigator.wakeLock || ENDS[match.status]) return;
    navigator.wakeLock.request('screen').then(function (l) { lock = l; l.addEventListener('release', function () { lock = null; }); }, function () {});
  }
  document.addEventListener('visibilitychange', wake);
  act.addEventListener('click', wake);
  wake();
  window.addEventListener('pagehide', function () { match.close(); if (lock) lock.release(); });
  // Sound may already play here (a tap on the lobby): then it starts by itself; if not, the button waits.
  signal.auto();
  return match;
}

// ---- The lobby (lobby.html): host a game, or listen for one ----

function lobby() {
  var page = document.querySelector('.lobby');
  var games = Object.keys(root.BLIP_GAMES || {}).filter(function (slug) { return BLIP_GAMES[slug].net; });
  var hostList = page.querySelector('.lobby-host'), note = page.querySelector('.lobby-note');
  games.forEach(function (slug) {
    var b = document.createElement('button');
    b.type = 'button';
    b.className = 'lobby-game';
    b.dataset.game = slug;
    b.textContent = BLIP_GAMES[slug].name;
    b.style.setProperty('--accent', BLIP_GAMES[slug].accent);
    b.addEventListener('click', function () { location.href = slug + '/index.html?seat=1'; });
    // Come from a game's Play with a friend: that game first, lit.
    if (slug === new URLSearchParams(location.search).get('game')) { b.classList.add('picked'); hostList.prepend(b); } else hostList.appendChild(b);
  });
  var listen = page.querySelector('.lobby-listen'), scope = page.querySelector('.net-scope');
  var LOBBY_WORDS = { idle: '', checking: 'Checking the Wi-Fi…', listening: 'Catching… now send the beep on the other device',
    heard: 'Got it! 🙌 Linking up…', nomic: "Can't hear a thing. Allow the mic and tap again",
    nonet: "No Wi-Fi here. Join your friend's Wi-Fi, or share Wi-Fi from a phone" };
  var signal = BeepSignal(2, null, null, null, function (r, bytes) {
    if (!handOff(r, bytes)) return;
    signal.close();
    location.href = r.game + '/index.html?table=' + r.code + '&seat=2';
  });
  signal.onState = function (s) {
    note.textContent = LOBBY_WORDS[s] || '';
    page.setAttribute('data-beep', s);
    listen.hidden = s === 'listening' || s === 'heard' || s === 'checking';
  };
  listen.addEventListener('click', function () {
    signal.begin();
    if (!scope.live) { scope.live = true; drawScope(scope, signal, function () { return true; }); }
  });
  window.addEventListener('pagehide', function () { signal.close(); });
}

// A match's coins: the host pays one when play starts; the guest plays free. Each device keeps its own picture of
// the deck: one player at it, whatever the game says about two.
function seatCoins(match) {
  var spend = root.blipSpendCoin, paid = false;
  root.blipSpendCoin = function () {
    if (match.seat !== 1 || paid) return 1;
    var r = spend ? spend() : 1;
    if (r) paid = true;
    return r;
  };
  var mode = root.blipSetMode;
  if (mode) root.blipSetMode = function () { return mode.call(root, 0); };
  if (match.seat === 2) {
    var wall = document.getElementById('need-coin-overlay');
    if (wall) {
      var hide = function () { if (wall.classList.contains('visible')) wall.classList.remove('visible'); };
      new MutationObserver(hide).observe(wall, { attributes: true, attributeFilter: ['class'] });
      hide();
    }
  }
}

Object.assign(BlipNet, { playWithFriend: playWithFriend, WORDS: WORDS, BEEP_WORDS: BEEP_WORDS, WIFI_HELP: WIFI_HELP, DUO: DUO });
if (typeof document !== 'undefined' && document.documentElement && document.documentElement.classList.contains('game-page')) {
  root.blipNetMatch = pageMatch();
  if (root.blipNetMatch) seatCoins(root.blipNetMatch);
  // Come by Play with a friend on the arcade (or the coin wall): the choice is up at once.
  else if (new URLSearchParams(location.search).has('friend') && typeof blipGameFromPath === 'function') {
    var friendGame = blipGameFromPath(location.pathname);
    if (friendGame) playWithFriend(friendGame.slug);
  }
}
if (typeof document !== 'undefined' && document.querySelector && document.querySelector('.lobby')) {
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', lobby); else lobby();
}
}());
