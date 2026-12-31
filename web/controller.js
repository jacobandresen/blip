/* BlipController: the game page's input layer. The <blip-deck>'s presses and dial, the keyboard and a gamepad
 * all set logical names (up … right, button1 … button4, p2up … p2button4, start, select); a held name becomes a key
 * event on the game's canvas. The deck lights itself; input from elsewhere is mirrored on it with deck.press(). */
(function () {
  var DIR = { up: 1, down: 1, left: 1, right: 1, p2up: 1, p2down: 1, p2left: 1, p2right: 1 };
  var ARROW_NAME = { ArrowUp: 'up', KeyW: 'up', ArrowDown: 'down', KeyS: 'down', ArrowLeft: 'left', KeyA: 'left',
    ArrowRight: 'right', KeyD: 'right' };
  var GP_NAME = { ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right', Space: 'button1',
    KeyZ: 'button2', Start: 'start', Select: 'select' };

  var cfg = { canvas: null, gate: null, onInput: null, onStart: null, onSelect: null, feedback: null, click: null };
  var keymap = null, held = {}, injected = {}, decks = [], dials = [];

  function buildKeymap(buttons, extra) {
    var list = buttons && buttons.length ? buttons : [{ key: ' ', code: 'Space' }], map = {};
    ['up', 'down', 'left', 'right'].forEach(function (n) {
      var key = 'Arrow' + n[0].toUpperCase() + n.slice(1);
      map[n] = { key: key, code: key };
    });
    list.forEach(function (b, i) { map['button' + (i + 1)] = { key: b.key, code: b.code }; });
    if (!map.button2) map.button2 = map.button1; // a one-button game: a gamepad's second button fires too
    for (var n in extra) if (extra[n]) map[n] = extra[n];
    return map;
  }

  // What a game declares wins over the arrows: where the arrows are player two's, ArrowUp lights player two's stick.
  function nameForCode(code) {
    for (var n in keymap) if (keymap[n].code === code) return n;
    return ARROW_NAME[code] || null;
  }

  // Two sources can hold one key (a deck button and a gamepad): it goes up when the last lets go.
  function injectKey(spec, type) {
    if (!cfg.canvas || !spec) return;
    var count = injected[spec.code] || 0;
    if (type === 'keydown') {
      injected[spec.code] = count + 1;
      if (count) return;
    } else if (count > 1) {
      injected[spec.code] = count - 1;
      return;
    } else delete injected[spec.code];
    cfg.canvas.dispatchEvent(new KeyboardEvent(type, { bubbles: true, cancelable: true, key: spec.key, code: spec.code }));
  }

  // select always leaves; everything else waits while the gate is shut (the coin wall).
  function swallowed(name) { return name !== 'select' && !!(cfg.gate && cfg.gate()); }
  function emitKey(spec, type) { if (type !== 'keydown' || !swallowed()) injectKey(spec, type); }
  // A consumer's sound or haptic that throws (no audio) never stops input.
  function click(kind) { try { if (cfg.click) cfg.click(kind); } catch (e) {} }
  function tick() { try { if (cfg.feedback) cfg.feedback(); } catch (e) {} }

  /** Hold or let go of `name`. opts.silent: only light the deck (the real key already reached the game);
   *  opts.silentClick: no press sound; opts.fromDeck: the deck lit it itself. */
  function set(name, down, opts) {
    opts = opts || {};
    down = !!down;
    var edge = name === 'start' || name === 'select';
    if (!keymap || (!edge && !keymap[name]) || down === !!held[name]) return;
    held[name] = down;
    if (!opts.fromDeck) decks.forEach(function (deck) { deck.press(name, down); });
    try { if (cfg.onInput) cfg.onInput(name, down); } catch (e) {}
    if (swallowed(name)) return;
    if (edge) {
      if (!down) return;
      if (!opts.silent) { click('menu'); tick(); }
      var action = name === 'start' ? cfg.onStart : cfg.onSelect;
      if (action) action();
      return;
    }
    if (opts.silent) return;
    injectKey(keymap[name], down ? 'keydown' : 'keyup');
    if (down) { if (!opts.silentClick) click(DIR[name] ? 'dpad' : 'face'); tick(); }
  }

  function releaseAll() {
    dials.forEach(function (stop) { stop(); });
    decks.forEach(function (deck) { deck.release(); });
    for (var n in held) if (held[n]) set(n, false);
  }

  /** The deck's presses become key events. */
  function bindDeck(deck) {
    if (!deck || decks.indexOf(deck) >= 0) return;
    decks.push(deck);
    deck.addEventListener('blip-input', function (e) { set(e.detail.name, e.detail.down, { fromDeck: true }); });
  }

  // The deck's dial (Rally's paddle): the bat follows the knob. Each blip-turn moves a target along the bat's travel,
  // o.sweep radians end to end (as the deck's hand is drawn), and o.up or o.down is held until o.position() (0 top ..
  // 1 bottom) is there, let go o.lead seconds of travel early (a match plays keys a few ticks late). A grab that hardly
  // turns is a tap (o.tap key, o.onTap). o.onInteract fires on every grab.
  function bindDial(deck, o) {
    if (!deck) return;
    o = o || {};
    // NEAR: the bat stops this close (of its travel); JUMP: a bigger step was the game moving it; TAP: radians.
    var NEAR = 0.005, JUMP = 0.08, GIVE_UP_MS = 400, TAP = 0.08;
    // clock: ms of frames, none longer than 50, so that a page that stalls does not look like a bat that stands still.
    var clock = 0, frameAt = null, grabbed = false, total = 0, target = null, raf = null, letGo = 0, movedAt = 0, turnedAt = 0;
    var seen = null, seenAt = 0, speed = 0, hold = { up: false, down: false };
    function dir(up, down) {
      [['up', up], ['down', down]].forEach(function (p) {
        if (p[1] === hold[p[0]]) return;
        hold[p[0]] = p[1];
        if (p[1]) { click('dpad'); movedAt = clock; }
        emitKey(o[p[0]], p[1] ? 'keydown' : 'keyup');
      });
    }
    function stop() {
      if (raf) cancelAnimationFrame(raf);
      raf = target = seen = frameAt = null; speed = 0;
      dir(false, false);
    }
    function steer(now) {
      raf = null;
      if (frameAt !== null) clock += Math.min(50, now - frameAt);
      frameAt = now;
      var p = o.position();
      if (seen === null || p !== seen) movedAt = clock;
      // Let go, the bat finishes the turn; one that stops short (a paused game, a wall) is given up.
      if (typeof p !== 'number' || target === null || (!grabbed && clock - Math.max(letGo, movedAt) > GIVE_UP_MS)) return stop();
      // Still turning, but the bat will not move: the end screen starts a new game on a fresh press only.
      if (grabbed && turnedAt >= movedAt && clock - movedAt > GIVE_UP_MS) {
        dir(false, false);
        movedAt = clock;
        raf = requestAnimationFrame(steer);
        return;
      }
      // The game put the bat somewhere (a start, a point): the target moves with it.
      if (seen !== null && Math.abs(p - seen) > JUMP) { target = Math.min(1, Math.max(0, target + p - seen)); seen = null; }
      // How fast the bat goes, to let go in time.
      if (seen !== null && now > seenAt) speed += (Math.abs(p - seen) / ((now - seenAt) / 1000) - speed) * 0.3;
      seen = p; seenAt = now;
      var off = target - p, near = NEAR + speed * (o.lead || 0);
      dir(off < -near, off > near);
      if (!grabbed && !hold.up && !hold.down) return stop();
      raf = requestAnimationFrame(steer);
    }
    function free() {
      grabbed = false;
      letGo = clock;
      if (!raf) target = null; // nothing turned
    }
    // let go before the deck does, so its release is not read as a tap
    dials.push(function () { free(); stop(); });
    deck.addEventListener('blip-input', function (e) {
      if (e.detail.name !== 'dial') return;
      if (e.detail.down) {
        grabbed = true;
        total = 0;
        if (o.onInteract) o.onInteract();
        // Grabbed again while the bat still runs to the last turn: that turn goes on.
        if (!raf) { var at = o.position(); target = typeof at === 'number' ? at : null; }
        return;
      }
      if (!grabbed) return;
      if (total < TAP && !document.hidden) {
        if (o.onTap) o.onTap();
        if (o.tap) { click('menu'); emitKey(o.tap, 'keydown'); emitKey(o.tap, 'keyup'); }
      }
      free();
    });
    deck.addEventListener('blip-turn', function (e) {
      if (e.detail.name !== 'dial' || !grabbed) return;
      total += Math.abs(e.detail.turn);
      turnedAt = clock;
      if (target !== null) target = Math.min(1, Math.max(0, target + e.detail.turn / o.sweep));
      if (!raf) raf = requestAnimationFrame(steer);
    });
  }

  // The physical keyboard already reaches the game: this only lights the deck to match.
  function bindKeyboard() {
    [['keydown', true], ['keyup', false]].forEach(function (p) {
      document.addEventListener(p[0], function (e) { var n = nameForCode(e.code); if (n) set(n, p[1], { silent: true }); });
    });
  }

  // poll(press, release) reports gamepad codes (GP_NAME); they drive player one.
  function bindGamepad(poll) {
    if (typeof poll !== 'function') return;
    function to(down) { return function (code) { if (GP_NAME[code]) set(GP_NAME[code], down); }; }
    poll(to(true), to(false));
  }

  /** opts: canvas (gets the key events), buttons [{ key, code }], keys { name: { key, code } } (more names, e.g.
   *  p2up), gate() (true holds input back), onInput(name, down), onStart(), onSelect(), feedback() (a haptic tick on
   *  each press), click(kind) (a press sound: 'face', 'dpad' or 'menu'). */
  function init(opts) {
    opts = opts || {};
    for (var k in cfg) if (opts[k] !== undefined) cfg[k] = opts[k];
    keymap = buildKeymap(opts.buttons, opts.keys);
    return window.BlipController;
  }

  window.BlipController = { init: init, set: set, releaseAll: releaseAll, bindDeck: bindDeck, bindDial: bindDial,
    bindKeyboard: bindKeyboard, bindGamepad: bindGamepad };
}());
