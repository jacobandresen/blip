/* What every BLIP page shares: the games, coins,
 * the layout rule, sound on/off, fullscreen and the front-end choice. Load
 * it before cabinet.js; the home screen loads it alone. */
var BLIP_CORE_SRC = document.currentScript ? document.currentScript.src : location.href;
var MAX_COINS = 5;

// A held finger must never raise a context menu (Android does, and it cancels the touch).
document.addEventListener('contextmenu', function (e) {
  if (!(e.target.closest && e.target.closest('input, textarea, [contenteditable]'))) e.preventDefault();
});
var TWO_PLAYER_KEYS = {
  up: { key: 'w', code: 'KeyW' }, down: { key: 's', code: 'KeyS' },
  left: { key: 'a', code: 'KeyA' }, right: { key: 'd', code: 'KeyD' },
  p2up: { key: 'ArrowUp', code: 'ArrowUp' }, p2down: { key: 'ArrowDown', code: 'ArrowDown' },
  p2left: { key: 'ArrowLeft', code: 'ArrowLeft' }, p2right: { key: 'ArrowRight', code: 'ArrowRight' },
  p2button1: { key: 'j', code: 'KeyJ' }, p2button2: { key: 'k', code: 'KeyK' }
};

/* ---- Layout: upright or landscape ----
 * One rule for every page's deck, applied as <html data-layout> and kept
 * current on resize, so the landing page and a game lay the bar out alike. */
function blipLandscape() {
  return window.innerHeight <= 520 && window.innerWidth > window.innerHeight * 1.25;
}
/** A phone: its game pages show the picture to the screen's edges (blip.css "On a phone"). */
function blipPhone() { return blipHasTouch() && (blipLandscape() || innerWidth <= 620); }
function blipApplyLayout() {
  var layout = blipLandscape() ? 'landscape' : 'upright';
  document.documentElement.setAttribute('data-layout', layout);
  document.querySelectorAll('blip-deck').forEach(function (deck) { deck.setAttribute('layout', layout); });
}
blipApplyLayout();
window.addEventListener('resize', blipApplyLayout);
window.addEventListener('orientationchange', blipApplyLayout);

/** The controller in use: 'pad', 'stick' or 'touch' (the strip, only on a
 * game that has one). */
function blipControls() {
  var root = document.documentElement;
  if (root.hasAttribute('data-touch')) return 'touch';
  return root.getAttribute('data-controls') === 'stick' ? 'stick' : 'pad';
}

/** A touch screen: the only place the touch strip is offered. */
function blipHasTouch() {
  return ('ontouchstart' in window) || navigator.maxTouchPoints > 0;
}

var blipControlOverride = null;
/** Touch devices start in touch mode, with a remembered player choice. */
function blipFrontendControls() {
  var game = blipGameFromPath(window.BLIP_DECK_GAME ? '/' + window.BLIP_DECK_GAME + '/' : location.pathname);
  var asked = blipControlOverride || new URLSearchParams(location.search).get('controls');
  if (game && game.slug !== 'rally' && blipHasTouch()) {
    if (asked === 'stick' || asked === 'pad' || asked === 'touch') return asked;
    try { asked = localStorage.getItem('blip-touch-controls'); } catch (e) {}
    return asked === 'stick' || asked === 'pad' ? asked : 'touch';
  }
  // Rally and non-touch devices keep their established deck selection.
  if (asked === 'stick' || asked === 'pad' || asked === 'touch') return asked;
  return blipFreePlay() ? 'touch' : 'stick';
}

/** Apply the front end's controller as <html data-controls> (+ data-touch). */
function blipApplyControls() {
  var root = document.documentElement;
  var game = blipGameFromPath(window.BLIP_DECK_GAME ? '/' + window.BLIP_DECK_GAME + '/' : window.location.pathname);
  var fixed = blipFrontendControls();
  var touch = fixed === 'touch' && !!(game && game.touch) && blipHasTouch();
  root.setAttribute('data-controls', fixed === 'stick' ? 'stick' : 'pad');
  document.querySelectorAll('blip-deck').forEach(function (deck) { deck.setAttribute('controls', blipDeckControls()); });
  if (touch) root.setAttribute('data-touch', game.touch.kind);
  else root.removeAttribute('data-touch');
}
/* Pages cross-fade between the arcade and a game where the browser has cross-document view transitions. */
function blipNativePageTransitions() {
  return 'onpageswap' in window && 'onpagereveal' in window && CSS.supports('view-transition-name', 'none');
}
/* The game page's machine on a computer: its monitor the shape of the arcade's cabinet's (267 x 219), as wide as the
 * height there is allows, at most 960 and inside the window's 16px margins. arcade.js aims its walk-up by it. */
