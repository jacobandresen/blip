/* Two devices, one game (issue #107): the blip-beep, the link, and the page around a match.
 *
 * A match is two pages running the same game in lockstep (crates/blip/src/net.rs); this file carries its bytes.
 * There is no server of any kind: the devices pair by sound (blip_beep.js). The host beeps its WebRTC offer, the
 * guest beeps its answer, and play goes straight between the two over the local network (host candidates only).
 *
 * window.BlipNet holds the pure parts for the unit tests. A game page opened as ?seat=1 (the host; ?table=CODE picks
 * its code) or ?seat=2 (the guest) plays a match (window.blipNetMatch). Tests shorten its waits with
 * window.blipNetTimes and carry its beeps through window.blipBeepTap.
 */
(function () {
'use strict';
var root = typeof window !== 'undefined' ? window : globalThis;

// ---- Codes and seeds ----
// ---- Codes and seeds ----

// Table codes skip letters a player could misread: B/8, G/6, I/1, O/0, Q, S/5, U/V, Z/2.
var LETTERS = 'ACDEFHJKLMNPRTWXY';
function tableCode(random) {
  random = random || Math.random;
  var s = '';
  for (var i = 0; i < 4; i++) s += LETTERS[Math.floor(random() * LETTERS.length) % LETTERS.length];
  return s;
}
function validCode(code) { return typeof code === 'string' && /^[ACDEFHJKLMNPRTWXY]{4}$/.test(code); }
// The match's random numbers: FNV-1a of the code, the same on both devices before they have met.
function seedFor(code) {
  var h = 0x811c9dc5;
  for (var i = 0; i < code.length; i++) { h ^= code.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
  return h >>> 0;
}

function hex(buf) { return Array.from(new Uint8Array(buf), function (b) { return (b < 16 ? '0' : '') + b.toString(16); }).join(''); }
function randomId() { return hex(root.crypto.getRandomValues(new Uint8Array(8))); }
function cryptoRandom() { return root.crypto.getRandomValues(new Uint32Array(1))[0] / 4294967296; }

// ---- Timings (ms); tests shorten them through window.blipNetTimes ----

var T = Object.assign({
  gather: 2500,       // longest wait for ICE candidates before an offer or answer goes
  slow: 8000,         // still connecting: perhaps a network that keeps devices apart
  giveUp: 30000,      // a link that never comes: say so
  quiet: 2500,        // no play from the peer: it is waiting (a hidden tab, a stall)
  gone: 12000,        // no word at all from the peer, on top of giveUp (mending by sound takes beeps): it has left
  redial: 4000,       // a dropped connection gets this long to come back by itself before it is beeped again
  beat: 1000,         // the heartbeat that shows a device is still there while its game waits
  leave: 8000,        // an ended match's card stays up this long before the page goes back
  beepFor: 120000,    // a host beeps this long for a guest, then waits for a tap
  heard: 20000,       // an offer heard on another page is still answered this long after
  tries: 3,           // links that fail after an answer is heard before the network is named
  unheard: 40000,     // a guest whose answer brings no link and no offer again for this long says so (two beep cycles)
  answerAfter: 2500,  // a guest answers within this, at random: two listeners rarely answer over each other
  hint: 20000         // a listener that has heard nothing this long is told what the other device should do
}, root.blipNetTimes || {});

// ---- The Wi-Fi check ----
//
// Two devices play over the network they share, so each needs an address on one. WebRTC names this device's own
// addresses without asking anyone: none (no Wi-Fi, flight mode) and there is nothing to beep. Whether the Wi-Fi lets
// the two devices reach each other only the link itself can tell: that is the handshake after the beeps, and a network
// that keeps devices apart is named then (blocked).
function wifiCheck() {
  if (!root.RTCPeerConnection) return Promise.resolve(0);
  var pc = new RTCPeerConnection({ iceServers: [] });
  pc.createDataChannel('check');
  return pc.createOffer().then(function (o) { return pc.setLocalDescription(o); })
    .then(function () {
      return new Promise(function (resolve) {
        if (pc.iceGatheringState === 'complete') return resolve();
        var t = setTimeout(resolve, T.gather);
        pc.addEventListener('icegatheringstatechange', function () { if (pc.iceGatheringState === 'complete') { clearTimeout(t); resolve(); } });
      });
    })
    .then(function () {
      var sdp = pc.localDescription.sdp;
      if (root.blipNetMangle) sdp = root.blipNetMangle(sdp);
      pc.close();
      return (sdp.match(/^a=candidate:\S+ \d+ udp \d+ \S+ \d+ typ host/gim) || []).length;
    }, function () { pc.close(); return 0; });
}

// ---- The blip-beep: the offer and the answer as sound (blip_beep.js) ----
//
// Turn by turn: the host beeps its offer, then keeps quiet long enough for an answer; the guest answers each offer it
// hears. Each device hears its own beeps too, and passes over its own kind. `game` null listens for any game (the
// lobby); an offer for another game goes to onOther.

var HANDOFF = 'blip-beep-heard';
function BeepSignal(seat, game, code, onCode, onOther) {
  var host = seat === 1, beep = root.BlipBeep, deliver = null, early = [];
  var ctx = null, stream = null, node = null, source = null, listener = null, analyser = null, closed = false;
  var mine = null, mineRe = 0, timer = null, answerTimer = null, since = 0, state = 'idle', pending = null, onState = function () {};
  var yielded = false, otherHostAt = 0;
  function tell(s) { if (s !== state) { state = s; onState(s); } }
  function scope() {
    if (!analyser && ctx) { analyser = ctx.createAnalyser(); analyser.fftSize = 1024; }
    return analyser;
  }
  function play(bytes) {
    if (!ctx || closed) return 0;
    var pcm = beep.encode(bytes, ctx.sampleRate), buf = ctx.createBuffer(1, pcm.length, ctx.sampleRate);
    buf.getChannelData(0).set(pcm);
    var src = ctx.createBufferSource(), gain = ctx.createGain();
    gain.gain.value = 0.9;
    src.buffer = buf; src.connect(gain); gain.connect(ctx.destination); gain.connect(scope());
    src.start();
    if (root.blipBeepTap) root.blipBeepTap(pcm, ctx.sampleRate);   // tests carry the sound to the other devices
    return pcm.length / ctx.sampleRate;
  }
  // The host's turn: its offer, then quiet for the answer (gathering, then a beep of the same length).
  function offerLoop() {
    clearTimeout(timer);
    if (closed || !mine || state !== 'beeping') return;
    if (Date.now() - since > T.beepFor) { quiet(); return tell('idle'); }   // nobody came: a tap starts again
    var took = play(mine);
    // Quiet for the answer (gathering, a moment, its beep), and a random while more, so two hosts in one room drift
    // apart instead of beeping over each other for ever.
    timer = setTimeout(offerLoop, (2 * took + 3 + 2 * took * Math.random()) * 1000);
  }
  // Another table's offer was on the air: its answer comes next, so the air is left to it.
  function yieldAir() {
    var took = beep.seconds(mine ? mine.length : 90);
    clearTimeout(timer);
    timer = setTimeout(offerLoop, (3 * took + 3 + took * Math.random()) * 1000);
  }
  function same(a, b) {
    if (!a || !b || a.length !== b.length) return false;
    for (var i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
    return true;
  }
  function smaller(a, b) {
    for (var i = 0; i < Math.min(a.length, b.length); i++) if (a[i] !== b[i]) return a[i] < b[i];
    return a.length < b.length;
  }
  function give(msg) { if (deliver) deliver(msg); else early.push(msg); }
  function heard(bytes) {
    if (closed) return;
    var r = beep.expand(bytes);
    if (!r || same(bytes, mine)) return;   // our own beep, heard back
    if (host && r.kind === 'offer') {
      if (state === 'beeping' && r.code !== code) {
        yieldAir();
        // Both devices beeping the same game: neither listens, so neither pairs. Told for a while (redrawn after).
        if (r.game === game) { otherHostAt = Date.now(); onState(state); setTimeout(function () { onState(state); }, T.hint); }
      }
      return;
    }
    if (!host && r.kind === 'offer' && r.game !== game) { if (!code && onOther) onOther(r, bytes); return; }
    if (r.game !== game) return;
    if (host && r.kind === 'answer' && r.code === code && r.re === mineRe && state === 'beeping') {
      clearTimeout(timer);
      tell('heard');
      give({ t: 'answer', sdp: r.sdp, re: r.re });
    } else if (!host && r.kind === 'offer' && (!code || r.code === code)) {
      if (!code) { code = r.code; if (onCode) onCode(code); }
      tell('heard');
      give({ t: 'offer', sdp: r.sdp, re: r.re, key: Array.from(bytes).join() });
    } else if (!host && r.kind === 'answer' && code && r.code === code) {
      // Another device answered this table's offer before ours went: ours stays unsaid.
      if (answerTimer) { clearTimeout(answerTimer); answerTimer = null; give({ t: 'rival', re: r.re }); }
      // Both answers went out: both guests would knock at the host with the offer's keys and spoil each other's link.
      // Each heard the other's, so both settle it the same way: the smaller answer stays, the other yields, and answers
      // the next offer late enough to hear the winner's first.
      else if (mine && r.re === mineRe && smaller(bytes, mine)) { yielded = true; give({ t: 'rival', re: r.re }); }
    }
  }
  function listen() {
    var md = navigator.mediaDevices;
    if (!md || !md.getUserMedia) return Promise.reject(new Error('no microphone'));
    return md.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false } }).then(function (s) {
      if (closed) { s.getTracks().forEach(function (t) { t.stop(); }); return; }
      if (stream) stream.getTracks().forEach(function (t) { t.stop(); });   // two taps: keep one microphone
      stream = s;
      listener = beep.Listener(ctx.sampleRate, heard);
      source = ctx.createMediaStreamSource(s);
      node = ctx.createScriptProcessor(4096, 1, 1);
      node.onaudioprocess = function (e) { if (!closed && listener) listener.push(e.inputBuffer.getChannelData(0).slice()); };
      source.connect(node);
      source.connect(scope());
      node.connect(ctx.destination);   // a processor runs only when it leads somewhere; it writes silence
      // A microphone taken away (another app, a revoked permission) says so instead of hearing nothing for ever.
      s.getAudioTracks().forEach(function (t) { t.onended = function () { if (stream === s && !closed) { quiet(); tell('nomic'); } }; });
    });
  }
  function quiet() {
    clearTimeout(timer); clearTimeout(answerTimer);
    if (node) { node.onaudioprocess = null; node.disconnect(); }
    if (source) source.disconnect();
    if (stream) stream.getTracks().forEach(function (t) { t.onended = null; t.stop(); });
    node = source = stream = listener = null;
  }
  // Sound stopped by the system (a call, another app): resumed if it may be; if not, a tap starts it again.
  function watch() {
    ctx.onstatechange = function () {
      if (closed || !ctx || ctx.state === 'running' || ctx.state === 'closed') return;
      if (state !== 'beeping' && state !== 'listening') return;
      ctx.resume().catch(function () {});
      setTimeout(function () {
        if (!closed && ctx && ctx.state !== 'running' && (state === 'beeping' || state === 'listening')) { quiet(); tell('idle'); }
      }, 1000);
    };
  }
  function begin() {
    if (closed || state === 'beeping' || state === 'listening' || state === 'heard' || state === 'checking') return;
    var AC = root.AudioContext || root.webkitAudioContext;
    if (!AC || !beep) return tell('nomic');
    if (!ctx) { ctx = new AC(); watch(); }
    if (ctx.resume) ctx.resume().catch(function () {});
    tell('checking');
    wifiCheck().then(function (addresses) {
      if (closed) return Promise.reject(null);
      if (!addresses) { tell('nonet'); return Promise.reject(null); }
      since = Date.now();
      tell(host ? 'beeping' : 'listening');
      return stream ? null : listen();
    }).then(function () {
      if (closed) return;
      if (pending) { var p = pending; pending = null; heard(p); }
      if (host) offerLoop();
    }, function (e) { if (e && !closed) tell('nomic'); });
  }
  return {
    get state() { return state; },
    get since() { return since; },
    get otherHost() { return host && state === 'beeping' && Date.now() - otherHostAt < T.hint; },
    set onState(f) { onState = f; },
    get pending() { return !!pending; },
    get analyser() { return analyser; },
    get ctx() { return ctx; },
    start: function (onMessage) { deliver = onMessage; early.splice(0).forEach(onMessage); },
    // An offer heard on another page (the lobby, another game's page): answered as soon as sound may play.
    hand: function (bytes) { if (!host) pending = bytes; },
    // From a tap: sound needs one to start, and the microphone may ask.
    begin: begin,
    // Without a tap: when this page may already play sound (a tap on the page before), it starts at once.
    auto: function () {
      var AC = root.AudioContext || root.webkitAudioContext;
      if (!AC || !beep || ctx || closed) return;
      ctx = new AC();
      watch();
      var go = function () { if (ctx && ctx.state === 'running' && state === 'idle') begin(); };
      if (ctx.resume) ctx.resume().then(go, function () {});
      setTimeout(go, 0);
    },
    send: function (msg) {
      if (closed || (msg.t !== 'offer' && msg.t !== 'answer')) return;
      var bytes = beep.compact(msg.sdp, msg.t, code || '', game || '', msg.re);
      if (!bytes || bytes.length > beep.MAX_DATA) return tell('toolong');
      mine = bytes; mineRe = msg.re;
      if (!host) {
        clearTimeout(answerTimer);
        var after = Math.random() * T.answerAfter + (yielded ? T.answerAfter + beep.seconds(bytes.length) * 1000 + 1000 : 0);
        yielded = false;
        answerTimer = setTimeout(function () { answerTimer = null; if (!closed) play(bytes); }, after);
        return;
      }
      if (!ctx || state === 'idle' || state === 'nomic' || state === 'nonet' || state === 'checking' || state === 'toolong') return;   // waits
      // A new offer while beeping goes at once; after a pairing (a dropped link) a moment first, for the guest's
      // microphone to come back on.
      var again = state !== 'beeping';
      tell('beeping');
      since = Date.now();
      clearTimeout(timer);
      timer = setTimeout(offerLoop, again ? 1500 : 0);
    },
    // Playing, the microphone is off (and its light); a link to mend by sound turns it on again.
    quiet: quiet,
    wake: function () { if (ctx && !stream && !closed && state !== 'nomic') listen().catch(function () { tell('nomic'); }); },
    close: function () {
      if (closed) return;
      closed = true;
      quiet();
      if (ctx) ctx.close().catch(function () {});
    }
  };
}

// ---- The match ----

var MAX_PACKET = 512, MAX_INBOX = 512, MAX_SDP = 12000, MAX_CTL = 2048;

// A page's wasm, by its bytes: two devices play together only on the same build.
function buildId() {
  if (root.blipNetBuild) return Promise.resolve(root.blipNetBuild);
  return fetch('index.wasm').then(function (r) { return r.arrayBuffer(); })
    .then(function (b) { return root.crypto.subtle.digest('SHA-256', b); })
    .then(function (h) { return hex(h).slice(0, 16); }, function () { return 'unknown'; });
}

// Statuses: looking (beeping or listening), connecting, slow, playing, waiting (peer paused), redialing, and the ends:
// left, blocked (the network keeps them apart), unheard (no link came of the beeps), mismatch, busy (the other device
// is already in a match with another page), desync.
var ENDS = { left: 1, blocked: 1, unheard: 1, mismatch: 1, busy: 1, desync: 1 };

function Match(opts) {
  var host = opts.seat === 1, me = randomId(), game = opts.game, build = null, code = opts.code, signal = opts.signal;
  var pc = null, ctl = null, play = null, everPlayed = false, status = '', ended = false, peerSession = null;
  var inbox = [], heardAt = 0, playedAt = 0, dialAt = 0, mendAt = 0, refused = 0, fails = 0;
  var redialTimer = null, beat = null, greeted = false;
  var offerId = 0, lastOffer = null, lastAnswer = null, lastRe = 0;
  var onStatus = opts.onStatus || function () {};

  function set(s, detail) {
    if (ended || s === status) return;
    status = s;
    if (ENDS[s]) { ended = true; stop(); }
    onStatus(s, detail);
  }
  function stop() {
    clearTimeout(redialTimer); clearInterval(beat);
    if (ctl && ctl.readyState === 'open') { try { ctl.send(JSON.stringify({ t: 'bye' })); } catch (e) {} }
    signal.close();
    var c = pc;
    // A moment for the goodbye to leave before the link goes.
    if (c) setTimeout(function () { try { c.close(); } catch (e) {} }, 200);
  }
  function linked() { return !!(ctl && ctl.readyState === 'open' && greeted); }

  // What the beeps carry: offers (to the guest) and answers (to the host).
  function onSignal(msg) {
    if (msg.t === 'rival') msg.sdp = '';
    if (ended || typeof msg.sdp !== 'string' || msg.sdp.length > MAX_SDP) return;
    if (!host && msg.t === 'offer') {
      if (linked()) return;   // a match under way: an offer now is an echo, or a recording played back
      var alive = pc && pc.connectionState !== 'failed' && pc.connectionState !== 'closed';
      if (msg.key === lastOffer && alive) {
        // The host missed our answer, or we are still making it.
        if (lastAnswer) { dialAt = Date.now(); signal.send({ t: 'answer', sdp: lastAnswer, re: msg.re }); }
        return;
      }
      lastOffer = msg.key;
      lastRe = msg.re;
      lastAnswer = null;
      answer(msg.sdp, msg.re);
    } else if (!host && msg.t === 'rival') {
      if (linked() || !lastOffer || msg.re !== lastRe) return;
      // Another device answered the same offer: we leave the host to it (and stop knocking at its address).
      if (pc) { try { pc.close(); } catch (e) {} }
      pc = ctl = play = null;
      lastOffer = lastAnswer = null;
      set(everPlayed ? 'redialing' : 'looking');
    } else if (host && msg.t === 'answer') {
      if (msg.re !== offerId || !pc || pc.signalingState !== 'have-local-offer') return;
      dialAt = Date.now();
      if (!everPlayed) set('connecting');
      pc.setRemoteDescription({ type: 'answer', sdp: msg.sdp }).catch(function () { redial(); });
    }
  }

  function connection() {
    if (pc) { try { pc.close(); } catch (e) {} }
    // No server to ask: the devices' own addresses are the way.
    var c = new RTCPeerConnection({ iceServers: [] });
    pc = c;
    // Negotiated channels open on both sides without another round of signalling. Play is unordered and never
    // resent: a late input is useless, and every packet repeats the last eight anyway.
    greeted = false;
    ctl = c.createDataChannel('ctl', { negotiated: true, id: 0, ordered: true });
    play = c.createDataChannel('play', { negotiated: true, id: 1, ordered: false, maxRetransmits: 0 });
    play.binaryType = 'arraybuffer';
    ctl.onopen = function () { if (pc === c) ctl.send(JSON.stringify({ t: 'hi', session: me, build: build, game: game, seat: opts.seat })); };
    ctl.onmessage = function (e) { if (pc === c) onCtl(e.data); };
    // The peer's side of the link went: our own state can take a while to say so.
    ctl.onclose = function () { if (pc === c && !ended) { clearTimeout(redialTimer); redialTimer = setTimeout(function () { if (pc === c) redial(); }, 300); } };
    play.onmessage = function (e) {
      if (pc !== c || !(e.data instanceof ArrayBuffer) || e.data.byteLength > MAX_PACKET || !e.data.byteLength) { refused++; return; }
      heardAt = playedAt = Date.now();
      inbox.push(new Uint8Array(e.data));
      if (inbox.length > MAX_INBOX) inbox.shift();
    };
    c.onconnectionstatechange = function () {
      if (pc !== c) return;
      var s = c.connectionState;
      if (s === 'failed') redial();
      else if (s === 'disconnected') {
        clearTimeout(redialTimer);
        redialTimer = setTimeout(function () { if (pc === c && c.connectionState !== 'connected') redial(); }, T.redial);
      }
    };
    return c;
  }
  function gathered(c) {
    return new Promise(function (resolve) {
      if (c.iceGatheringState === 'complete') return resolve();
      var t = setTimeout(resolve, T.gather);
      c.addEventListener('icegatheringstatechange', function () {
        if (c.iceGatheringState === 'complete') { clearTimeout(t); resolve(); }
      });
    });
  }
  function offer() {
    var c = connection(), id = 1 + Math.floor(cryptoRandom() * 65535);
    offerId = id;
    dialAt = 0;   // the clock starts when the answer is heard: until then the host is waiting for its guest
    c.createOffer().then(function (o) { return c.setLocalDescription(o); })
      .then(function () { return gathered(c); })
      .then(function () { if (pc === c && !ended) signal.send({ t: 'offer', sdp: mangle(c.localDescription.sdp), re: id }); })
      .catch(function () {});
  }
  function answer(sdp, re) {
    var c = connection();
    dialAt = Date.now();
    if (!everPlayed) set('connecting');
    c.setRemoteDescription({ type: 'offer', sdp: sdp })
      .then(function () { return c.createAnswer(); })
      .then(function (a) { return c.setLocalDescription(a); })
      .then(function () { return gathered(c); })
      .then(function () {
        if (pc !== c || ended) return;
        lastAnswer = mangle(c.localDescription.sdp);
        signal.send({ t: 'answer', sdp: lastAnswer, re: re });
      })
      .catch(function () { if (pc === c) { lastOffer = null; set(everPlayed ? 'redialing' : 'looking'); } });
  }
  // A dropped link: the game simply waits (lockstep), and the devices pair again by sound.
  function redial() {
    if (ended) return;
    if (pc) { try { pc.close(); } catch (e) {} }
    pc = ctl = play = null;
    greeted = false;
    // A host whose answered offers keep failing names the network rather than beeping on for ever.
    if (host && !everPlayed && dialAt && ++fails >= T.tries) return set('blocked');
    // Noticing a dead link can take seconds: the time to mend it by beep counts from here.
    if (everPlayed && status !== 'redialing') mendAt = Date.now();
    set(everPlayed ? 'redialing' : host ? 'looking' : 'connecting');
    signal.wake();
    if (host) offer();
  }
  // Tests rewrite what a device says about itself (window.blipNetMangle), to play a network that drops it.
  function mangle(sdp) { return root.blipNetMangle ? root.blipNetMangle(sdp) : sdp; }

  function onCtl(data) {
    if (typeof data !== 'string' || data.length > MAX_CTL) { refused++; return; }
    var m;
    try { m = JSON.parse(data); } catch (e) { refused++; return; }
    if (!m || typeof m.t !== 'string') { refused++; return; }
    heardAt = Date.now();
    if (m.t === 'hi') {
      // One greeting per link: the peer must be the same game and build, in the other seat, and after a drop the
      // same page as before.
      if (greeted) { refused++; return; }
      if (m.build !== build || m.game !== game) return set('mismatch');
      if (m.seat !== (host ? 2 : 1)) { refused++; return; }
      if (peerSession && m.session !== peerSession) {
        // Another page where our partner was (a reload): a match can't be picked up there. It is told, and its link
        // goes; we wait on for our own.
        refused++;
        try { ctl.send(JSON.stringify({ t: 'nope' })); } catch (e) {}
        return;
      }
      greeted = true;
      peerSession = m.session;
      everPlayed = true;
      fails = 0;
      signal.quiet();
      dialAt = 0;
      playedAt = Date.now();
      set('playing');
    } else if (m.t === 'bye') {
      set('left');
    } else if (m.t === 'nope') {
      set('busy');
    }
  }

  // Liveness: our heartbeat, and the peer's play and word.
  function watchdog() {
    if (ended) return;
    var now = Date.now();
    if (ctl && ctl.readyState === 'open') { try { ctl.send(JSON.stringify({ t: 'beat' })); } catch (e) {} }
    if (everPlayed) {
      if (now - (status === 'redialing' ? Math.max(heardAt, mendAt) : heardAt) > T.gone + T.giveUp) return set('left');
      if (status === 'playing' && now - playedAt > T.quiet) set('waiting');
      else if (status === 'waiting' && now - playedAt <= T.quiet) set('playing');
      else if (status === 'redialing' && linked()) set('playing');
    } else if (dialAt) {
      var waited = now - dialAt;
      // A host whose answered offer never became a link (its guest gone mid-handshake, or a network between them)
      // beeps again; redial names the network once that has failed often enough.
      if (host && waited > T.giveUp) return redial();
      if (!host && waited > T.unheard) return set('unheard');
      if (waited > T.slow && status === 'connecting') set('slow');
    }
  }

  buildId().then(function (id) {
    build = id;
    if (ended) return;
    set('looking');
    signal.start(onSignal);
    if (host) offer();
    beat = setInterval(watchdog, T.beat);
  });

  return {
    seat: opts.seat,
    get code() { return code; },
    set code(c) { if (!code && validCode(c)) code = c; },
    get seed() { return code ? seedFor(code) : 0; },
    get status() { return status; },
    get refused() { return refused; },
    send: function (bytes) {
      if (!play || play.readyState !== 'open' || bytes.length > MAX_PACKET || play.bufferedAmount > 65536) return;
      try { play.send(bytes); } catch (e) {}
    },
    recv: function () { return inbox.shift() || null; },
    report: function (kind, a, b) {
      if (kind === 1) { this.tick = a; this.refusedByGame = b; }
      if (kind === 2) set('desync', a);
      // For tests: how many checksums both devices found the same, and ours by tick (the last minute's).
      if (kind === 3) { this.agreed = a; this.sums[this.tick] = b >>> 0; delete this.sums[this.tick - 3600]; }
    },
    tick: 0,
    refusedByGame: 0,
    agreed: 0,
    sums: {},
    // For tests: the link as it is, and a drop that is not a goodbye.
    debug: {
      ctl: function () { return ctl; }, play: function () { return play; }, pc: function () { return pc; },
      offerId: function () { return offerId; }, signal: function () { return signal; },
      drop: function () { if (pc) { try { pc.close(); } catch (e) {} } redial(); }
    },
    // The link's round trip in ms (null before there is one).
    linkMs: function () {
      if (!pc || !pc.getStats) return Promise.resolve(null);
      return pc.getStats().then(function (stats) {
        var ms = null;
        stats.forEach(function (r) {
          if (r.type === 'candidate-pair' && r.state === 'succeeded' && r.nominated && typeof r.currentRoundTripTime === 'number') ms = Math.max(1, Math.round(r.currentRoundTripTime * 1000));
        });
        return ms;
      }, function () { return null; });
    },
    // A match under way holds the kiosk's idle return; a table waiting for a guest does not.
    busy: function () {
      if (ended) return false;
      // Jacking in counts as play too: the kiosk does not walk away from two people pairing.
      var st = signal.state;
      return everPlayed || status === 'connecting' || status === 'slow' || st === 'beeping' || st === 'listening' || st === 'heard' || st === 'checking';
    },
    end: function () { set('left'); },
    close: function () { set('left'); }
  };
}

// ---- The game page: the bridge to the game, the status card, the coins ----

var WORDS = {
  playing: ['JACKED IN', ''],
  connecting: ['JACKING IN', 'HANDSHAKE'],
  slow: ['STILL JACKING IN', 'BOTH ON ONE WI-FI?'],
  waiting: ['WAITING FOR THE OTHER PLAYER', ''],
  redialing: ['SIGNAL LOST', 'JACKING IN AGAIN: HOLD THE DEVICES CLOSE'],
  left: ['THE OTHER PLAYER LEFT', ''],
  blocked: ['THIS WI-FI KEEPS DEVICES APART', 'BOTH ON ONE WI-FI, NO GUEST MODE OR VPN'],
  unheard: ['NO LINK TO THE OTHER DEVICE', 'BRING THEM CLOSE, ON ONE WI-FI, AND JACK IN AGAIN'],
  mismatch: ['THE OTHER DEVICE HAS ANOTHER VERSION', 'RELOAD BOTH PAGES'],
  busy: ['THE OTHER DEVICE IS IN ANOTHER MATCH', 'JACK IN ANEW ON BOTH'],
  desync: ['OUT OF STEP: THE MATCH ENDED', '']
};
// While looking, the card tells the beep's own state.
var BEEP_WORDS = {
  'host-idle': ['JACK IN', 'TAP BEEP, THEN LISTEN ON THE OTHER DEVICE'],
  'guest-idle': ['JACK IN', 'TAP LISTEN, THEN BEEP ON THE OTHER DEVICE'],
  'guest-answer': ['SIGNAL HEARD', 'TAP ANSWER'],
  checking: ['JACKING IN', 'CHECKING THE WI-FI'],
  nonet: ['NO WI-FI', 'JOIN THE SAME WI-FI AS THE OTHER DEVICE, THEN TAP AGAIN'],
  beeping: ['JACKING IN', 'BEEPING: HOLD THE DEVICES CLOSE'],
  listening: ['JACKING IN', 'LISTENING: HOLD THE DEVICES CLOSE'],
  heard: ['SIGNAL HEARD', 'HANDSHAKE'],
  nomic: ['NO MICROPHONE', 'ALLOW IT AND TAP AGAIN'],
  // Both devices beep: one has to listen.
  twohosts: ['BOTH DEVICES ARE BEEPING', 'ON ONE: LEAVE, THEN JACK IN AND LISTEN'],
  // Listening a while, and nothing.
  quiet: ['NOTHING HEARD YET', 'TAP BEEP: HOST ON THE OTHER DEVICE, ITS SOUND UP'],
  toolong: ['THIS DEVICE CAN\'T BEEP ITS ADDRESS', 'TRY ANOTHER WI-FI']
};
var NO_LINK = ['THIS BROWSER CAN\'T JACK IN', 'TRY ANOTHER BROWSER'];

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

// The beep on a little oscilloscope, while the card shows it.
function drawScope(canvas, signal, live) {
  var g = canvas.getContext && canvas.getContext('2d'), data = null;
  if (!g) return;
  (function frame() {
    if (!live()) return;
    var a = signal.analyser, w = canvas.width, h = canvas.height;
    g.fillStyle = 'rgba(2,10,4,0.45)';
    g.fillRect(0, 0, w, h);
    g.strokeStyle = '#3dff7a';
    g.lineWidth = 2;
    g.beginPath();
    if (a) {
      if (!data || data.length !== a.fftSize) data = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(data);
      for (var x = 0; x < w; x++) {
        var y = h / 2 - data[Math.floor(x * data.length / w)] * h * 0.9;
        if (x) g.lineTo(x, y); else g.moveTo(x, y);
      }
    } else { g.moveTo(0, h / 2); g.lineTo(w, h / 2); }
    g.stroke();
    requestAnimationFrame(frame);
  }());
}

/** JACK IN on a game's own page: this device beeps (hosts) or listens (joins), for this game. */
function jackIn(slug) {
  var game = root.BLIP_GAMES && BLIP_GAMES[slug];
  if (!game || !game.net || document.getElementById('net-card')) return;
  var card = document.createElement('div');
  card.id = 'net-card';
  card.className = 'visible jack-choice';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-modal', 'true');   // Escape is BACK here, not the way out of the game
  card.innerHTML = '<div class="net-panel net-term"><div class="net-head">BLIP-BEEP</div><div class="net-msg"></div>' +
    '<div class="net-sub">BOTH ON ONE WI-FI. ONE DEVICE BEEPS, THE OTHER LISTENS</div><div class="net-buttons">' +
    '<button type="button" class="net-act" data-seat="1">BEEP: HOST</button><button type="button" class="net-act" data-seat="2">LISTEN: JOIN</button>' +
    '<button type="button" class="net-leave">BACK</button></div></div>';
  card.querySelector('.net-msg').textContent = 'JACK IN: ' + game.name;
  card.querySelectorAll('.net-act').forEach(function (b) {
    b.addEventListener('click', function () { location.href = '../' + slug + '/index.html?seat=' + b.dataset.seat; });
  });
  // Escape is BACK, for a keyboard or a pad's back button.
  card.addEventListener('keydown', function (e) { if (e.key === 'Escape') { e.stopPropagation(); card.querySelector('.net-leave').click(); } });
  card.querySelector('.net-leave').addEventListener('click', function () {
    card.remove();
    if (new URLSearchParams(location.search).has('jack')) history.replaceState(null, '', location.pathname);
  });
  // On the screen, where game.js placed the coin wall (it places both again on a resize).
  var wall = document.getElementById('need-coin-overlay');
  if (wall) ['left', 'top', 'width', 'height'].forEach(function (k) { card.style[k] = wall.style[k]; });
  document.body.appendChild(card);
  card.querySelector('.net-act').focus();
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
    '<div class="net-buttons"><button type="button" class="net-act" hidden></button><button type="button" class="net-leave">LEAVE</button></div></div>';
  document.body.appendChild(card);
  function leave() {
    try { if (match) match.close(); } catch (e) {}
    location.href = location.pathname;   // the same game, on this device alone
  }
  card.querySelector('.net-leave').addEventListener('click', leave);
  var msg = card.querySelector('.net-msg'), sub = card.querySelector('.net-sub'), act = card.querySelector('.net-act'), head = card.querySelector('.net-head');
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
    if (handOff(r, bytes)) { match.close(); location.replace('../' + r.game + '/index.html?table=' + r.code + '&seat=2'); }
  });
  if (handed) signal.hand(handed.bytes);
  // The game starts from the table's seed: a guest without the code waits for the offer before loading it.
  if (!code) root.blipNetReady = new Promise(function (r) { ready = r; });
  act.addEventListener('click', function () { signal.begin(); });
  var leaveTimer = null, flash = null;
  match = Match({
    code: code || null, seat: seat, game: game.slug, signal: signal,
    onStatus: function (s) {
      document.documentElement.setAttribute('data-net-status', s);
      show();
      if (ENDS[s] && !leaveTimer) leaveTimer = setTimeout(leave, T.leave);
    }
  });
  signal.onState = function (s) { document.documentElement.setAttribute('data-net-sound', s); show(); };
  document.documentElement.setAttribute('data-net-sound', signal.state);
  var scope = card.querySelector('.net-scope');
  // The game's own music and effects are off while jacking in: a listener's own speaker drowns the beep it is
  // listening for (beep.test: music as loud as the beep stops it).
  var hushed = false, hintTimer = null;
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
      // A moment of JACKED IN, then the game.
      if (!flash) {
        // Nobody picks "two players" in a match: the host starts, and the guest joins as player two (Rally's serve
        // starts both).
        words(['JACKED IN', seat === 1 ? 'PRESS START' : game.slug === 'rally' ? 'THE HOST PRESSES START'
          : 'THE HOST PRESSES START; THEN PRESS A BUTTON TO JOIN']);
        card.classList.add('jacked');
        card.classList.remove('jacking');
        // The Wi-Fi as the link found it: the time there and back between the two devices.
        match.linkMs().then(function (ms) { if (ms !== null && card.classList.contains('jacked')) head.textContent = 'BLIP-BEEP \u00b7 LINK ' + ms + ' MS'; });
        flash = setTimeout(function () { card.classList.remove('jacked'); head.textContent = 'BLIP-BEEP'; if (match.status === 'playing') words(null); }, 3500);
      }
      act.hidden = true;
      hush(false);
      return;
    }
    clearTimeout(flash); flash = null; card.classList.remove('jacked');
    hush(!ENDS[s] && (st === 'checking' || st === 'beeping' || st === 'listening' || st === 'heard' || s === 'connecting' || s === 'slow' || s === 'redialing'));
    var key = st === 'idle' ? (seat === 1 ? 'host-idle' : signal.pending ? 'guest-answer' : 'guest-idle') : st;
    if (signal.otherHost) key = 'twohosts';
    if (st === 'listening' && s === 'looking') {
      var left = T.hint - (Date.now() - signal.since);
      if (left <= 0) key = 'quiet';
      else if (!hintTimer) hintTimer = setTimeout(function () { hintTimer = null; show(); }, left + 50);
    }
    words(s === 'looking' ? BEEP_WORDS[key] : WORDS[s] || null);
    act.hidden = !(s === 'looking' && idle);
    act.textContent = seat === 1 ? 'BEEP' : signal.pending ? 'ANSWER' : 'LISTEN';
    card.classList.toggle('jacking', st === 'checking' || st === 'beeping' || st === 'listening' || st === 'heard' || s === 'connecting' || s === 'redialing');
    if (card.classList.contains('visible') && !scope.live) {
      scope.live = true;
      drawScope(scope, signal, function () { return (scope.live = card.classList.contains('visible') && !card.classList.contains('jacked')); });
    }
  }
  show();
  window.addEventListener('pagehide', function () { match.close(); });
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
    // Come from a game's JACK IN: that game first, lit.
    if (slug === new URLSearchParams(location.search).get('game')) { b.classList.add('picked'); hostList.prepend(b); } else hostList.appendChild(b);
  });
  var listen = page.querySelector('.lobby-listen'), scope = page.querySelector('.net-scope');
  var LOBBY_WORDS = { idle: '', checking: 'CHECKING THE WI-FI', listening: 'LISTENING: TAP BEEP ON THE OTHER DEVICE',
    heard: 'SIGNAL HEARD: JACKING IN', nomic: 'NO MICROPHONE: ALLOW IT AND TAP AGAIN', nonet: 'NO WI-FI: JOIN THE SAME WI-FI AS THE OTHER DEVICE' };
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

