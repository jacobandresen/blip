/* The game page: the bridge to the game's wasm, and the page around it (input comes through blip-deck.js's BlipController).
 * Deferred: it runs once the page is parsed, after mq_js_bundle.js and before index.wasm loads. */

// ---- The bridge ---- Wires Rust (wasm) FFI imports to the page's callbacks below.

register_plugin = function (importObject) {
    var drawNames=['glDrawElements','glDrawArrays','glDrawElementsInstanced','glDrawArraysInstanced'],draws={},ready=false;
    drawNames.forEach(function(name){
        var original=importObject.env[name];if(typeof original!=='function')return;draws[name]=original;
        importObject.env[name]=function(){
            var result=original.apply(this,arguments),count=arguments[name.indexOf('Arrays')>=0?2:1];
            if(!ready&&count>0&&gl.getParameter(gl.FRAMEBUFFER_BINDING)===null){
                ready=true;Object.keys(draws).forEach(function(key){importObject.env[key]=draws[key];});
                requestAnimationFrame(window.blipCanvasReady);
            }
            return result;
        };
    });
    importObject.env.blip_spend_coin = function () { window.blipSpendCoin(); };
    importObject.env.blip_set_mode = function (mode) { window.blipSetMode(mode); };
    importObject.env.blip_paddles = function (left, right) {
        if (typeof window.blipPaddles === 'function') {
            window.blipPaddles(left, right);
        }
    };
    importObject.env.blip_game_over = function (score) { window.blipGameOver(score); };
    importObject.env.blip_high_score = function () { return window.blipHighScore(); };
    importObject.env.blip_board = function (at) { return window.blipBoard(at); };
    importObject.env.blip_keep_board = function (at, value) { window.blipKeepBoard(at, value); };
    importObject.env.blip_goal = function (which) { return window.blipGoal(which); };
    // Touch play: is a finger down in this slot, and where, as a
    // fraction of the canvas (axis 0 = x, 1 = y).
    importObject.env.blip_touch_down = function (slot) {
        return typeof window.blipTouchDown === 'function' ? window.blipTouchDown(slot) | 0 : 0;
    };
    importObject.env.blip_touch_pos = function (slot, axis) {
        return typeof window.blipTouchPos === 'function' ? +window.blipTouchPos(slot, axis) : 0;
    };
    // A game opened as an app (home screen, its own icon) draws a clean,
    // modern picture: no CRT, and at the screen's full pixel density, so
    // the pixels are scaled up sharp rather than shrunk and blurred.
    var clean = document.documentElement.hasAttribute('data-appstyle');
    importObject.env.blip_crt = function () { return clean ? 0 : 1; };
    importObject.env.blip_glitch = function () { return clean ? 0 : 1; };
    var setupCanvas = importObject.env.setup_canvas_size;
    if ((clean || blipPhone()) && typeof setupCanvas === 'function') {
        importObject.env.setup_canvas_size = function () { return setupCanvas.call(this, true); };
    }
    importObject.env.blip_picture = function (w, h) {
        window.blipPicture = { w: w, h: h };
        window.dispatchEvent(new Event('blip-picture'));
    };
    // What the player holds: 0 a keyboard, 1 the deck's pad or stick, 2 the
    // touch surface. A title screen words its prompts by it.
    importObject.env.blip_controls = function () {
        var root = document.documentElement;
        if (root.hasAttribute('data-touch')) return 2;
        return root.hasAttribute('data-has-touch') ? 1 : 0;
    };
    importObject.env.blip_ai_level = function () { return window.blipAiLevel; };
    importObject.env.blip_keep_ai_level = function (level) { window.blipKeepAiLevel(level); };
    importObject.env.blip_haptic = function () {
        if (typeof window.blipHaptic === 'function') window.blipHaptic();
    };
    // A two-device match (friend.js); without one the game plays alone.
    // blip-net missing (offline before it was cached): the five calls say "no match".
    if (window.BlipNet) window.BlipNet.plug(importObject.env, function () { return window.blipNetMatch || null; }, function () { return wasm_memory; });
    else ['blip_net_seat', 'blip_net_seed', 'blip_net_send', 'blip_net_recv', 'blip_net_report'].forEach(function (k) { importObject.env[k] = function () { return 0; }; });
};

miniquad_add_plugin({ register_plugin: register_plugin });

