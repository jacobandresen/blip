/* Prominent arcade Share modal ("PASS THE COIN!"): inspired by the Play with a friend flow (friend.js).
 * Works on the 3D arcade, every playable game page, and every docs page — zero trackers, zero external SDKs.
 * Offers X, Reddit, Bluesky, and Mastodon (with quick instance picker), plus Copy Link, Reroll taglines, and native Share.
 */
(function () {
'use strict';
if (window.blipOpenShare) return;

var SITE = 'https://jacobandresen.github.io/blip/';
var MASTODON_KEY = 'blip-mastodon-instance';
var INSTANCES = ['mastodon.social', 'mastodon.gamedev.place', 'fosstodon.org'];

function pageContext() {
  var g = typeof window.blipGameFromPath === 'function' ? window.blipGameFromPath(location.pathname) : null;
  var path = location.pathname || '';
  var m = path.match(/\/games\/([a-z0-9-]+)\/(?:index\.html)?$/i);
  if (!g && m) {
    if (window.BLIP_GAMES) {
      for (var i = 0; i < window.BLIP_GAMES.length; i++) {
        if (window.BLIP_GAMES[i].slug === m[1]) { g = window.BLIP_GAMES[i]; break; }
      }
    }
    if (!g) g = { slug: m[1], name: m[1].toUpperCase(), net: false };
  }
  if (g) {
    var title = g.name.charAt(0) + g.name.slice(1).toLowerCase();
    var url = SITE + g.slug + '/';
    return {
      slug: g.slug,
      name: title,
      url: url,
      kicker: 'PASS THE COIN \u00b7 ' + g.name,
      heading: 'BRAG ABOUT ' + g.name + '!',
      sub: 'No ads, no paywalls, no installs \u2014 drop a coin in a friend\u2019s feed!',
      lines: [
        'Playing ' + title + ' on BLIP Arcade \u2014 free, ad-free retro arcade right in your browser! ' + (g.net ? '(Supports 2-player online too!)' : 'Zero download.'),
        'Think you can beat my high score in ' + title + '? Play free in your browser on BLIP Arcade \u2014 no ads, no sign-up!',
        'Found a hidden gem: ' + title + ' on BLIP Arcade. Pure golden-age arcade vibes, runs straight in the browser!'
      ]
    };
  }
  var isAi = /\/ai\/(?:index\.html)?$/i.test(path);
  var isMa = /\/martial-arts\/(?:index\.html)?$/i.test(path);
  var isDocs = /\/games\/(?:index\.html)?$/i.test(path);
  var url = isAi ? SITE + 'ai/' : isMa ? SITE + 'martial-arts/' : isDocs ? SITE + 'games/' : SITE;
  if (isAi) {
    return {
      slug: 'ai', name: 'BLIP Arcade AI', url: url,
      kicker: 'PASS THE COIN \u00b7 BLIP-AI',
      heading: 'SHARE THE AI GUIDE!',
      sub: 'Show a dev or gamer how deterministic C99 retro game AI works in Rust/WASM!',
      lines: [
        'How BLIP Arcade builds fair retro game AI with a tiny C99 library (blip-ai) in Rust + WASM \u2014 great read with walkthroughs:',
        'Zero-cheating arcade AI: flood-fill pathfinding, flanking, and automated fun-testing bots in BLIP Arcade:'
      ]
    };
  }
  if (isMa) {
    return {
      slug: 'martial-arts', name: 'Martial Arts of Brawler', url: url,
      kicker: 'PASS THE COIN \u00b7 BRAWLER',
      heading: 'SHARE THE DOJO!',
      sub: '10 fighters, 10 real martial arts & motion-captured moves \u2014 free in the browser!',
      lines: [
        'The Martial Arts of Brawler: 10 fighters, 10 real fighting disciplines & real motion-capture moves in a free browser arcade fighter:',
        'From Shotokan Karate and Muay Thai to Pankration and Jeet Kune Do \u2014 check out Brawler on BLIP Arcade:'
      ]
    };
  }
  return {
    slug: 'arcade', name: 'BLIP Arcade', url: url,
    kicker: 'PASS THE COIN \u00b7 13 FREE CABINETS',
    heading: 'SPREAD THE ARCADE!',
    sub: 'BLIP has zero ads and zero marketing budget \u2014 word of mouth is how players find these cabinets!',
    lines: [
      'Found BLIP Arcade \u2014 13 free, ad-free retro arcade games right in your browser (with 2-player online & offline Blip-Beep play!):',
      'Walk a 3D retro arcade right in your browser! 13 free non-commercial classic tributes, zero ads, instant play:',
      'Need a quick arcade break? BLIP Arcade has 13 free browser cabinets \u2014 snake, fighter, racing, co-op classics & more:'
    ]
  };
}

function playCoinChime(celebrate) {
  try {
    if (typeof window.blipMuted === 'function' && window.blipMuted()) return;
    var AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    var ctx = new AC();
    var notes = celebrate ? [587.33, 880, 1174.66] : [523.25, 783.99];
    notes.forEach(function (freq, idx) {
      var osc = ctx.createOscillator(), g = ctx.createGain();
      osc.type = 'triangle';
      osc.frequency.value = freq;
      var t = ctx.currentTime + idx * 0.065;
      g.gain.setValueAtTime(0.0001, t);
      g.gain.exponentialRampToValueAtTime(0.11, t + 0.012);
      g.gain.exponentialRampToValueAtTime(0.0001, t + 0.19);
      osc.connect(g); g.connect(ctx.destination);
      osc.start(t); osc.stop(t + 0.21);
    });
    setTimeout(function () { try { ctx.close(); } catch (e) {} }, 600);
  } catch (e) {}
}

function ensureStyles() {
  if (document.getElementById('blip-share-css')) return;
  var st = document.createElement('style');
  st.id = 'blip-share-css';
  st.textContent = [
    '#blip-share-modal{position:fixed;inset:0;z-index:1200;display:none;align-items:center;justify-content:center;padding:18px;background:rgba(8,6,26,.84);backdrop-filter:blur(5px);font-family:"Press Start 2P",monospace;box-sizing:border-box}',
    '#blip-share-modal.is-open{display:flex}',
    '#blip-share-modal *{box-sizing:border-box}',
    '.bs-panel{position:relative;width:100%;max-width:540px;max-height:94vh;overflow-y:auto;scrollbar-width:none;-ms-overflow-style:none;padding:20px 22px 18px;border:3px solid #221a2e;border-radius:16px;background:#120f24;color:#faf0d4;text-align:center;box-shadow:0 0 0 3px #ffffff1a,0 8px 0 #221a2e,0 22px 54px rgba(0,0,0,.72);animation:bs-in .22s cubic-bezier(.3,1.5,.5,1)}',
    '#blip-share-modal ::-webkit-scrollbar{display:none}',
    '.bs-panel.is-pop{animation:bs-shake .28s steps(4)}',
    '.bs-panel.is-pop::before{content:"";position:absolute;inset:-28%;z-index:-1;pointer-events:none;background:radial-gradient(circle,#fac43c99,#ff3d9a44 38%,transparent 65%);animation:bs-burst .65s ease-out forwards}',
    '@keyframes bs-in{from{opacity:0;transform:scale(.92) translateY(10px)}to{opacity:1;transform:none}}',
    '@keyframes bs-shake{0%{transform:translate(0)}25%{transform:translate(-3px,2px)}50%{transform:translate(3px,-2px)}75%{transform:translate(-2px,1px)}100%{transform:translate(0)}}',
    '@keyframes bs-burst{from{opacity:1;transform:scale(.45)}to{opacity:0;transform:scale(1.35)}}',
    '.bs-x{position:absolute;top:12px;right:12px;width:32px;height:32px;border:3px solid #221a2e;border-radius:9px;background:#2c2545;color:#faf0d4;font:700 16px/1 system-ui,sans-serif;cursor:pointer;box-shadow:0 3px 0 #221a2e;display:grid;place-items:center}',
    '.bs-x:hover,.bs-x:focus-visible{background:#ff3d9a;color:#221a2e;outline:2px solid #fac43c;outline-offset:2px}',
    '.bs-kicker{display:inline-block;margin-bottom:10px;color:#2de1ff;font-size:9px;letter-spacing:.18em}',
    '.bs-title{margin:0;color:#fac43c;font-size:clamp(14px,3vw,20px);line-height:1.45;text-shadow:3px 3px 0 #221a2e}',
    '.bs-sub{margin:10px auto 0;max-width:44ch;font:500 13.5px/1.55 system-ui,-apple-system,Segoe UI,Roboto,sans-serif;color:#dfd4b8}',
    '.bs-quote-wrap{margin:12px 0 10px;padding:10px 12px;border:3px solid #221a2e;border-radius:12px;background:#1a1e3a;text-align:left;box-shadow:inset 0 2px 6px rgba(0,0,0,.4)}',
    '.bs-quote-bar{display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:6px}',
    '.bs-quote-lbl{font-size:8px;letter-spacing:.12em;color:#fac43c}',
    '.bs-reroll{border:2px solid #221a2e;border-radius:8px;background:#2c2545;color:#faf0d4;padding:5px 9px;font:400 8px/1 "Press Start 2P",monospace;cursor:pointer;box-shadow:0 2px 0 #221a2e;transition:transform .12s}',
    '.bs-reroll:hover,.bs-reroll:focus-visible{background:#fac43c;color:#221a2e;transform:translateY(-1px);outline:2px solid #2de1ff}',
    '.bs-quote{width:100%;min-height:46px;border:0;background:transparent;color:#faf0d4;font:500 13px/1.4 system-ui,-apple-system,Segoe UI,Roboto,sans-serif;resize:none;outline:none;overflow:hidden}',
    '.bs-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px;margin-top:10px}',
    '.bs-net{display:flex;align-items:center;justify-content:center;gap:9px;padding:11px 12px;border:3px solid #221a2e;border-radius:12px;font:400 10px/1.2 "Press Start 2P",monospace;text-decoration:none;cursor:pointer;box-shadow:0 4px 0 #221a2e;transition:transform .15s cubic-bezier(.3,1.6,.5,1),box-shadow .12s}',
    '.bs-net svg{width:18px;height:18px;fill:currentColor;flex:none}',
    '.bs-net:hover,.bs-net:focus-visible{transform:translateY(-3px) scale(1.04) rotate(0deg)!important;outline:3px solid #fac43c;outline-offset:2px}',
    '.bs-net:active{transform:translateY(3px)!important;box-shadow:0 1px 0 #221a2e}',
    '.bs-xcom{background:#181b28;color:#faf0d4;transform:rotate(-1.6deg)}',
    '.bs-reddit{background:#ff5722;color:#221a2e;transform:rotate(1.6deg)}',
    '.bs-bsky{background:#1185fe;color:#ffffff;transform:rotate(-1.3deg)}',
    '.bs-masto{background:#6364ff;color:#ffffff;transform:rotate(1.4deg)}',
    '.bs-masto-box{margin-top:12px;padding:12px 14px;border:3px solid #221a2e;border-radius:12px;background:#1e1a3a;text-align:left;display:none}',
    '.bs-masto-box.is-open{display:block;animation:bs-in .18s ease-out}',
    '.bs-masto-row{display:flex;gap:8px;flex-wrap:wrap;margin-top:8px}',
    '.bs-masto-in{flex:1;min-width:160px;padding:8px 10px;border:2px solid #221a2e;border-radius:8px;background:#120f24;color:#faf0d4;font:600 13px/1.2 system-ui,sans-serif}',
    '.bs-masto-go{padding:9px 12px;border:2px solid #221a2e;border-radius:8px;background:#6364ff;color:#fff;font:400 9px/1 "Press Start 2P",monospace;cursor:pointer;box-shadow:0 3px 0 #221a2e}',
    '.bs-masto-go:hover{filter:brightness(1.12)}',
    '.bs-masto-pills{display:flex;flex-wrap:wrap;gap:6px;margin-top:8px}',
    '.bs-mpill{padding:4px 8px;border:2px solid #221a2e;border-radius:999px;background:#2c2545;color:#dfd4b8;font:600 11px/1 system-ui,sans-serif;cursor:pointer}',
    '.bs-mpill:hover{background:#fac43c;color:#221a2e}',
    '.bs-foot{display:flex;flex-wrap:wrap;justify-content:center;gap:10px;margin-top:12px}',
    '.bs-native-hero{width:100%;margin-top:10px;padding:11px 14px;border:3px solid #221a2e;border-radius:12px;background:linear-gradient(#5ef0ff,#2de1ff);color:#221a2e;font:400 10px/1.3 "Press Start 2P",monospace;cursor:pointer;box-shadow:0 4px 0 #221a2e;display:flex;align-items:center;justify-content:center;gap:9px;transition:transform .14s cubic-bezier(.3,1.6,.5,1)}',
    '.bs-native-hero[hidden]{display:none}',
    '.bs-native-hero:hover,.bs-native-hero:focus-visible{transform:translateY(-2px) scale(1.02);outline:3px solid #fac43c;outline-offset:2px}',
    '.bs-native-hero:active{transform:translateY(3px);box-shadow:0 1px 0 #221a2e}',
    '.bs-act{padding:10px 14px;border:3px solid #221a2e;border-radius:10px;background:#fac43c;color:#221a2e;font:400 9.5px/1.3 "Press Start 2P",monospace;cursor:pointer;box-shadow:0 4px 0 #221a2e;transition:transform .14s cubic-bezier(.3,1.6,.5,1)}',
    '.bs-act.alt{background:#2de1ff;color:#221a2e}',
    '.bs-act:hover,.bs-act:focus-visible{transform:translateY(-2px) scale(1.04);outline:3px solid #ff3d9a;outline-offset:2px}',
    '.bs-act:active{transform:translateY(2px);box-shadow:0 1px 0 #221a2e}',
    '.bs-status{min-height:18px;margin-top:12px;font-size:9px;line-height:1.5;color:#68be4c}',
    '@media (max-width:480px){.bs-grid{grid-template-columns:1fr}.bs-panel{padding:20px 16px 18px}}'
  ].join('\n');
  document.head.appendChild(st);
}

var SVG = {
  x: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"/></svg>',
  reddit: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm5.8 11.33c.02.16.03.32.03.49 0 2.49-2.9 4.51-6.47 4.51-3.57 0-6.47-2.02-6.47-4.51 0-.17.01-.33.04-.49a1.48 1.48 0 0 1-.66-1.23c0-.83.67-1.5 1.5-1.5.4 0 .77.16 1.04.42 1.02-.73 2.42-1.2 3.98-1.25l.75-3.54a.37.37 0 0 1 .44-.29l2.49.53a1.07 1.07 0 1 1-.16.74l-2.16-.46-.65 3.09c1.52.06 2.89.53 3.9 1.25.27-.26.64-.42 1.04-.42.83 0 1.5.67 1.5 1.5 0 .51-.26.96-.64 1.16zM9.25 13a1.08 1.08 0 1 0 0 2.16 1.08 1.08 0 0 0 0-2.16zm5.5 0a1.08 1.08 0 1 0 0 2.16 1.08 1.08 0 0 0 0-2.16zm-5.22 3.22c-.14-.14-.14-.38 0-.52.14-.14.38-.14.52 0 .64.64 1.44.91 2.45.91s1.81-.27 2.45-.91c.14-.14.38-.14.52 0 .14.14.14.38 0 .52-.8.8-1.78 1.13-2.97 1.13s-2.17-.33-2.97-1.13z"/></svg>',
  bsky: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5.2 3.8C7.9 5.8 10.8 9.9 12 12.2c1.2-2.3 4.1-6.4 6.8-8.4 1.9-1.4 4.9-2.5 4.9 1 0 .7-.4 5.9-.6 6.8-.8 3-3.9 3.8-6.6 3.3 4.7.8 5.9 3.5 3.3 6.2-4.9 5-7.1-1.3-7.6-2.9-.1-.3-.2-.5-.2-.5s-.1.2-.2.5c-.5 1.6-2.7 7.9-7.6 2.9-2.6-2.7-1.4-5.4 3.3-6.2-2.7.5-5.8-.3-6.6-3.3C.7 10.7.3 5.5.3 4.8c0-3.5 3-2.4 4.9-1z"/></svg>',
  masto: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M21.3 14.1c-.3 1.5-2.6 3.1-5.2 3.4-1.4.2-2.7.3-4.1.3-2.3-.1-4.1-.5-4.1-.5 0 .2 0 .4.1.6.3 2.2 2.2 2.3 4 2.4 1.8.1 3.4-.4 3.4-.4l.1 1.6s-1.3.7-3.5.8c-1.3.1-2.8 0-4.6-.5-3.9-1-4.6-5.2-4.7-9.4V9.3c0-4.7 3.1-6.1 3.1-6.1C7.3 2.5 9.6 2.2 12 2.2h.1c2.4 0 4.7.3 6.3 1 0 0 3.1 1.4 3.1 6.1 0 0 .1 3.5-.2 4.8zM18 9.6c0-1.1-.3-2-.8-2.6-.6-.6-1.4-.9-2.3-.9-1.1 0-1.9.4-2.4 1.2l-.5.9-.5-.9c-.5-.8-1.3-1.2-2.4-1.2-.9 0-1.7.3-2.3.9-.6.6-.8 1.5-.8 2.6v5.3h2.1V9.8c0-1.1.5-1.6 1.4-1.6 1 0 1.5.7 1.5 2v2.8h2.1v-2.8c0-1.3.5-2 1.5-2 .9 0 1.4.5 1.4 1.6v5.1H18V9.6z"/></svg>'
};

var modal = null, panel = null, quoteEl = null, statusEl = null, mastoBox = null, mastoIn = null;
var curCtx = null, lineIdx = 0, wasPaused = false;

function setStatus(msg, pop) {
  if (statusEl) statusEl.textContent = msg;
  if (pop && panel) {
    panel.classList.remove('is-pop');
    void panel.offsetWidth;
    panel.classList.add('is-pop');
    playCoinChime(true);
  }
}

function sharePayload() {
  var text = (quoteEl && quoteEl.value.trim()) || curCtx.lines[0];
  return { text: text, url: curCtx.url };
}

function closeModal() {
  if (!modal || !modal.classList.contains('is-open')) return;
  modal.classList.remove('is-open');
  if (mastoBox) mastoBox.classList.remove('is-open');
  if (typeof window.blipPause === 'function' && !wasPaused) window.blipPause(false);
}

function buildModal() {
  if (modal) return;
  ensureStyles();
  modal = document.createElement('div');
  modal.id = 'blip-share-modal';
  modal.setAttribute('role', 'dialog');
  modal.setAttribute('aria-modal', 'true');
  modal.setAttribute('aria-labelledby', 'bs-title');
  modal.innerHTML =
    '<div class="bs-panel">' +
      '<button type="button" class="bs-x" aria-label="Close share dialog">&times;</button>' +
      '<div class="bs-kicker" id="bs-kicker"></div>' +
      '<h2 class="bs-title" id="bs-title"></h2>' +
      '<p class="bs-sub" id="bs-sub"></p>' +
      '<div class="bs-quote-wrap">' +
        '<div class="bs-quote-bar"><span class="bs-quote-lbl">YOUR ARCADE SHOUT-OUT</span><button type="button" class="bs-reroll" id="bs-reroll">\ud83c\udfb2 REROLL</button></div>' +
        '<textarea class="bs-quote" id="bs-quote" rows="2" aria-label="Share message"></textarea>' +
      '</div>' +
      '<button type="button" class="bs-native-hero" id="bs-native" hidden>\ud83d\udcf1 SHARE VIA PHONE / APPS&hellip;</button>' +
      '<div class="bs-grid">' +
        '<button type="button" class="bs-net bs-xcom" data-share-net="x">' + SVG.x + '<span>X</span></button>' +
        '<button type="button" class="bs-net bs-reddit" data-share-net="reddit">' + SVG.reddit + '<span>Reddit</span></button>' +
        '<button type="button" class="bs-net bs-bsky" data-share-net="bsky">' + SVG.bsky + '<span>Bluesky</span></button>' +
        '<button type="button" class="bs-net bs-masto" data-share-net="mastodon">' + SVG.masto + '<span>Mastodon</span></button>' +
      '</div>' +
      '<div class="bs-masto-box" id="bs-masto-box">' +
        '<div class="bs-quote-lbl">YOUR MASTODON SERVER</div>' +
        '<div class="bs-masto-row">' +
          '<input type="text" class="bs-masto-in" id="bs-masto-in" placeholder="mastodon.social" aria-label="Mastodon server domain">' +
          '<button type="button" class="bs-masto-go" id="bs-masto-go">POST &rarr;</button>' +
        '</div>' +
        '<div class="bs-masto-pills">' + INSTANCES.map(function (d) { return '<button type="button" class="bs-mpill" data-inst="' + d + '">' + d + '</button>'; }).join('') + '</div>' +
      '</div>' +
      '<div class="bs-foot">' +
        '<button type="button" class="bs-act" id="bs-copy">COPY LINK</button>' +
      '</div>' +
      '<div class="bs-status" id="bs-status" role="status" aria-live="polite"></div>' +
    '</div>';
  document.body.appendChild(modal);
  panel = modal.querySelector('.bs-panel');
  quoteEl = modal.querySelector('#bs-quote');
  statusEl = modal.querySelector('#bs-status');
  mastoBox = modal.querySelector('#bs-masto-box');
  mastoIn = modal.querySelector('#bs-masto-in');

  var savedInst = 'mastodon.social';
  try { savedInst = localStorage.getItem(MASTODON_KEY) || savedInst; } catch (e) {}
  mastoIn.value = savedInst;

  modal.querySelector('.bs-x').addEventListener('click', closeModal);
  modal.addEventListener('click', function (e) { if (e.target === modal) closeModal(); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && modal.classList.contains('is-open')) closeModal(); });

  modal.querySelector('#bs-reroll').addEventListener('click', function () {
    if (!curCtx) return;
    lineIdx = (lineIdx + 1) % curCtx.lines.length;
    quoteEl.value = curCtx.lines[lineIdx];
    playCoinChime(false);
    setStatus('FRESH LINE LOADED!', false);
  });

  modal.querySelectorAll('[data-share-net]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var net = btn.getAttribute('data-share-net');
      var p = sharePayload();
      if (net === 'mastodon') {
        mastoBox.classList.toggle('is-open');
        if (mastoBox.classList.contains('is-open')) { mastoIn.focus(); mastoIn.select(); }
        return;
      }
      var href = '';
      if (net === 'x') href = 'https://x.com/intent/tweet?text=' + encodeURIComponent(p.text) + '&url=' + encodeURIComponent(p.url);
      else if (net === 'reddit') href = 'https://www.reddit.com/submit?url=' + encodeURIComponent(p.url) + '&title=' + encodeURIComponent(p.text);
      else if (net === 'bsky') href = 'https://bsky.app/intent/compose?text=' + encodeURIComponent(p.text + ' ' + p.url);
      if (href) {
        window.open(href, '_blank', 'noopener,noreferrer');
        setStatus('COIN PASSED! YOU\u2019RE A LEGEND \ud83d\udd79\ufe0f', true);
      }
    });
  });

  modal.querySelectorAll('.bs-mpill').forEach(function (pill) {
    pill.addEventListener('click', function () { mastoIn.value = pill.getAttribute('data-inst'); mastoIn.focus(); });
  });

  function launchMastodon() {
    var host = (mastoIn.value || '').trim().replace(/^https?:\/\//i, '').replace(/\/.*$/, '');
    if (!host || host.indexOf('.') === -1) { setStatus('ENTER A SERVER LIKE mastodon.social', false); return; }
    try { localStorage.setItem(MASTODON_KEY, host); } catch (e) {}
    var p = sharePayload();
    window.open('https://' + host + '/share?text=' + encodeURIComponent(p.text + '\n' + p.url), '_blank', 'noopener,noreferrer');
    setStatus('SENT TO ' + host.toUpperCase() + '! \ud83d\udd79\ufe0f', true);
  }
  modal.querySelector('#bs-masto-go').addEventListener('click', launchMastodon);
  mastoIn.addEventListener('keydown', function (e) { if (e.key === 'Enter') { e.preventDefault(); launchMastodon(); } });

  modal.querySelector('#bs-copy').addEventListener('click', function () {
    var p = sharePayload();
    var ok = function () { setStatus('LINK COPIED! +100 PTS \ud83c\udf89', true); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(p.url).then(ok, function () { setStatus(p.url, false); });
    } else {
      var ta = document.createElement('textarea'); ta.value = p.url; document.body.appendChild(ta); ta.select();
      try { document.execCommand('copy'); ok(); } catch (e) { setStatus(p.url, false); }
      ta.remove();
    }
  });

  var nativeBtn = modal.querySelector('#bs-native');
  if (navigator.share) {
    nativeBtn.hidden = false;
    nativeBtn.addEventListener('click', function () {
      var p = sharePayload();
      navigator.share({ title: curCtx.name + ' | BLIP Arcade', text: p.text, url: p.url })
        .then(function () { setStatus('SHARED! THANK YOU \ud83d\udd79\ufe0f', true); }, function () {});
    });
  }
}