var BLIP_MONITOR_ASPECT = 267 / 219;
function blipCabinetWidth(monitorHeight) {
  return Math.round(Math.min(960, innerWidth - 32, monitorHeight * BLIP_MONITOR_ASPECT));
}
function blipSetControls(choice) {
  if (!blipHasTouch() || !/^(touch|stick|pad)$/.test(choice)) return;
  var game = blipGameFromPath(location.pathname);
  if (!game || game.slug === 'rally') return;
  if (window.blipReleaseTouch) window.blipReleaseTouch();
  if (window.BlipController) BlipController.releaseAll();
  blipControlOverride = choice;
  try { localStorage.setItem('blip-touch-controls', choice); } catch (e) {}
  if (new URLSearchParams(location.search).has('controls')) {
    var url = new URL(location.href);
    url.searchParams.delete('controls');
    history.replaceState(null, '', url.pathname + url.search + url.hash);
  }
  blipApplyControls();
  window.dispatchEvent(new Event('blip-controls-changed'));
}

/* ---- Per-game cabinet identity ---- Card colours on the landing page,
 * marquee and bezel glow on each game page. `accent` is an "r, g, b" triple
 * so CSS can build solid and translucent colours. */
// `buttons` map deck caps; `stick` accepts engage/release and maxR pixels plus hysteresis degrees.
// `touch.kind`: drag follows a finger, swipe steers by flick,
// platform runs/blows/jumps, action steers by dragging and has holdable actions.
// `legend` is the control list printed on the cabinet's screen in the arcade.
// `capLabel` is printed on the panel by a one-button game's caps (default FIRE; a two-button game labels its `buttons`).
// `medals`: the scores that win bronze, silver and gold (bots measured 2026-12-19 over 3 minutes: bronze just past random
// play, silver a good game, gold two to three times that).
// `net: true` offers the game for two devices (blip_net.js, lobby.html).
// `controls` is the key legend a PC sees after the first coin: [label, keys, alternative keys]; `hint` labels the touch strip; `mouseHint` labels a touchscreen laptop's mouse controls.
var BLIP_GAMES = {
  serpent:            { name: 'SERPENT', medals: [300, 2000, 8000], legend: 'STEER',  accent: '50, 200, 50', capLabel: 'START', touchControls: [['STEER',['SWIPE']],['START',['TAP']]], controls: [['STEER',['↑','←','↓','→'],['W','A','S','D']],['START',['SPACE']]],
                         touch: { kind: 'swipe', hint: 'Swipe to steer', mouseHint: 'Click and drag to steer' } },
  bouncer:            { name: 'BOUNCER', medals: [1000, 5000, 15000], legend: 'MOVE · LAUNCH',  accent: '0, 200, 200', capLabel: 'LAUNCH', touchControls: [['MOVE',['DRAG']],['LAUNCH',['TAP']]], controls: [['MOVE',['←','→'],['A','D']],['LAUNCH',['SPACE']]],
                         touch: { kind: 'drag', hint: 'Tap to launch', mouseHint: 'Point to move &middot; Click to launch' } },
  defender:  { name: 'DEFENDER', medals: [1500, 6000, 15000], legend: 'MOVE · FIRE', accent: '200, 50, 200', touchControls: [['MOVE',['DRAG']],['FIRE',['HOLD']]], controls: [['MOVE',['←','→'],['A','D']],['FIRE',['SPACE']]],
                         touch: { kind: 'drag', hint: 'Hold to fire', mouseHint: 'Point to move &middot; Hold the button to fire' } },
  // Rally plays by its dial on every device: no touch strip.
  rally:              { name: 'RALLY', legend: 'BAT · SERVE',    accent: '220, 50, 50', net: true, capLabel: 'SERVE', touchControls: [['MOVE YOUR BAT',['SPIN THE DIAL']],['SERVE',['TAP']]], controls: [['YOUR BAT',['W','S'],['↑','↓']],['SERVE',['SPACE']]] },
  meteors:            { name: 'METEORS', medals: [800, 2500, 8000], legend: 'TURN · THRUST · FIRE',  accent: '180, 180, 180', touchControls: [['TURN AND THRUST',['DRAG']],['FIRE',['TOUCH FIRE']],['HYPERSPACE',['TOUCH HYPERSPACE']]], controls: [['TURN',['←','→'],['A','D']],['THRUST',['↑'],['W']],['FIRE',['SPACE']],['HYPERSPACE',['Z']]],
                         touch: { kind: 'action', hint: 'Drag to turn and thrust', actions: ['FIRE', 'HYPER'] },
                         buttons: [{ key: ' ', code: 'Space', label: 'FIRE' }, { key: 'z', code: 'KeyZ', label: 'HYPER' }] },
  // Two caps; holding toward hits high. `keys` maps P1 to WASD.
  brawler:            { name: 'BRAWLER', medals: [20000, 75000, 200000], legend: 'MOVE · PUNCH · KICK', accent: '220, 60, 40', net: true, touchControls: [['MOVE',['DRAG']],['PUNCH',['TOUCH PUNCH']],['KICK',['TOUCH KICK']]], controls: [['MOVE',['←','→'],['A','D']],['PUNCH',['SPACE'],['F']],['KICK',['Z'],['G']]],
                         touch: { kind: 'action', hint: 'Drag to move', actions: ['PUNCH', 'KICK'] },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'PUNCH' },
                                   { key: 'g', code: 'KeyG', label: 'KICK' }],
                         keys: TWO_PLAYER_KEYS,
                         stick: { engage: 10, release: 6, maxR: 54, hyst: 10 } },
  // A tribute to Bubble Bobble. Two caps: bubble (fire) and jump; up
  // jumps too. Like Brawler, player one is WASD so the arrows are player
  // two's, who drops in with their own bubble or jump.
  bubbler:            { name: 'BUBBLER', medals: [10000, 30000, 80000], sticker: 'かわいい', legend: 'RUN · BUBBLE · JUMP', accent: '120, 210, 255', net: true, touchControls: [['RUN',['SLIDE']],['BUBBLE',['TAP']],['JUMP',['FLICK UP']]], controls: [['RUN',['←','→'],['A','D']],['BUBBLE',['SPACE'],['F']],['JUMP',['↑'],['W']]],
                         touch: { kind: 'platform', hint: 'Touch to bubble &middot; slide to run &middot; swipe up to jump',
                                  mouseHint: 'Drag to run &middot; click to bubble &middot; drag up to jump' },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'BUBBLE' },
                                   { key: 'g', code: 'KeyG', label: 'JUMP' }],
                         keys: TWO_PLAYER_KEYS },
  // A bullet-weaving shooter: fine nudges. A small dead zone, a long pivot
  // leash so re-centring neutralises, and a firm notch so a dodge holds.
  raider:         { name: 'RAIDER', medals: [50000, 250000, 750000], legend: 'STEER · FIRE', accent: '50, 100, 220', net: true, touchControls: [['STEER AND THROTTLE',['DRAG']],['FIRE',['TOUCH FIRE']],['BREAK',['TOUCH BREAK']]], controls: [['STEER',['←','→'],['A','D']],['THROTTLE',['↑','↓'],['W','S']],['FIRE',['SPACE']],['BREAK',['G'],['Z']]],
                         touch: { kind: 'action', hint: 'Drag to steer and throttle', actions: ['FIRE', 'BREAK'] },
                         buttons: [{ key: ' ', code: 'Space', label: 'FIRE' }, { key: 'g', code: 'KeyG', label: 'BREAK' }],
                         stick: { engage: 11, release: 6, maxR: 58, hyst: 12 } },
  // Viper-inspired trail arena: relative left/right turns, passable dim gaps.
  // Space only starts/restarts; J joins player two. Drag steers by horizontal position.
  adder:              { name: 'ADDER', medals: [200, 600, 1500], legend: 'TURN LEFT · RIGHT', accent: '224, 160, 52', net: true, touchControls: [['STEER',['DRAG']],['START',['TAP']]], controls: [['TURN',['A','D'],['←','→']],['START',['SPACE']]],
                         buttons: [{ key: ' ', code: 'Space', label: 'START' }],
                         keys: Object.assign({}, TWO_PLAYER_KEYS, { p2button2: TWO_PLAYER_KEYS.p2button1 }),
                         touch: { kind: 'drag', hint: 'Drag left/right to steer &middot; tap to start',
                                  mouseHint: 'Point left/right to steer &middot; click to start' } },
  // A maze shooter in the spirit of Wizard of Wor: 4-way stick, A casts a
  // bolt down the corridor, B casts reveal. Two caps on a snappable stick.
  warlock:            { name: 'WARLOCK', medals: [500, 2500, 7500], legend: 'MOVE · BOLT · REVEAL', accent: '150, 60, 200', net: true, cabinetTitle: true, touchControls: [['MOVE',['DRAG']],['BOLT',['TOUCH BOLT']],['REVEAL',['TOUCH REVEAL']]], controls: [['MOVE',['←','↑','↓','→'],['W','A','S','D']],['BOLT',['SPACE'],['F']],['REVEAL',['Z'],['G']]],
                         touch: { kind: 'action', hint: 'Drag to move', actions: ['BOLT', 'REVEAL'] },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'BOLT' },
                                   { key: 'g', code: 'KeyG', label: 'REVEAL' }],
                         keys: TWO_PLAYER_KEYS,
                         stick: { engage: 10, release: 6, maxR: 54, hyst: 10 } },
  // A paper round in the spirit of Paperboy: houses on both sides, A throws left and B right. The stick steers
  // (a damped, handlebar-like pull) and pedals. A second player climbs on the back of the tandem: the front seat
  // steers and throws left, the back seat pedals and throws right.
  rounds:             { name: 'ROUNDS', medals: [500, 2000, 6000], legend: 'STEER · THROW LEFT · RIGHT', accent: '240, 120, 150', net: true, touchControls: [['STEER AND PEDAL',['DRAG']],['THROW LEFT',['TOUCH LEFT']],['THROW RIGHT',['TOUCH RIGHT']]], controls: [['STEER',['A','D'],['←','→']],['FASTER · SLOWER',['W','S'],['↑','↓']],['THROW LEFT',['F'],['SPACE']],['THROW RIGHT',['G'],['Z']]],
                         touch: { kind: 'action', hint: 'Drag to steer and pedal', actions: ['LEFT', 'RIGHT'] },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'LEFT' },
                                   { key: 'g', code: 'KeyG', label: 'RIGHT' }],
                         keys: TWO_PLAYER_KEYS,
                         stick: { engage: 10, release: 6, maxR: 54, hyst: 10 } },
  // A cube-hopper in the spirit of Q*bert: four diagonal hops and a stomp. A straight push hops the diagonal a
  // quarter turn clockwise (up hops up-right), so arrows work; a swipe snaps to the nearest diagonal.
  kubo:               { name: 'KUBO', medals: [1500, 10000, 25000], legend: 'HOP · STOMP', accent: '250, 196, 60', net: true, touchControls: [['HOP',['SWIPE']],['STOMP',['TAP']]], controls: [['HOP',['↑','→','↓','←'],['W','D','S','A']],['STOMP',['SPACE'],['F']]],
                         touch: { kind: 'swipe', diagonal: true, hint: 'Swipe to hop &middot; tap to stomp', mouseHint: 'Click and drag to hop &middot; click to stomp' },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'STOMP' }],
                         keys: TWO_PLAYER_KEYS },
  // A coastal road trip in the spirit of OutRun: the stick steers, A is the gas and B the brake (both down brakes).
  // Automatic gears; the road forks left (gentler) or right (harder) at the end of every stage.
  coast:              { name: 'COAST', medals: [15000, 50000, 120000], legend: 'STEER · GAS · NITRO · BRAKE', accent: '40, 180, 150', touchControls: [['STEER',['DRAG']],['GAS',['ALWAYS ON']],['NITRO',['TOUCH NITRO']],['BRAKE',['TOUCH BRAKE']]], controls: [['STEER',['←','→'],['A','D']],['GAS',['↑'],['W']],['NITRO',['SPACE'],['F']],['BRAKE',['Z','↓'],['G','S']]],
                         touch: { kind: 'action', hint: 'Drag to steer', actions: ['NITRO', 'BRAKE'] },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'NITRO' },
                                   { key: 'g', code: 'KeyG', label: 'BRAKE' }],
                         stick: { engage: 10, release: 6, maxR: 54, hyst: 10 } },
  // A tube shooter in the spirit of Gyruss: the stick points to a place on the ring and the ship flies the short way
  // round to it; pushing on toward where it already is carries it on round.
  orbit:              { name: 'ORBIT', medals: [20000, 100000, 250000], legend: 'FLY ROUND · FIRE · CANNON', accent: '236, 72, 148', net: true, touchControls: [['FLY ROUND',['DRAG']],['FIRE',['TOUCH FIRE']],['CANNON',['TOUCH CANNON']]], controls: [['FLY ROUND',['←','↑','↓','→'],['W','A','S','D']],['FIRE',['SPACE'],['F']],['CANNON',['Z'],['G']]],
                         touch: { kind: 'action', hint: 'Drag round the ring', actions: ['FIRE', 'CANNON'] },
                         buttons: [{ key: 'f', code: 'KeyF', label: 'FIRE' },
                                   { key: 'g', code: 'KeyG', label: 'CANNON' }],
                         keys: TWO_PLAYER_KEYS,
                         stick: { engage: 10, release: 6, maxR: 54, hyst: 10 } }
};