// Called by game.js's register_plugin: the game's five calls into the match.
function plug(env) {
  var m = root.blipNetMatch;
  env.blip_net_seat = function () { return m ? m.seat : 0; };
  env.blip_net_seed = function () { return m ? m.seed : 0; };
  env.blip_net_send = function (ptr, len) { if (m) m.send(new Uint8Array(root.wasm_memory.buffer, ptr, len).slice()); };
  env.blip_net_recv = function (ptr, cap) {
    var p = m && m.recv();
    if (!p) return 0;
    if (p.length > cap) return 0;
    new Uint8Array(root.wasm_memory.buffer, ptr, p.length).set(p);
    return p.length;
  };
  env.blip_net_report = function (kind, a, b) { if (m) m.report(kind, a, b); };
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

var BlipNet = { jackIn: jackIn,
  tableCode: tableCode, validCode: validCode, seedFor: seedFor, BeepSignal: BeepSignal, wifiCheck: wifiCheck, Match: Match, plug: plug,
  WORDS: WORDS, BEEP_WORDS: BEEP_WORDS, ENDS: ENDS, T: T
};
root.BlipNet = BlipNet;
if (typeof document !== 'undefined' && document.documentElement && document.documentElement.classList.contains('game-page')) {
  root.blipNetMatch = pageMatch();
  if (root.blipNetMatch) seatCoins(root.blipNetMatch);
  // Come by the arcade's JACK IN (or the coin wall's): the choice is up at once.
  else if (new URLSearchParams(location.search).has('jack') && typeof blipGameFromPath === 'function') {
    var jackGame = blipGameFromPath(location.pathname);
    if (jackGame) jackIn(jackGame.slug);
  }
}
if (typeof document !== 'undefined' && document.querySelector && document.querySelector('.lobby')) {
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', lobby); else lobby();
}
}());