(function () {
'use strict';

// Every touch here is the game's but one on a link, a button or a card: iOS would show its magnifier or, from the
// screen's side, swipe back to the page before.
document.addEventListener('touchstart', function (e) { if (!onPageControl(e) && e.cancelable) e.preventDefault(); }, { passive: false });
/** Whether an event is on something of the page's own, not the game's. */
function onPageControl(e) {
  return e.target.closest && e.target.closest('a, button, input, textarea, #need-coin-overlay, #net-card, #controls-card, #install-sheet, #blip-share-modal, .swipe-hint');
}

// The vendored runtime reports its failures with alert(), a dialog nobody
// at a kiosk can dismiss. They go to the console instead.
window.alert = function (msg) { try { console.error('[blip] ' + msg); } catch (e) {} };

// ---- Pause ---- The games have no pause of their own. In app mode the
// controls card stops the game as an app's menus do: the
// runtime's frame callback (named `animation`) is held back and the sound
// suspended. The engine caps a frame at 0.1s, so play resumes without a jump.
(function () {
  var paused = false, held = [];
  var raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = function (cb) {
    if (paused && cb && cb.name === 'animation') { held.push(cb); return -1; }
    return raf(cb);
  };
  window.blipPause = function (on) {
    on = !!on;
    if (on === paused) return;
    paused = on;
    document.documentElement.toggleAttribute('data-paused', on);
    try {
      if (Howler.ctx) { if (on) Howler.ctx.suspend(); else Howler.ctx.resume(); }
    } catch (e) {}
    if (window.BlipController && on) window.BlipController.releaseAll();
    if (!on) window.blipFrame();
  };
  /** One frame of a paused game: a screen of another size is blank until it is drawn. */
  window.blipFrame = function () { var q = held; held = []; q.forEach(function (cb) { raf(cb); }); };
}());

var TOPBAR_H   = 56;
var MARQUEE_H  = 94;
var GAME = blipGameFromPath(location.pathname);
var FRAME_PAD  = 14; // matches the cabinet screen's inset below the arcade

var loader    = document.getElementById('loader');
var barInner  = document.getElementById('bar-inner');
var statusEl  = document.getElementById('status');
var canvas    = document.getElementById('glcanvas');
var overlay   = document.getElementById('need-coin-overlay');
// Launched from the home screen or the game's own icon: no coins at all.
var FREE_PLAY = blipFreePlay();

updateCoinsHud();

function leaveGame() {
  location.href = blipFrontendUrl();
}

var returningToCabinet = false;
function returnToCabinet(event) {
  if (event && (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey)) return;
  if (event) event.preventDefault();
  if (returningToCabinet) return;
  returningToCabinet = true;
  var departure = { slug:GAME && GAME.slug, at:Date.now() };
  if (blipAppMode()) {
    // The game's own app has nowhere else to go: back to its title.
  } else if (blipFrontend() === 'home' && document.documentElement.hasAttribute('data-appstyle')) {
    try { sessionStorage.setItem('blip-home-return', JSON.stringify(departure)); } catch (e) {}
    // The page fades to its launch screen first, where the Home Screen's window picks it up and closes into the icon:
    // a cut straight to that black window was the one jump on the way home.
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
      var shade = document.body.appendChild(Object.assign(document.createElement('div'), { className: 'launch-fade leave-fade' }));
      var gone = false, go = function () { if (!gone) { gone = true; location.href = blipFrontendUrl(); } };
      shade.addEventListener('animationend', go, { once: true });
      setTimeout(go, 600);
      return;
    }
  } else {
    try { departure.frame = canvas.toDataURL('image/png'); } catch (e) {}
    var screen = document.getElementById('arcade-bezel').getBoundingClientRect();
    departure.screen = { x:screen.left, y:screen.top, w:screen.width, h:screen.height };
    // The canvas the frame was taken from: the arcade's walk back starts with that picture on it.
    var drawn = canvas.getBoundingClientRect();
    departure.picture = { x:drawn.left, y:drawn.top, w:drawn.width, h:drawn.height };
    departure.native = blipNativePageTransitions();
    try { sessionStorage.setItem('blip-cabinet-return', JSON.stringify(departure)); } catch (e) {}
  }
  location.href = blipFrontendUrl();
}

// ---- Per-game marquee + cabinet accent ----
// Built here rather than in each game's HTML.
(function () {
  var game = GAME;
  if (!game) return;
  document.documentElement.style.setProperty('--cab', game.accent);
  // In the arcade the page is the machine up close, in its own colours (blip.css).
  if (!document.documentElement.hasAttribute('data-appstyle'))
    document.documentElement.setAttribute('data-machine', game.slug);
  var bar = document.createElement('div');
  bar.id = 'marquee-bar';
  bar.className = 'jukebox-marquee';
  bar.dataset.machine = game.slug;
  var sign = document.createElement('a');
  sign.href=blipFrontendUrl();sign.title=blipAppMode()?'Back to the title':'Return to the '+({home:'home screen',cabinet:'cabinet'}[blipFrontend()]);
  sign.id = 'marquee-name';
  sign.setAttribute('aria-label', game.name);
  sign.dataset.title = game.name.charAt(0) + game.name.slice(1).toLowerCase();
  showBest(sign);
  // An app's launch screen shows its icon while the game loads.
  document.documentElement.style.setProperty('--app-icon', 'url("' + new URL('icon-512.png?v=37', location.href).href + '")');
  // The cabinet's own marquee (blip.css), as it stands in the arcade: the same machine.
  sign.classList.add('machine-marquee');
  sign.appendChild(Object.assign(document.createElement('b'), { className: 'machine-marquee-name', textContent: game.name }));
  bar.append(sign);
  document.body.insertBefore(bar, document.body.firstChild);
  // Play with a friend, where nobody misses it (hidden in a match: blip.css).
  if (game.net) {
    var tab = Object.assign(document.createElement('a'), { className: 'friend-tab', href: '?friend=1' });
    tab.innerHTML = '<svg viewBox="0 0 10 6" shape-rendering="crispEdges" aria-hidden="true"><path fill="currentColor" d="M1 0h2v2H1zM0 2h4v4H0zM7 0h2v2H7zM6 2h4v4H6z"/></svg><span>Play with a friend</span>';
    tab.setAttribute('aria-label', 'Play with a friend');
    tab.addEventListener('click', function (e) { if (window.BlipNet) { e.preventDefault(); BlipNet.playWithFriend(game.slug); } });
    document.body.appendChild(tab);
  }
  rememberGame(game);
  sign.addEventListener('click', returnToCabinet);
  document.querySelector('.blip-logo').addEventListener('click', returnToCabinet);
  // An app's way back: "< Home" where the logo stands. A game in its own app has nowhere to go back to.
  if (document.documentElement.hasAttribute('data-appstyle') && !blipAppMode()) {
    var back = document.createElement('a');
    back.className = 'app-back';
    back.href = blipFrontendUrl();
    back.innerHTML = '<svg viewBox="0 0 12 20" aria-hidden="true"><path d="M10 2 2 10l8 8" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/></svg>Home';
    back.addEventListener('click', returnToCabinet);
    document.body.appendChild(back);
  }
}());

// A kiosk nobody is playing goes back to the cabinet: in fullscreen, two
// minutes without a key, a touch or a pad press (deck and gamepad arrive as
// key events on the canvas).
(function () {
  var IDLE_MS = 120000, last = Date.now();
  function poke() { last = Date.now(); }
  ['keydown', 'pointerdown', 'pointermove', 'touchstart'].forEach(function (ev) {
    window.addEventListener(ev, poke, { capture: true, passive: true });
  });
  // A finger held still sends nothing more, but it is still playing.
  var down = 0;
  window.addEventListener('pointerdown', function () { down++; }, { capture: true, passive: true });
  ['pointerup', 'pointercancel'].forEach(function (ev) {
    window.addEventListener(ev, function () { down = Math.max(0, down - 1); }, { capture: true, passive: true });
  });
  // However it got there, a miscount must not hold the kiosk awake: no touches left means none down.
  ['touchend', 'touchcancel'].forEach(function (ev) {
    document.addEventListener(ev, function (e) { if (!e.touches.length) down = 0; }, { capture: true, passive: true });
  });
  window.addEventListener('blur', function () { down = 0; });
  setInterval(function () {
    if (down > 0 || (window.blipNetMatch && blipNetMatch.busy())) poke();
    if (!document.documentElement.hasAttribute('data-fullscreen') || document.hidden) return;
    if (Date.now() - last >= IDLE_MS) leaveGame();
  }, 5000);
}());

// Stop all audio when navigating away (pagehide is reliable on iOS Safari / PWA)
window.addEventListener('pagehide', function () {
  Howler.stop();
});

// The arcade walks back to the machine last played.
function rememberGame(game) {
  try { sessionStorage.setItem('blip-last-game', game.slug); } catch (e) {}
}

// Control detents use vibration where supported, otherwise a 40 ms sub-bass pulse.
var HAS_TOUCH = blipHasTouch();
function feedbackTick() {
  if (!HAS_TOUCH || overlay.classList.contains('visible')) return;
  if (navigator.vibrate) {
    try { if (navigator.vibrate(7)) return; } catch (e) {}
  }
  try {
    var ctx = getKioskAudio();
    if (!ctx) return;
    var t = ctx.currentTime;
    var osc = ctx.createOscillator(), gain = ctx.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(150, t);
    osc.frequency.exponentialRampToValueAtTime(55, t + 0.026);
    gain.gain.setValueAtTime(0.0001, t);
    gain.gain.exponentialRampToValueAtTime(0.2, t + 0.004);
    gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.05);
    osc.connect(gain); gain.connect(blipOut(ctx));
    osc.start(t); osc.stop(t + 0.055);
  } catch (e) {}
}
// Called from WASM when play starts (from the title or a game-over
// restart), once more per second player. Out of coins, the debt is
// kept and the coins that go in next pay it before the game goes on.
var coinsOwed = 0;
window.blipSpendCoin = function () {
  if (FREE_PLAY) return inPlay(true);
  var n = getCoins();
  if (n <= 0) {
    coinsOwed++;
    overlay.classList.add('visible');
    return 0;
  }
  saveCoins(n - 1);
  updateCoinsHud();
  return inPlay(true);
};
// Play with a friend sits on the top bar, right of the game's title (just its two-player mark where the words do not
// fit before the bar's next control). A phone held upright has no room there: it sits on the deck's top edge, over the buttons. Without a top bar (fullscreen) it keeps off the picture: the band above it or a
// margin beside it; in play with no room anywhere it steps aside till the game ends.
function inPlay(on) {
  var was = document.documentElement.hasAttribute('data-in-play');
  document.documentElement.toggleAttribute('data-in-play', on);
  if (was !== !!on && blipPhone() && blipLandscape()) fillCanvas();
  if (on) endOver();
  placeFriend();
  return 1;
}
function placeFriend() {
  var tab = document.querySelector('.friend-tab'), root = document.documentElement;
  if (!tab || !canvas) return;
  tab.style.left = tab.style.right = tab.style.top = '';
  tab.classList.remove('docked', 'in-bar', 'mini', 'on-deck');
  root.removeAttribute('data-friend-off');
  var play = root.hasAttribute('data-in-play'), gap = 4;
  var deck = blipPhone() && !blipLandscape() && !root.hasAttribute('data-touch') && document.querySelector('blip-deck');
  var panel = deck && deck.shadowRoot && deck.shadowRoot.querySelector('[part~="panel"]'), edge = panel && panel.getBoundingClientRect();
  if (edge && edge.height) {
    tab.classList.add('on-deck');
    tab.style.left = 'auto'; tab.style.right = (innerWidth - edge.right + 12) + 'px'; tab.style.top = (edge.top - tab.offsetHeight / 2) + 'px';
    return;
  }
  var bar = document.getElementById('marquee-bar'), title = bar && (bar.querySelector('.machine-marquee-name') || bar.querySelector('#marquee-name'));
  var tb = title && title.getBoundingClientRect();
  if (tb && tb.width && getComputedStyle(bar).display !== 'none' && getComputedStyle(bar).visibility !== 'hidden') {
    tab.classList.add('in-bar');
    // The nearest control right of the title on the bar's line (a help button): the pill ends before it.
    var limit = innerWidth - 8;
    Array.prototype.forEach.call(document.querySelectorAll('body *'), function (el) {
      if (el === tab || tab.contains(el) || el.contains(title) || title.contains(el)) return;
      var r = el.getBoundingClientRect();
      if (r.width && r.height && r.left >= tb.right - 1 && r.left < limit && r.top < tb.bottom && r.bottom > tb.top) limit = r.left;
    });
    for (var mini = 0; mini < 2; mini++) {
      tab.classList.toggle('mini', !!mini);
      var jw = tab.offsetWidth, jh = tab.offsetHeight, x = tb.right + 14;
      if (x + jw <= limit - 8) {
        tab.style.left = x + 'px'; tab.style.right = 'auto';
        tab.style.top = (tb.top + tb.height / 2 - jh / 2) + 'px';
        return;
      }
    }
    tab.classList.remove('in-bar', 'mini');
  }
  tab.classList.toggle('docked', play);
  var cr = canvas.getBoundingClientRect(), pic = window.blipPicture;
  var w = cr.width, h = cr.height;
  if (pic && pic.w && pic.h) { w = Math.min(cr.width, cr.height * pic.w / pic.h); h = Math.min(cr.height, cr.width * pic.h / pic.w); }
  var p = { left: cr.left + (cr.width - w) / 2, top: cr.top + (cr.height - h) / 2, right: cr.left + (cr.width + w) / 2 };
  jw = tab.offsetWidth; jh = tab.offsetHeight;
  // Beside the picture on the left it hangs below the logo.
  var logo = document.querySelector('.blip-logo'), lb = logo ? logo.getBoundingClientRect().bottom : 0;
  if (p.top - (blipPhone() ? cr.top : 0) >= jh + 2 * gap) {
    tab.style.top = (p.top - jh - gap) + 'px';
  } else if (p.left >= jw + 4 * gap) {
    tab.style.top = Math.max(p.top + 2 * gap, blipPhone() ? lb + 2 * gap : 0) + 'px'; tab.style.left = ((p.left - jw) / 2) + 'px'; tab.style.right = 'auto';
  } else if (innerWidth - p.right >= jw + 4 * gap) {
    tab.style.top = (p.top + 2 * gap) + 'px'; tab.style.left = (p.right + (innerWidth - p.right - jw) / 2) + 'px'; tab.style.right = 'auto';
  } else if (play) root.setAttribute('data-friend-off', '');
}
window.addEventListener('resize', function () { requestAnimationFrame(placeFriend); });
window.addEventListener('blip-picture', function () { requestAnimationFrame(placeFriend); });
if (document.fonts && document.fonts.ready) document.fonts.ready.then(function () { requestAnimationFrame(placeFriend); });
new MutationObserver(function () { requestAnimationFrame(placeFriend); }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-fullscreen', 'data-layout', 'data-bare'] });

// Called from WASM the moment a game ends (game-over or won): keep this
// browser's best. The finish and the game-over screen stay in view; the coin
// wall comes up only when the player starts again without a credit
// (blipSpendCoin).
window.blipGameOver = function (score) {
  inPlay(false);
  offerDare(score | 0);
  if (!window.blipNetMatch) wonToday(GAME ? blipWinToday(GAME.slug, score | 0) : 0);
  if (GAME && (score | 0) > blipHighScore()) {
    try { localStorage.setItem('blip-best-' + GAME.slug, String(score | 0)); } catch (e) {}
  }
  showBest();
};

// A friend's dare: a link to the game that carries the score to beat (?beat=12340). The HUD and the end screen show it
// (blip_goal), and so does the coin wall.
var DARE = GAME && GAME.medals ? Math.min(parseInt((/^\d{1,9}$/.exec(new URLSearchParams(location.search).get('beat') || '') || ['0'])[0], 10), 999999999) : 0;
if (DARE) overlay.querySelector('.nco-msg').textContent = 'CAN YOU BEAT ' + DARE.toLocaleString('en') + '?';
else if (GAME && blipToday().slug === GAME.slug && !blipToday().won)
  overlay.querySelector('.nco-msg').textContent = "TODAY'S GAME: SCORE " + blipToday().goal.toLocaleString('en') + ' TO WIN THE DAY';
// The medals' scores (0 to 2) and the dare (3); 0 in a match, whose score is not one player's.
window.blipGoal = function (which) {
  if (!GAME || !GAME.medals || window.blipNetMatch) return 0;
  return which === 3 ? DARE : GAME.medals[which] || 0;
};

// Dare a friend, at game over: the phone's share sheet, or the link copied. Not on a kiosk, whose player has no one to
// send it to from there.
var dareTab = null;
function offerDare(score) {
  if (score <= 0 || !GAME || !GAME.medals || window.blipNetMatch) return;
  if (!dareTab) {
    dareTab = Object.assign(document.createElement('button'), { className: 'dare-tab', type: 'button' });
    dareTab.addEventListener('click', sendDare);
    document.body.appendChild(dareTab);
  }
  dareTab.dataset.score = score;
  dareTab.textContent = 'Dare a friend';
  dareTab.hidden = false;
  placeDare();
}
// What a dare says: the score and the medal it is worth, and the days in a row when it won today's game.
function dareWords(score, name) {
  var medal = ['', '\ud83e\udd49 ', '\ud83e\udd48 ', '\ud83e\udd47 '][GAME.medals.filter(function (at) { return score >= at; }).length];
  var today = blipToday(), won = today.won && today.slug === GAME.slug && score >= today.goal;
  return medal + 'I scored ' + score.toLocaleString('en') + ' in ' + name + (won ? ", today's game on BLIP" : '') +
    (won && today.row > 1 ? ', and have won ' + today.row + ' days in a row' : '') + '. Can you beat it?';
}
function sendDare() {
  var score = +dareTab.dataset.score, name = blipTitleCase(GAME.name);
  var url = location.origin + location.pathname.replace(/index\.html$/, '') + '?beat=' + score;
  var text = dareWords(score, name);
  function say(words) { dareTab.textContent = words; canvas.focus({ preventScroll: true }); }
  if (HAS_TOUCH && navigator.share) navigator.share({ title: name + ' on BLIP', text: text, url: url }).catch(function () {});
  else if (navigator.clipboard) navigator.clipboard.writeText(text + ' ' + url).then(function () { say('Link copied!'); }, function () { say('Could not copy'); });
}
// Today's game won: a word on the picture's top until the next game.
var todayNote = null;
function wonToday(row) {
  if (!row) return;
  todayNote = Object.assign(document.createElement('div'), { className: 'today-note', textContent: "\u2605 Today's game won!" + (row > 1 ? ' ' + row + ' days in a row' : '') });
  todayNote.setAttribute('role', 'status');
  document.body.appendChild(todayNote);
  placeDare();
}
// The end screen is gone, for the title or the next game: so is what stood on it.
function endOver() {
  if (dareTab) dareTab.hidden = true;
  if (todayNote) { todayNote.remove(); todayNote = null; }
}
// Below the end screen's box, inside the picture.
function placeDare() {
  if (!dareTab || dareTab.hidden) return;
  var cr = canvas.getBoundingClientRect(), pic = window.blipPicture;
  var h = pic && pic.w ? Math.min(cr.height, cr.width * pic.h / pic.w) : cr.height;
  dareTab.style.left = (cr.left + cr.width / 2) + 'px';
  dareTab.style.top = (cr.top + (cr.height + h) / 2 - h * 0.11) + 'px';
  if (todayNote) { todayNote.style.left = dareTab.style.left; todayNote.style.top = (cr.top + (cr.height - h) / 2 + h * 0.13) + 'px'; }
}
window.addEventListener('resize', function () { requestAnimationFrame(placeDare); });
window.addEventListener('blip-picture', function () { requestAnimationFrame(placeDare); });

// The title bar's subtitle in app mode: the score to beat.
function showBest(sign) {
  sign = sign || document.getElementById('marquee-name');
  if (!sign) return;
  var best = blipHighScore();
  if (best) sign.dataset.best = 'Best ' + best.toLocaleString();
  else delete sign.dataset.best;
}

// This browser's best for the game, 0 before one is played.
function blipHighScore() {
  return GAME ? blipBest(GAME.slug) : 0;
}
window.blipHighScore = blipHighScore;

// The machine's high-score table (crates/blip/src/board.rs): ten numbers a game, and the initials last entered, which
// every game shares.
function boardOf(key) {
  try { var kept = JSON.parse(localStorage.getItem(key) || 'null'); return Array.isArray(kept) ? kept : []; } catch (e) { return []; }
}
function boardKey(at) { return at < 10 ? 'blip-board-' + (GAME ? GAME.slug : '') : 'blip-initials'; }
window.blipBoard = function (at) { return boardOf(boardKey(at))[at % 10] | 0; };
window.blipKeepBoard = function (at, value) {
  var kept = boardOf(boardKey(at));
  for (var i = 0; i < at % 10; i++) kept[i] = kept[i] | 0;
  kept[at % 10] = value;
  try { localStorage.setItem(boardKey(at), JSON.stringify(kept)); } catch (e) {}
};

// Called from WASM (Rally) when a game starts: one player at each device, nothing to change here.
window.blipSetMode = function () {};

// Called from WASM (rally) every frame with both paddle positions (0 top .. 1
// bottom), so the dial turns under keyboard play too.
(function () {
  var deck = document.querySelector('blip-deck');
  // Full paddle travel ≈ 1½ turns of the knob, geared like a real spinner.
  var SWEEP = 3 * Math.PI;
  // Called every frame; only a change turns the deck's dial.
  var mine = null, shown = null;
  // The bat this device turns, for the dial to steer it (BlipController.bindDial).
  window.blipDial = { sweep: SWEEP, position: function () { return mine; } };
  window.blipPaddles = function (left, right) {
    // In a match the guest's bat is the right one.
    mine = window.blipNetMatch && blipNetMatch.seat === 2 ? right : left;
    if (mine !== shown && deck && deck.turnTo) { shown = mine; deck.turnTo((mine - 0.5) * SWEEP); }
  };
}());

// A coin in: it pays off anything owed first, and the wall only lifts
// once nothing is.
function coinIn() {
  var n = getCoins() + 1;
  var waiting = coinsOwed > 0;
  if (waiting) { coinsOwed--; n--; }
  saveCoins(n);
  updateCoinsHud();
  playCoinInsert();
  if (coinsOwed <= 0) overlay.classList.remove('visible');
  if (waiting && !coinsOwed) inPlay(true); // the game that waited goes on: the last one's dare is over
}

document.getElementById('insert-coin-btn').addEventListener('click', function () {
  canvas.focus();
  if (returningToCabinet) return;
  if (getCoins() >= MAX_COINS) playNoRoom();
  else coinIn();
});

// The level of AI, 0 to 2 (blip::AiLevel): the Play card's row, the How to play card's and the game's own are one choice.
window.blipAiLevel = 1;
function aiRow(look) {
  return '<div class="' + look + '" role="group" aria-label="Level of AI">AI' + ['CHILL', 'SHARP', 'WICKED'].map(function (name, i) {
    return '<button type="button" data-ai="' + i + '" aria-pressed="' + (i === window.blipAiLevel) + '">' + name + '</button>';
  }).join('') + '</div>';
}
window.blipKeepAiLevel = function (level) {
  window.blipAiLevel = level;
  document.querySelectorAll('[data-ai]').forEach(function (b) { b.setAttribute('aria-pressed', +b.dataset.ai === level); });
};
document.addEventListener('click', function (e) {
  if (e.target.closest && e.target.closest('[data-ai]')) window.blipKeepAiLevel(+e.target.closest('[data-ai]').dataset.ai);
}, true);
overlay.querySelector('.nco-play').insertAdjacentHTML('afterend', aiRow('nco-ai'));

// One press on the wall, on Play or anywhere, puts the coin in and starts a game for one. A game waiting for its coin
// goes on by itself; one still loading starts when it is ready.
var playWanted = false;
overlay.addEventListener('click', function (e) {
  if (e.target.closest && e.target.closest('a')) {   // Play with a friend is not a coin
    if (window.BlipNet && GAME) { e.preventDefault(); BlipNet.playWithFriend(GAME.slug); }
    return;
  }
  if (!e.isTrusted || returningToCabinet || !overlay.classList.contains('visible') || e.target.closest('.nco-ai')) return;
  var waiting = coinsOwed > 0;
  if (getCoins() < MAX_COINS) coinIn();
  try { canvas.focus(); } catch (err) {}
  if (waiting || overlay.classList.contains('visible')) return;
  if (gameIsReady()) setTimeout(pressStart, 60); else playWanted = true;
});
function gameIsReady() { return document.documentElement.hasAttribute('data-game-ready'); }
// One press, past the title: a game with a fighter select opens on it, so the player picks their own.
function pressStart() {
  canvas.focus({preventScroll:true});
  canvas.dispatchEvent(new KeyboardEvent('keydown',{bubbles:true,cancelable:true,key:' ',code:'Space'}));
  setTimeout(function(){canvas.dispatchEvent(new KeyboardEvent('keyup',{bubbles:true,cancelable:true,key:' ',code:'Space'}));},80);
}

// The controls card (cabinet.js builds it): this game's keys and touch choices.
var cardApi = (function () {
  var noTouch = !document.documentElement.hasAttribute('data-has-touch');
  if (!GAME) return null;
  var appStyle = document.documentElement.hasAttribute('data-appstyle');
  var exitLabel = blipAppMode() ? 'BACK TO THE TITLE' : appStyle ? 'HOME' : 'ANOTHER GAME';
  function cardLegend(noExit) {
    var touch = !noTouch && blipControls() === 'touch';
    var list = (noTouch ? GAME.controls : GAME.touchControls).slice();
    // Rally's dial is its own control: nothing to name after a stick or a pad.
    if (!noTouch && !touch && GAME.slug !== 'rally') {
      var drive = blipControls() === 'stick' ? 'JOYSTICK' : 'D-PAD';
      var second = GAME.buttons && GAME.buttons[1] && GAME.buttons[1].label;
      list = list.map(function (row) {
        return [row[0], row[1].map(function (key) {
          if (/^(SWIPE|DRAG|SLIDE)$/.test(key)) return drive;
          if (key === 'FLICK UP' || (second && key.indexOf('TOUCH ' + second) === 0)) return 'BLUE BUTTON';
          return /^(TAP|HOLD|TOUCH .*)$/.test(key) ? 'RED BUTTON' : key;
        })];
      });
    }
    // A game in its own app has no Home to tap, only Escape or Backspace back to its title.
    if (!noExit && (noTouch || !blipAppMode())) list.push([exitLabel, noTouch ? ['ESC'] : [appStyle ? 'TAP ‹ HOME' : 'TAP BLIP LOGO'], noTouch ? ['BACKSPACE'] : null]);
    return legendHtml(list);
  }
  var canChoose = !noTouch && FREE_PLAY && GAME.slug !== 'rally';
  var choices = canChoose ? '<div class="cc-control-options" role="group" aria-label="Control style">' +
    [['touch', 'TOUCH'], ['stick', 'JOYSTICK'], ['pad', 'D-PAD']].map(function (entry) {
      return '<button type="button" data-control-choice="' + entry[0] + '" aria-pressed="' + (blipControls() === entry[0]) + '">' + entry[1] + '</button>';
    }).join('') + '</div>' : '';
  var install = blipStandalone() ? '' : '<button type="button" id="cc-install">' +
    (appStyle ? 'Add to Home Screen' : 'ADD ' + GAME.name + ' TO HOME SCREEN') + '</button>';
  // Play with a friend where the card covers the pill (blip.css).
  var friend = GAME.net ? '<button type="button" id="cc-friend">Play with a friend</button>' : '';
  install = install || friend ? '<p class="cc-install">' + friend + install + '</p>' : '';
  if (appStyle) install = '<button type="button" class="cc-play">Play</button>' + aiRow('cc-control-options') + install;
  var api = blipControlsCard({
    label: 'HOW TO PLAY', name: GAME.name, html: choices + '<div class="pc-legend">' + cardLegend() + '</div>' + install,
    after: function (open) {
      // On a phone the card covers the game: it waits (an arcade's own machine, unattended, plays on to its attract).
      var root = document.documentElement;
      if (!open || root.hasAttribute('data-appstyle') || blipPhone() && root.hasAttribute('data-in-play') && !root.hasAttribute('data-net')) window.blipPause(open);
      try { canvas.focus({ preventScroll: true }); } catch (e) {}
    }
  });
  if (canChoose) {
    var card = document.getElementById('controls-card');
    Array.prototype.forEach.call(card.querySelectorAll('[data-control-choice]'), function (button) {
      button.addEventListener('click', function (e) {
        e.stopPropagation();
        blipSetControls(button.dataset.controlChoice);
        card.querySelector('.pc-legend').innerHTML = cardLegend();
        wallLegend();
        Array.prototype.forEach.call(card.querySelectorAll('[data-control-choice]'), function (item) {
          item.setAttribute('aria-pressed', String(item === button));
        });
        fillCanvas();
      });
    });
  }
  // The coin wall teaches the same keys before the first coin.
  function wallLegend() {
    var wall = document.querySelector('#need-coin-overlay .nco-legend');
    if (wall) wall.innerHTML = cardLegend(true);
  }
  wallLegend();
  window.addEventListener('blip-controls-changed', wallLegend);
  return api;
}());

// ---- Saving this game to a home screen ---- Chrome and Android install it
// from their own prompt; iOS can only be told where Share is. Either way the
// saved page is ./?app, so the icon opens the game in its own app mode.
function showInstallSheet() {
  if (blipStandalone() || !GAME || document.getElementById('install-sheet')) return;
  try { history.replaceState(null, '', './?app'); } catch (e) {}
  var name = GAME.name.charAt(0) + GAME.name.slice(1).toLowerCase();
  var sheet = document.createElement('div');
  sheet.id = 'install-sheet';
  sheet.setAttribute('role', 'dialog');
  sheet.setAttribute('aria-modal', 'true');
  sheet.setAttribute('aria-labelledby', 'install-title');
  var share = '<svg class="install-share" viewBox="0 0 16 20" aria-label="Share"><path d="M8 1v11M4.5 4.5 8 1l3.5 3.5M5 8H2v11h12V8h-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  var body = blipIOS()
    ? '<ol class="install-steps"><li>Tap ' + share + ' <b>Share</b> in Safari\'s toolbar.</li><li>Choose <b>Add to Home Screen</b>.</li></ol>'
    : '<p class="install-wait">Use your browser\'s menu: <b>Install app</b> or <b>Add to Home screen</b>.</p>';
  sheet.innerHTML = '<div class="install-card"><img class="install-icon" src="icon-180.png?v=36" alt="">' +
    '<h2 id="install-title">Add ' + name + ' to your Home Screen</h2>' +
    '<p class="install-lede">Its icon opens ' + name + ' straight away, full screen, free to play.</p>' + body +
    '<div class="install-actions"><button type="button" class="install-go" hidden>INSTALL</button><button type="button" class="install-close">NOT NOW</button></div></div>';
  document.body.appendChild(sheet);
  var go = sheet.querySelector('.install-go'), close = sheet.querySelector('.install-close');
  function offer() {
    if (!window.blipInstallPrompt) return;
    go.hidden = false;
    var wait = sheet.querySelector('.install-wait');
    if (wait) wait.hidden = true;
    go.focus();
  }
  function dismiss() {
    sheet.remove();
    try { canvas.focus({ preventScroll: true }); } catch (e) {}
  }
  go.addEventListener('click', function () {
    var prompt = window.blipInstallPrompt;
    window.blipInstallPrompt = null;
    if (!prompt) return dismiss();
    prompt.prompt();
    (prompt.userChoice || Promise.resolve()).then(dismiss, dismiss);
  });
  close.addEventListener('click', dismiss);
  sheet.addEventListener('keydown', function (e) { if (e.key === 'Escape') { e.stopPropagation(); dismiss(); } });
  document.addEventListener('blip-install-ready', offer);
  offer();
  if (go.hidden) close.focus();
}
document.addEventListener('click', function (e) {
  if (e.target.closest && e.target.closest('#cc-install')) showInstallSheet();
  if (e.target.closest && e.target.closest('#cc-friend') && window.BlipNet && BlipNet.playWithFriend) {
    if (cardApi) cardApi.set(false);
    BlipNet.playWithFriend(GAME.slug);
  }
});

if (new URLSearchParams(location.search).has('install')) showInstallSheet();

// ---- App mode: the first time, how to play ---- The game's first frame
// comes up under its controls card, paused; Play, any key or a tap on the card
// starts a game for one, Escape shows the title. Once per game (blip-seen-<slug>).
function introduceControls() {
  var root = document.documentElement;
  if (!cardApi || !GAME || !root.hasAttribute('data-appstyle')) return;
  if (root.hasAttribute('data-net') || document.getElementById('net-card')) return;
  var key = 'blip-seen-' + GAME.slug;
  try { if (localStorage.getItem(key)) return; localStorage.setItem(key, '1'); } catch (e) { return; }
  root.setAttribute('data-intro', '');
  new MutationObserver(function (list, obs) {
    if (!root.hasAttribute('data-card')) { root.removeAttribute('data-intro'); obs.disconnect(); }
  }).observe(root, { attributes: true, attributeFilter: ['data-card'] });
  cardApi.set(true);
  document.getElementById('controls-card').addEventListener('click', function (e) {
    if (root.hasAttribute('data-intro') && !e.target.closest('#cc-friend')) setTimeout(pressStart, 60);
  }, true); // before the card's own listener puts it away
  function onKey(e) {
    window.removeEventListener('keydown', onKey, true);
    if (!root.hasAttribute('data-card')) return;
    e.preventDefault(); e.stopImmediatePropagation();
    cardApi.set(false);
    if (e.key !== 'Escape') setTimeout(pressStart, 60);
  }
  window.addEventListener('keydown', onKey, true);
}

// A hidden app is a paused one: no music from a tab in the background.
document.addEventListener('visibilitychange', function () {
  var root = document.documentElement;
  if (!root.hasAttribute('data-appstyle') && !blipPhone()) return;
  if (document.hidden) window.blipPause(true);
  else if (!root.hasAttribute('data-card') && !waitForThumbs()) window.blipPause(false);
});

/** A phone turned round, or back from another app, in the middle of a game: no thumb is on the controls, so the game
 * waits for a touch. A match goes on, as it does on the friend's device. */
function waitForThumbs() {
  var root = document.documentElement;
  if (!blipPhone() || !root.hasAttribute('data-in-play') || root.hasAttribute('data-net')) return false;
  if (root.hasAttribute('data-waiting')) return true;
  root.setAttribute('data-waiting', '');
  window.blipPause(true);
  phoneHint('wait-hint', 'Tap to go on');
  var types = ['touchstart', 'pointerdown', 'keydown'];
  function go() {
    types.forEach(function (type) { window.removeEventListener(type, go, true); });
    root.removeAttribute('data-waiting');
    window.blipPause(false);
  }
  types.forEach(function (type) { window.addEventListener(type, go, true); });
  return true;
}
/** A word to somebody holding a phone; blip.css says when it shows. */
function phoneHint(name, html) {
  return document.querySelector('.' + name)
    || document.body.appendChild(Object.assign(document.createElement('div'), { className: 'phone-hint ' + name, innerHTML: html }));
}

// Mirror the overlay onto <body> (body.need-coin lights the coin button).
// When it closes, a coin just went in: give focus back to the canvas so the
// title screen answers the keyboard.
var overlayWasVisible = overlay.classList.contains('visible');
new MutationObserver(function () {
  var vis = overlay.classList.contains('visible');
  document.body.classList.toggle('need-coin', vis);
  placeFriend();
  if (vis) {
    if (window.BlipController) window.BlipController.releaseAll();
    if (window.blipReleaseTouch) window.blipReleaseTouch();
  }
  if (overlayWasVisible && !vis && canvas) {
    try { canvas.focus(); } catch (e) {}
  }
  overlayWasVisible = vis;
}).observe(overlay, { attributes: true, attributeFilter: ['class'] });

// No credits on arrival (fresh session, deep link): the coin wall is up, and
// it blocks injectKey() until a coin goes in.
if (!FREE_PLAY && getCoins() <= 0) overlay.classList.add('visible');

// ---- Canvas sizing ----
// The kiosk bar is position:fixed;bottom:0. We leave PAD px on each side
// plus full clearance for the bar so it never overlaps the canvas.

// Sideways the deck moves into the picture's side gutters (one layout rule
// for every page, in blip_core.js).
blipApplyLayout();

/** The deck's controls (its documented parts) and the touch strip: what the picture keeps clear of. */
function deckControls(bar) {
  // With touch chosen the deck's own controls are hidden; sideways only the action buttons stand beside the picture.
  if (document.documentElement.hasAttribute('data-touch') && blipLandscape()) return Array.prototype.slice.call(bar.querySelectorAll('#touch-strip .ts-action'));
  var deck = bar.querySelector('blip-deck'), own = deck && deck.shadowRoot;
  var parts = own ? Array.prototype.slice.call(own.querySelectorAll('[part~="stick"], [part~="dpad"], [part~="dial"], [part~="button"]')) : [];
  return parts.concat(Array.prototype.slice.call(bar.querySelectorAll('#touch-strip .ts-half')));
}

/** Reserve the panel through the highest visible control, including any part
 * that rises above its fixed box. */
function deckCover(bar) {
  var top = bar.getBoundingClientRect().top;
  var parts = deckControls(bar);
  for (var i = 0; i < parts.length; i++) {
    var r = parts[i].getBoundingClientRect();
    if (r.width > 0 && r.height > 0 && r.top < top) top = r.top;
  }
  return Math.ceil(window.innerHeight - top);
}

/** Fullscreen on a PC: the game alone on the screen, no top bar (blip.css "Fullscreen on a PC"). */
function fullscreenPC() {
  return document.documentElement.hasAttribute('data-fullscreen') && !blipHasTouch();
}
/** No deck and no cabinet frame, so the picture runs to the edges: fullscreen on a PC, or a bare page (data-bare). */
function bareScreen() {
  var root = document.documentElement;
  return root.hasAttribute('data-bare') || (root.hasAttribute('data-fullscreen') && !blipHasTouch());
}

/** Fullscreen on a touch screen: no top bar, the picture to the edges, and sideways the controls over them. */
function fullscreenTouch() {
  return document.documentElement.hasAttribute('data-fullscreen') && blipHasTouch();
}
/** What the notch and the rounded corners take of the screen's top and sides. */
function screenInsets() {
  var probe = document.createElement('div');
  probe.style.cssText = 'position:fixed;visibility:hidden;padding:env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) 0 env(safe-area-inset-left,0px)';
  document.body.appendChild(probe);
  var s = getComputedStyle(probe), all = { top: parseFloat(s.paddingTop) || 0, left: parseFloat(s.paddingLeft) || 0, right: parseFloat(s.paddingRight) || 0 };
  probe.remove();
  return all;
}

// App mode needs no deck where nothing plays on it: a PC (keys or a pad),
// or a tablet with a gamepad connected (cabinet.js sets data-pad), until a
// finger touches the screen again.
(function () {
  var root = document.documentElement;
  if (!root.hasAttribute('data-appstyle')) return;
  var touched = false;
  function update() {
    var bare = !blipHasTouch() || (root.hasAttribute('data-pad') && !touched);
    if (bare === root.hasAttribute('data-bare')) return;
    root.toggleAttribute('data-bare', bare);
    fillCanvas();
  }
  new MutationObserver(function () { if (!root.hasAttribute('data-pad')) touched = false; update(); })
    .observe(root, { attributes: true, attributeFilter: ['data-pad'] });
  document.addEventListener('touchstart', function () { if (!touched && root.hasAttribute('data-bare')) { touched = true; update(); } }, { passive: true, capture: true });
}());

function fillCanvas() {
  blipApplyLayout();
  var turned = fillCanvas.landscape === !blipLandscape();
  fillCanvas.landscape = blipLandscape();
  if (turned) waitForThumbs();
  var tb = document.getElementById('topbar');
  var bare = bareScreen(), full = !bare && fullscreenTouch(), phone = !bare && (blipPhone() || full);
  var inset = phone ? screenInsets() : null;
  document.documentElement.toggleAttribute('data-phone', phone);
  // The frame is FRAME_PAD wide; without it the picture needs no margin.
  var PAD = bare || phone ? 0 : FRAME_PAD;
  var screenInset = bare || phone ? 0 : FRAME_PAD + 1;
  // The picture starts at the cabinet fascia and uses the same 14px inset as
  // the display below the arcade on the landing page.
  var GAP = 0;
  // Sideways the deck sits in the gutters. Upright, reserve its full panel.
  TOPBAR_H = bare || blipLandscape() ? 0 : (tb ? Math.max(deckCover(tb), 56) : 56);
  var mb = document.getElementById('marquee-bar');
  // Fullscreen on a PC has no top bar: the picture takes the whole screen (blip.css).
  // Sideways on a phone the sign goes while a game is played: it took an eighth of the height.
  if (mb && !full && !fullscreenPC() && !(phone && blipLandscape() && document.documentElement.hasAttribute('data-in-play'))) {
    MARQUEE_H = Math.max(mb.offsetHeight, 28);
  } else MARQUEE_H = full ? inset.top : 0;
  // Sideways the controls stand in the two gutters; keep the picture out
  // of them (a wide game like Brawler would otherwise run under the cross).
  var gl = PAD, gr = PAD;
  if (phone && blipLandscape()) { gl = inset.left; gr = inset.right; }
  if (blipLandscape() && tb && !full) {
    var mid = window.innerWidth / 2;
    var ctl = deckControls(tb);
    for (var i = 0; i < ctl.length; i++) {
      var r = ctl[i].getBoundingClientRect();
      if (!r.width || !r.height) continue;
      if (r.left + r.width / 2 < mid) gl = Math.max(gl, Math.ceil(r.right) + 6);
      else gr = Math.max(gr, Math.ceil(window.innerWidth - r.left) + 6);
    }
  }
  var w = window.innerWidth - gl - gr;
  if (!bare && !blipLandscape()) {
    var cabinetWidth = parseFloat(getComputedStyle(document.documentElement)
      .getPropertyValue('--cabinet-width')) || innerWidth - 32;
    var screenWidth = phone ? innerWidth : Math.min(innerWidth - 32, cabinetWidth) - screenInset * 2;
    w = Math.max(0, Math.min(w, screenWidth));
    gl = (innerWidth - w) / 2;
  }
  var h = window.innerHeight - TOPBAR_H - MARQUEE_H - GAP - screenInset * 2;
  var screenTop = MARQUEE_H + GAP + screenInset;
  var bezel = document.getElementById('arcade-bezel');
  if (!bare && !blipLandscape() && bezel) {
    // Match the landing page's panel boundary, including the 1px bezel border.
    bezel.style.setProperty('--cabinet-panel-depth',
      TOPBAR_H + 'px');
    var frame = bezel.getBoundingClientRect();
    // On a screen wider than the machine (the room shows beside it, blip.css) it is the arcade's cabinet seen near:
    // its monitor the shape of the cabinet's (#game-grid .card-shot-wrap, 267 x 219 of its 300 x 660), as wide as
    // that makes it for the height there is, so walking up to the machine ends on this one.
    var rootStyle = document.documentElement.style, grille = document.querySelector('body > .machine-speaker');
    if (matchMedia('(min-width:1017px)').matches && frame.height > 0) {
      var cabinet = blipCabinetWidth(frame.height);
      if (Math.abs(cabinet - frame.width) > 1 && fillCanvas.reshaped !== cabinet) {
        fillCanvas.reshaped = cabinet;
        rootStyle.setProperty('--cabinet-width', cabinet + 'px');
        return fillCanvas();
      }
      // The speaker grille where the arcade's cabinet has it (36, 63, 228 x 13 of its 300 wide front, the monitor at
      // 16.5, 84, 267 wide), at this monitor's scale.
      var s = frame.width / 267;
      if (grille) grille.style.cssText = 'left:' + (frame.left + 19.5 * s) + 'px;right:auto;width:' + (228 * s) + 'px;top:' + (frame.top - 21 * s) + 'px;height:' + (13 * s) + 'px';
    } else if (rootStyle.getPropertyValue('--cabinet-width')) {
      fillCanvas.reshaped = null;
      if (grille) grille.removeAttribute('style');
      rootStyle.removeProperty('--cabinet-width');
      return fillCanvas();
    }
    gl = frame.left + screenInset;
    screenTop = frame.top + screenInset;
    w = frame.width - screenInset * 2;
    h = frame.height - screenInset * 2;
  }
  document.querySelectorAll('.cabinet-glass, #need-coin-overlay, #net-card, #launch-frame').forEach(function(surface) {
    surface.style.left = gl + 'px'; surface.style.top = screenTop + 'px';
    surface.style.width = w + 'px'; surface.style.height = h + 'px';
  });
  canvas.style.setProperty('width',  w + 'px', 'important');
  canvas.style.setProperty('height', h + 'px', 'important');
  canvas.style.setProperty('top',    screenTop + 'px', 'important');
  canvas.style.setProperty('left',   gl + 'px', 'important');
  canvas.style.setProperty('transform', 'none', 'important');
  // The controls position themselves off --topbar-h, the bar's real height.
  document.documentElement.style.setProperty('--topbar-h', TOPBAR_H + 'px');
  // Where the screen is, for the arcade's walk up to its cabinet to end on (openMachine in arcade.js).
  if (!bare && !full && document.documentElement.hasAttribute('data-machine')) {
    // And its monitor and deck, for the arcade to build its cabinet as this machine seen from farther (cabinet.js).
    var monitor = bezel && bezel.getBoundingClientRect(), deck = tb && tb.getBoundingClientRect();
    var box = function (r) { return r ? [r.left, r.top, r.width, r.height].map(Math.round) : null; };
    try { localStorage.setItem('blip-screen-box', JSON.stringify({ w: innerWidth, h: innerHeight, box: [gl, screenTop, w, h], deck: TOPBAR_H,
      monitor: box(monitor), panel: box(deck) })); } catch (e) {}
  }
  syncBuffer();
  if (document.documentElement.hasAttribute('data-paused')) window.blipFrame();
  placeFullscreenToggle();
  offerSwipe(full);
}

/** An iPhone's browser puts its bars away only for a finger that scrolls. Fullscreen and sideways, where they cost an
 * eighth of the height, the page is taller than the screen, and a word over the stick asks for the swipe until they have
 * gone; out of play, or tapped away. */
function offerSwipe(full) {
  var root = document.documentElement, tall = full && blipLandscape() && blipIOS() && !blipStandalone();
  var bars = Math.min(screen.width, screen.height) - innerHeight > 20;
  root.toggleAttribute('data-tall', tall);
  root.toggleAttribute('data-swipe', tall && bars && !offerSwipe.declined);
  if (tall) phoneHint('swipe-hint', '▲<br>Swipe up<br>for the<br>whole<br>screen').onclick = function () { offerSwipe.declined = true; root.removeAttribute('data-swipe'); };
}
// A wide picture is small on an upright phone.
window.addEventListener('blip-picture', function () {
  if (blipHasTouch() && window.blipPicture.w > window.blipPicture.h * 1.2) phoneHint('tilt-hint', '<i></i>Tilt for a bigger picture');
});

// The fullscreen button. A touch screen has it on the top bar, and in a corner while fullscreen (blip.css). On a PC it
// is a faint corner button by the picture's top-right corner, never over the game's hearts there:
// beside the picture where its screen (the monitor, or the whole screen when bare) has room, else above it, else inside
// it below the HUD (a tenth down).
var fsToggle = null;
function placeFullscreenToggle() {
  if (!fsToggle) {
    fsToggle = document.createElement('button');
    fsToggle.type = 'button'; fsToggle.id = 'fs-toggle';
    fsToggle.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path class="fs-on" d="M2 6V2h4M10 2h4v4M14 10v4h-4M6 14H2v-4"/><path class="fs-off" d="M6 2v4H2M14 6h-4V2M10 14v-4h4M2 10h4v4"/></svg>';
    fsToggle.addEventListener('click', function () {
      blipSetFullscreen(!document.documentElement.hasAttribute('data-fullscreen'));
      try { canvas.focus({ preventScroll: true }); } catch (e) {}
    });
    document.body.appendChild(fsToggle);
    window.addEventListener('blip-picture', placeFullscreenToggle);
  }
  var on = document.documentElement.hasAttribute('data-fullscreen');
  fsToggle.title = on ? 'Leave fullscreen' : 'Fullscreen';
  fsToggle.setAttribute('aria-label', fsToggle.title);
  if (blipHasTouch()) return;
  var cr = canvas.getBoundingClientRect(), pic = window.blipPicture, a = pic && pic.h ? pic.w / pic.h : cr.width / cr.height;
  var pw = Math.min(cr.width, cr.height * a), ph = pw / a, pl = cr.left + (cr.width - pw) / 2, pt = cr.top + (cr.height - ph) / 2, pr = pl + pw;
  var monitor = !bareScreen() && document.getElementById('arcade-bezel'), mr = monitor && monitor.getBoundingClientRect();
  var right = mr && mr.width ? mr.right - FRAME_PAD : innerWidth, top = mr && mr.width ? mr.top + FRAME_PAD : 0;
  var size = 26, gap = 8, x, y;
  if (right - pr >= size + gap * 2) { x = pr + gap; y = pt + gap; }
  else if (pt - top >= size + gap * 2) { x = pr - size; y = pt - size - gap; }
  else { x = pr - size - gap; y = pt + ph * 0.1 + gap; }
  fsToggle.style.left = Math.round(x) + 'px'; fsToggle.style.top = Math.round(y) + 'px';
}

/** The macroquad runtime sizes the drawing buffer on window resize only
 * (its window.onresize); a layout change without one (fullscreen, another
 * controller) would leave the game drawn for the old size, stretched. */
function syncBuffer() {
  var dpr = window.high_dpi ? window.devicePixelRatio || 1 : 1;   // the runtime's high-DPI buffer (app style)
  if (canvas.width === Math.floor(canvas.clientWidth * dpr) && canvas.height === Math.floor(canvas.clientHeight * dpr)) return;
  if (typeof window.onresize !== 'function') return;
  // A game's own call (blipSetMode) lands here mid-frame; miniquad's resize
  // handler run now would re-enter it and panic, so it runs once the frame returns.
  queueMicrotask(function () {
    try { window.onresize(); } catch (e) { /* the game has not loaded yet */ }
  });
}

// From the arcade the player walks up to the machine; this page opens on the picture its screen showed, where the
// game will draw, and lets the first frame come up through it (blip-cabinet-launch, set by the arcade).
var cabinetTransition = null;
// Back to the arcade the pages cross-fade (the arcade walks back from the machine), the fascia's fittings holding still.
window.addEventListener('pageswap',function(event){
  if(!event.viewTransition)return;
  if(returningToCabinet&&document.documentElement.hasAttribute('data-machine'))document.documentElement.setAttribute('data-machine-leaving','');
  else event.viewTransition.skipTransition();
});
window.addEventListener('pageshow',function(){document.documentElement.removeAttribute('data-machine-leaving');});
window.addEventListener('pagereveal',function(event){
  fillCanvas();
  if(!event.viewTransition){document.documentElement.removeAttribute('data-machine-handoff');return;}
  if(!document.documentElement.hasAttribute('data-machine-handoff')){event.viewTransition.skipTransition();return;}
  cabinetTransition=event.viewTransition.finished.catch(function(){});
  cabinetTransition.then(function(){document.documentElement.removeAttribute('data-machine-handoff');});
});
var launchFrame = (function () {
  if (blipAppMode() || document.documentElement.hasAttribute('data-appstyle')) return null;
  var launch = null;
  try {
    launch = JSON.parse(sessionStorage.getItem('blip-cabinet-launch') || 'null');
    sessionStorage.removeItem('blip-cabinet-launch');
  } catch (e) {}
  if (!launch || !GAME || launch.slug !== GAME.slug || !(Date.now() - launch.at < 15000) || typeof launch.art !== 'string') return null;
  var art;
  if(/^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(launch.art))art=launch.art;
  else {
    try { var url = new URL(launch.art, location.href); } catch (e) { return null; }
    if (url.origin !== location.origin) return null;
    art=url.href;
  }
  if(launch.native)document.documentElement.setAttribute('data-machine-handoff','');
  var frame = document.createElement('div');
  frame.id = 'launch-frame';
  frame.setAttribute('aria-hidden', 'true');
  frame.style.backgroundImage = 'url(' + JSON.stringify(art) + ')';
  document.body.appendChild(frame);
  // Reveal the fallback page only after its frozen picture has loaded.
  var picture = new Image();
  picture.onload = picture.onerror = function () { document.documentElement.removeAttribute('data-launching'); };
  picture.src = art;
  return frame;
}());
function dropLaunchFrame() {
  if (!launchFrame) return;
  if(document.documentElement.hasAttribute('data-machine-handoff')){
    requestAnimationFrame(function(){
      (cabinetTransition||Promise.resolve()).then(function(){document.documentElement.removeAttribute('data-machine-handoff');dropLaunchFrame();});
    });
    return;
  }
  var frame = launchFrame;
  launchFrame = null;
  // Once the game's start-up has passed (it holds the page for a few frames), so the fade plays whole.
  setTimeout(function () { frame.classList.add('launch-frame-out'); }, 150);
  setTimeout(function () { frame.remove(); }, 850);
}

window.addEventListener('resize', fillCanvas);
// iOS knows the new size a moment after the turn, and may leave the page scrolled.
window.addEventListener('orientationchange', function () {
  [60, 400].forEach(function (ms) { setTimeout(function () { if (!document.documentElement.hasAttribute('data-tall')) window.scrollTo(0, 0); fillCanvas(); }, ms); });
});
if (window.visualViewport) visualViewport.addEventListener('resize', fillCanvas);
fillCanvas();
if (!launchFrame) {
  document.documentElement.removeAttribute('data-launching');
  document.documentElement.removeAttribute('data-machine-handoff');
}

// Re-fit whenever the deck changes shape (marquee injected, caps added,
// controller switched) instead of at guessed moments.
if (typeof ResizeObserver === 'function') {
  var deckWatch = new ResizeObserver(function () { fillCanvas(); });
  // The deck sizes itself (it is as tall as its controls), so watching it
  // catches a controller switch or a resize that moves its top edge.
  ['#topbar', '#marquee-bar', 'blip-deck'].forEach(function (sel) {
    var el = document.querySelector(sel);
    if (el) deckWatch.observe(el);
  });
}

// Fullscreen went on or off (blip_core.js; the corner toggle, placeFullscreenToggle): the deck comes or
// goes, so the picture is fitted again.
window.onBlipFullscreenChange = function () {
  fillCanvas();
  try { canvas.focus({ preventScroll: true }); } catch (e) {}
};

// A game that traps (a Rust panic aborts) leaves a frozen picture, and a
// kiosk has nobody to reload it: say so, then go back to the cabinet.
var gameStopped = false;
function onGameStopped(err) {
  if (gameStopped || typeof WebAssembly === 'undefined' || !(err instanceof WebAssembly.RuntimeError)) return;
  gameStopped = true;
  dropLaunchFrame();
  if (loader) loader.style.display = 'flex';
  if (statusEl) statusEl.textContent = 'GAME STOPPED';
  if (barInner && barInner.parentNode) barInner.parentNode.style.display = 'none';
  setTimeout(leaveGame, 2500);
}
window.addEventListener('error', function (e) { onGameStopped(e.error); });
window.addEventListener('unhandledrejection', function (e) { onGameStopped(e.reason); });

function hideLoader() {
  if (gameStopped) return;
  if (loader && loader.style.display !== 'none') {
    // An app's launch screen fades into the first frame.
    if (document.documentElement.hasAttribute('data-appstyle') && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
      var fading = loader.cloneNode(true);
      fading.removeAttribute('id');
      fading.className = 'launch-fade';
      document.body.appendChild(fading);
      fading.addEventListener('animationend', function () { fading.remove(); });
    }
    loader.style.display = 'none';
    fillCanvas();
    dropLaunchFrame();
    introduceControls();
    canvas.focus();
  }
}

// The game hears keys only while the canvas has focus. A name prompt that
// closes leaves it on <body>, a click on a bar button on the button, and the
// keyboard is dead: on a kiosk with no mouse, for good. Hand it back.
function refocusGame() {
  var a = document.activeElement;
  if (a === canvas || (a && a.closest && a.closest('input, textarea, .friend-choice'))) return;
  try { canvas.focus({ preventScroll: true }); } catch (e) {}
}
new MutationObserver(refocusGame).observe(document.body, { childList: true });
document.addEventListener('click', function (e) {
  if (e.detail > 0) setTimeout(refocusGame, 0);   // a pointer's click, not Enter on a button
}, true);
window.addEventListener('keydown', function () {
  if (document.activeElement === document.body) refocusGame();
}, true);

// Canvas dimensions exist before WASM starts; only a real draw proves readiness.
window.blipCanvasReady=function(){
  fillCanvas();
  requestAnimationFrame(function(){requestAnimationFrame(function(){
    document.documentElement.setAttribute('data-game-ready','');hideLoader();
    // A machine started in the arcade waits on its title for the player's own Fire; Play on this page is that Fire.
    function play() {
      if(document.hidden) document.addEventListener('visibilitychange',play,{once:true});
      else if(getCoins()>0) pressStart();
    }
    if(playWanted&&!blipAppMode()) setTimeout(play,180);
  });});
};

// The GPU dropped the picture. An alert would hang a kiosk for good: load
// the page again, or the cabinet if that was tried in the last half minute.
canvas.addEventListener('webglcontextlost', function (e) {
  e.preventDefault();
  if (gameStopped) return;
  gameStopped = true;
  var again = true;
  try {
    again = Date.now() - (+sessionStorage.getItem('blip-gl-lost') || 0) > 30000;
    sessionStorage.setItem('blip-gl-lost', String(Date.now()));
  } catch (err) {}
  if (loader) loader.style.display = 'flex';
  if (statusEl) statusEl.textContent = 'ONE MOMENT';
  setTimeout(function () {
    if (again) window.location.reload();
    else leaveGame();
  }, 1200);
}, false);

// Pad, stick, keyboard and gamepad presses become canvas key events via BlipController; Rally's dial uses bindDial().

var isRally = window.location.pathname.indexOf('/rally/') !== -1;

// While the game is being played, <html data-live> pauses the decorative
// main-thread animations (logo glow, marquee bulbs): each one restyles and
// repaints every frame on the thread the game and the touch deck share.
(function () {
  var root = document.documentElement, t = null;
  window.addEventListener('keydown', function () {
    if (!t) root.setAttribute('data-live', '');
    else clearTimeout(t);
    t = setTimeout(function () { t = null; root.removeAttribute('data-live'); }, 4000);
  }, true);
}());

// Block the real keyboard from reaching the game while the coin wall is up.
// Not the high-score prompt's: its Enter and Escape are for the name field.
// Fire, Enter and 5 insert a coin at the wall; controls never add credit during play.
window.addEventListener('keydown', function (e) {
  // Keys for Play, Play with a friend and its choice are for those buttons: no coin, and not the game's.
  if (e.target && e.target.closest && e.target.closest('.friend-tab, #net-card, #need-coin-overlay')) return;
  var wall = overlay.classList.contains('visible');
  var coinKey = e.key === '5' || (wall && (e.key === ' ' || e.key === 'Enter'));
  var muteKey = e.key === 'm' || e.key === 'M';
  var leaveKey = e.key === 'Escape' || e.key === 'Backspace';
  // isTrusted: the deck and a gamepad send synthetic keys, gated elsewhere.
  if (coinKey && !e.repeat && e.isTrusted && getCoins() < MAX_COINS) { coinIn(); if (wall && e.key === ' ' && !gameIsReady()) playWanted = true; }
  if (wall && !coinKey && !muteKey && !leaveKey) e.stopImmediatePropagation();
}, true);

(function () {
  var game = GAME;
  var buttonSpecs = (game && game.buttons) || [{ key: ' ', code: 'Space' }];
  var primary = buttonSpecs[0] || { key: ' ', code: 'Space' };
  // blipBuildDeck has set the deck up from BLIP_GAMES (the game's buttons). Rally
  // has dials instead of the stick and pad, and hides them below.
  var twoUp = !isRally;
  var root = document.documentElement;

  function coinGated() { return overlay.classList.contains('visible'); }
  function dispatch(spec, type) {
    canvas.dispatchEvent(new KeyboardEvent(type, {
      bubbles: true, cancelable: true, key: spec.key, code: spec.code
    }));
  }
  // START taps the primary action — the title screen's "PRESS START", the
  // serve, the launch. SELECT leaves for the arcade's game grid (the trip
  // the BLIP logo makes) and is allowed even off the coin wall.
  function tapPrimary() {
    if(coinGated())return;
    // Held for a few frames: Brawler samples the key, and a press that is
    // down and up inside one frame never happened.
    dispatch(primary, 'keydown');
    setTimeout(function () { dispatch(primary, 'keyup'); }, 60);
  }
  // Backspace or Escape does it from the keyboard: a kiosk has no mouse for the logo.
  window.addEventListener('keydown', function (e) {
    if ((e.key !== 'Backspace' && e.key !== 'Escape') || e.repeat) return;
    if (e.target && e.target.closest && e.target.closest('input, textarea')) return;
    // Escape first closes a sheet open over the game; the controls card takes it before this.
    if (e.key === 'Escape' && document.querySelector('[aria-modal="true"]')) return;
    e.preventDefault();
    if (e.key === 'Escape') returnToCabinet(); else leaveGame();
  }, true);

  // The deck (<blip-deck>) lights what it is pressed with, and BlipController mirrors the keyboard and a gamepad
  // on it. In a one-player game the arrows are player ONE's own (P1_ALONE in the game), so a player-two name lights
  // player one's controls: by name alone it lit the idle second station.
  var deck = document.querySelector('blip-deck');
  function reflectInput(name, down) {
    if (twoUp && /^p2(up|down|left|right)$/.test(name)) {
      deck.press(name.slice(2), down);
      // the controller has just lit the idle second station too: only player one's stick moves
      if (down) deck.press(name, false);
    }
  }

  BlipController.init({
    canvas: canvas,
    buttons: buttonSpecs,
    keys: (game && game.keys) || null,
    gate: coinGated,
    feedback: feedbackTick,
    click: blipDeckClick,
    onInput: reflectInput,
    onStart: tapPrimary,
    onSelect: leaveGame
  });
  BlipController.bindKeyboard();
  BlipController.bindGamepad(pollGamepad);
  BlipController.bindDeck(deck);
  if (game && game.stick) deck.tuning = game.stick;

  // No controller to choose: the front end decides it (blipFrontendControls).
  var touchSpec = game && game.touch;
  var touchPlay = bindTouchPlay();
  window.blipReleaseTouch = touchPlay.release;


  // Touch drag sends positions; swipe sends keys. Serpent accepts picture swipes in every mode.
  // Touch screens only; a touchscreen laptop's mouse may hover-play the trackpad.
  function bindTouchPlay() {
    var none = { release: function () {}, resync: function () {} };
    if (!touchSpec || !blipHasTouch()) return none;
    var kind = touchSpec.kind;
    var SWIPE_PX = 22;                 // a flick this long turns the snake
    var pad = null;                    // the finger or pointer on the trackpad: { id, x, y, pressed, mouse, rect }, canvas fractions
    var swipe = null;                  // { id, x, y, moved }
    var fireHeld = false;
    var rect = null;

    var strip = document.getElementById('touch-strip');
    var bar = document.getElementById('topbar');
    var glass = strip.querySelector('.ts-glass'), half = strip.querySelector('.ts-half');

    // The trackpad is never wider than the game's picture: the canvas
    // letterboxed to the size the game reported (blip_picture).
    function fitStrip() {
      if (kind === 'action' && blipLandscape()) {
        glass.style.left = '0px';
        glass.style.width = '100%';
        return;
      }
      if (!bar) return;
      var cr = canvas.getBoundingClientRect(), br = bar.getBoundingClientRect();
      var pic = window.blipPicture, w = cr.width;
      if (pic && pic.w && pic.h) w = Math.min(cr.width, Math.round(cr.height * pic.w / pic.h));
      var left = cr.left + (cr.width - w) / 2;
      if (!blipLandscape()) {
        var innerLeft = Math.max(cr.left, br.left + 12);
        var innerRight = br.right - 12;
        w = Math.min(w, Math.max(0, innerRight - innerLeft));
        left = Math.max(innerLeft, Math.min(left, innerRight - w));
      }
      glass.style.left = Math.round(left - br.left) + 'px';
      glass.style.width = w + 'px';
    }
    window.addEventListener('blip-picture', fitStrip);
    window.addEventListener('resize', fitStrip);
    new MutationObserver(fitStrip).observe(root, {
      attributes: true, attributeFilter: ['data-layout']
    });
    new ResizeObserver(fitStrip).observe(canvas);
    fitStrip();
    var thumb = strip.querySelector('.ts-thumb');
    var arrow = strip.querySelector('.ts-arrow');

    // 0 = nothing, 1 = a PC's pointer hovering, 2 = pressed.
    window.blipTouchDown = function (slot) {
      if (coinGated()) return 0;
      var t = slot ? null : pad;
      return t ? (t.pressed ? 2 : 1) : 0;
    };
    window.blipTouchPos = function (slot, axis) {
      if (coinGated()) return 0;
      var t = slot ? null : pad;
      return t ? (axis ? t.y : t.x) : 0;
    };
    window.blipHaptic = function () {
      if (blipControls() === 'touch' && navigator.vibrate) {
        try { navigator.vibrate(12); } catch (e) {}
      }
    };

    // Where a finger lands is the whole picture: across the strip's width if it
    // is on the strip, one to one on the picture. Rally's bats move by how far
    // a finger drags, so they keep the picture's scale.
    function surfaceRect(e) {
      var onStrip = e.target && e.target.closest && e.target.closest('.ts-glass');
      return (kind === 'drag' && onStrip ? glass : canvas).getBoundingClientRect();
    }
    function frac(e, r) {
      r = r || rect;
      return { x: (e.clientX - r.left) / r.width, y: (e.clientY - r.top) / r.height };
    }
    function setFire(down) {
      if (down === fireHeld) return;
      fireHeld = down;
      if (!down || !coinGated()) dispatch(primary, down ? 'keydown' : 'keyup');
    }
    function tapKey(spec) {
      if (coinGated()) return;
      dispatch(spec, 'keydown');
      dispatch(spec, 'keyup');
    }
    function showThumb(t) {
      if (kind === 'drag' && t) {
        var sr = glass.getBoundingClientRect();
        thumb.style.transform = 'translateX(' + (rect.left + t.x * rect.width - sr.left) + 'px)';
      }
      var held = !!(pad || swipe);
      strip.classList.toggle('held', held);
      // The demo finger has made its point once the player has touched.
      if (held) strip.classList.add('used');
      half.classList.toggle('held', !!pad);
    }
    function flashArrow(dir) {
      arrow.setAttribute('data-dir', dir);
      arrow.classList.remove('flash');
      void arrow.offsetWidth;
      arrow.classList.add('flash');
    }
    // A PC plays the trackpad like a laptop's: the pointer moves the paddle
    // just by hovering over it (or the picture), a click is the tap.
    function onSurface(e) {
      return e.target === canvas || !!(e.target && e.target.closest && e.target.closest('.ts-glass'));
    }
    function placeMouse(e, pressed) {
      var f = frac(e);
      return (pad = { id: e.pointerId, x: f.x, y: f.y, pressed: pressed, mouse: true });
    }
    function dropMouse() {
      if (!pad || !pad.mouse) return;
      pad = null;
      if (kind === 'drag') setFire(false);
      showThumb(null);
    }

    // The hint follows whatever was used last: a touchscreen laptop has both.
    function noteInput(e) {
      var type = e.pointerType === 'mouse' ? 'mouse' : 'touch';
      if (strip.getAttribute('data-input') !== type) strip.setAttribute('data-input', type);
    }
    window.addEventListener('pointerdown', noteInput, true);
    window.addEventListener('pointermove', noteInput, true);

    // Touch-down blows a bubble (release missed drags); slides run and upward flicks jump.
    // BlipController injects the keys: the run is left or right, a bubble button1, a jump button2.
    var RUN_PX = 10, FLICK_PX = 20, LEASH_PX = 28;
    var plat = {};                     // pointerId -> { x0, y0, dir }
    function lightZones() {
      var any = Object.keys(plat).length > 0;
      half.classList.toggle('held', any);
      strip.classList.toggle('held', any);
      if (any) strip.classList.add('used');
    }
    function runTo(p, dir) {
      if (dir === p.dir) return;
      if (p.dir) BlipController.set(p.dir, false, { silentClick: true });
      if (dir) BlipController.set(dir, true, { silentClick: true });
      p.dir = dir;
    }
    function tapButton(name) {
      BlipController.set(name, true);
      setTimeout(function () { BlipController.set(name, false); }, 60);
      if (navigator.vibrate) { try { navigator.vibrate(8); } catch (e) {} }
    }
    function platDown(e) {
      plat[e.pointerId] = { x0: e.clientX, y0: e.clientY, dir: null };
      tapButton('button1');
      lightZones();
    }
    function platMove(e) {
      var p = plat[e.pointerId];
      if (!p) return;
      var dx = e.clientX - p.x0;
      if (dx > LEASH_PX) { p.x0 = e.clientX - LEASH_PX; dx = LEASH_PX; }
      if (dx < -LEASH_PX) { p.x0 = e.clientX + LEASH_PX; dx = -LEASH_PX; }
      runTo(p, dx > RUN_PX ? 'right' : dx < -RUN_PX ? 'left' : null);
      if (p.y0 - e.clientY > FLICK_PX) { tapButton('button2'); p.y0 = e.clientY; }
      else if (e.clientY > p.y0) p.y0 = e.clientY;
    }
    function platUp(e) {
      var p = plat[e.pointerId];
      if (!p) return;
      runTo(p, null);
      delete plat[e.pointerId];
      lightZones();
    }
    function platRelease() {
      for (var id in plat) platUp({ pointerId: id });
    }
    // The game changed mode and the shell let go of every key: a thumb still
    // running picks up again on its next move.
    function resync() {
      for (var id in plat) plat[id].dir = null;
      if (steer) steer.held = {};
    }

    // Action games share a relative thumb area and holdable touch actions.
    var steer = null;                  // the steering thumb: { id, x, y, held }
    var actionFingers = {};            // pointerId -> the button it holds
    function steering(id) { return !!steer && steer.id === id; }
    function steerAction(e) {
      if (!steering(e.pointerId)) return;
      var dx = e.clientX - steer.x, dy = e.clientY - steer.y;
      var next = { left: dx < -14, right: dx > 14, up: dy < -14, down: dy > 14 };
      ['left', 'right', 'up', 'down'].forEach(function (name) {
        if (next[name] === steer.held[name]) return;
        BlipController.set(name, next[name], { silentClick: true });
        steer.held[name] = next[name];
      });
      strip.classList.add('used');
      strip.classList.add('held');
    }
    function releaseAction(id) {
      if (steer && String(steer.id) === String(id)) {
        Object.keys(steer.held).forEach(function (name) {
          if (steer.held[name]) BlipController.set(name, false, { silentClick: true });
        });
        steer = null;
      }
      if (id in actionFingers) {
        var button = actionFingers[id];
        delete actionFingers[id];
        if (!Object.keys(actionFingers).some(function (key) { return actionFingers[key] === button; })) {
          BlipController.set('button' + button, false);
          var zone = strip.querySelector('.ts-action[data-button="' + button + '"]');
          if (zone) zone.classList.remove('held');
        }
      }
      if (!steer && !Object.keys(actionFingers).length) strip.classList.remove('held');
    }
    function actionDown(e) {
      if (kind !== 'action' || blipControls() !== 'touch' || onPageControl(e) || coinGated()) return false;
      var zone = e.target.closest && e.target.closest('.ts-action');
      if (zone) {
        var button = Number(zone.dataset.button);
        actionFingers[e.pointerId] = button;
        BlipController.set('button' + button, true);
        zone.classList.add('held');
        strip.classList.add('held', 'used');
        return true;
      } else if (onSurface(e)) {
        if (!steer) steer = { id: e.pointerId, x: e.clientX, y: e.clientY, held: {} };
        strip.classList.add('held', 'used');
        return true;
      }
      return false;
    }
    function actionTouch(t) {
      return { target: t.target, pointerId: 'touch-' + t.identifier, clientX: t.clientX, clientY: t.clientY };
    }
    // iOS may cancel PointerEvents when another finger lands. The TouchList
    // keeps each thumb's identity through simultaneous steering and attacks.
    document.addEventListener('touchstart', function (e) {
      if (kind !== 'action') return;
      for (var i = 0; i < e.changedTouches.length; i++) {
        if (actionDown(actionTouch(e.changedTouches[i]))) e.preventDefault();
      }
    }, { passive: false });
    document.addEventListener('touchmove', function (e) {
      if (kind !== 'action') return;
      for (var i = 0; i < e.changedTouches.length; i++) {
        var touch = actionTouch(e.changedTouches[i]);
        if (steering(touch.pointerId)) {
          steerAction(touch); e.preventDefault();
        }
      }
    }, { passive: false });
    ['touchend', 'touchcancel'].forEach(function (type) {
      document.addEventListener(type, function (e) {
        if (kind !== 'action') return;
        for (var i = 0; i < e.changedTouches.length; i++) releaseAction('touch-' + e.changedTouches[i].identifier);
      });
    });
    window.addEventListener('pointerdown', function (e) {
      if (e.pointerType !== 'mouse') return;
      if (actionDown(e)) e.preventDefault();
    }, { passive: false });
    window.addEventListener('pointermove', function (e) {
      if (kind === 'action' && e.pointerType === 'mouse' && steering(e.pointerId)) {
        e.preventDefault(); steerAction(e);
      }
    }, { passive: false });
    window.addEventListener('pointerup', function (e) { if (kind === 'action' && e.pointerType === 'mouse') releaseAction(e.pointerId); });
    window.addEventListener('pointercancel', function (e) { if (kind === 'action' && e.pointerType === 'mouse') releaseAction(e.pointerId); });

    window.addEventListener('pointerdown', function (e) {
      if (kind !== 'platform') return;
      if (blipControls() !== 'touch' || onPageControl(e) || coinGated()) return;
      e.preventDefault();
      platDown(e);
    }, { passive: false });
    window.addEventListener('pointermove', function (e) {
      if (kind === 'platform' && plat[e.pointerId]) { e.preventDefault(); platMove(e); }
    }, { passive: false });
    window.addEventListener('pointerup', function (e) { if (kind === 'platform') platUp(e); });

    window.addEventListener('pointerdown', function (e) {
      if (kind === 'platform' || kind === 'action') return;
      var on = blipControls() === 'touch';
      if (!on && !(kind === 'swipe' && e.target === canvas && e.pointerType !== 'mouse')) return;
      if (onPageControl(e) || coinGated()) return;
      e.preventDefault();
      rect = surfaceRect(e);
      if (kind === 'swipe') {
        if (swipe) return;               // the first finger keeps the swipe
        swipe = { id: e.pointerId, x: e.clientX, y: e.clientY, moved: false };
      } else if (e.pointerType === 'mouse') {
        placeMouse(e, true);
        if (kind === 'drag') setFire(true);
      } else {
        // A second finger would take the control from the first, and lifting it would drop both.
        if (pad && !pad.mouse) return;
        var r = surfaceRect(e), f = frac(e, r);
        pad = { id: e.pointerId, x: f.x, y: f.y, pressed: true, mouse: false, rect: r };
        if (kind === 'drag') setFire(true);
      }
      showThumb(pad);
    }, { passive: false });

    window.addEventListener('pointermove', function (e) {
      if (swipe && e.pointerId === swipe.id) {
        e.preventDefault();
        var dx = e.clientX - swipe.x, dy = e.clientY - swipe.y;
        if (Math.max(Math.abs(dx), Math.abs(dy)) < SWIPE_PX) return;
        swipe.x = e.clientX; swipe.y = e.clientY; swipe.moved = true;
        // Kubo hops on diagonals: a flick snaps to the nearest one and taps both its keys at once. Each flick is a hop.
        if (touchSpec.diagonal) {
          var keys = [dy > 0 ? 'down' : 'up', dx > 0 ? 'right' : 'left'];
          if (keys.join('-') === swipe.dir || coinGated()) return;
          swipe.dir = keys.join('-');
          var spec = function (k) { var c = 'Arrow' + k.charAt(0).toUpperCase() + k.slice(1); return { key: c, code: c }; };
          keys.forEach(function (k) { dispatch(spec(k), 'keydown'); });
          keys.forEach(function (k) { dispatch(spec(k), 'keyup'); });
          flashArrow(keys.join('-'));
          return;
        }
        var dir = Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 'right' : 'left') : (dy > 0 ? 'down' : 'up');
        // Re-anchor, so one drag can chain turns round a corner; a straight
        // drag turns once.
        if (dir === swipe.dir) return;
        swipe.dir = dir;
        var code = 'Arrow' + dir.charAt(0).toUpperCase() + dir.slice(1);
        tapKey({ key: code, code: code });
        flashArrow(dir);
        return;
      }
      if (e.pointerType === 'mouse' && kind === 'drag') {
        var held = !!(pad && pad.mouse && pad.pressed);
        if (blipControls() !== 'touch' || coinGated() || (!held && !onSurface(e))) { dropMouse(); return; }
        if (!held) rect = surfaceRect(e);
        showThumb(placeMouse(e, held));
        return;
      }
      if (pad && pad.id === e.pointerId) {
        e.preventDefault();
        var f = frac(e, pad.rect);
        pad.x = f.x; pad.y = f.y;
        showThumb(pad);
      }
    }, { passive: false });

    function end(e) {
      if (swipe && e.pointerId === swipe.id) {
        if (!swipe.moved && e.type === 'pointerup') tapKey(primary);
        swipe = null;
      }
      if (pad && pad.id === e.pointerId) {
        // The mouse goes back to hovering if it is still over the trackpad.
        if (pad.mouse && e.type === 'pointerup' && onSurface(e)) pad.pressed = false;
        else pad = null;
      }
      if (kind === 'drag' && !(pad && pad.pressed)) setFire(false);
      showThumb(pad);
    }
    window.addEventListener('pointerup', end);
    // iOS cancels fingers that are still down when a second one moves
    // (controller.js), so a finger's pointercancel is not a lift; the
    // last finger's touchend releases everything instead.
    window.addEventListener('pointercancel', function (e) { if (e.pointerType === 'mouse') end(e); });
    ['touchend', 'touchcancel'].forEach(function (t) {
      document.addEventListener(t, function (e) { if (!e.touches.length) release(); }, { passive: true });
    });
    document.documentElement.addEventListener('mouseleave', function () {
      if (pad && pad.mouse && !pad.pressed) dropMouse();
    });

    function release() {
      platRelease();
      if (kind === 'action') {
        if (steer) releaseAction(steer.id);
        Object.keys(actionFingers).forEach(releaseAction);
      }
      pad = null;
      swipe = null;
      setFire(false);
      showThumb(null);
    }
    window.addEventListener('blur', release);
    document.addEventListener('visibilitychange', function () {
      if (document.hidden) release();
    });
    return { release: release, resync: resync };
  }

  // ---- Rally: the deck's dial steers the bat ----
  // A tap on the picture starts the game that waits for it, and serves in Rally. (The strip and a swipe game's picture
  // read their own taps.)
  if (blipHasTouch()) canvas.addEventListener('touchstart', function () {
    if (blipControls() === 'touch' || (game && game.touch && game.touch.kind === 'swipe') || coinGated()) return;
    if (isRally || !root.hasAttribute('data-in-play')) pressStart();
  }, { passive: true });
  if (isRally) {
    // a finger, a mouse or a pen
    BlipController.bindDial(document.querySelector('blip-deck'), {
      up:   { key: 'ArrowUp',   code: 'ArrowUp' },
      down: { key: 'ArrowDown', code: 'ArrowDown' },
      tap:  { key: ' ', code: 'Space' },
      sweep: blipDial.sweep,
      position: blipDial.position,
      // A match plays a key DELAY ticks late: let go about that much travel early (friend.js sets the match later).
      get lead() { return window.blipNetMatch ? 0.12 : 0.03; }
    });
    return;
  }

  // Called from WASM when a game changes mode (0 one player, 1 two, 2 a title open to a second): one player at each
  // device, so the shell only lets go of every key. This runs inside the game's frame: a key-up injected now re-enters
  // miniquad's event handler and panics, so let go once the frame returns.
  // The title is back, or a way to play is chosen on it.
  window.blipSetMode = function () {
    endOver();
    queueMicrotask(function () {
      BlipController.releaseAll();
      touchPlay.resync();
    });
  };

  // The deck is built: fit the picture to what it covers, and once more next
  // frame for the separately injected marquee.
  fillCanvas();
  requestAnimationFrame(fillCanvas);

}());


})();
