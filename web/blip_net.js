/* Play with a friend: the page around a match, on blip-net (github.com/jacobandresen/blip-net, loaded before this:
 * window.BlipBeep, window.BlipRelay and window.BlipNet). blip-net pairs devices either offline by the blip-beep
 * (BeepSignal) or by a 4-letter lobby code over public WebRTC servers (RelaySignal); this file is Blip's side: the
 * card and its words, the choice on a game's page, the lobby, the hand-off between pages, the coins, and the build
 * both devices must share.
 *
 * A game page opened as ?seat=1 (the host; ?table=CODE picks its code) or ?seat=2 (the guest) plays a match
 * (window.blipNetMatch). ?mode=code selects Lobby (4-letter token via public WebRTC servers); otherwise Blip-Beep
 * (audio, offline LAN-only). Tests shorten waits with window.blipNetTimes and carry beeps through window.blipBeepTap.
 */
(function () {
'use strict';
var root = typeof window !== 'undefined' ? window : globalThis;
var BlipNet = root.BlipNet;
if (!BlipNet) return;   // blip-net did not load (offline before it was cached): the game plays alone
var T = BlipNet.T, ENDS = BlipNet.ENDS, Match = BlipNet.Match, BeepSignal = BlipNet.BeepSignal;
var RelaySignal = BlipNet.RelaySignal || null, checkLobby = BlipNet.checkLobby || null;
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
var HANDOFF_CODE = 'blip-code-heard';
var LOBBY_NS = 'blip';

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
// Lobby mode (4-letter code): short, simple, kid-friendly copy with zero tech jargon.
var CODE_WORDS = {
  'host-connecting': ['Starting game…', 'Getting your code ready'],
  'guest-connecting': ['Joining…', 'Finding your friend'],
  'host-waiting': ['Share this code!', 'Your friend types it in to join'],
  'guest-waiting': ['Looking for your friend…', 'Hang tight!'],
  'guest-quiet': ['No game found yet', 'Check the 4 letters with your friend'],
  heard: ['Found them! 🙌', 'Linking up…'],
  offline: ['No internet', 'Use Blip-Beep nearby instead!'],
  idle: ['Game went to sleep 😴', 'Tap Start again when ready'],
  'relay-connecting': ['Linking up… ✨', 'Almost ready!'],
  'relay-slow': ['Still linking up…', 'Hang tight, or use Blip-Beep!'],
  'relay-waiting': ['Waiting for your friend…', 'Tell them to come back!'],
  'relay-redialing': ['Signal blinked!', 'Getting your friend back…'],
  'relay-blocked': ["Can't connect on this Wi-Fi", 'Use Blip-Beep nearby, or share Wi-Fi!'],
  'relay-webrtc': ["Couldn't link up", 'Tap Try again, or use Blip-Beep!'],
  'relay-unheard': ["Couldn't find your friend", 'Check the 4 letters, or use Blip-Beep!'],
  'relay-mismatch': ['Different versions', 'Tap Reload on both devices!'],
  'relay-busy': ["Friend's already in a game", 'Start a new game on both!'],
  'relay-desync': ['Game got out of sync!', 'Tap Play again for a fresh match'],
  'check-offline': ['No internet', 'Use Blip-Beep on the same Wi-Fi!'],
  'check-norelay': ["Can't connect on this Wi-Fi", 'Try Blip-Beep nearby instead!'],
  'check-noice': ["Can't connect on this Wi-Fi", 'Try Blip-Beep nearby instead!'],
  'check-unsupported': ["This browser can't link up", 'Open BLIP in Chrome, Safari, or Firefox!']
};
var NO_LINK = ["This browser can't play with a friend", 'Try another browser'];
// Where the Wi-Fi is the trouble, the card offers the Share Wi-Fi screen (wifi.html).
var WIFI_HELP = { blocked: 1, 'blocked-networks': 1, unheard: 1, slow: 1, nonet: 1, toolong: 1 };
var WIFI_LABEL = '📶 Share Wi-Fi from a phone';

function cleanCode(raw) {
  return String(raw || '').toUpperCase().replace(/[^A-Z]/g, '').slice(0, 4);
}
function codeError(raw) {
  var c = String(raw || '').toUpperCase().replace(/\s+/g, '');
  if (c.length < 4) return 'Need all 4 letters! (like ACDE)';
  if (!validCode(c)) return 'Double-check those 4 letters with your friend!';
  return '';
}
function renderTiles(el, code) {
  el.textContent = '';
  for (var i = 0; i < code.length; i++) {
    var s = document.createElement('span');
    s.className = 'net-tile';
    s.style.setProperty('--i', i);
    s.textContent = code[i];
    el.appendChild(s);
  }
}

function canBeep() { return !!(root.RTCPeerConnection && root.BlipBeep); }
function checkWords(reason) { return CODE_WORDS['check-' + reason] || CODE_WORDS['check-norelay']; }
function saveHandoff(key, payload) {
  try { sessionStorage.setItem(key, JSON.stringify(Object.assign({ at: Date.now() }, payload))); } catch (e) {}
}
function loadHandoff(key) {
  var h = null;
  try { h = JSON.parse(sessionStorage.getItem(key) || 'null'); sessionStorage.removeItem(key); } catch (e) {}
  return h && Date.now() - h.at < T.heard ? h : null;
}

// An offer heard here for another page: kept a moment for that page, which answers it.
function handOff(r, bytes) {
  var other = root.BLIP_GAMES && BLIP_GAMES[r.game];
  if (!other || !other.net) return false;
  saveHandoff(HANDOFF, { b: Array.from(bytes) });
  return true;
}
function takeHandOff(slug, code) {
  var h = loadHandoff(HANDOFF);
  if (!h || !Array.isArray(h.b) || !root.BlipBeep) return null;
  var bytes = Uint8Array.from(h.b), r = BlipBeep.expand(bytes);
  if (!r || r.kind !== 'offer' || r.game !== slug || (code && r.code !== code)) return null;
  return { bytes: bytes, code: r.code };
}

function handOffCode(offer) {
  var other = offer && root.BLIP_GAMES && BLIP_GAMES[offer.game];
  if (!other || !other.net || !validCode(offer.code) || typeof offer.sdp !== 'string') return false;
  saveHandoff(HANDOFF_CODE, { game: offer.game, code: offer.code, sdp: offer.sdp, re: offer.re, from: offer.from || null });
  return true;
}
function takeCodeHandOff(slug, code) {
  var h = loadHandoff(HANDOFF_CODE);
  if (!h || h.game !== slug || (code && h.code !== code) || typeof h.sdp !== 'string') return null;
  return h;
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

function safeCheckLobby(fresh) {
  if (!checkLobby) return Promise.resolve({ ok: true });
  try {
    return Promise.resolve(checkLobby({ fresh: !!fresh }))
      .then(function (r) { return r && typeof r === 'object' ? r : { ok: false, reason: 'norelay' }; },
        function () { return { ok: false, reason: 'norelay' }; });
  } catch (e) {
    return Promise.resolve({ ok: false, reason: 'norelay' });
  }
}

function wireCodeInput(input, errEl) {
  input.addEventListener('input', function () {
    var pos = input.selectionStart;
    var cleaned = cleanCode(input.value);
    if (input.value !== cleaned) {
      input.value = cleaned;
      try { input.setSelectionRange(pos, pos); } catch (e) {}
    }
    if (errEl) errEl.textContent = '';
  });
  input.addEventListener('keydown', function (e) { if (e.key !== 'Escape') e.stopPropagation(); });
  input.addEventListener('keyup', function (e) { if (e.key !== 'Escape') e.stopPropagation(); });
}

/** Play with a friend on a game's own page: defaults to 4-letter lobby code (with pre-flight check), offers
 * Blip-Beep prominently on failure, and keeps a subtle manual "Using Blip-Beep?" toggle when healthy. */
function playWithFriend(slug) {
  var game = root.BLIP_GAMES && BLIP_GAMES[slug];
  if (!game || !game.net || document.getElementById('net-card')) return;
  var card = document.createElement('div');
  card.id = 'net-card';
  card.className = 'visible friend-choice';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-modal', 'true');   // Escape is BACK here, not the way out of the game
  var html = RelaySignal
    ? '<div class="net-panel net-term"><div class="net-head">PLAY WITH A FRIEND</div><div class="net-msg"></div>' +
      '<div class="net-health" role="alert" hidden></div>' +
      '<div class="net-code-row">' +
        '<button type="button" class="net-code-host">🎮 Start a game</button>' +
      '</div>' +
      '<div class="net-divider net-code-divider">or join with a code</div>' +
      '<div class="net-code-row">' +
        '<form class="net-code-form" novalidate>' +
          '<input type="text" class="net-code-input" maxlength="4" inputmode="text" autocomplete="off" autocorrect="off" autocapitalize="characters" spellcheck="false" enterkeyhint="go" placeholder="ACDE" aria-label="4-letter code">' +
          '<button type="submit" class="net-code-join">🚀 Join</button>' +
        '</form>' +
      '</div>' +
      '<div class="net-code-err" role="status"></div>' +
      '<div class="net-beep-fallback" hidden>' +
        '<div class="net-divider">Blip-Beep (same Wi-Fi)</div>' +
        '<div class="net-buttons">' +
          '<button type="button" class="net-act" data-seat="1">🔊 Send the beep</button><button type="button" class="net-act" data-seat="2">👂 Catch the beep</button>' +
        '</div>' +
      '</div>' +
      '<div class="net-buttons"><button type="button" class="net-leave">Back</button></div>' +
      '<button type="button" class="net-beep-toggle"' + (canBeep() ? '' : ' hidden') + '>Using Blip-Beep?</button></div>'
    : '<div class="net-panel net-term"><div class="net-head">PLAY WITH A FRIEND</div><div class="net-msg"></div>' +
      '<div class="net-sub">Same Wi-Fi. One sends, one catches</div><div class="net-buttons">' +
      '<button type="button" class="net-act" data-seat="1">🔊 Send the beep</button><button type="button" class="net-act" data-seat="2">👂 Catch the beep</button>' +
      '<button type="button" class="net-leave">Back</button></div></div>';
  card.innerHTML = html;
  card.querySelector('.net-msg').textContent = 'Play ' + game.name + ' with a friend';
  card.querySelectorAll('.net-act').forEach(function (b) {
    b.addEventListener('click', function () { location.href = pageUrl(location.pathname, { seat: b.dataset.seat }); });
  });
  if (RelaySignal) {
    var hostBtn = card.querySelector('.net-code-host');
    var joinBtn = card.querySelector('.net-code-join');
    var form = card.querySelector('.net-code-form');
    var input = card.querySelector('.net-code-input');
    var err = card.querySelector('.net-code-err');
    var health = card.querySelector('.net-health');
    var beepFallback = card.querySelector('.net-beep-fallback');
    var beepToggle = card.querySelector('.net-beep-toggle');
    var lastCheck = null, checkPromise = null, checking = false, manualBeep = false;
    wireCodeInput(input, err);
    function showBeepFallback(focusSeat) {
      if (!beepFallback || !canBeep()) return;
      beepFallback.hidden = false;
      if (beepToggle) beepToggle.hidden = true;
      if (focusSeat || document.activeElement !== input) {
        var targetBtn = card.querySelector('.net-act[data-seat="' + (focusSeat || 1) + '"]');
        if (targetBtn) targetBtn.focus();
      }
    }
    function showCardTrouble(reason, focusSeat) {
      var w = checkWords(reason);
      health.textContent = '⚠️ ' + w[0] + ' — ' + w[1];
      health.hidden = false;
      card.classList.add('lobby-down');
      showBeepFallback(focusSeat);
    }
    function clearCardTrouble() {
      health.hidden = true;
      card.classList.remove('lobby-down');
      if (beepFallback && !manualBeep) beepFallback.hidden = true;
      if (beepToggle) beepToggle.hidden = manualBeep || !canBeep();
    }
    if (beepToggle) {
      beepToggle.addEventListener('click', function () {
        manualBeep = true;
        card.classList.add('beep-open');
        showBeepFallback(2);
      });
    }
    function probeCard(fresh) {
      if (!checkLobby) return Promise.resolve({ ok: true });
      checkPromise = safeCheckLobby(fresh).then(function (res) {
        lastCheck = res;
        if (!card.isConnected) return res;
        if (res.ok) clearCardTrouble();
        else showCardTrouble(res.reason);
        return res;
      });
      return checkPromise;
    }
    // Verify WebRTC server connectivity before navigating to start or join a game; offer Blip-Beep if it fails.
    function ensureConnected(seat, go) {
      if (checking) return;
      if (!checkLobby) return go();
      checking = true;
      hostBtn.disabled = true;
      if (joinBtn) joinBtn.disabled = true;
      err.textContent = 'Checking…';
      var p = (lastCheck && !lastCheck.ok) ? probeCard(true) : (checkPromise || probeCard(false));
      p.then(function (res) {
        checking = false;
        hostBtn.disabled = false;
        if (joinBtn) joinBtn.disabled = false;
        if (!card.isConnected) return;
        err.textContent = '';
        if (res.ok) go();
        else showCardTrouble(res.reason, seat);
      });
    }
    hostBtn.addEventListener('click', function () {
      ensureConnected(1, function () {
        location.href = pageUrl(location.pathname, { seat: 1, mode: 'code', table: tableCode(cryptoRandom) });
      });
    });
    form.addEventListener('submit', function (e) {
      e.preventDefault();
      var code = cleanCode(input.value), why = codeError(input.value);
      if (why) { err.textContent = why; input.focus(); return; }
      ensureConnected(2, function () {
        location.href = pageUrl(location.pathname, { seat: 2, mode: 'code', table: code });
      });
    });
    if (checkLobby) probeCard(false);
  }
  // Escape is Back, for a keyboard or a pad's back button.
  card.addEventListener('keydown', function (e) { if (e.key === 'Escape') { e.stopPropagation(); card.querySelector('.net-leave').click(); } });
  card.querySelector('.net-leave').addEventListener('click', function () {
    card.remove();
    if (new URLSearchParams(location.search).has('friend')) history.replaceState(null, '', pageUrl(location.pathname, {}));
  });
  // On the screen, where game.js placed the coin wall (it places both again on a resize).
  var wall = document.getElementById('need-coin-overlay');
  if (wall) ['left', 'top', 'width', 'height'].forEach(function (k) { card.style[k] = wall.style[k]; });
  document.body.appendChild(card);
  (card.querySelector('.net-code-host') || card.querySelector('.net-act')).focus();
}

// This page's own way of being opened (?app for an own-icon app, from=, cabinet=), kept across the reloads pairing makes:
// iOS counts a page with a referrer as not an app, and would drop the app's look.
function pageUrl(path, params) {
  var q = new URLSearchParams(location.search);
  ['seat', 'table', 'friend', 'mode'].forEach(function (k) { q.delete(k); });
  for (var k in params) q.set(k, params[k]);
  var s = q.toString().replace(/(^|&)app=(&|$)/, '$1app$2');
  return path + (s ? '?' + s : '');
}
function joinUrl(code) {
  return location.href.split(/[?#]/)[0] + '?seat=2&mode=code&table=' + encodeURIComponent(code);
}
function inGameApp() {
  return new URLSearchParams(location.search).has('app') || (typeof blipAppMode === 'function' && blipAppMode());
}
function guestCodeRetryUrl() {
  return inGameApp() ? pageUrl(location.pathname, { friend: 1 }) : '../lobby.html?mode=code';
}

function pageMatch() {
  var q = new URLSearchParams(location.search);
  var seat = Number(q.get('seat')), code = (q.get('table') || '').toUpperCase();
  var mode = q.get('mode') === 'code' ? 'code' : 'beep';
  var game = typeof blipGameFromPath === 'function' && blipGameFromPath(location.pathname);
  if ((seat !== 1 && seat !== 2) || !game || !game.net) return null;
  if ((code && !validCode(code)) || (mode === 'code' && seat === 2 && !code)) {
    // Broken/missing code in a lobby link: open Play with a friend instead of failing silently.
    if (mode === 'code') {
      playWithFriend(game.slug);
      var errEl = document.querySelector('#net-card .net-code-err');
      if (errEl) errEl.textContent = code ? codeError(code) : "Enter your friend's 4-letter code!";
      var inp = document.querySelector('#net-card .net-code-input');
      if (inp) inp.focus();
    }
    return null;
  }
  document.documentElement.setAttribute('data-net', seat === 1 ? 'host' : 'guest');
  document.documentElement.setAttribute('data-net-mode', mode);
  var isCode = mode === 'code';
  var headTitle = isCode ? 'LOBBY' : 'BLIP-BEEP';
  var card = document.createElement('div');
  card.id = 'net-card';
  card.innerHTML = '<div class="net-panel net-term"><div class="net-head">' + headTitle + '</div>' +
    (isCode ? '<div class="net-token-box"><span class="net-token" aria-label="Lobby code"></span><button type="button" class="net-copy">📋 Copy link</button><a class="net-sms" hidden>💬 SMS</a><button type="button" class="net-share" hidden>📤 Share</button></div>' : '') +
    '<div class="net-msg"></div>' +
    '<div class="net-sub"></div>' +
    (isCode ? '<div class="net-dots" aria-hidden="true"><i></i><i></i><i></i></div>' : '<canvas class="net-scope" width="240" height="44" aria-hidden="true"></canvas>') +
    '<div class="net-buttons"><button type="button" class="net-act" hidden></button>' +
    '<a class="net-code-other" href="' + guestCodeRetryUrl() + '" hidden>🎟️ Try another code</a>' +
    '<a class="net-alt" hidden></a>' +
    '<a class="net-wifi" href="../wifi.html" hidden></a>' +
    '<button type="button" class="net-leave">Leave</button></div></div>';
  card.dataset.seat = seat;
  card.dataset.mode = mode;
  card.querySelector('.net-wifi').textContent = WIFI_LABEL;
  document.body.appendChild(card);
  function leave() {
    try { if (match) match.close(); } catch (e) {}
    location.href = pageUrl(location.pathname, {});   // the same game, on this device alone
  }
  card.querySelector('.net-leave').addEventListener('click', leave);
  var msg = card.querySelector('.net-msg'), sub = card.querySelector('.net-sub'), act = card.querySelector('.net-act'), head = card.querySelector('.net-head');
  var wifi = card.querySelector('.net-wifi'), alt = card.querySelector('.net-alt'), otherCode = card.querySelector('.net-code-other');
  function words(w) {
    card.classList.toggle('visible', !!w);
    if (!w) return;
    msg.textContent = w[0];
    sub.textContent = w[1];
  }
  function offerBeepAlt(showAlt, focusAlt) {
    var on = !!(showAlt && canBeep());
    alt.hidden = !on;
    if (!on) return;
    alt.textContent = '🔊 Switch to Blip-Beep';
    alt.href = pageUrl(location.pathname, { seat: seat });
    if (focusAlt) alt.focus();
  }
  if (!root.RTCPeerConnection || (isCode ? !RelaySignal : !root.BlipBeep)) {
    document.documentElement.setAttribute('data-net-status', 'unsupported');
    card.classList.add('trouble');
    head.textContent = '⚠️ ' + headTitle;
    words(isCode ? CODE_WORDS['check-unsupported'] : NO_LINK);
    // Only offer Blip-Beep when the browser actually supports WebRTC (RTCPeerConnection + BlipBeep).
    offerBeepAlt(isCode, false);
    return null;
  }

  var handed = null;
  if (isCode) {
    handed = seat === 2 ? takeCodeHandOff(game.slug, code) : null;
    if (handed) code = handed.code;
    if (seat === 1 && !code) {
      code = tableCode(cryptoRandom);
      try { history.replaceState(null, '', pageUrl(location.pathname, { seat: 1, mode: 'code', table: code })); } catch (e) {}
    }
    var tokenEl = card.querySelector('.net-token'), copyBtn = card.querySelector('.net-copy'), smsBtn = card.querySelector('.net-sms'), shareBtn = card.querySelector('.net-share');
    var inviteUrl = joinUrl(code);
    var inviteText = 'Join my ' + game.name + ' game on BLIP! Code: ' + code;
    renderTiles(tokenEl, code);
    copyBtn.addEventListener('click', function () {
      var done = function () {
        copyBtn.textContent = '🙌 Copied!';
        setTimeout(function () { copyBtn.textContent = '📋 Copy link'; }, 1600);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(inviteUrl).then(done, done);
      else done();
    });
    if (smsBtn && seat === 1) {
      smsBtn.hidden = false;
      smsBtn.href = 'sms:?&body=' + encodeURIComponent(inviteText + '\n' + inviteUrl);
    }
    if (shareBtn && typeof navigator.share === 'function' && seat === 1) {
      shareBtn.hidden = false;
      shareBtn.addEventListener('click', function () {
        navigator.share({
          title: 'Play ' + game.name + ' on BLIP!',
          text: inviteText,
          url: inviteUrl
        }).catch(function () {});
      });
    }
  } else {
    handed = seat === 2 ? takeHandOff(game.slug, code) : null;
    if (handed) code = handed.code;
    if (seat === 1 && !code) code = tableCode(cryptoRandom);
  }

  var ready = null, match = null, signal = null, precheckFailed = null, leftPage = false;
  var leaveTimer = null, flash = null, lastCue = null, hushed = false, hintTimer = null, micWhy = null;
  var scope = card.querySelector('.net-scope');
  var tokenBox = card.querySelector('.net-token-box');
  // Hold game load until we have a code (guest beep) or pre-flight WebRTC check passes (code mode).
  if (!code || (isCode && checkLobby)) root.blipNetReady = new Promise(function (r) { ready = r; });

  // The card's sounds are the blip-beep signature itself (BlipBeep.sound): heard it, linked, your friend left.
  var CUES = { heard: 'pair', playing: 'linked', left: 'leave' };
  function cue(s) {
    var kind = CUES[s], ctx = signal && signal.ctx;
    if (!kind || kind === lastCue) return;
    lastCue = kind;
    (BlipNet.cues = BlipNet.cues || []).push(kind);
    if (!ctx || !root.BlipBeep || !BlipBeep.sound || ctx.state !== 'running') return;
    var pcm = BlipBeep.sound(kind, ctx.sampleRate), buf = ctx.createBuffer(1, pcm.length, ctx.sampleRate), src = ctx.createBufferSource();
    buf.getChannelData(0).set(pcm);
    src.buffer = buf;
    src.connect(typeof blipOut === 'function' ? blipOut(ctx) : ctx.destination);
    src.start();
  }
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
    if (isCode || on === hushed || typeof Howler === 'undefined' || !Howler.volume) return;
    hushed = on;
    Howler.volume(on ? 0 : 1);
    document.documentElement.toggleAttribute('data-net-hush', on);
  }
  function showPrecheck() {
    if (tokenBox) tokenBox.hidden = true;
    wifi.hidden = true;
    if (otherCode) otherCode.hidden = true;
    if (precheckFailed) {
      card.classList.add('trouble');
      card.classList.remove('pairing');
      head.textContent = '⚠️ ' + headTitle;
      words(checkWords(precheckFailed));
      act.hidden = false;
      act.textContent = '🔄 Try again';
      offerBeepAlt(true, true);
      wifi.hidden = !(precheckFailed === 'noice' || precheckFailed === 'norelay');
    } else {
      card.classList.remove('trouble');
      card.classList.add('pairing');
      head.textContent = headTitle;
      words([seat === 1 ? 'Starting game…' : 'Joining…', 'Checking connection…']);
      act.hidden = true;
      alt.hidden = true;
    }
  }
  function showCode(s, st) {
    var connectingKey = seat === 1 ? 'host-connecting' : 'guest-connecting';
    var ckey = st;
    if (st === 'connecting') ckey = connectingKey;
    else if (st === 'waiting') {
      ckey = seat === 1 ? 'host-waiting' : 'guest-waiting';
      if (seat === 2 && s === 'looking') {
        var leftC = T.hint - (Date.now() - signal.since);
        if (leftC <= 0) ckey = 'guest-quiet';
        else if (!hintTimer) hintTimer = setTimeout(function () { hintTimer = null; show(); }, leftC + 50);
      }
    }
    var saidC = null;
    if (s === 'looking' || !s) {
      saidC = CODE_WORDS[ckey] || CODE_WORDS[connectingKey];
      if (ckey === 'guest-quiet' && code) saidC = ['No game found for ' + code + ' yet', saidC[1]];
    } else {
      var rkey = (s === 'blocked' && match.why === 'webrtc') ? 'relay-webrtc' : 'relay-' + s;
      saidC = CODE_WORDS[rkey] || WORDS[s] || null;
    }
    if (handed && saidC && !ENDS[s] && s !== 'waiting') saidC = [picked(game.name), saidC[1]];
    var sigTrouble = (s === 'looking' || !s) && (st === 'offline' || st === 'idle');
    var trouble = sigTrouble || s === 'blocked' || s === 'unheard' || s === 'mismatch' || s === 'busy' || s === 'desync';
    card.classList.toggle('trouble', trouble);
    head.textContent = trouble ? '⚠️ ' + headTitle : headTitle;
    words(saidC);
    wifi.hidden = !(s === 'blocked' && match.why !== 'webrtc');
    act.hidden = !trouble;
    act.textContent = (s === 'looking' && st === 'idle') ? '🎮 Start again'
      : s === 'mismatch' ? '🔄 Reload'
      : s === 'busy' ? (seat === 1 ? '🎮 New game' : '🎟️ Enter a code')
      : s === 'desync' ? '🔄 Play again'
      : '🔄 Try again';
    if (otherCode) otherCode.hidden = !(seat === 2 && (ckey === 'guest-quiet' || s === 'unheard'));
    offerBeepAlt(sigTrouble || s === 'blocked' || s === 'unheard' || s === 'slow' || ckey === 'guest-quiet', false);
    if (tokenBox) tokenBox.hidden = !!(ENDS[s] || s === 'waiting' || s === 'moving' || st === 'offline');
    card.classList.toggle('pairing', !trouble && (st === 'connecting' || st === 'waiting' || st === 'heard' || s === 'connecting' || s === 'slow' || s === 'redialing'));
  }
  function showBeep(s, st) {
    var idle = st === 'idle' || st === 'nomic' || st === 'nonet';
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
    if (handed && said && !ENDS[s]) said = [picked(game.name), said[1]];
    words(said);
    wifi.hidden = !WIFI_HELP[key];
    var showCodeAlt = !!(RelaySignal && (key === 'blocked' || key === 'blocked-networks'));
    alt.hidden = !showCodeAlt;
    if (showCodeAlt) {
      alt.textContent = '🎮 Start a game with a code';
      alt.href = seat === 1 ? pageUrl(location.pathname, { seat: 1, mode: 'code', table: tableCode(cryptoRandom) }) : guestCodeRetryUrl();
    }
    act.hidden = !(s === 'looking' && idle);
    act.textContent = seat === 1 ? '🔊 Send the beep' : signal.pending ? '🙌 Answer' : '👂 Catch the beep';
    card.classList.toggle('pairing', st === 'checking' || st === 'beeping' || st === 'listening' || st === 'heard' || s === 'connecting' || s === 'redialing');
    if (scope && card.classList.contains('visible') && !scope.live) {
      scope.live = true;
      drawScope(scope, signal, function () { return (scope.live = card.classList.contains('visible') && !card.classList.contains('linked')); });
    }
  }
  function show() {
    if (!match || !signal) return showPrecheck();
    var s = match.status, st = signal.state;
    if (s === 'playing') {
      if (!flash) {
        words([WORDS.playing[0], seat === 1 ? 'Press Start!' : game.slug === 'rally' ? 'Your friend presses Start'
          : 'Your friend presses Start, then hit a button to join']);
        card.classList.add('linked');
        card.classList.remove('pairing');
        match.linkMs().then(function (ms) { if (ms !== null && card.classList.contains('linked')) head.textContent = headTitle + ' \u00b7 ' + ms + ' MS'; });
        flash = setTimeout(function () { card.classList.remove('linked'); head.textContent = headTitle; if (match.status === 'playing') words(null); }, 3500);
      }
      act.hidden = true;
      wifi.hidden = true;
      alt.hidden = true;
      if (otherCode) otherCode.hidden = true;
      card.classList.remove('trouble');
      hush(false);
      return;
    }
    clearTimeout(flash); flash = null; card.classList.remove('linked');
    if (isCode) showCode(s, st); else showBeep(s, st);
  }

  function startSession() {
    if (leftPage || match) return;
    signal = isCode
      ? RelaySignal({
          seat: seat, app: game.slug, code: code, namespace: LOBBY_NS,
          onCode: function (heardCode) { match.code = heardCode; if (ready) ready(); },
          onOther: function (offer) {
            if (handOffCode(offer)) {
              match.close();
              location.replace(pageUrl('../' + offer.game + '/index.html', { table: offer.code, seat: 2, mode: 'code' }));
            }
          }
        })
      : BeepSignal(seat, game.slug, code || null, function (heardCode) {
          match.code = heardCode;
          if (ready) ready();
        }, function (r, bytes) {
          if (handOff(r, bytes)) { match.close(); location.replace(pageUrl('../' + r.game + '/index.html', { table: r.code, seat: 2 })); }
        });
    if (handed) signal.hand(isCode ? handed : handed.bytes);
    match = Match({
      code: code || null, seat: seat, game: game.slug, signal: signal, build: buildId(),
      onStatus: function (s) {
        document.documentElement.setAttribute('data-net-status', s);
        cue(s);
        show();
        var autoLeave = isCode ? s === 'left' : (ENDS[s] && s !== 'blocked' && s !== 'unheard');
        if (autoLeave && !leaveTimer) leaveTimer = setTimeout(leave, T.leave);
      }
    });
    signal.onState = function (s) {
      document.documentElement.setAttribute(isCode ? 'data-net-relay' : 'data-net-sound', s);
      if (s === 'heard') cue(s);
      micWhy = null;
      if (!isCode && s === 'nomic') micTrouble().then(function (why) { if (signal.state === 'nomic') { micWhy = why; show(); } });
      show();
    };
    document.documentElement.setAttribute(isCode ? 'data-net-relay' : 'data-net-sound', signal.state);
    root.blipNetMatch = match;
    seatCoins(match);
    if (isCode && ready) { ready(); ready = null; }
    show();
    if (!isCode) signal.auto();
  }

  function runPrecheck(fresh) {
    precheckFailed = null;
    document.documentElement.setAttribute('data-net-relay', 'checking');
    show();
    safeCheckLobby(fresh).then(function (res) {
      if (leftPage) return;
      if (res.ok) startSession();
      else {
        precheckFailed = res.reason || 'norelay';
        document.documentElement.setAttribute('data-net-status', 'blocked');
        document.documentElement.setAttribute('data-net-relay', 'offline');
        show();
      }
    });
  }

  act.addEventListener('click', function () {
    if (isCode && !match) { runPrecheck(true); return; }
    if (isCode && match && ENDS[match.status]) {
      if (match.status === 'busy' || match.status === 'desync') {
        location.href = seat === 1
          ? pageUrl(location.pathname, { seat: 1, mode: 'code', table: tableCode(cryptoRandom) })
          : guestCodeRetryUrl();
        return;
      }
      location.reload();
      return;
    }
    if (signal) signal.begin();
  });

  // The screen stays on while pairing and playing (a phone that locks drops the link); asked again on coming back.
  var lock = null;
  function wake() {
    if (lock || document.visibilityState !== 'visible' || !navigator.wakeLock || (match && ENDS[match.status])) return;
    navigator.wakeLock.request('screen').then(function (l) { lock = l; l.addEventListener('release', function () { lock = null; }); }, function () {});
  }
  document.addEventListener('visibilitychange', wake);
  act.addEventListener('click', wake);
  wake();
  window.addEventListener('pagehide', function () { leftPage = true; if (match) match.close(); if (lock) lock.release(); });

  if (isCode && checkLobby) runPrecheck(false);
  else startSession();
  return match;
}

// ---- The lobby (lobby.html): Lobby code mode and Blip-Beep mode ----

function lobby() {
  var page = document.querySelector('.lobby');
  var q = new URLSearchParams(location.search);
  var games = Object.keys(root.BLIP_GAMES || {}).filter(function (slug) { return BLIP_GAMES[slug].net; });
  var pickedSlug = q.get('game');
  var arcadeLink = page.querySelector('.lobby-arcade-link');
  if (arcadeLink && typeof blipFrontend === 'function' && blipFrontend() === 'home') {
    arcadeLink.href = 'home.html';
    arcadeLink.textContent = 'home screen';
  }
  var beepHost = page.querySelector('.lobby-beep-host') || page.querySelector('.lobby-host');

  if (beepHost) {
    games.forEach(function (slug) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'lobby-game';
      b.dataset.game = slug;
      b.textContent = BLIP_GAMES[slug].name;
      b.style.setProperty('--accent', BLIP_GAMES[slug].accent);
      b.addEventListener('click', function () { location.href = slug + '/index.html?seat=1'; });
      // Come from a game's Play with a friend: that game first, lit.
      if (slug === pickedSlug) { b.classList.add('picked'); beepHost.prepend(b); } else beepHost.appendChild(b);
    });
  }

  // ---- Blip-Beep (audio) mode ----
  var listen = page.querySelector('.lobby-listen'), scope = page.querySelector('.net-scope');
  var beepNote = page.querySelector('.lobby-beep-note') || page.querySelector('.lobby-note');
  var LOBBY_WORDS = { idle: '', checking: 'Checking the Wi-Fi…', listening: 'Catching… now send the beep on the other device',
    heard: 'Got it! 🙌 Linking up…', nomic: "Can't hear a thing. Allow the mic and tap again",
    nonet: "No Wi-Fi here. Join your friend's Wi-Fi, or share Wi-Fi from a phone" };
  var beepSignal = BeepSignal(2, null, null, null, function (r, bytes) {
    if (!handOff(r, bytes)) return;
    beepSignal.close();
    location.href = r.game + '/index.html?table=' + r.code + '&seat=2';
  });
  beepSignal.onState = function (s) {
    if (beepNote) beepNote.textContent = LOBBY_WORDS[s] || '';
    page.setAttribute('data-beep', s);
    if (listen) listen.hidden = s === 'listening' || s === 'heard' || s === 'checking';
  };
  if (listen) {
    listen.addEventListener('click', function () {
      beepSignal.begin();
      if (scope && !scope.live) { scope.live = true; drawScope(scope, beepSignal, function () { return true; }); }
    });
  }

  // ---- Lobby code (4-letter token) mode ----
  var codeForm = page.querySelector('.lobby-code-form');
  var codeInput = page.querySelector('.lobby-code-input');
  var codeNote = page.querySelector('.lobby-code-note');
  var codeJoinBtn = page.querySelector('.lobby-join');
  var codeSignal = null, codeHint = null, joinSeq = 0;
  function stopCodeLookup() {
    joinSeq++;
    clearTimeout(codeHint); codeHint = null;
    if (codeSignal) { codeSignal.close(); codeSignal = null; }
    page.removeAttribute('data-relay');
    if (codeJoinBtn) codeJoinBtn.disabled = false;
  }
  if (codeForm && codeInput && RelaySignal) {
    wireCodeInput(codeInput, codeNote);
    codeForm.addEventListener('submit', function (e) {
      e.preventDefault();
      var code = cleanCode(codeInput.value), why = codeError(codeInput.value);
      if (why) {
        if (codeNote) codeNote.textContent = why;
        codeInput.focus();
        return;
      }
      stopCodeLookup();
      var mySeq = ++joinSeq;
      if (codeJoinBtn) codeJoinBtn.disabled = true;
      if (codeNote) codeNote.textContent = 'Checking…';
      // Verify WebRTC server connectivity before trying to join a friend's code.
      var check = (lastHealth && !lastHealth.ok) ? runHealthCheck(true) : (healthPromise || runHealthCheck(false));
      Promise.resolve(check).then(function (res) {
        if (mySeq !== joinSeq) return;
        if (codeJoinBtn) codeJoinBtn.disabled = false;
        if (res && !res.ok) {
          if (codeNote) codeNote.textContent = '';
          showLobbyAlert(res.reason);
          if (useBeepBtn && !useBeepBtn.hidden) useBeepBtn.focus();
          return;
        }
        if (codeNote) codeNote.textContent = 'Looking for ' + code + '… 👀';
        page.setAttribute('data-relay', 'connecting');
        codeSignal = RelaySignal({
          seat: 2, app: null, code: code, namespace: LOBBY_NS,
          onOther: function (offer) {
            if (!handOffCode(offer)) return;
            stopCodeLookup();
            if (codeNote) codeNote.textContent = 'Found ' + BLIP_GAMES[offer.game].name + '! Jumping in… 🚀';
            location.href = offer.game + '/index.html?table=' + offer.code + '&seat=2&mode=code';
          }
        });
        codeSignal.onState = function (s) {
          page.setAttribute('data-relay', s);
          if (s === 'connecting' && codeNote) codeNote.textContent = 'Knocking on the door… ✨';
          else if (s === 'waiting' && codeNote) {
            codeNote.textContent = 'Looking for ' + code + '… 👀';
            clearTimeout(codeHint);
            codeHint = setTimeout(function () {
              if (codeSignal && codeSignal.state === 'waiting' && codeNote) {
                codeNote.textContent = 'Still looking for ' + code + '… did your friend start a game?';
              }
            }, T.hint);
          } else if (s === 'offline' && codeNote) {
            clearTimeout(codeHint);
            codeNote.textContent = "⚠️ Can't connect right now — use Blip-Beep instead!";
            showLobbyAlert('norelay');
          }
        };
        codeSignal.begin();
      });
    });
  }

  // ---- Lobby health probe (Game lobby is default; Blip-Beep is offered only as a fallback when WebRTC fails) ----
  var healthEl = page.querySelector('.lobby-health');
  var alertBox = page.querySelector('.lobby-alert');
  var alertMsg = page.querySelector('.lobby-alert-msg');
  var alertSub = page.querySelector('.lobby-alert-sub');
  var useBeepBtn = page.querySelector('.lobby-use-beep');
  var beepToggleRow = page.querySelector('.lobby-beep-link-row');
  var beepToggleBtn = page.querySelector('.lobby-beep-toggle');
  var useCodeBtn = page.querySelector('.lobby-use-code');
  var recheckBtn = page.querySelector('.lobby-recheck');
  var lastHealth = null, healthPromise = null;

  function syncBeepToggle() {
    if (!beepToggleRow) return;
    var alertVisible = alertBox && !alertBox.hidden;
    beepToggleRow.hidden = !canBeep() || !!alertVisible;
  }
  function showLobbyAlert(reason) {
    if (!alertBox) return;
    var w = checkWords(reason);
    if (alertMsg) alertMsg.textContent = '⚠️ ' + w[0];
    if (alertSub) alertSub.textContent = w[1];
    if (useBeepBtn) useBeepBtn.hidden = !canBeep();
    page.setAttribute('data-lobby-health', 'down');
    var inCode = page.getAttribute('data-mode') !== 'beep';
    alertBox.hidden = !inCode;
    if (healthEl) healthEl.hidden = true;
    syncBeepToggle();
  }
  function clearLobbyAlert(ready) {
    if (alertBox) alertBox.hidden = true;
    if (ready) {
      page.setAttribute('data-lobby-health', 'ok');
      var inCode = page.getAttribute('data-mode') !== 'beep';
      if (healthEl) { healthEl.textContent = '🟢 Ready!'; healthEl.hidden = !inCode; }
    }
    syncBeepToggle();
  }
  function runHealthCheck(fresh) {
    if (!checkLobby || !RelaySignal) return Promise.resolve({ ok: true });
    var showWait = setTimeout(function () {
      if (healthEl && !alertBox.hidden) return;
      if (healthEl && page.getAttribute('data-lobby-health') !== 'ok') {
        healthEl.textContent = 'Checking…';
        healthEl.hidden = false;
      }
    }, 400);
    healthPromise = safeCheckLobby(fresh).then(function (res) {
      clearTimeout(showWait);
      lastHealth = res;
      if (res.ok) clearLobbyAlert(true);
      else showLobbyAlert(res.reason);
      return res;
    });
    return healthPromise;
  }
  if (useBeepBtn) useBeepBtn.addEventListener('click', function () { setMode('beep'); });
  if (beepToggleBtn) beepToggleBtn.addEventListener('click', function () { setMode('beep'); if (listen && !listen.hidden) listen.focus(); });
  if (useCodeBtn) useCodeBtn.addEventListener('click', function () { setMode('code'); });
  if (recheckBtn) recheckBtn.addEventListener('click', function () {
    if (alertBox) alertBox.hidden = true;
    if (healthEl) { healthEl.textContent = 'Checking…'; healthEl.hidden = false; }
    runHealthCheck(true);
  });

  // ---- Mode switching (code by default; beep on fallback or ?mode=beep) ----
  var panels = page.querySelectorAll('.lobby-panel');
  function setMode(m) {
    if (m === 'code' && !RelaySignal) m = 'beep';
    if (m !== 'code' && m !== 'beep') m = RelaySignal ? 'code' : 'beep';
    if (m === 'code') beepSignal.quiet();
    else stopCodeLookup();
    page.setAttribute('data-mode', m);
    var healthState = page.getAttribute('data-lobby-health');
    if (alertBox) alertBox.hidden = !(m === 'code' && healthState === 'down');
    if (healthEl) healthEl.hidden = !(m === 'code' && healthState === 'ok');
    if (m === 'code' && !healthState) runHealthCheck(false);
    if (useCodeBtn) useCodeBtn.hidden = !RelaySignal;
    syncBeepToggle();
    panels.forEach(function (p) { p.hidden = p.dataset.panel !== m; });
  }
  var wantMode = q.get('mode') === 'beep' ? 'beep' : (q.get('mode') === 'code' ? 'code' : (RelaySignal ? 'code' : 'beep'));
  if (panels.length) setMode(wantMode);

  window.addEventListener('pagehide', function () { beepSignal.close(); stopCodeLookup(); });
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

Object.assign(BlipNet, { playWithFriend: playWithFriend, WORDS: WORDS, BEEP_WORDS: BEEP_WORDS, CODE_WORDS: CODE_WORDS, WIFI_HELP: WIFI_HELP, codeError: codeError });
if (typeof document !== 'undefined' && document.documentElement && document.documentElement.classList.contains('game-page')) {
  root.blipNetMatch = pageMatch();
  // Come by Play with a friend on the arcade (or the coin wall): the choice is up at once.
  if (!root.blipNetMatch && !document.getElementById('net-card') && new URLSearchParams(location.search).has('friend') && typeof blipGameFromPath === 'function') {
    var friendGame = blipGameFromPath(location.pathname);
    if (friendGame) playWithFriend(friendGame.slug);
  }
}
if (typeof document !== 'undefined' && document.querySelector && document.querySelector('.lobby')) {
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', lobby); else lobby();
}
}());