// Two can play: with a friend, on two devices (Play with a friend).
/* ---- Today's game ---- One game a day, the same for everyone (the local date picks it), won by taking its bronze medal.
 * The days won in a row are kept on this device. */
function blipToday() {
  var now = new Date(), day = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 864e5;
  var slugs = Object.keys(BLIP_GAMES).filter(function (s) { return BLIP_GAMES[s].medals; });
  var slug = slugs[day % slugs.length], kept = {};
  try { kept = JSON.parse(localStorage.getItem('blip-today') || '{}') || {}; } catch (e) {}
  var row = kept.day >= day - 1 && kept.day <= day ? kept.row | 0 : 0;
  return { slug: slug, day: day, goal: BLIP_GAMES[slug].medals[0], won: kept.day === day, row: row };
}
/** A finished game's score: wins the day if it is today's and good enough. Returns the days in a row, 0 if not won now. */
function blipWinToday(slug, score) {
  var today = blipToday();
  if (today.won || slug !== today.slug || score < today.goal) return 0;
  try { localStorage.setItem('blip-today', JSON.stringify({ day: today.day, row: today.row + 1 })); } catch (e) {}
  return today.row + 1;
}
/* ---- Medals ---- Won by this browser's best score; every place a game is picked shows them, so there is one to come back for. */
function blipBest(slug) {
  try { return parseInt(localStorage.getItem('blip-best-' + slug) || '0', 10) || 0; } catch (e) { return 0; }
}
/** How many of a game's three medals are won. */
function blipMedalsWon(slug) {
  var best = blipBest(slug);
  return (BLIP_GAMES[slug].medals || []).filter(function (at) { return best >= at; }).length;
}
/** Three dots, bronze, silver and gold, the won ones lit; '' before the first. */
function blipMedalDots(slug) {
  var won = blipMedalsWon(slug);
  return won ? '<span class="medal-dots" data-won="' + won + '" aria-hidden="true"><i></i><i></i><i></i></span>' : '';
}
function blipTwoPlayer(slug) {
  return !!BLIP_GAMES[slug].net;
}
function blipPlayers(slug) { return blipTwoPlayer(slug) ? '1 or 2 players' : '1 player'; }