function isMobilePhone() {
  var ua = navigator.userAgent || '';
  if (/Mobi|Android|iPhone|iPad|iPod/i.test(ua)) return true;
  if (document.documentElement.hasAttribute('data-phone') || document.documentElement.hasAttribute('data-has-touch')) return true;
  return !!(window.matchMedia && window.matchMedia('(pointer: coarse)').matches);
}

function openModal(ctx, focusMastodon) {
  buildModal();
  curCtx = ctx;
  lineIdx = 0;
  modal.querySelector('#bs-kicker').textContent = curCtx.kicker;
  modal.querySelector('#bs-title').textContent = curCtx.heading;
  modal.querySelector('#bs-sub').textContent = curCtx.sub;
  quoteEl.value = curCtx.lines[0];
  setStatus('', false);
  mastoBox.classList.toggle('is-open', !!focusMastodon);
  wasPaused = document.documentElement.hasAttribute('data-paused');
  if (typeof window.blipPause === 'function' && !wasPaused) window.blipPause(true);
  modal.classList.add('is-open');
  playCoinChime(false);
  if (focusMastodon && mastoIn) { mastoIn.focus(); mastoIn.select(); }
}

window.blipOpenShare = function (opts) {
  var o = opts || {};
  var ctx = Object.assign(pageContext(), o);
  openModal(ctx, o.mode === 'mastodon');
};

// Wire any static [data-open-share] trigger on the page (arcade, game pages, docs pages).
function bindTriggers() {
  document.addEventListener('click', function (e) {
    var btn = e.target && e.target.closest && e.target.closest('[data-open-share]');
    if (!btn) return;
    e.preventDefault();
    var mode = btn.getAttribute('data-open-share') || '';
    window.blipOpenShare(mode ? { mode: mode } : undefined);
  });
}
bindTriggers();
}());