// Pick out the game slug from a shell-page URL, e.g. "/blip/serpent/index.html"
// or "/serpent/" both resolve to "serpent". Returns null off the game pages.
function blipGameFromPath(pathname) {
  var m = /\/([a-z_]+)\/(?:index\.html)?$/i.exec(pathname || '');
  var g = m && BLIP_GAMES[m[1]];
  return g ? Object.assign({ slug: m[1], players: 1, touch: null, cabinetTitle: false }, g) : null;
}

/** The deck's controller: Rally's dial (<html data-dials>), else the page's stick or pad. */
function blipDeckControls() {
  var root = document.documentElement;
  return root.hasAttribute('data-dials') ? 'dial' : root.getAttribute('data-controls') === 'pad' ? 'pad' : 'stick';
}

/* The game's control deck (<blip-deck>, from jsDelivr), set up from BLIP_GAMES: one player at each device (a friend
 * plays on their own); the game's buttons by their legends; the page's controller and layout. A cabinet in the arcade's
 * aisle shows its game's deck (machine-deck.html?game=<slug>). */
function blipBuildDeck() {
  var deck = document.querySelector('blip-deck'), root = document.documentElement;
  var game = blipGameFromPath(window.BLIP_DECK_GAME ? '/' + window.BLIP_DECK_GAME + '/' : location.pathname);
  if (!game) return;
  if (root.hasAttribute('data-deck-preview')) root.setAttribute('data-machine', game.slug);
  var labels = (game.buttons || [{}]).map(function (b) { return b.label || game.capLabel || 'FIRE'; });
  deck.setAttribute('buttons', JSON.stringify(labels));
  deck.setAttribute('controls', blipDeckControls());
  deck.setAttribute('layout', root.getAttribute('data-layout') || 'upright');
  deck.setAttribute('aria-label', 'Controls');
  if (game.touch && blipHasTouch()) deck.parentElement.appendChild(blipTouchStrip(game.touch));
}

/* The touch strip: a glass trackpad in place of the deck, and action buttons. One player at each device. */
function blipTouchStrip(touch) {
  var kind = touch.kind;
  var actions = kind === 'action' ? '<div class="ts-actions">' + touch.actions.map(function (label, i) {
    return '<div class="ts-action" data-button="' + (i + 1) + '">' + label + '</div>';
  }).join('') + '</div>' : '';
  var strip = document.createElement('div');
  strip.id = 'touch-strip';
  strip.setAttribute('aria-hidden', 'true');
  strip.innerHTML = '<div class="ts-glass"><div class="ts-half" data-slot="0"></div>' + actions + '<span class="ts-demo"></span><span class="ts-thumb"></span><span class="ts-arrow"></span>' +
    '<span class="ts-hint for-touch">' + (kind === 'drag' ? 'Drag to move &middot; ' : '') + touch.hint + '</span>' +
    '<span class="ts-hint for-mouse">' + (touch.mouseHint || touch.hint) + '</span></div>';
  return strip;
}

// Before first paint, so no controller flashes. data-has-touch shows the
// TOUCH badges on the landing page.
blipApplyControls();
if (blipHasTouch()) document.documentElement.setAttribute('data-has-touch', '');

function getCoins() {
  try {
    var n = parseInt(sessionStorage.getItem('blip-coins') || '0', 10);
    return isNaN(n) ? 0 : Math.min(Math.max(n, 0), MAX_COINS);
  } catch (e) { return 0; }
}

function saveCoins(n) {
  try { sessionStorage.setItem('blip-coins', n); } catch (e) {}
}


/* ---- Sound on / off ---- The choice is stored ('blip-mute'). The games'
 * sounds are Howler's, muted there; the cabinet's own (coins, clicks) all
 * leave through blipOut(), one gain that is shut while muted. */
var _blipOut = null;
function blipMuted() { try { return localStorage.getItem('blip-mute') === '1'; } catch (e) { return false; } }
function blipOut(ctx) {
  if (!_blipOut || _blipOut.context !== ctx) {
    _blipOut = ctx.createGain();
    _blipOut.connect(ctx.destination);
  }
  _blipOut.gain.value = blipMuted() ? 0 : 1;
  return _blipOut;
}
/** A source of white noise `seconds` long, scaled by shape(t, p) (seconds in, share done) when given. */
function blipNoise(ctx, seconds, shape) {
  var buffer = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * seconds), ctx.sampleRate), data = buffer.getChannelData(0);
  for (var i = 0; i < data.length; i++) data[i] = (Math.random() * 2 - 1) * (shape ? shape(i / ctx.sampleRate, i / data.length) : 1);
  var source = ctx.createBufferSource();
  source.buffer = buffer;
  return source;
}
function blipSyncMuteButton(on) {
  var btn = document.getElementById('mute-btn');
  if (!btn) return;
  btn.setAttribute('aria-pressed', on ? 'true' : 'false');
  btn.setAttribute('aria-label', on ? 'Unmute arcade sound' : 'Mute arcade sound');
  btn.title = on ? 'Sound muted (M)' : 'Sound on (M)';
}
function blipSetMuted(on) {
  try { localStorage.setItem('blip-mute', on ? '1' : '0'); } catch (e) {}
  if (typeof Howler !== 'undefined') Howler.mute(on);
  if (_blipOut) _blipOut.gain.value = on ? 0 : 1;
  document.documentElement.toggleAttribute('data-muted', on);
  blipSyncMuteButton(on);
}
if (blipMuted()) {
  document.documentElement.setAttribute('data-muted', '');
  if (typeof Howler !== 'undefined') Howler.mute(true);
}

/* Restore the saved fullscreen layout after navigation. */
(function () {
  var root = document.documentElement;
  var KEY = 'blip-fullscreen';
  var enter = root.requestFullscreen || root.webkitRequestFullscreen;
  function wanted() {
    if (root.hasAttribute('data-deck-preview')) return false;
    try { return localStorage.getItem(KEY) === '1'; } catch (e) { return false; }
  }
  function inBrowserFullscreen() {
    return !!(document.fullscreenElement || document.webkitFullscreenElement);
  }
  function request() {
    if (!enter || inBrowserFullscreen()) return;
    try {
      var p = enter.call(root);
      // Refused (an embedded page, no gesture yet): the layout still holds.
      if (p && p.catch) p.catch(function () {});
    } catch (e) {}
  }
  // In fullscreen a mouse left lying loses its pointer after three seconds.
  var cursorT = null;
  function wakeCursor() {
    root.removeAttribute('data-cursor-idle');
    clearTimeout(cursorT);
    if (!root.hasAttribute('data-fullscreen')) return;
    cursorT = setTimeout(function () { root.setAttribute('data-cursor-idle', ''); }, 3000);
  }
  ['mousemove', 'mousedown'].forEach(function (ev) {
    window.addEventListener(ev, wakeCursor, { passive: true });
  });

  function apply(on) {
    root.toggleAttribute('data-fullscreen', on);
    wakeCursor();
    if (typeof window.onBlipFullscreenChange === 'function') {
      try { window.onBlipFullscreenChange(on); } catch (e) {}
    }
  }
  function set(on) {
    try { localStorage.setItem(KEY, on ? '1' : '0'); } catch (e) {}
    apply(on);
  }
  // From a button: into the browser's fullscreen at once (this click is the gesture it needs), or out of it.
  window.blipSetFullscreen = function (on) {
    set(on);
    if (on) request();
    else if (inBrowserFullscreen()) { var exit = document.exitFullscreen || document.webkitExitFullscreen; try { var p = exit && exit.call(document); if (p && p.catch) p.catch(function () {}); } catch (e) {} }
  };
  // Before first paint where this script is in <head>.
  if (wanted()) root.setAttribute('data-fullscreen', '');

  function build() {
    window.addEventListener('keydown', function (e) {
      if ((e.key !== 'm' && e.key !== 'M') || e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.target && e.target.closest && e.target.closest('input, textarea')) return;
      blipSetMuted(!blipMuted());
    }, true);
    apply(wanted());
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', build);
  else build();

  // Esc, or the browser's own way out, turns the mode off. Leaving the page
  // drops real fullscreen too, and that must not count: the choice has to
  // survive into the next page.
  var leaving = false;
  ['beforeunload', 'pagehide'].forEach(function (ev) {
    window.addEventListener(ev, function () { leaving = true; });
  });
  ['fullscreenchange', 'webkitfullscreenchange'].forEach(function (ev) {
    document.addEventListener(ev, function () {
      if (leaving) return;
      if (!inBrowserFullscreen() && root.hasAttribute('data-fullscreen')) set(false);
    });
  });
  // Back in real fullscreen on the first key or click of a page.
  ['keydown', 'mousedown', 'pointerup', 'touchend'].forEach(function (ev) {
    window.addEventListener(ev, function (e) {
      if (!wanted() || inBrowserFullscreen()) return;
      if (e.key === 'Escape') return;
      request();
    }, true);
  });
}());


/* ---- Front ends ---- The cabinet or the home screen. */
function blipFrontend() {
  try {
    var which = localStorage.getItem('blip-frontend');
    return which === 'home' ? which : 'cabinet';
  } catch (e) { return 'cabinet'; }
}
function blipSetFrontend(which) {
  which = which === 'home' ? which : 'cabinet';
  try { localStorage.setItem('blip-frontend', which); } catch (e) {}
  try {
    sessionStorage.setItem('blip-freeplay', which === 'cabinet' ? '0' : '1');
  } catch (e) {}
}

// iOS or iPadOS (which reports itself as a Mac with touch).
function blipIOS() {
  return /iP(hone|ad|od)/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
}
function blipTitleCase(s) { return s.toLowerCase().replace(/\b[a-z]/g, function (c) { return c.toUpperCase(); }); }
/** Running from a home-screen icon: no browser chrome around the page. */
function blipStandalone() {
  if (window.navigator.standalone === true) return true;
  try { return matchMedia('(display-mode: standalone), (display-mode: fullscreen)').matches; } catch (e) { return false; }
}

/** A game page opened from its own home-screen icon. The manifest starts it
 * at ./?app; iOS saves the page's own URL, so a launch with no referrer that
 * has not come through a front end in this session counts too. */
function blipAppMode() {
  var game = blipGameFromPath(location.pathname);
  if (!game || !blipStandalone()) return false;
  if (new URLSearchParams(location.search).has('app')) return true;
  var visited = null;
  try { visited = sessionStorage.getItem('blip-frontend-visit'); } catch (e) {}
  return !document.referrer && !visited;
}

/** App mode, free to play: any game can start this way. Its own icon,
 * a link with ?app, a launch from the home screen, or any visit while the
 * home screen is the front end chosen. A session that has the cabinet open
 * ('blip-freeplay' 0) keeps coins, and the cabinet's preview always does. */
function blipFreePlay() {
  if (blipAppMode()) return true;
  var q = new URLSearchParams(location.search);
  if (q.get('cabinet') === '1') return false;
  if (q.get('from') === 'api') return true;
  if (q.has('app')) return true;
  var session = null;
  try { session = sessionStorage.getItem('blip-freeplay'); } catch (e) {}
  if (session !== null) return session === '1';
  return blipFrontend() !== 'cabinet';
}

/** Where a game page goes back to, relative to the game's directory. */
function blipFrontendUrl() {
  if (blipAppMode()) return './?app';
  if (blipGameFromPath(location.pathname) && new URLSearchParams(location.search).get('from') === 'api') return '../api.html';
  if (!blipFreePlay()) return '../index.html';
  return '../home.html';
}

(function () {
  var root = document.documentElement;
  if (blipGameFromPath(location.pathname)) {
    // Opened as an app (home screen, or its own icon): an app's look, not the cabinet's.
    if (blipFreePlay()) { root.setAttribute('data-freeplay', ''); root.setAttribute('data-appstyle', ''); }
    // An app on a PC plays from the keyboard or a gamepad: no deck on screen.
    if (blipFreePlay() && !blipHasTouch()) root.setAttribute('data-bare', '');
    // The system bar (Android, a desktop app window) takes the title bar's colour.
    if (blipFreePlay()) {
      var tint = document.querySelector('meta[name=theme-color]') || document.head.appendChild(document.createElement('meta'));
      tint.name = 'theme-color'; tint.content = '#161618';
    }
    if (blipAppMode()) root.setAttribute('data-app', '');
  } else {
    try { sessionStorage.setItem('blip-frontend-visit', '1'); } catch (e) {}
  }
}());

// Chrome's install prompt, kept for the game page's own Install button.
window.addEventListener('beforeinstallprompt', function (e) {
  e.preventDefault();
  window.blipInstallPrompt = e;
  document.dispatchEvent(new Event('blip-install-ready'));
});

// The worker lives beside this script, whichever page (or game app) loads it.
// A PR preview shares production's origin and caches: its worker would wipe
// production's cache on activate, so previews run without one.
if ('serviceWorker' in navigator && /\/pr-preview\//.test(location.pathname)) {
  navigator.serviceWorker.getRegistrations().then(function (regs) {
    regs.forEach(function (r) { if (/\/pr-preview\//.test(r.scope)) r.unregister(); });
  });
} else if ('serviceWorker' in navigator && document.querySelector('link[rel=manifest]')) {
  navigator.serviceWorker.register(new URL('sw.js', BLIP_CORE_SRC).href);
}
