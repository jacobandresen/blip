// Shared BLIP Arcade chrome and HTML generators for the human-visible pages:
//   - web/games/index.html        (all-games arcade directory)
//   - web/games/<slug>/index.html (per-game SEO landing page & tribute guide)
//   - web/ai/index.html           (specific guide to blip-ai, difficulty, and playtest bots)
//
// Visual tokens match crates/blip/src/look.rs (INK, CREAM, GOLD, HEART, LEAF, SEA, PLUM, NIGHT, DUSK)
// and web/blip.css (.blip-box, .nco-play, .machine-marquee) so the docs feel part of the games.

import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { BRAWLER_DOSSIER, MARTIAL_ARTS, SITE, SITE_NAME, WEB_DIR, esc } from './page_info.mjs';

const AUTHOR = { '@type': 'Person', name: 'Jacob Andresen' };
const BLIP_AI_REPO = 'https://github.com/jacobandresen/blip-ai';
const jsonLd = (data) => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;
const kbdList = (keys) => keys.map((k) => `<kbd>${esc(k)}</kbd>`).join('');

function social({ title, description, url, image, imageAlt = title, type = 'website' }) {
  return [
    `<meta name="description" content="${esc(description)}">`,
    `<meta name="robots" content="index,follow,max-image-preview:large">`,
    `<link rel="canonical" href="${url}">`,
    `<meta property="og:type" content="${type}">`,
    `<meta property="og:site_name" content="${SITE_NAME}">`,
    `<meta property="og:title" content="${esc(title)}">`,
    `<meta property="og:description" content="${esc(description)}">`,
    `<meta property="og:url" content="${url}">`,
    `<meta property="og:image" content="${image}">`,
    `<meta property="og:image:alt" content="${esc(imageAlt)}">`,
    '<meta property="og:image:width" content="1200">', '<meta property="og:image:height" content="630">',
    `<meta name="twitter:card" content="summary_large_image">`,
    `<meta name="twitter:title" content="${esc(title)}">`,
    `<meta name="twitter:description" content="${esc(description)}">`,
    `<meta name="twitter:image" content="${image}">`,
    `<meta name="twitter:image:alt" content="${esc(imageAlt)}">`,
  ].map((l) => '  ' + l).join('\n');
}

function baseCss(root) {
  return `    @font-face{font-family:'Press Start 2P';src:url('${root}press-start-2p.woff2') format('woff2');font-display:swap}
    :root{
      --ink:#221a2e;--cream:#faf0d4;--muted:#d6ccb8;--dim:#a59cb5;
      --gold:#fac43c;--gold-hi:#ffe39a;--gold-lo:#e5a624;
      --heart:#e8404c;--leaf:#68be4c;--sea:#48a8d6;--plum:#a85cc8;
      --night:#1a1e3a;--dusk:#2c2e56;--deep:#13152a;
      --px:'Press Start 2P','Courier New',monospace;
    }
    *{box-sizing:border-box}
    html{scroll-behavior:smooth;background:var(--night)}
    body{margin:0;min-height:100vh;color:var(--cream);font:15.5px/1.6 system-ui,-apple-system,Segoe UI,Roboto,sans-serif;
      background:
        radial-gradient(900px 440px at 14% -4%,rgba(250,196,60,.15),transparent 60%),
        radial-gradient(840px 460px at 88% 4%,rgba(72,168,214,.14),transparent 60%),
        radial-gradient(760px 540px at 50% 100%,rgba(168,92,200,.12),transparent 65%),
        var(--night)}
    a{color:var(--gold);text-decoration:none}
    a:hover{text-decoration:underline;text-underline-offset:3px}
    a:focus-visible,button:focus-visible,input:focus-visible{outline:3px solid var(--gold);outline-offset:3px}
    .topbar{position:sticky;top:0;z-index:20;height:52px;
      background:linear-gradient(180deg,#ffffff12,#fff0 40%),#1c1b20;
      border-bottom:1px solid #050506;box-shadow:0 1px 0 #ffffff12,0 6px 16px #000b,inset 0 1px #ffffff1f}
    .topbar-in{width:100%;height:100%;padding:0 24px 0 8px;display:flex;align-items:center;justify-content:space-between;gap:12px}
    .logo{width:116px;height:40px;display:inline-flex;align-items:center;justify-content:center;text-decoration:none;filter:drop-shadow(0 2px 3px #000a)}
    .logo img{width:100%;height:auto;display:block}
    .nav-right{display:flex;align-items:center;gap:10px;flex-wrap:nowrap}
    .nav-link{height:28px;padding:0 11px;display:inline-flex;align-items:center;gap:6px;border-radius:14px;text-decoration:none;
      font:400 10px/1 var(--px);color:#f7e7be;background:linear-gradient(#2d3142,#161924);
      box-shadow:0 0 0 1px #000,0 2px 4px #000a,inset 0 1px #ffffff30;transition:background .15s,color .15s,box-shadow .15s}
    .nav-link svg{width:15px;height:15px;fill:currentColor;flex:none}
    .nav-link:hover,.nav-link.is-here{color:#fff;background:linear-gradient(#3f465e,#1f2436);
      box-shadow:0 0 0 1px #000,0 0 10px #ffc85a66,inset 0 1px #ffffff45;text-decoration:none}
    .nav-link.is-here{color:var(--gold)}
    .nav-gh{height:28px;padding:0 12px 0 8px;display:inline-flex;align-items:center;gap:7px;border-radius:14px;text-decoration:none;
      color:var(--ink);background:linear-gradient(#ffe39a,#f2b53c);box-shadow:0 0 0 1px #000,0 2px 4px #000a,inset 0 1px #fff9;transition:background .15s,box-shadow .15s}
    .nav-gh:hover{background:linear-gradient(#fff0c2,#ffc85a);box-shadow:0 0 0 1px #000,0 0 12px #ffc85a99,inset 0 1px #fff9;text-decoration:none}
    .nav-gh svg{width:18px;height:18px;fill:currentColor;flex:none}
    .nav-gh i{font:400 10px/1 var(--px);font-style:normal}
    .nav-share{position:relative;height:28px;padding:0 12px 0 9px;display:inline-flex;align-items:center;gap:6px;border:0;border-radius:14px;cursor:pointer;
      color:var(--ink);background:linear-gradient(#ff6eb8,#ff3d9a);box-shadow:0 0 0 1px #000,0 2px 4px #000a,0 0 12px #ff3d9a55,inset 0 1px #fff8;transition:background .15s,box-shadow .15s}
    .nav-share:hover,.nav-share:focus-visible{background:linear-gradient(#ff94cc,#ff52a8);box-shadow:0 0 0 1px #000,0 0 14px #ff3d9abb,inset 0 1px #fff9}
    .nav-share svg{width:14px;height:14px;fill:currentColor;flex:none}
    .nav-share i{font:400 10px/1 var(--px);font-style:normal}
    .nav-share span{position:absolute;top:calc(100% + 14px);right:-6px;width:230px;padding:12px 14px;border:3px solid var(--ink);border-radius:12px;
      background:var(--cream);color:var(--ink);font:12px/1.5 'Courier New',monospace;box-shadow:0 4px 0 var(--ink);text-align:left;
      opacity:0;visibility:hidden;translate:0 -4px;transition:opacity .15s,translate .15s,visibility .15s;pointer-events:none;z-index:40}
    .nav-share b{display:block;margin-bottom:6px;font:10px/1.5 var(--px)}
    .nav-share:is(:hover,:focus-visible) span{opacity:1;visibility:visible;translate:0 0}
    .cta-room{display:inline-flex;align-items:center;gap:8px;padding:8px 16px;border-radius:999px;font-weight:800;font-size:13.5px;
      color:var(--ink);background:linear-gradient(180deg,var(--gold-hi),var(--gold));border:3px solid var(--ink);
      box-shadow:0 4px 0 var(--ink);transition:transform .1s,box-shadow .1s,filter .12s;cursor:pointer;text-decoration:none}
    .cta-room:hover{filter:brightness(1.06);transform:translateY(-1px);box-shadow:0 5px 0 var(--ink);text-decoration:none}
    .cta-room:active{transform:translateY(3px);box-shadow:0 1px 0 var(--ink)}
    .wrap{max-width:1200px;margin:0 auto;padding:26px 20px 72px}
    .eyebrow{display:inline-block;font:400 9.5px/1.4 var(--px);letter-spacing:.06em;color:var(--ink);
      background:var(--gold);border:2px solid var(--ink);box-shadow:0 3px 0 var(--ink);padding:5px 11px;border-radius:999px;margin-bottom:14px}
    .panel-kicker{font:400 9.5px/1.3 var(--px);color:var(--gold);letter-spacing:.07em;margin-bottom:10px;display:block;text-shadow:2px 2px 0 var(--ink)}
    .tag{font-size:11.5px;font-weight:700;padding:3px 10px;border-radius:999px;background:var(--deep);color:var(--cream);border:2px solid var(--ink)}
    .tag-net{color:var(--ink);background:var(--gold)}
    .tag-free{color:var(--ink);background:var(--leaf)}
    .marquee{margin:0;font-size:0;background:linear-gradient(180deg,color-mix(in srgb,var(--trim) 88%,#fff),color-mix(in srgb,var(--trim) 80%,#000));
      border-bottom:3px solid var(--ink);box-shadow:inset 0 2px 0 rgba(255,255,255,.45),inset 0 -5px 9px rgba(0,0,0,.35)}
    .marquee a,.marquee-in{display:flex;align-items:center;justify-content:center;gap:12px;padding:12px 14px;text-decoration:none}
    .m-name{font:400 15px/1 var(--px);color:var(--cream);letter-spacing:.04em;
      text-shadow:-2px -2px var(--ink),2px -2px var(--ink),-2px 2px var(--ink),2px 2px var(--ink),0 4px var(--ink)}
    .m-art{width:30px;height:24px;flex:none;background:url('${root}marquee.svg') 0 calc(var(--row) * -24px)/30px auto no-repeat;
      image-rendering:pixelated;filter:drop-shadow(0 2px 0 var(--ink))}
    .m-art.flip{transform:scaleX(-1)}
    .bezel{padding:10px 12px 12px;background:var(--deep);border-bottom:3px solid var(--ink)}
    .screen{display:block;position:relative;aspect-ratio:4/3;background:#0e1020;border-radius:10px;overflow:hidden;
      border:3px solid var(--ink);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--trim) 35%,transparent),0 0 18px color-mix(in srgb,var(--trim) 22%,transparent)}
    .screen img{width:100%;height:100%;object-fit:cover;object-position:center;display:block;transition:transform .35s ease}
    .screen::after{content:'';position:absolute;inset:0;pointer-events:none;border-radius:7px;
      background:repeating-linear-gradient(0deg,rgba(0,0,0,.13) 0 1px,transparent 1px 3px),
        linear-gradient(180deg,rgba(255,255,255,.09),transparent 22%,transparent 82%,rgba(0,0,0,.32));
      box-shadow:inset 0 0 18px rgba(0,0,0,.4)}
    .ctrls{display:flex;flex-wrap:wrap;gap:6px 10px;padding:9px 11px;border-radius:11px;
      background:var(--deep);border:2px solid var(--ink);font-size:12px;color:var(--dim)}
    .ctrl-row{display:inline-flex;align-items:center;gap:4px;flex-wrap:wrap}
    .ctrl-lbl{color:var(--cream);font-weight:700;margin-right:2px}
    .ctrl-or{color:var(--dim);font-size:11px;padding:0 1px}
    kbd{display:inline-block;padding:2px 6px;border-radius:6px;font:700 10.5px/1.2 ui-monospace,SFMono-Regular,Menlo,monospace;
      color:var(--ink);background:var(--cream);border:2px solid var(--ink);box-shadow:0 2px 0 var(--ink)}
    .btn-play{display:inline-flex;align-items:center;justify-content:center;padding:8px 16px;border-radius:999px;font-weight:800;font-size:13.5px;
      color:var(--ink);background:color-mix(in srgb,var(--trim) 76%,#fff);border:3px solid var(--ink);
      box-shadow:0 4px 0 var(--ink);transition:transform .1s,box-shadow .1s,filter .12s;text-decoration:none}
    .btn-play:hover{filter:brightness(1.06);transform:translateY(-1px);box-shadow:0 5px 0 var(--ink);text-decoration:none}
    .btn-play:active{transform:translateY(3px);box-shadow:0 1px 0 var(--ink)}
    .btn-friend,.btn-ghost{display:inline-flex;align-items:center;gap:7px;padding:8px 13px;border-radius:999px;font-weight:700;font-size:13px;
      color:var(--cream);background:var(--dusk);border:2px solid var(--ink);box-shadow:0 3px 0 var(--ink);cursor:pointer;transition:transform .1s,background .14s;text-decoration:none}
    .btn-friend:hover,.btn-ghost:hover{background:#383b6b;transform:translateY(-1px);text-decoration:none}
    .btn-friend:active,.btn-ghost:active{transform:translateY(2px);box-shadow:0 1px 0 var(--ink)}
    .panel{padding:22px 22px 24px;border-radius:16px;background:linear-gradient(180deg,var(--dusk),#222447);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 30px rgba(0,0,0,.35)}
    .panel h3{margin:0 0 8px;font-size:19px;color:var(--cream)}
    .panel p{margin:0;color:var(--muted);font-size:14.8px}
    .tiers{display:flex;gap:8px;margin-top:14px;flex-wrap:wrap}
    .tier{font:400 10px/1 var(--px);padding:6px 10px;border-radius:8px;border:2px solid var(--ink);box-shadow:0 2px 0 var(--ink);color:var(--ink)}
    .tier.chill{background:var(--leaf)}
    .tier.sharp{background:var(--gold)}
    .tier.wicked{background:var(--heart);color:#fff}
    .tribute-plaque{padding:22px 24px;border-radius:16px;margin:24px 0;
      background:linear-gradient(135deg,rgba(250,196,60,.16),var(--dusk) 58%);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 30px rgba(0,0,0,.34)}
    .tribute-plaque h2{margin:0 0 8px;font-size:20px;color:var(--gold-hi);text-shadow:2px 2px 0 var(--ink)}
    .tribute-plaque p{margin:0;color:var(--cream);font-size:14.8px}
    .share-box{padding:22px 24px;border-radius:16px;margin:26px 0 8px;
      background:linear-gradient(135deg,rgba(72,168,214,.16),var(--dusk) 56%,rgba(250,196,60,.12));
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 30px rgba(0,0,0,.35)}
    .share-box h2{margin:0 0 8px;font-size:20px;color:var(--cream);text-shadow:2px 2px 0 var(--ink)}
    .share-box p{margin:0 0 14px;color:var(--muted);font-size:14.6px;max-width:780px}
    .share-row{display:flex;flex-wrap:wrap;gap:9px;align-items:center}
    .share-btn{display:inline-flex;align-items:center;gap:7px;padding:8px 14px;border-radius:999px;font:700 13px/1 system-ui,sans-serif;
      color:var(--cream);background:var(--deep);border:2px solid var(--ink);box-shadow:0 3px 0 var(--ink);cursor:pointer;text-decoration:none;transition:transform .1s,background .14s}
    .share-btn:hover{background:#383b6b;color:var(--gold);transform:translateY(-1px);text-decoration:none}
    .share-btn:active{transform:translateY(2px);box-shadow:0 1px 0 var(--ink)}
    .share-btn.primary{background:linear-gradient(180deg,var(--gold-hi),var(--gold));color:var(--ink);border-width:3px}
    .share-btn.primary:hover{filter:brightness(1.06);color:var(--ink)}
    .share-btn[hidden]{display:none}
    .share-status{font:700 12.5px/1 system-ui,sans-serif;color:var(--leaf);min-height:1em}
    .medals{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
    .medal{display:inline-flex;align-items:center;gap:6px;padding:5px 11px;border-radius:999px;font-size:12.5px;font-weight:800;
      border:2px solid var(--ink);box-shadow:0 2px 0 var(--ink);color:var(--ink)}
    .medal.bronze{background:#e29a62}.medal.silver{background:#d7e0ec}.medal.gold{background:var(--gold)}
    footer{margin-top:48px;padding-top:22px;border-top:3px solid var(--ink);color:var(--dim);font-size:13.5px;
      display:flex;flex-direction:column;gap:10px}
    .foot-links{line-height:1.9}.foot-links a{color:var(--cream)}.foot-links a:hover{color:var(--gold)}
    @media (max-width:700px){
      .topbar-in{padding:0 8px}.nav-right{gap:7px}.nav-gh{padding:0 5px}.nav-gh i{display:none}
    }
    @media (max-width:600px){
      .logo{width:86px;height:34px}.nav-link.hide-sm{display:none}.nav-link{padding:0 8px;font-size:9px}.wrap{padding:18px 14px 52px}
      .eyebrow{font-size:8px;letter-spacing:.04em;padding:5px 9px}.m-name{font-size:13px}
    }`;
}

function topbar(root, here) {
  const cls = (k, extra = '') => `nav-link${here === k ? ' is-here' : ''}${extra ? ' ' + extra : ''}`;
  const gh = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"/></svg>';
  const sh = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M12.5 1.5a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4zm-9 4.3a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4zm9 4.3a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4z"/><path d="M5.4 7.1l5.2-2.6M5.4 8.9l5.2 2.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>';
  return `  <header class="topbar">
    <div class="topbar-in">
      <a class="logo" href="${root}index.html" aria-label="${SITE_NAME} home"><img src="${root}blip-logo.svg" alt="${SITE_NAME}"></a>
      <nav class="nav-right" aria-label="Primary">
        <button type="button" class="nav-share" data-open-share aria-label="Share on X, Reddit, Bluesky or Mastodon">${sh}<i>SHARE</i><span><b>Pass the Coin!</b>Share on X, Reddit, Bluesky or Mastodon.</span></button>
        <a class="${cls('ai')}" href="${root}ai/index.html">AI</a>
        <a class="nav-link hide-sm" href="${root}lobby.html">LOBBY</a>
        <a class="nav-gh" href="https://github.com/jacobandresen/blip" target="_blank" rel="noopener" aria-label="Blip on GitHub">${gh}<i>GitHub</i></a>
      </nav>
    </div>
  </header>`;
}

function footer(root, games) {
  const links = games.map((g) => `<a href="${root}games/${g.slug}/index.html">${esc(g.name)}</a>`).join(' \u00b7 ');
  return `    <footer>
      <div class="foot-links"><strong>Game guides:</strong> ${links}</div>
      <div>${SITE_NAME} &middot; Non-commercial retro tribute arcade (no ads, no paywalls) &middot; <a href="${root}index.html">3D Arcade Room</a> &middot; <a href="${root}games/index.html">All Games</a> &middot; <a href="${root}martial-arts/index.html">Martial Arts of Brawler</a> &middot; <a href="${root}ai/index.html">How the AI Works</a> &middot; <a href="${root}lobby.html">Join Lobby</a> &middot; <a href="${BLIP_AI_REPO}" target="_blank" rel="noopener">blip-ai on GitHub</a></div>
    </footer>`;
}

function ctrlHtml(g) {
  return g.controlRows.map((c) =>
    `<span class="ctrl-row"><span class="ctrl-lbl">${esc(c.label)}</span>${kbdList(c.keys)}${c.alt ? `<span class="ctrl-or">/</span>${kbdList(c.alt)}` : ''}</span>`).join('');
}

function touchCtrlHtml(g) {
  return g.touchRows.map((c) =>
    `<span class="ctrl-row"><span class="ctrl-lbl">${esc(c.label)}</span>${kbdList(c.keys)}</span>`).join('');
}

function shareBox({ kicker, heading, pitch, url, shareText }) {
  const encUrl = encodeURIComponent(url);
  const encText = encodeURIComponent(shareText);
  const xHref = `https://x.com/intent/tweet?text=${encText}&url=${encUrl}`;
  const redditHref = `https://www.reddit.com/submit?url=${encUrl}&title=${encText}`;
  const bskyHref = `https://bsky.app/intent/compose?text=${encodeURIComponent(`${shareText} ${url}`)}`;
  const mailHref = `mailto:?subject=${encodeURIComponent(heading)}&body=${encodeURIComponent(`${shareText}\n\n${url}`)}`;
  return `    <section class="share-box" aria-label="Share with friends">
      <span class="panel-kicker">${kicker}</span>
      <h2>${esc(heading)}</h2>
      <p>${pitch}</p>
      <div class="share-row">
        <button type="button" class="share-btn primary" data-open-share>Pass the Coin (Share)&hellip;</button>
        <button type="button" class="share-btn" data-copy="${esc(url)}">Copy Link</button>
        <a class="share-btn" href="${xHref}" target="_blank" rel="noopener">X &nearr;</a>
        <a class="share-btn" href="${redditHref}" target="_blank" rel="noopener">Reddit &nearr;</a>
        <a class="share-btn" href="${bskyHref}" target="_blank" rel="noopener">Bluesky &nearr;</a>
        <button type="button" class="share-btn" data-open-share="mastodon">Mastodon &nearr;</button>
        <a class="share-btn" href="${mailHref}">Email</a>
        <span class="share-status" role="status" aria-live="polite"></span>
      </div>
    </section>`;
}

function shareScript(root = '../') {
  return `  <script src="${root}share.js" defer></script>
  <script>
    (function () {
      var status = document.querySelector('.share-status');
      function say(msg) { if (status) { status.textContent = msg; clearTimeout(say.t); say.t = setTimeout(function () { status.textContent = ''; }, 2600); } }
      document.querySelectorAll('[data-copy]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          var url = btn.getAttribute('data-copy');
          if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(url).then(function () { say('Copied! Paste it to a friend.'); }, function () { prompt('Copy this link:', url); });
          } else { prompt('Copy this link:', url); }
        });
      });
    }());
  </script>`;
}

/** 1. All-games visible arcade directory: web/games/index.html */
export function renderGamesDirectory(games, { guideUrl, guideTitle, guideDescription }) {
  const dir = path.join(WEB_DIR, 'games');
  mkdirSync(dir, { recursive: true });
  const twoGames = games.filter((g) => g.two);
  const twoCount = twoGames.length;
  const coopCount = twoGames.filter((g) => g.coop).length;
  const versusCount = twoCount - coopCount;
  const soloCount = games.length - twoCount;
  const twoNames = twoGames.map((g) => g.name).join(', ').replace(/, ([^,]+)$/, ' and $1');
  const data = [{
    '@context': 'https://schema.org', '@type': 'CollectionPage', name: guideTitle, url: guideUrl,
    description: guideDescription, inLanguage: 'en', author: AUTHOR, isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
  }, {
    '@context': 'https://schema.org', '@type': 'ItemList', name: `All ${games.length} games in ${SITE_NAME}`,
    itemListElement: games.map((g, i) => ({ '@type': 'ListItem', position: i + 1, url: g.guideUrl, name: g.name })),
  }, {
    '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
      { '@type': 'ListItem', position: 2, name: 'All Games', item: guideUrl },
    ],
  }];
  const cards = games.map((g, i) => {
    const mode = g.two ? (g.coop ? '2P Co-op Online' : '2P Versus Online') : '1P Arcade';
    const modeKind = g.two ? (g.coop ? 'coop' : 'versus') : 'solo';
    const searchText = `${g.name} ${g.genre} ${g.guide.tribute} ${mode}`.toLowerCase();
    const ctrls = ctrlHtml(g);
    return `      <article class="cab" data-mode="${modeKind}" data-search="${esc(searchText)}" style="--trim:${g.trim};--row:${g.marqueeRow}">
        <h2 class="marquee"><a href="../${g.slug}/index.html"><span class="m-art" aria-hidden="true"></span><span class="m-name">${esc(g.name.toUpperCase())}</span><span class="m-art flip" aria-hidden="true"></span></a></h2>
        <div class="bezel">
          <a class="screen" href="../${g.slug}/index.html" tabindex="-1">
            <img src="../${g.slug}/screenshot.png" alt="${esc(g.name)} gameplay screenshot \u2013 ${esc(g.genre)}"${i > 2 ? ' loading="lazy"' : ''}>
          </a>
        </div>
        <div class="body">
          <div class="tags">
            <span class="tag">${esc(g.genre)}</span>
            <span class="tag ${g.two ? 'tag-net' : ''}">${mode}</span>
          </div>
          <p class="desc">${esc(g.guide.hook)}</p>
          ${ctrls ? `<div class="ctrls" aria-label="Controls">${ctrls}</div>` : ''}
          <div class="actions">
            <a class="btn-play" href="../${g.slug}/index.html">Play ${esc(g.name)}</a>
            <a class="btn-friend" href="${g.slug}/index.html">Guide</a>
            ${g.two ? `<a class="btn-friend" href="../${g.slug}/index.html?friend=1">2P</a>` : ''}
          </div>
        </div>
      </article>`;
  }).join('\n');
  const spectrum = games.map((g) => `<span style="background:${g.trim}"></span>`).join('');
  const slugJson = JSON.stringify(games.map((g) => g.slug));
  const html = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(guideTitle)}</title>
${social({ title: guideTitle, description: guideDescription, url: guideUrl, image: `${SITE}share.jpg`, imageAlt: `${SITE_NAME} games gallery` })}
  ${data.map(jsonLd).join('\n  ')}
  <link rel="preload" href="../press-start-2p.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="icon" type="image/x-icon" href="../favicon.ico?v=5">
  <link rel="icon" type="image/svg+xml" href="../favicon.svg?v=5">
  <style>
${baseCss('../')}
    .hero{position:relative;padding:24px 26px;border-radius:18px;border:3px solid var(--ink);
      background:linear-gradient(155deg,var(--dusk),#202344);
      box-shadow:0 7px 0 var(--ink),0 22px 48px rgba(0,0,0,.44);margin-bottom:22px;overflow:hidden;
      display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:18px 28px}
    .hero-copy{flex:1 1 540px}
    h1{margin:0 0 10px;font-size:clamp(24px,3.1vw,36px);line-height:1.15;letter-spacing:-.02em;text-wrap:balance;text-shadow:3px 3px 0 var(--ink)}
    h1 em{font-style:normal;color:var(--gold)}
    .lead{margin:0;max-width:680px;color:var(--muted);font-size:15.5px}
    .hero-side{display:flex;flex-direction:column;gap:9px;min-width:230px}
    .stat{display:flex;align-items:center;gap:10px;padding:8px 13px;border-radius:12px;
      background:var(--deep);border:2px solid var(--ink);box-shadow:0 3px 0 var(--ink);font-size:13.5px;color:var(--cream)}
    .stat b{font:400 12px/1 var(--px);color:var(--gold);min-width:26px;text-align:right}
    .toolbar{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;margin:0 0 18px}
    .filters{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
    .pill{appearance:none;border:2px solid var(--ink);background:var(--dusk);color:var(--cream);font:700 13px/1 system-ui,sans-serif;
      padding:8px 13px;border-radius:999px;cursor:pointer;box-shadow:0 3px 0 var(--ink);transition:transform .1s,background .14s}
    .pill:hover{background:#383b6b;transform:translateY(-1px)}
    .pill.is-on{background:var(--gold);color:var(--ink)}
    .tool-right{display:flex;align-items:center;gap:10px;flex-wrap:wrap}
    .find{background:var(--deep);color:var(--cream);border:2px solid var(--ink);border-radius:999px;padding:7px 14px;
      font:500 13.5px/1.2 system-ui,sans-serif;width:210px;box-shadow:inset 0 2px 4px rgba(0,0,0,.4)}
    .find::placeholder{color:var(--dim)}
    .count{font:400 10px/1 var(--px);color:var(--gold);letter-spacing:.05em;text-shadow:2px 2px 0 var(--ink)}
    .grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:20px}
    .cab{display:flex;flex-direction:column;border-radius:16px;overflow:hidden;background:linear-gradient(180deg,var(--dusk),#212344);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 32px rgba(0,0,0,.42);
      transition:transform .16s ease,box-shadow .16s ease}
    .cab:hover{transform:translateY(-4px);box-shadow:0 10px 0 var(--ink),0 0 26px color-mix(in srgb,var(--trim) 32%,transparent)}
    .cab:hover .screen img{transform:scale(1.035)}
    .cab.is-hidden{display:none}
    .body{padding:14px 16px 17px;display:flex;flex-direction:column;gap:10px;flex:1}
    .tags{display:flex;flex-wrap:wrap;gap:6px}
    .desc{margin:0;color:var(--muted);font-size:14.2px;line-height:1.52}
    .actions{margin-top:auto;padding-top:4px;display:flex;flex-wrap:wrap;align-items:center;gap:8px}
    .promo{grid-column:span 2;display:flex;flex-direction:column;overflow:hidden;border-radius:16px;
      background:linear-gradient(155deg,var(--dusk),#202344);border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 16px 36px rgba(0,0,0,.45)}
    .promo.is-hidden{display:none}
    .promo-art{display:block;position:relative;aspect-ratio:21/9;background:var(--deep);overflow:hidden;border-bottom:3px solid var(--ink)}
    .promo-art img{width:100%;height:100%;object-fit:cover;display:block;transition:transform .4s ease}
    .promo:hover .promo-art img{transform:scale(1.025)}
    .promo-art::after{content:'';position:absolute;inset:0;pointer-events:none;background:linear-gradient(180deg,transparent 50%,rgba(26,30,58,.82))}
    .promo-body{padding:20px 26px 24px;display:flex;flex-direction:column;gap:11px;flex:1}
    .spectrum{display:flex;height:7px;border-radius:999px;overflow:hidden;gap:2px;margin-bottom:2px;border:2px solid var(--ink);background:var(--ink)}
    .spectrum span{flex:1;border-radius:999px}
    .promo h2{margin:0;font-size:clamp(21px,2.2vw,27px);line-height:1.2;text-wrap:balance;text-shadow:2px 2px 0 var(--ink)}
    .promo p{margin:0;color:var(--muted);max-width:560px;font-size:14.5px}
    .promo-actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:auto;padding-top:6px}
    .empty{display:none;grid-column:1/-1;text-align:center;padding:34px 20px;border-radius:16px;background:var(--dusk);border:3px solid var(--ink);color:var(--muted)}
    .empty.is-on{display:block}
    .guides{margin-top:34px;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:18px}
    @media (max-width:1020px){.grid{grid-template-columns:repeat(2,minmax(0,1fr))}.promo{grid-column:span 1}.guides{grid-template-columns:1fr}}
    @media (max-width:640px){
      .hero{padding:18px 16px}.hero-side{width:100%;display:grid;grid-template-columns:repeat(3,1fr);gap:7px}
      .stat{flex-direction:column;align-items:flex-start;gap:4px;padding:8px 9px;font-size:11.5px;line-height:1.25}.stat b{text-align:left}
      .find{width:100%}.tool-right{width:100%;justify-content:space-between}
      .grid{grid-template-columns:1fr;gap:16px}.promo-body{padding:18px 16px 20px}
    }
  </style>
</head>
<body>
${topbar('../', 'games')}
  <main class="wrap">
    <section class="hero">
      <div class="hero-copy">
        <span class="eyebrow">FREE &middot; NO ADS &middot; FAN TRIBUTES</span>
        <h1>${games.length} <em>Free Retro Arcade Games</em> in Your Browser</h1>
        <p class="lead">Every cabinet in ${SITE_NAME} is a handmade tribute to a classic arcade game &mdash; original rules, Rust WebAssembly code, pixel art, and procedural music. Zero ads, zero paywalls, zero commercial gain.</p>
      </div>
      <div class="hero-side">
        <span class="stat"><b>${games.length}</b> Original Tributes</span>
        <span class="stat"><b>${twoCount}</b> Two-Device Online</span>
        <span class="stat"><b>0</b> Ads or Paywalls</span>
      </div>
    </section>

    <div class="toolbar" id="games">
      <div class="filters" role="group" aria-label="Filter games by mode">
        <button type="button" class="pill is-on" data-filter="all">All (${games.length})</button>
        <button type="button" class="pill" data-filter="net">2-Player (${twoCount})</button>
        <button type="button" class="pill" data-filter="coop">Co-op (${coopCount})</button>
        <button type="button" class="pill" data-filter="versus">Versus (${versusCount})</button>
        <button type="button" class="pill" data-filter="solo">Solo (${soloCount})</button>
      </div>
      <div class="tool-right">
        <input type="search" class="find" id="find-game" placeholder="Search games or classics..." aria-label="Search games">
        <span class="count" id="shown-count" aria-live="polite">${games.length} CABINETS</span>
      </div>
    </div>

    <section class="grid" aria-label="All games">
${cards}
      <div class="empty" id="no-match">No cabinet matches that search. <button type="button" class="btn-ghost" id="reset-btn" style="margin-left:10px">Show all ${games.length}</button></div>
      <aside class="promo" id="promo-card" aria-label="Explore the arcade">
        <a class="promo-art" href="../index.html" tabindex="-1"><img src="../share.jpg" alt="${SITE_NAME} illuminated 3D arcade aisle" width="1200" height="630" loading="lazy"></a>
        <div class="promo-body">
          <div class="spectrum" aria-hidden="true">${spectrum}</div>
          <span class="panel-kicker">CAN&rsquo;T DECIDE?</span>
          <h2>Walk the illuminated 3D arcade aisle &mdash; or spin a random cabinet.</h2>
          <p>Step up to any machine in the room with ambient cabinet attract audio, glowing marquees, and instant coin-drop play.</p>
          <div class="promo-actions">
            <a class="cta-room" href="../index.html">Enter the 3D Arcade Room &rarr;</a>
            <button type="button" class="btn-ghost" id="random-btn">Play a Random Cabinet</button>
          </div>
        </div>
      </aside>
    </section>

    <section class="tribute-plaque" aria-label="Non-commercial fan tribute">
      <span class="panel-kicker">PURE ARCADE LOVE &middot; ZERO COMMERCIAL GAIN</span>
      <h2>Made for the joy of classic arcades &mdash; never for profit.</h2>
      <p>Every game here is an original fan tribute inspired by the golden-age cabinets we grew up loving, with its own name, rules, code, pixel art, and procedural music. There are no ads, no coins to buy, no accounts, and no commercial gain of any kind &mdash; just open a tab and play.</p>
    </section>

    <section class="guides" id="two-devices" aria-label="How BLIP Arcade works">
      <div class="panel">
        <span class="panel-kicker">TWO DEVICES &middot; ZERO LOCAL SPLIT</span>
        <h3>Play with a Friend</h3>
        <p>${twoCount} games &mdash; ${twoNames} &mdash; run in lockstep across two devices. Pair anywhere over the web with a <strong>4-letter lobby code</strong>, or use offline <strong>Blip-Beep</strong> audio pairing when there is no internet relay.</p>
      </div>
      <div class="panel">
        <span class="panel-kicker">REAL GAME AI &middot; NO CHEATING</span>
        <h3>CHILL, SHARP &amp; WICKED AI</h3>
        <p>Every cabinet runs compact C99 pathfinding, flanking, and steering AI (<a href="${BLIP_AI_REPO}" target="_blank" rel="noopener">blip-ai</a>) in safe Rust &mdash; plus playtest bots that guard fun in CI. <a href="../ai/index.html">Read the AI walkthroughs &rarr;</a></p>
        <div class="tiers">
          <span class="tier chill">CHILL</span>
          <span class="tier sharp">SHARP</span>
          <span class="tier wicked">WICKED</span>
        </div>
      </div>
      <div class="panel">
        <span class="panel-kicker">PLAY ANYWHERE</span>
        <h3>Keyboard, Gamepad &amp; Touch</h3>
        <p>Full keyboard controls on desktop, plug-and-play USB/Bluetooth gamepads, and a built-in arcade touch deck on phones and tablets. Add any game straight to your Home Screen as its own app.</p>
      </div>
    </section>

${shareBox({
  kicker: 'PASS THE COIN ALONG',
  heading: 'Know someone who misses real retro arcades?',
  pitch: 'BLIP Arcade has zero ads, zero paywalls, and zero marketing budget &mdash; word of mouth is the only way new players find these cabinets. Drop a link in your group chat or challenge a friend to a 2-player match!',
  url: SITE,
  shareText: `Found BLIP Arcade — ${games.length} free, ad-free retro browser games (including 2-player online & offline Blip-Beep play!):`,
})}

${footer('../', games)}
  </main>

${shareScript()}

  <script>
    (function () {
      var slugs = ${slugJson};
      var btns = document.querySelectorAll('.pill[data-filter]');
      var cabs = document.querySelectorAll('.cab[data-mode]');
      var promo = document.getElementById('promo-card');
      var empty = document.getElementById('no-match');
      var find = document.getElementById('find-game');
      var out = document.getElementById('shown-count');
      var mode = 'all';
      function apply() {
        var q = (find ? find.value : '').trim().toLowerCase();
        var n = 0;
        cabs.forEach(function (c) {
          var m = c.getAttribute('data-mode');
          var okMode = mode === 'all' || (mode === 'net' ? (m === 'coop' || m === 'versus') : m === mode);
          var okText = !q || (c.getAttribute('data-search') || '').indexOf(q) !== -1;
          var show = okMode && okText;
          c.classList.toggle('is-hidden', !show);
          if (show) n++;
        });
        if (promo) promo.classList.toggle('is-hidden', mode !== 'all' || !!q);
        if (empty) empty.classList.toggle('is-on', n === 0);
        btns.forEach(function (b) { b.classList.toggle('is-on', b.getAttribute('data-filter') === mode); });
        if (out) out.textContent = n + (n === 1 ? ' CABINET' : ' CABINETS');
      }
      btns.forEach(function (b) { b.addEventListener('click', function () { mode = b.getAttribute('data-filter'); apply(); }); });
      if (find) find.addEventListener('input', apply);
      var reset = document.getElementById('reset-btn');
      if (reset) reset.addEventListener('click', function () { mode = 'all'; if (find) find.value = ''; apply(); });
      var rnd = document.getElementById('random-btn');
      if (rnd) rnd.addEventListener('click', function () { location.href = '../' + slugs[Math.floor(Math.random() * slugs.length)] + '/index.html'; });
    }());
  </script>
</body>
</html>
`;
  writeFileSync(path.join(dir, 'index.html'), html);
}

/** 2. Per-game SEO landing page: web/games/<slug>/index.html */
export function renderGameLandingPages(games) {
  const bySlug = Object.fromEntries(games.map((g) => [g.slug, g]));
  for (let idx = 0; idx < games.length; idx++) {
    const g = games[idx];
    const prev = games[(idx + games.length - 1) % games.length];
    const next = games[(idx + 1) % games.length];
    const dir = path.join(WEB_DIR, 'games', g.slug);
    mkdirSync(dir, { recursive: true });
    const modeLabel = g.two ? (g.coop ? '2-Player Co-op Online' : '2-Player Versus Online') : '1-Player Arcade';
    const pageTitle = g.guideSeo.title;
    const pageDesc = g.guideSeo.desc;
    const faq = [
      {
        q: `Is ${g.name} free to play, and are there ads or microtransactions?`,
        a: `Yes, ${g.name} is 100% free in your browser with no downloads, no sign-ups, no ads, and no commercial gain of any kind. BLIP Arcade is a hobby project built purely for the love of classic arcades.`,
      },
      {
        q: `Is ${g.name} a clone or ROM of ${g.guide.tribute}?`,
        a: `No. ${g.name} is an original fan tribute inspired by ${g.guide.tribute} (${g.guide.year}), written from scratch with its own name, rules, pixel art, Rust engine code, and procedural sound.`,
      },
      {
        q: g.two ? `Can I play ${g.name} with a friend on two devices?` : `Can I play ${g.name} on my phone or with a gamepad?`,
        a: g.two
          ? `Yes! ${g.name} supports ${g.coop ? '2-player co-op' : '2-player versus'} in lockstep across two phones or computers using a 4-letter lobby code, or offline Blip-Beep sound pairing when there is no internet relay.`
          : `Yes! ${g.name} runs right in your mobile or desktop browser with keyboard controls, plug-and-play USB/Bluetooth gamepads, and a built-in arcade touch deck.`,
      },
      {
        q: `How do I get a high score in ${g.name}?`,
        a: g.tips[0] + (g.medals ? ` Aim for Bronze at ${g.medals[0].toLocaleString('en-US')}, Silver at ${g.medals[1].toLocaleString('en-US')}, and Gold at ${g.medals[2].toLocaleString('en-US')} points.` : ''),
      },
    ];
    const data = [{
      '@context': 'https://schema.org', '@type': 'VideoGame', name: g.name, url: g.url, mainEntityOfPage: g.guideUrl,
      image: g.image, screenshot: [`${SITE}${g.slug}/screenshot.png`, ...g.shots.map((s) => s.url)], description: g.description, genre: g.genre,
      keywords: `${g.keywords}, ${g.guide.tribute.toLowerCase()} tribute, free non-commercial arcade game`,
      inLanguage: 'en', gamePlatform: 'Web browser', applicationCategory: 'Game', operatingSystem: 'Any',
      isAccessibleForFree: true, author: AUTHOR,
      playMode: g.two ? ['SinglePlayer', g.coop ? 'CoOp' : 'MultiPlayer'] : 'SinglePlayer',
      numberOfPlayers: { '@type': 'QuantitativeValue', minValue: 1, maxValue: g.two ? 2 : 1 },
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD', availability: 'https://schema.org/InStock' },
      isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
    }, {
      '@context': 'https://schema.org', '@type': 'FAQPage',
      mainEntity: faq.map((f) => ({ '@type': 'Question', name: f.q, acceptedAnswer: { '@type': 'Answer', text: f.a } })),
    }, {
      '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
        { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
        { '@type': 'ListItem', position: 2, name: 'All Games', item: `${SITE}games/` },
        { '@type': 'ListItem', position: 3, name: g.name, item: g.guideUrl },
      ],
    }];
    const ctrls = ctrlHtml(g);
    const highlights = g.guide.highlights.map((h) => `          <li>${esc(h)}</li>`).join('\n');
    const faqHtml = faq.map((f) => `      <details class="faq-item" open>
        <summary>${esc(f.q)}</summary>
        <p>${esc(f.a)}</p>
      </details>`).join('\n');
    const relCards = g.guide.related.map((slug) => bySlug[slug]).filter(Boolean).map((r) => `      <article class="rel-card" style="--trim:${r.trim};--row:${r.marqueeRow}">
        <div class="marquee"><a href="../${r.slug}/index.html"><span class="m-art" aria-hidden="true"></span><span class="m-name">${esc(r.name.toUpperCase())}</span><span class="m-art flip" aria-hidden="true"></span></a></div>
        <div class="bezel"><a class="screen" href="../../${r.slug}/index.html" tabindex="-1"><img src="../../${r.slug}/screenshot.png" alt="${esc(r.name)} screenshot" loading="lazy"></a></div>
        <div class="rel-body">
          <span class="tag">${esc(r.genre)}</span>
          <p>${esc(r.guide.hook)}</p>
          <div class="rel-act"><a class="btn-play" href="../../${r.slug}/index.html">Play ${esc(r.name)}</a><a class="btn-friend" href="../${r.slug}/index.html">Guide</a></div>
        </div>
      </article>`).join('\n');

    const html = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(pageTitle)}</title>
${social({ title: pageTitle, description: pageDesc, url: g.guideUrl, image: g.image, imageAlt: `${g.name} \u2013 ${g.genre} on ${SITE_NAME}` })}
  ${data.map(jsonLd).join('\n  ')}
  <link rel="preload" href="../../press-start-2p.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="icon" type="image/x-icon" href="../../favicon.ico?v=5">
  <link rel="icon" type="image/svg+xml" href="../../favicon.svg?v=5">
  <style>
${baseCss('../../')}
    body{background:
      radial-gradient(880px 440px at 18% -6%,color-mix(in srgb,${g.trim} 22%,transparent),transparent 62%),
      radial-gradient(780px 440px at 88% 4%,rgba(250,196,60,.11),transparent 62%),
      var(--night)}
    .crumb{display:flex;flex-wrap:wrap;gap:8px;align-items:center;font-size:13px;color:var(--dim);margin-bottom:16px}
    .crumb a{color:var(--cream)}.crumb a:hover{color:var(--gold)}
    .hero-cab{display:grid;grid-template-columns:1.05fr 1fr;gap:26px;align-items:center;padding:24px;border-radius:20px;
      background:linear-gradient(155deg,var(--dusk),#202344);border:3px solid var(--ink);
      box-shadow:0 7px 0 var(--ink),0 22px 54px rgba(0,0,0,.48),0 0 36px color-mix(in srgb,${g.trim} 18%,transparent)}
    .hero-marquee{border-radius:12px;overflow:hidden;margin-bottom:14px;display:inline-flex;border:3px solid var(--ink);box-shadow:0 4px 0 var(--ink)}
    .hero-cab h1{margin:0 0 10px;font-size:clamp(24px,3.2vw,36px);line-height:1.15;text-wrap:balance;text-shadow:3px 3px 0 var(--ink)}
    .hero-lead{margin:0 0 16px;color:var(--muted);font-size:16px}
    .tags{display:flex;flex-wrap:wrap;gap:7px;margin-bottom:14px}
    .hero-actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
    .hero-actions .btn-play{padding:11px 22px;font-size:15px}
    .hero-monitor{border-radius:14px;overflow:hidden;border:3px solid var(--ink);background:var(--deep);
      box-shadow:0 6px 0 var(--ink),0 0 28px color-mix(in srgb,${g.trim} 22%,transparent)}
    .hero-monitor .bezel{border-bottom:0;padding:12px}
    .specs{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;margin-top:18px}
    .spec{padding:12px 14px;border-radius:13px;background:var(--deep);border:2px solid var(--ink);box-shadow:0 3px 0 var(--ink)}
    .spec dt{font:400 8.5px/1.3 var(--px);color:var(--gold);margin:0 0 6px;letter-spacing:.06em}
    .spec dd{margin:0;color:var(--cream);font-weight:700;font-size:13.8px}
    .cards2{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:18px;margin-top:20px}
    .feat-list{margin:0;padding-left:18px;color:var(--muted);display:flex;flex-direction:column;gap:8px;font-size:14.8px}
    .feat-list li::marker{color:${g.trim}}
    .faq{margin-top:22px;display:flex;flex-direction:column;gap:10px}
    .faq-item{background:linear-gradient(180deg,var(--dusk),#222447);border:3px solid var(--ink);border-radius:14px;padding:15px 18px;box-shadow:0 4px 0 var(--ink)}
    .faq-item summary{cursor:pointer;font-weight:700;font-size:15.5px;color:var(--cream);list-style:none}
    .faq-item summary::-webkit-details-marker{display:none}
    .faq-item p{margin:8px 0 0;color:var(--muted);font-size:14.5px}
    .sec-title{margin:34px 0 14px;font-size:21px;text-shadow:2px 2px 0 var(--ink)}
    .rel-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:18px}
    .rel-card{display:flex;flex-direction:column;border-radius:15px;overflow:hidden;background:linear-gradient(180deg,var(--dusk),#212344);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink);transition:transform .15s,box-shadow .15s}
    .rel-card:hover{transform:translateY(-3px);box-shadow:0 9px 0 var(--ink),0 0 22px color-mix(in srgb,var(--trim) 28%,transparent)}
    .rel-body{padding:13px 15px 15px;display:flex;flex-direction:column;gap:9px;flex:1}
    .rel-body p{margin:0;color:var(--muted);font-size:13.8px}
    .rel-act{margin-top:auto;display:flex;gap:8px;flex-wrap:wrap;padding-top:4px}
    .origin-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:18px;margin-top:20px}
    .dossier-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;margin-top:14px}
    .mech-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px;margin-top:14px}
    .roster-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px;margin-top:14px}
    .f-card{border-radius:15px;overflow:hidden;background:linear-gradient(180deg,var(--dusk),#212344);border:3px solid var(--ink);box-shadow:0 5px 0 var(--ink);display:flex;flex-direction:column}
    .f-shot{display:block;position:relative;aspect-ratio:16/10;background:var(--deep);border-bottom:3px solid var(--ink);overflow:hidden}
    .f-shot img{width:100%;height:100%;object-fit:cover;display:block;transition:transform .3s ease}
    .f-card:hover .f-shot img{transform:scale(1.03)}
    .f-body{padding:14px 16px 16px;display:flex;flex-direction:column;gap:8px;flex:1}
    .f-head{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:6px 10px}
    .f-name{font:400 13px/1 var(--px);color:var(--gold);text-shadow:2px 2px 0 var(--ink)}
    .f-style{font-size:12.5px;font-weight:700;color:var(--cream)}
    .f-stats{display:flex;flex-wrap:wrap;gap:6px;font-size:11.5px}
    .f-stat{padding:2px 8px;border-radius:999px;background:var(--deep);border:2px solid var(--ink);color:var(--muted)}
    .f-stat b{color:var(--cream)}
    .f-moves{font-size:12.8px;color:var(--cream);line-height:1.5}
    .f-moves span{color:var(--gold);font-weight:700}
    .f-note{margin:0;font-size:13.5px;color:var(--muted);line-height:1.48}
    .f-links{margin-top:auto;padding-top:4px;display:flex;flex-wrap:wrap;gap:8px;font-size:12.5px}
    .aisle-nav{margin-top:34px;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;
      padding:14px 18px;border-radius:14px;background:var(--deep);border:3px solid var(--ink);box-shadow:0 4px 0 var(--ink)}
    .shot-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;margin-top:14px}
    .shot-card{margin:0;border-radius:15px;overflow:hidden;background:linear-gradient(180deg,var(--dusk),#212344);
      border:3px solid var(--ink);box-shadow:0 5px 0 var(--ink);display:flex;flex-direction:column;transition:transform .15s,box-shadow .15s}
    .shot-card:hover{transform:translateY(-3px);box-shadow:0 8px 0 var(--ink),0 0 22px color-mix(in srgb,${g.trim} 26%,transparent)}
    .shot-btn{display:block;width:100%;padding:0;border:0;background:var(--deep);cursor:zoom-in;border-bottom:3px solid var(--ink);overflow:hidden;aspect-ratio:4/3}
    .shot-btn img{width:100%;height:100%;object-fit:contain;display:block;background:#0e0c18;transition:transform .25s ease}
    .shot-card:hover .shot-btn img{transform:scale(1.03)}
    .shot-card figcaption{padding:11px 14px 13px;font-size:13.2px;color:var(--muted);line-height:1.45}
    .shot-card figcaption strong{display:block;font:400 8.5px/1.4 var(--px);color:var(--gold);margin-bottom:5px;letter-spacing:.06em}
    .lb{position:fixed;inset:0;z-index:200;display:none;align-items:center;justify-content:center;padding:20px;background:rgba(12,10,22,.88);backdrop-filter:blur(4px)}
    .lb.is-open{display:flex}
    .lb-box{max-width:min(920px,94vw);max-height:92vh;display:flex;flex-direction:column;gap:12px;align-items:center;
      padding:16px;border-radius:18px;background:var(--dusk);border:3px solid var(--ink);box-shadow:0 10px 0 var(--ink),0 24px 60px rgba(0,0,0,.65)}
    .lb-box img{max-width:100%;max-height:74vh;width:auto;height:auto;border-radius:10px;border:3px solid var(--ink);background:#0e0c18;display:block}
    .lb-bar{width:100%;display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}
    .lb-cap{margin:0;font-size:14px;color:var(--cream);flex:1;min-width:180px}
    .lb-btns{display:flex;gap:8px;align-items:center}
    @media (max-width:900px){.hero-cab,.cards2,.origin-grid,.dossier-grid,.mech-grid,.roster-grid,.rel-grid,.shot-grid{grid-template-columns:1fr}.specs{grid-template-columns:repeat(2,minmax(0,1fr))}}
  </style>
</head>
<body>
${topbar('../../', 'games')}
  <main class="wrap">
    <nav class="crumb" aria-label="Breadcrumb">
      <a href="../../index.html">${SITE_NAME}</a><span>/</span><a href="../index.html">All Games</a><span>/</span><span>${esc(g.name)}</span>
    </nav>

    <section class="hero-cab" style="--trim:${g.trim};--row:${g.marqueeRow}">
      <div>
        <div class="marquee hero-marquee"><span class="marquee-in"><span class="m-art" aria-hidden="true"></span><span class="m-name">${esc(g.name.toUpperCase())}</span><span class="m-art flip" aria-hidden="true"></span></span></div>
        <div class="tags">
          <span class="tag">${esc(g.genre)}</span>
          <span class="tag ${g.two ? 'tag-net' : ''}">${modeLabel}</span>
          <span class="tag tag-free">100% Free &middot; No Ads</span>
        </div>
        <h1>${esc(g.name)} &mdash; Free Online ${esc(g.genre.replace(/\b[a-z]/g, (c) => c.toUpperCase()))}</h1>
        <p class="hero-lead">${esc(g.guide.hook)}</p>
        ${ctrls ? `<div class="ctrls" aria-label="Controls">${ctrls}</div>` : ''}
        <div class="hero-actions">
          <a class="btn-play" href="../../${g.slug}/index.html">Play ${esc(g.name)} Now &rarr;</a>
          ${g.two ? `<a class="btn-friend" href="../../${g.slug}/index.html?friend=1">Play with a Friend</a>` : ''}
          <a class="btn-ghost" href="../../index.html">3D Arcade Room</a>
        </div>
      </div>
      <div class="hero-monitor">
        <div class="bezel">
          <a class="screen" href="../../${g.slug}/index.html" aria-label="Launch ${esc(g.name)}">
            <img src="../../${g.slug}/screenshot.png" alt="${esc(g.name)} gameplay screenshot \u2013 ${esc(g.genre)}" fetchpriority="high">
          </a>
        </div>
      </div>
    </section>

    <dl class="specs" aria-label="Cabinet facts">
      <div class="spec"><dt>INSPIRATION</dt><dd>${esc(g.guide.tribute)} (${esc(g.origin.year)})</dd></div>
      <div class="spec"><dt>ORIGINAL STUDIO</dt><dd>${esc(g.origin.studio)}</dd></div>
      <div class="spec"><dt>PLAYERS</dt><dd>${modeLabel}</dd></div>
      <div class="spec"><dt>PRICE</dt><dd>Free forever &middot; Zero ads</dd></div>
    </dl>

    <h2 class="sec-title">In-Game Screenshots</h2>
    <section class="shot-grid" aria-label="${esc(g.name)} gameplay screenshots">
${g.shots.map((s, i) => `      <figure class="shot-card">
        <button class="shot-btn" type="button" data-lb-src="../../${g.slug}/${s.file}" data-lb-cap="${esc(`${g.name} — ${s.caption}`)}" aria-label="Zoom screenshot ${i + 1}: ${esc(s.caption)}">
          <img src="../../${g.slug}/${s.file}" alt="${esc(`${g.name} gameplay screenshot ${i + 2}: ${s.caption}`)}" loading="lazy">
        </button>
        <figcaption><strong>SHOT 0${i + 1}</strong>${esc(s.caption)}</figcaption>
      </figure>`).join('\n')}
    </section>

    <section class="tribute-plaque" aria-label="Tribute and non-commercial statement">
      <span class="panel-kicker">FAN TRIBUTE &middot; ZERO COMMERCIAL GAIN</span>
      <h2>A love letter to ${esc(g.guide.tribute)} &mdash; built for fun, never for profit.</h2>
      <p>${esc(g.name)} is an original browser game inspired by ${esc(g.guide.tribute)} (${esc(g.origin.year)}), written from scratch with its own name, rules, pixel art, Rust engine code, and procedural sound. No money is made from ${SITE_NAME}: there are no ads, no paywalls, no coins to buy, and no accounts &mdash; just a free arcade cabinet you can step up to anytime.</p>
    </section>

    <section class="origin-grid" aria-label="Arcade origins and studio history">
      <div class="panel">
        <span class="panel-kicker">ARCADE ORIGINS &middot; ${esc(g.origin.year)}</span>
        <h3>Where the Genre Came From</h3>
        <p>${esc(g.origin.story)}</p>
      </div>
      <div class="panel">
        <span class="panel-kicker">THE ${esc(g.name.toUpperCase())} SPIN</span>
        <h3>How ${esc(g.name)} Makes It Its Own</h3>
        <p>${esc(g.origin.spin)}</p>
      </div>
    </section>${g.slug === 'brawler' ? `

    <h2 class="sec-title">Martial Arts &amp; Motion-Capture Dossier</h2>
    <p style="margin:-6px 0 14px;color:var(--muted);font-size:15px">Want to dive deeper into each fighter&rsquo;s real-world discipline? <a href="../../martial-arts/index.html">Read the complete Martial Arts of Brawler overview &amp; reading guide &rarr;</a></p>
    <section class="dossier-grid" aria-label="Motion capture provenance">
${BRAWLER_DOSSIER.mocap.map((m) => `      <div class="panel">
        <span class="panel-kicker">REAL RECORDED MOTION</span>
        <h3><a href="${m.url}" target="_blank" rel="noopener">${esc(m.source)}</a></h3>
        <p style="font-size:12.5px;color:var(--gold);margin-bottom:8px">${esc(m.credit)}</p>
        <p>${esc(m.detail)}</p>
      </div>`).join('\n')}
    </section>

    <h2 class="sec-title">Combat System &amp; Frame Data</h2>
    <section class="mech-grid" aria-label="Fighting game mechanics">
${BRAWLER_DOSSIER.mechanics.map(([title, text]) => `      <div class="panel">
        <h3>${esc(title)}</h3>
        <p>${esc(text)}</p>
      </div>`).join('\n')}
    </section>

    <h2 class="sec-title">The 10 Fighters &amp; Their Martial Data</h2>
    <section class="roster-grid" aria-label="Brawler 10-fighter roster">
${BRAWLER_DOSSIER.fighters.map((f) => {
  const ma = MARTIAL_ARTS.find((m) => m.fighters.includes(f.name));
  const fSlug = f.name.toLowerCase();
  return `      <article class="f-card">
        <a class="f-shot" href="../../brawler/index.html" tabindex="-1"><img src="../../martial-arts/${fSlug}.png" alt="${esc(f.name)} fighting with ${esc(f.style)} at ${esc(f.stage)}" width="640" height="400" loading="lazy"></a>
        <div class="f-body">
          <div class="f-head"><span class="f-name">${esc(f.name)}</span><span class="f-style">${esc(f.style)} &middot; ${esc(f.stage)}</span></div>
          <div class="f-stats">
            <span class="f-stat">HP <b>${f.hp}</b></span>
            <span class="f-stat">Power <b>${f.power}</b></span>
            <span class="f-stat">Reach <b>${f.reach}</b></span>
            <span class="f-stat">Speed <b>${f.speed}</b></span>
          </div>
          <div class="f-moves"><span>Combo:</span> ${esc(f.combo)}<br><span>Specials:</span> ${esc(f.tricks)}</div>
          <p class="f-note">${esc(f.note)}</p>
          ${ma ? `<div class="f-links"><a href="../../martial-arts/index.html#${ma.id}">Style guide &rarr;</a> &middot; <a href="${ma.official[1]}" target="_blank" rel="noopener">${esc(ma.official[0])} &nearr;</a></div>` : ''}
        </div>
      </article>`;
}).join('\n')}
    </section>` : ''}

    <h2 class="sec-title">How the AI Is Implemented in ${esc(g.name)}</h2>
    <section class="dossier-grid" aria-label="AI implementation details">
      <div class="panel">
        <span class="panel-kicker">ENGINE &amp; ALGORITHMS</span>
        <h3>Under the Hood</h3>
        <p>${esc(g.aiDeep.engine)}</p>
      </div>
      <div class="panel">
        <span class="panel-kicker">CHILL &middot; SHARP &middot; WICKED</span>
        <h3>Fair Difficulty Scaling</h3>
        <p>${esc(g.aiDeep.tiers)}</p>
        <div class="tiers">
          <span class="tier chill">CHILL</span>
          <span class="tier sharp">SHARP</span>
          <span class="tier wicked">WICKED</span>
        </div>
      </div>
      <div class="panel">
        <span class="panel-kicker">PLAYTEST BOT &amp; FUN CI</span>
        <h3>Tested at Human Speed</h3>
        <p>${esc(g.aiDeep.bot)}</p>
        <p style="margin-top:10px"><a href="../../ai/index.html">Read the full blip-ai walkthroughs &rarr;</a></p>
      </div>
    </section>

    <section class="cards2" aria-label="Game details and devices">
      <div class="panel">
        <span class="panel-kicker">WHAT MAKES IT ITS OWN</span>
        <h3>Inside ${esc(g.name)}</h3>
        <ul class="feat-list">
${highlights}
        </ul>
      </div>
      <div class="panel">
        <span class="panel-kicker">${g.two ? 'TWO DEVICES &middot; LOCKSTEP ONLINE' : 'DESKTOP, GAMEPAD &amp; PHONE'}</span>
        <h3>${g.two ? `Play ${esc(g.name)} with a Friend` : 'Play Anywhere, No Download'}</h3>
        <p>${g.two
          ? `Link two phones or computers in lockstep with a <strong>4-letter lobby code</strong> over the web, or pair offline in the same room by sound with <strong>Blip-Beep</strong>. Also supports keyboard, USB/Bluetooth gamepads, and touch. <a href="../../${g.slug}/index.html?friend=1">Start a friend match &rarr;</a>`
          : `${esc(g.name)} runs straight in any modern browser with keyboard controls, USB/Bluetooth gamepads, and BLIP&rsquo;s built-in arcade touch deck. Add it to your phone&rsquo;s Home Screen as a lightweight offline-ready app.`}</p>
      </div>
    </section>

    <section class="cards2" aria-label="Pro tips and scoring">
      <div class="panel">
        <span class="panel-kicker">PRO TIPS &amp; SCORING SECRETS</span>
        <h3>How to Master ${esc(g.name)}</h3>
        <ul class="feat-list">
${g.tips.map((t) => `          <li>${esc(t)}</li>`).join('\n')}
        </ul>
      </div>
      <div class="panel">
        <span class="panel-kicker">TOUCH, KEYBOARD &amp; MEDALS</span>
        <h3>Controls &amp; Score Targets</h3>
        ${touchCtrlHtml(g) ? `<p style="margin-bottom:8px"><strong>Phone &amp; tablet touch deck:</strong></p><div class="ctrls" aria-label="Touch controls" style="margin-bottom:12px">${touchCtrlHtml(g)}</div>` : `<p style="margin-bottom:10px">Plays cleanly on desktop keyboards, USB/Bluetooth gamepads, and BLIP&rsquo;s mobile arcade touch deck.</p>`}
        ${g.medals ? `<p><strong>Cabinet medal targets:</strong></p><div class="medals"><span class="medal bronze">Bronze ${g.medals[0].toLocaleString('en-US')}</span><span class="medal silver">Silver ${g.medals[1].toLocaleString('en-US')}</span><span class="medal gold">Gold ${g.medals[2].toLocaleString('en-US')}</span></div>` : `<p>Win a match on SHARP or push into WICKED difficulty to test your reflexes.</p>`}
      </div>
    </section>

${shareBox({
  kicker: g.two ? 'CHALLENGE A FRIEND &middot; PASS THE COIN' : 'BEAT MY SCORE &middot; PASS THE COIN',
  heading: g.two ? `Challenge a friend to ${g.name}` : `Think your friends can beat you at ${g.name}?`,
  pitch: g.two
    ? `Send this link to a friend and jump into a live 2-device match in seconds &mdash; no installs, no accounts, no ads. Sharing is the only way a free hobby arcade gets discovered.`
    : `Send them straight to the ${esc(g.name)} cabinet${g.medals ? ` and see who hits <strong>Gold (${g.medals[2].toLocaleString('en-US')} pts)</strong> first` : ''} &mdash; free, instant in the browser, zero ads. Word of mouth is the only way players find BLIP.`,
  url: g.url,
  shareText: `Play ${g.name} free in your browser — ad-free ${g.genre.toLowerCase()} on BLIP Arcade${g.two ? ' (2-player online!)' : '!'}`,
})}

    <h2 class="sec-title">Quick Questions About ${esc(g.name)}</h2>
    <section class="faq" aria-label="Frequently asked questions">
${faqHtml}
    </section>

    <h2 class="sec-title">More Cabinets You Might Like</h2>
    <section class="rel-grid" aria-label="Related games">
${relCards}
    </section>

    <nav class="aisle-nav" aria-label="Walk between game guides">
      <a class="btn-ghost" href="../${prev.slug}/index.html">&larr; ${esc(prev.name)}</a>
      <a class="btn-ghost" href="../index.html">All ${games.length} Games</a>
      <a class="btn-ghost" href="../${next.slug}/index.html">${esc(next.name)} &rarr;</a>
    </nav>

${footer('../../', games)}
  </main>
  <div class="lb" id="shot-lb" role="dialog" aria-modal="true" aria-label="${esc(g.name)} screenshot viewer">
    <div class="lb-box">
      <img id="lb-img" src="../../${g.slug}/screenshot.png" alt="${esc(g.name)} screenshot preview">
      <div class="lb-bar">
        <p class="lb-cap" id="lb-cap"></p>
        <div class="lb-btns">
          <button class="btn-ghost" type="button" id="lb-prev" aria-label="Previous screenshot">&larr; Prev</button>
          <button class="btn-ghost" type="button" id="lb-next" aria-label="Next screenshot">Next &rarr;</button>
          <button class="btn-play" type="button" id="lb-close">Close</button>
        </div>
      </div>
    </div>
  </div>
${shareScript('../../')}
  <script>
    (function () {
      var lb = document.getElementById('shot-lb');
      var img = document.getElementById('lb-img');
      var cap = document.getElementById('lb-cap');
      var btns = Array.prototype.slice.call(document.querySelectorAll('[data-lb-src]'));
      if (!lb || !img || !btns.length) return;
      var cur = 0;
      function show(i) {
        cur = (i + btns.length) % btns.length;
        img.src = btns[cur].getAttribute('data-lb-src');
        var text = btns[cur].getAttribute('data-lb-cap') || '';
        img.alt = text;
        if (cap) cap.textContent = text;
        lb.classList.add('is-open');
      }
      function hide() { lb.classList.remove('is-open'); }
      btns.forEach(function (b, i) { b.addEventListener('click', function () { show(i); }); });
      document.getElementById('lb-prev').addEventListener('click', function () { show(cur - 1); });
      document.getElementById('lb-next').addEventListener('click', function () { show(cur + 1); });
      document.getElementById('lb-close').addEventListener('click', hide);
      lb.addEventListener('click', function (e) { if (e.target === lb) hide(); });
      document.addEventListener('keydown', function (e) {
        if (!lb.classList.contains('is-open')) return;
        if (e.key === 'Escape') hide();
        else if (e.key === 'ArrowLeft') show(cur - 1);
        else if (e.key === 'ArrowRight') show(cur + 1);
      });
    }());
  </script>
</body>
</html>
`;
    writeFileSync(path.join(dir, 'index.html'), html);
  }
}

/** 3. Specific, SEO-optimized page detailing blip-ai, difficulty, and playtest bots: web/ai/index.html */
export function renderAiPage(games) {
  const dir = path.join(WEB_DIR, 'ai');
  mkdirSync(dir, { recursive: true });
  const aiUrl = `${SITE}ai/`;
  const aiTitle = `BLIP Arcade AI – blip-ai Engine, Walkthroughs & Fun Bots`;
  const aiDesc = `Inside BLIP Arcade's deterministic game AI: the open-source blip-ai C99 library in safe Rust, pathfinding and flanking walkthroughs, and playtest fun bots.`;
  const data = [{
    '@context': 'https://schema.org', '@type': 'TechArticle', headline: 'How the AI Works in BLIP Arcade',
    name: aiTitle, url: aiUrl, image: `${SITE}share.jpg`, description: aiDesc, inLanguage: 'en', author: AUTHOR,
    keywords: 'blip-ai, retro game ai, flood fill pathfinding, game playtest bots, rust wasm arcade ai, fair arcade difficulty, automated fun testing',
    isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
  }, {
    '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
      { '@type': 'ListItem', position: 2, name: 'The AI', item: aiUrl },
    ],
  }];
  const gameRows = games.map((g) => `      <article class="ai-game" style="--trim:${g.trim};--row:${g.marqueeRow}">
        <div class="ai-head">
          <span class="m-art" aria-hidden="true"></span>
          <h3><a href="../games/${g.slug}/index.html">${esc(g.name)}</a></h3>
          <span class="tag">${esc(g.genre)}</span>
        </div>
        <p>${esc(g.guide.aiNote)}</p>
        <div class="ai-links"><a href="../${g.slug}/index.html">Play ${esc(g.name)} &rarr;</a> &middot; <a href="../games/${g.slug}/index.html">Game guide</a></div>
      </article>`).join('\n');

  const html = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(aiTitle)}</title>
${social({ title: aiTitle, description: aiDesc, url: aiUrl, image: `${SITE}share.jpg`, imageAlt: `${SITE_NAME} AI architecture`, type: 'article' })}
  ${data.map(jsonLd).join('\n  ')}
  <link rel="preload" href="../press-start-2p.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="icon" type="image/x-icon" href="../favicon.ico?v=5">
  <link rel="icon" type="image/svg+xml" href="../favicon.svg?v=5">
  <style>
${baseCss('../')}
    .crumb{display:flex;gap:8px;align-items:center;font-size:13px;color:var(--dim);margin-bottom:16px}
    .crumb a{color:var(--cream)}.crumb a:hover{color:var(--gold)}
    .hero{position:relative;padding:28px;border-radius:20px;border:3px solid var(--ink);
      background:linear-gradient(155deg,var(--dusk),#1f2448);
      box-shadow:0 7px 0 var(--ink),0 22px 54px rgba(0,0,0,.48);margin-bottom:20px}
    .hero h1{margin:0 0 12px;font-size:clamp(25px,3.4vw,40px);line-height:1.14;text-wrap:balance;text-shadow:3px 3px 0 var(--ink)}
    .hero h1 em{font-style:normal;color:var(--sea)}
    .hero p{margin:0;max-width:800px;color:var(--muted);font-size:16px}
    .hero-links{display:flex;flex-wrap:wrap;gap:10px;margin-top:18px}
    .toc{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 26px}
    .toc a{padding:7px 12px;border-radius:999px;background:var(--deep);border:2px solid var(--ink);color:var(--cream);font-weight:700;font-size:13px;box-shadow:0 3px 0 var(--ink);text-decoration:none}
    .toc a:hover{background:var(--dusk);color:var(--gold)}
    .grid3{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:18px;margin-top:20px}
    .sec-h{margin:38px 0 8px;font-size:23px;text-shadow:2px 2px 0 var(--ink)}
    .sec-p{margin:0 0 18px;color:var(--muted);max-width:840px;font-size:15.2px}
    code{font:700 12.5px/1.3 ui-monospace,SFMono-Regular,Menlo,monospace;color:#9ee2ff;background:var(--deep);border:1px solid var(--ink);padding:2px 6px;border-radius:6px}
    pre{margin:12px 0 0;padding:14px 16px;border-radius:12px;overflow-x:auto;background:var(--deep);border:3px solid var(--ink);
      font:500 12.5px/1.55 ui-monospace,SFMono-Regular,Menlo,monospace;color:var(--cream);box-shadow:inset 0 2px 6px rgba(0,0,0,.4)}
    .walk{display:flex;flex-direction:column;gap:18px;margin-top:18px}
    .walk-card{padding:22px 24px;border-radius:16px;background:linear-gradient(180deg,var(--dusk),#222447);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 30px rgba(0,0,0,.35)}
    .walk-card h3{margin:0 0 8px;font-size:19px;color:var(--cream)}
    .walk-card p{margin:0 0 10px;color:var(--muted);font-size:14.6px}
    .walk-steps{margin:8px 0 0;padding-left:20px;color:var(--muted);font-size:14.4px;display:flex;flex-direction:column;gap:6px}
    .walk-steps strong{color:var(--cream)}
    .metrics{width:100%;border-collapse:collapse;margin-top:10px;font-size:14.2px}
    .metrics th,.metrics td{text-align:left;padding:11px 13px;border-bottom:2px solid rgba(34,26,46,.65)}
    .metrics th{font:400 9.5px/1.3 var(--px);color:var(--gold);letter-spacing:.06em;background:var(--deep)}
    .metrics td{color:var(--muted)}.metrics td:first-child{color:var(--cream);font-weight:700;white-space:nowrap}
    .ai-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;margin-top:16px}
    .ai-game{padding:16px 17px;border-radius:15px;background:linear-gradient(180deg,var(--dusk),#212344);
      border:3px solid var(--ink);box-shadow:0 5px 0 var(--ink);display:flex;flex-direction:column;gap:9px}
    .ai-head{display:flex;align-items:center;gap:10px;flex-wrap:wrap}
    .ai-head h3{margin:0;font-size:17px}.ai-head h3 a{color:var(--cream)}.ai-head h3 a:hover{color:var(--gold)}
    .ai-game p{margin:0;color:var(--muted);font-size:13.8px;line-height:1.5}
    .ai-links{margin-top:auto;padding-top:4px;font-size:13px;color:var(--dim)}
    @media (max-width:960px){.grid3,.ai-grid{grid-template-columns:1fr}}
  </style>
</head>
<body>
${topbar('../', 'ai')}
  <main class="wrap">
    <nav class="crumb" aria-label="Breadcrumb">
      <a href="../index.html">${SITE_NAME}</a><span>/</span><span>The AI</span>
    </nav>

    <section class="hero">
      <span class="eyebrow">BLIP-AI (C99 + RUST) &middot; FAIR OPPONENTS &middot; AUTOMATED FUN BOTS</span>
      <h1>The <em>AI</em> Inside ${SITE_NAME}</h1>
      <p>No rubber-banding, no secret input reading, and no cloud APIs. Every cabinet in ${SITE_NAME} runs compact, deterministic game AI directly in WebAssembly &mdash; powered by the standalone open-source <a href="${BLIP_AI_REPO}" target="_blank" rel="noopener"><strong>blip-ai</strong></a> C99 library (<code>v2.0.0</code>) wrapped in safe Rust, plus a fleet of playtest bots that measure whether each game is actually fun.</p>
      <div class="hero-links">
        <a class="cta-room" href="${BLIP_AI_REPO}" target="_blank" rel="noopener">View blip-ai on GitHub &rarr;</a>
        <a class="btn-ghost" href="../games/index.html">Browse All ${games.length} Games</a>
        <a class="btn-ghost" href="../index.html">Walk the 3D Arcade</a>
      </div>
    </section>

    <nav class="toc" aria-label="On this page">
      <a href="#blip-ai">1. blip-ai Engine &amp; Walkthroughs</a>
      <a href="#difficulty">2. CHILL &middot; SHARP &middot; WICKED</a>
      <a href="#fun-bots">3. Playtest Bots &amp; Fun CI</a>
      <a href="#per-game">4. AI in All ${games.length} Games</a>
    </nav>

    <h2 class="sec-h" id="blip-ai">1. The <a href="${BLIP_AI_REPO}" target="_blank" rel="noopener"><code>blip-ai</code></a> Repository &amp; Walkthroughs</h2>
    <p class="sec-p"><a href="${BLIP_AI_REPO}" target="_blank" rel="noopener"><code>github.com/jacobandresen/blip-ai</code></a> is a standalone, zero-dependency C99 library that knows nothing about BLIP itself (even 8-bit C64 ports run it unchanged). At build time, <code>crates/blip-ai/build.rs</code> compiles its C99 sources with <code>clang</code> straight into WebAssembly and exposes them through low-allocation, bounds-checked Rust types (<code>Field</code> with O(1) <code>Arc</code> sharing, reusable <code>Map::refill</code>, <code>Place</code>, <code>Move</code>, <code>steer</code>, <code>share</code>/<code>share_flat</code>, <code>way</code>, <code>notice</code>, <code>learn</code>, <code>pick</code>, <code>draw</code>, <code>dice</code>). Because every call is pure integer math with zero floating-point drift, two devices in a lockstep online match always make identical AI decisions.</p>

    <div class="walk">
      <article class="walk-card">
        <span class="panel-kicker">WALKTHROUGH 1 &middot; PATHFINDING &amp; FLEEING</span>
        <h3>Flood-Fill Distance Maps (<code>ai_map_clear</code> &rarr; <code>ai_map_goal</code> &rarr; <code>ai_map_flood</code> &rarr; <code>ai_map_to</code> / <code>ai_map_from</code>)</h3>
        <p>Instead of running a separate A* search for every monster, <code>blip-ai</code> floods outward from the goal(s) once into a flat byte array of step counts. One flood answers every enemy on the board in O(1) lookup time.</p>
        <ol class="walk-steps">
          <li><strong>Encode the board:</strong> <code>Field::new</code> pads the grid with a 1-cell solid wall border (<code>(w + 2) &times; (h + 2)</code>) and stores a 1-byte bitmask per cell (<code>1</code> = wall, <code>2 &lt;&lt; dir</code> = blocked exit).</li>
          <li><strong>Seed &amp; flood:</strong> <code>ai_map_clear</code> resets every cell to <code>254</code> (unreachable), <code>ai_map_goal</code> marks each target at distance <code>0</code>, and <code>ai_map_flood</code> (or distance-bounded <code>ai_map_limit</code>) runs a breadth-first wave around walls. Re-flooding via <code>Map::refill</code> reuses the step buffer and thread-local queue with zero heap allocations.</li>
          <li><strong>Chase or flee:</strong> <code>ai_map_to(cell)</code> steps downhill toward the nearest goal (<a href="../warlock/index.html">Warlock</a>&rsquo;s corridor monsters, <a href="../kubo/index.html">Kubo</a>&rsquo;s pyramid pursuers); <code>ai_map_from(cell)</code> steps uphill away from danger (<a href="../serpent/index.html">Serpent</a>&rsquo;s fleeing golden mouse).</li>
        </ol>
<pre>// Example from crates/blip-ai: 5x3 room with a wall at column 2 (open only at row 2)
//   (0,0) . # . (4,0)=GOAL     distance field after ai_map_flood:
//   (0,1) . # . (4,1)            8  7  #  1  0
//   (0,2) . . . (4,2)            7  6  #  2  1
//                                6  5  4  3  2
// map.steps((0,0)) == Some(8), map.to((0,0)) == Some(Step::Right)
// map.away((4,0))  == Some(Step::Down)  // stepping away from the goal</pre>
      </article>

      <article class="walk-card">
        <span class="panel-kicker">WALKTHROUGH 2 &middot; GRAVITY-AWARE PLATFORMING</span>
        <h3>Walking, Leaping &amp; Jumping Between Floors (<code>ai_floors</code> &rarr; <code>ai_floor_to</code> &rarr; <code>ai_ledge</code>)</h3>
        <p>In side-view platformers like <a href="../bubbler/index.html">Bubbler</a>, monsters cannot simply walk upward through empty air. <code>blip-ai</code> precomputes gravity-legal movement directly into the field&rsquo;s wall byte.</p>
        <ol class="walk-steps">
          <li><strong>Describe each cell&rsquo;s physics:</strong> <code>Field::floors</code> encodes <code>Place</code> flags: <code>wall (1)</code>, <code>floor (32)</code>, <code>firm</code> (cannot drop through), <code>low</code> (cannot jump up from here), and <code>rise</code> slopes (<code>64</code> left, <code>128</code> right).</li>
          <li><strong>Compile jump &amp; leap edges:</strong> <code>ai_floors</code> scans the grid once and wires up valid drop-downs, gap leaps, slope climbs, and jump-up ledges.</li>
          <li><strong>Read the exact move:</strong> After flooding toward the player, <code>ai_floor_to</code> returns both the direction and a movement flag: <code>8</code> = <code>Move::Leap</code> over a gap, <code>16</code> = <code>Move::Climb</code> a slope, <code>Step::Up</code> = <code>Move::Jump(ai_ledge)</code> to the exact upper ledge cell, or <code>Move::Walk</code>.</li>
        </ol>
<pre>// Upper floor has a 2-cell gap at columns 2..=3; lower floor runs full width
// map.step((0, 0)) -> Move::Walk(Right)   // walk toward gap
// map.step((1, 0)) -> Move::Leap(Right)   // leap across the gap
// map.step((3, 1)) -> Move::Jump((4, 0))  // jump from lower floor up onto ledge (4, 0)</pre>
      </article>

      <article class="walk-card">
        <span class="panel-kicker">WALKTHROUGH 3 &middot; COORDINATED FLANKING</span>
        <h3>Splitting Hunters Across Ambush Spots (<code>ai_share</code>)</h3>
        <p>If three monsters all chase the player&rsquo;s exact tile, they clump into a single easy target. Instead, games like <a href="../bubbler/index.html">Bubbler</a> and <a href="../warlock/index.html">Warlock</a> pick multiple ambush/flanking spots and hand the step-distance matrix to <code>ai_share</code>.</p>
        <ol class="walk-steps">
          <li><strong>Build the cost table:</strong> <code>off[place][hunter]</code> holds how many flood-fill steps each hunter needs to reach each ambush spot (<code>254</code> if unreachable).</li>
          <li><strong>Minimize the worst arrival:</strong> Rather than greedy nearest-first assignment, <code>ai_share</code> pairs hunters to places (including 2-step chains with unassigned hunters) so the <em>last</em> hunter arrives as early as possible &mdash; closing the pincer simultaneously.</li>
        </ol>
<pre>// Two ambush spots [A, B], two hunters [H0, H1]:
//   Spot A distances: H0 = 2 steps, H1 = 3 steps
//   Spot B distances: H0 = 4 steps, H1 = 9 steps
// Greedy would send H0 -> A (2) and H1 -> B (9)  => pincer closes in 9 steps.
// blip_ai::share(&amp;off) returns [Some(1), Some(0)]:
//   H1 -> A (3 steps) and H0 -> B (4 steps)      => both arrive within 4 steps!</pre>
      </article>

      <article class="walk-card">
        <span class="panel-kicker">WALKTHROUGH 4 &middot; FREE-ANGLE STEERING &amp; ONLINE LEARNING</span>
        <h3>Ray-Probing (<code>ai_steer</code>) &amp; Bandit Adaptation (<code>ai_learn</code> / <code>ai_pick</code>)</h3>
        <p>Not every game lives on a tile grid. <a href="../adder/index.html">Adder</a>&rsquo;s snakes steer smoothly in 360&deg;, and opponents across the arcade adapt between tactics without needing heavy neural networks.</p>
        <ol class="walk-steps">
          <li><strong>Lazy directional steering:</strong> <code>ai_steer(ways, want, enough, look)</code> fans outward from the desired direction <code>want</code>, calling the game&rsquo;s <code>look(way)</code> callback only as many times as needed to find the nearest heading clear for at least <code>enough</code> units (or the widest gap if boxed in).</li>
          <li><strong>Eighth-step value updates &amp; habit tracking:</strong> <code>ai_learn(&amp;mut value, reward)</code> moves a tactic&rsquo;s 1-byte score an eighth of the way toward what it just earned (<code>100</code> with reward <code>255</code> &rarr; <code>120</code>), <code>ai_pick(values, curious, seed)</code> exploits the best option or explores <code>curious/255</code> of the time, and <code>ai_notice(&amp;mut habits, did)</code> tracks recency-weighted player habits so opponents like <a href="../bubbler/index.html">Bubbler</a>&rsquo;s gang cover your favourite escape route first.</li>
        </ol>
<pre>// 5 fanned headings, want heading 4, need clearance >= 20:
// clearances = [9, 40, 20, 30, 9]
// blip_ai::steer(5, 4, 20, |w| clearances[w]) == 3  // nearest clear heading to 4!</pre>
      </article>
    </div>

    <h2 class="sec-h" id="difficulty">2. Three Fair Difficulty Levels</h2>
    <p class="sec-p">Every single game lets you choose <strong>CHILL</strong>, <strong>SHARP</strong>, or <strong>WICKED</strong> right on its title screen. Two iron rules hold across the whole arcade: <strong>WICKED must remain winnable</strong>, and <strong>no AI level ever shortens a danger&rsquo;s warning</strong>.</p>
    <div class="grid3">
      <div class="panel">
        <span class="tier chill">CHILL</span>
        <h3 style="margin-top:12px">Learn the Cabinet</h3>
        <p>Wider reaction windows, gentler enemy cadence, and room to experiment with controls &mdash; without turning off the core mechanics that make the game exciting.</p>
      </div>
      <div class="panel">
        <span class="tier sharp">SHARP</span>
        <h3 style="margin-top:12px">The Classic Rules</h3>
        <p>The canonical arcade balance each game&rsquo;s specification describes: crisp pacing, honest telegraphs, and opponents that reward good positioning.</p>
      </div>
      <div class="panel">
        <span class="tier wicked">WICKED</span>
        <h3 style="margin-top:12px">Hard, Never Cheap</h3>
        <p>Sharper flanking, tighter aim, and smarter counters &mdash; still playing through the exact same inputs and full warning times as a human player.</p>
      </div>
    </div>

    <h2 class="sec-h" id="fun-bots">3. Automated Playtest Bots &amp; the CI &ldquo;Fun&rdquo; Gate</h2>
    <p class="sec-p">Every game ships with its own playtest bot (<code>bot.rs</code>) that plays through normal controller inputs &mdash; never peeking at forbidden state or teleporting &mdash; complete with a simulated <strong>250 ms human reaction time</strong>. On every pull request, CI runs the bots across deterministic seeds and measures six research-backed enjoyment signals; if a change makes a game less fun, CI fails the build.</p>
    <div class="panel" style="overflow-x:auto">
      <table class="metrics" aria-label="Six fun metrics measured by playtest bots">
        <thead>
          <tr><th>Measure</th><th>Weight</th><th>What the Playtest Bot Checks</th></tr>
        </thead>
        <tbody>
          <tr><td>Skill</td><td>3&times;</td><td>Does skilled bot play decisively outscore random button-mashing across seeds?</td></tr>
          <tr><td>Close Calls</td><td>2&times;</td><td>Near-misses within 16 px versus actual hits at human reaction time &mdash; tension you can dodge.</td></tr>
          <tr><td>Busy</td><td>1&times;</td><td>Share of active gameplay without dead stretches longer than 2 seconds.</td></tr>
          <tr><td>Variety</td><td>1&times;</td><td>Spatial entropy of player movement across an 8&times;8 grid &mdash; does the game move you around?</td></tr>
          <tr><td>Calm</td><td>1&times;</td><td>Are lives lost one at a time, rather than unfair rapid double-deaths within 10 seconds?</td></tr>
          <tr><td>Difficulty</td><td>1&times;</td><td>Survivable deaths-per-minute at 250 ms human reaction time (also flags unfair level spikes).</td></tr>
        </tbody>
      </table>
    </div>

    <h2 class="sec-h" id="per-game">4. How AI Works in Each of the ${games.length} Games</h2>
    <p class="sec-p">Every cabinet tunes its own opponents and hazards to match its genre &mdash; click any game to jump straight into its cabinet or read its full guide.</p>
    <section class="ai-grid" aria-label="Per-game AI breakdown">
${gameRows}
    </section>

    <section class="tribute-plaque">
      <span class="panel-kicker">OPEN &amp; NON-COMMERCIAL</span>
      <h2>Zero commercial gain, zero tracking &mdash; just craft.</h2>
      <p>All of ${SITE_NAME}&rsquo;s games, AI (<a href="${BLIP_AI_REPO}" target="_blank" rel="noopener">blip-ai</a>), and procedural music run locally in your browser for free, with no ads, no paywalls, and no data collection. <a href="../games/index.html">Browse all ${games.length} games &rarr;</a></p>
    </section>

${shareBox({
  kicker: 'PASS THE COIN ALONG',
  heading: 'Know someone who misses real retro arcades?',
  pitch: 'BLIP Arcade has zero ads, zero paywalls, and zero marketing budget &mdash; word of mouth is the only way new players find these cabinets. Drop a link in your group chat or challenge a friend to a 2-player match!',
  url: SITE,
  shareText: `Found BLIP Arcade — ${games.length} free, ad-free retro browser games (including 2-player online & offline Blip-Beep play!):`,
})}

${footer('../', games)}
  </main>

${shareScript()}
</body>
</html>
`;
  writeFileSync(path.join(dir, 'index.html'), html);
}

/** 4. Special martial arts overview for Brawler's 10 fighters & styles: web/martial-arts/index.html */
export function renderMartialArtsPage(games) {
  const dir = path.join(WEB_DIR, 'martial-arts');
  mkdirSync(dir, { recursive: true });
  const maUrl = `${SITE}martial-arts/`;
  const maTitle = `Martial Arts of Brawler – 10 Fighting Styles & Mocap | BLIP`;
  const maDesc = `Explore all 10 martial arts behind Brawler's fighters — Shotokan Karate, Jeet Kune Do, Wushu, Muay Thai, Boxing and more — with real mocap and official links.`;
  const data = [{
    '@context': 'https://schema.org', '@type': 'Article', headline: 'Martial Arts of Brawler: 10 Fighting Styles & Real Motion Capture',
    name: maTitle, url: maUrl, image: `${SITE}brawler/share.jpg`, description: maDesc, inLanguage: 'en', author: AUTHOR,
    keywords: 'martial arts fighting game, shotokan karate, jeet kune do, wushu, muay thai, western boxing, pankration, cmu mocap karate, brawler fighters',
    isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
  }, {
    '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
      { '@type': 'ListItem', position: 2, name: 'Brawler', item: `${SITE}games/brawler/` },
      { '@type': 'ListItem', position: 3, name: 'Martial Arts', item: maUrl },
    ],
  }];
  const toc = MARTIAL_ARTS.map((s) => `<a href="#${s.id}">${esc(s.fighters.join(', '))} &middot; ${esc(s.name.split(' (')[0])}</a>`).join('\n      ');
  const styleCards = MARTIAL_ARTS.map((s, i) => `      <article class="style-card" id="${s.id}" style="--trim:${s.accent}">
        <div class="style-bar">
          <span class="style-fighter">${esc(s.fighters.join(' · '))}</span>
          <span class="style-origin">${esc(s.origin)}</span>
        </div>
        <div class="bezel">
          <a class="screen style-screen" href="../brawler/index.html" tabindex="-1">
            <img src="${s.slug}.png" alt="${esc(s.fighters[0])} performing ${esc(s.name)} in Brawler" width="640" height="400"${i > 1 ? ' loading="lazy"' : ''}>
          </a>
        </div>
        <div class="style-body">
          <h2>${esc(s.name)}</h2>
          <p class="style-sum">${esc(s.summary)}</p>
          <p class="style-game"><strong>In Brawler:</strong> ${esc(s.inBrawler)}</p>
          <div class="style-links" aria-label="Official and further reading on ${esc(s.name)}">
            <a class="read-pill official" href="${s.official[1]}" target="_blank" rel="noopener">Official: ${esc(s.official[0])} &nearr;</a>
            ${s.links.map(([label, href]) => `<a class="read-pill" href="${href}" target="_blank" rel="noopener">${esc(label)} &nearr;</a>`).join('')}
          </div>
        </div>
      </article>`).join('\n');
  const mocapCards = BRAWLER_DOSSIER.mocap.map((m) => `      <div class="panel">
        <span class="panel-kicker">MOTION CAPTURE ARCHIVE</span>
        <h3><a href="${m.url}" target="_blank" rel="noopener">${esc(m.source)} &nearr;</a></h3>
        <p style="font-size:12.5px;color:var(--gold);margin-bottom:8px">${esc(m.credit)}</p>
        <p>${esc(m.detail)}</p>
      </div>`).join('\n');

  const html = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(maTitle)}</title>
${social({ title: maTitle, description: maDesc, url: maUrl, image: `${SITE}brawler/share.jpg`, imageAlt: `Martial Arts of Brawler on ${SITE_NAME}`, type: 'article' })}
  ${data.map(jsonLd).join('\n  ')}
  <link rel="preload" href="../press-start-2p.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="icon" type="image/x-icon" href="../favicon.ico?v=5">
  <link rel="icon" type="image/svg+xml" href="../favicon.svg?v=5">
  <style>
${baseCss('../')}
    body{background:
      radial-gradient(900px 460px at 16% -4%,rgba(224,54,42,.20),transparent 60%),
      radial-gradient(840px 460px at 88% 4%,rgba(250,196,60,.14),transparent 60%),
      var(--night)}
    .crumb{display:flex;flex-wrap:wrap;gap:8px;align-items:center;font-size:13px;color:var(--dim);margin-bottom:16px}
    .crumb a{color:var(--cream)}.crumb a:hover{color:var(--gold)}
    .hero{display:grid;grid-template-columns:1.15fr .85fr;gap:24px;align-items:center;padding:26px;border-radius:20px;
      border:3px solid var(--ink);background:linear-gradient(155deg,var(--dusk),#202344);
      box-shadow:0 7px 0 var(--ink),0 22px 54px rgba(0,0,0,.48);margin-bottom:22px}
    .hero h1{margin:0 0 12px;font-size:clamp(24px,3.3vw,38px);line-height:1.14;text-wrap:balance;text-shadow:3px 3px 0 var(--ink)}
    .hero h1 em{font-style:normal;color:var(--gold)}
    .hero p{margin:0 0 18px;color:var(--muted);font-size:15.8px}
    .hero-act{display:flex;flex-wrap:wrap;gap:10px}
    .hero-shot{border-radius:14px;overflow:hidden;border:3px solid var(--ink);background:var(--deep);box-shadow:0 6px 0 var(--ink)}
    .hero-shot .bezel{border-bottom:0;padding:10px}
    .toc{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 26px}
    .toc a{padding:6px 11px;border-radius:999px;background:var(--deep);border:2px solid var(--ink);color:var(--cream);font-weight:700;font-size:12.5px;box-shadow:0 3px 0 var(--ink);text-decoration:none}
    .toc a:hover{background:var(--dusk);color:var(--gold)}
    .styles{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:18px}
    .style-card{display:flex;flex-direction:column;border-radius:16px;overflow:hidden;background:linear-gradient(180deg,var(--dusk),#212344);
      border:3px solid var(--ink);box-shadow:0 6px 0 var(--ink),0 14px 30px rgba(0,0,0,.35)}
    .style-bar{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px;padding:10px 16px;
      background:linear-gradient(180deg,color-mix(in srgb,var(--trim) 82%,#fff),color-mix(in srgb,var(--trim) 78%,#000));
      border-bottom:3px solid var(--ink)}
    .style-fighter{font:400 11.5px/1 var(--px);color:var(--cream);text-shadow:-2px -2px var(--ink),2px -2px var(--ink),-2px 2px var(--ink),2px 2px var(--ink),0 3px var(--ink)}
    .style-origin{font-size:12px;font-weight:800;color:var(--ink);background:rgba(250,240,212,.88);padding:3px 9px;border-radius:999px;border:2px solid var(--ink)}
    .style-screen{aspect-ratio:16/10}
    .style-body{padding:16px 18px 18px;display:flex;flex-direction:column;gap:10px;flex:1}
    .style-body h2{margin:0;font-size:20px;color:var(--cream);text-shadow:2px 2px 0 var(--ink)}
    .style-sum{margin:0;color:var(--muted);font-size:14.4px}
    .style-game{margin:0;padding:10px 12px;border-radius:11px;background:var(--deep);border:2px solid var(--ink);color:var(--cream);font-size:13.8px}
    .style-game strong{color:var(--gold)}
    .style-links{margin-top:auto;padding-top:6px;display:flex;flex-wrap:wrap;align-items:center;gap:7px}
    .read-pill{display:inline-flex;align-items:center;padding:5px 10px;border-radius:999px;font-size:12px;font-weight:700;
      color:var(--cream);background:var(--deep);border:2px solid var(--ink);box-shadow:0 2px 0 var(--ink);text-decoration:none}
    .read-pill:hover{background:#383b6b;color:var(--gold);text-decoration:none}
    .read-pill.official{background:var(--gold);color:var(--ink)}
    .read-pill.official:hover{background:var(--gold-hi);color:var(--ink)}
    .sec-h{margin:38px 0 12px;font-size:22px;text-shadow:2px 2px 0 var(--ink)}
    .grid3{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:18px}
    @media (max-width:920px){.hero,.styles,.grid3{grid-template-columns:1fr}}
  </style>
</head>
<body>
${topbar('../', 'martial')}
  <main class="wrap">
    <nav class="crumb" aria-label="Breadcrumb">
      <a href="../index.html">${SITE_NAME}</a><span>/</span><a href="../games/brawler/index.html">Brawler</a><span>/</span><span>Martial Arts</span>
    </nav>

    <section class="hero" style="--trim:#e0362a">
      <div>
        <span class="eyebrow">10 FIGHTERS &middot; 10 REAL-WORLD STYLES &middot; REAL MOCAP</span>
        <h1>The <em>Martial Arts</em> of Brawler</h1>
        <p>Every fighter on Brawler&rsquo;s roster draws from a distinct real-world martial tradition &mdash; from Shotokan karate kata and Bruce Lee&rsquo;s Jeet Kune Do to Muay Thai, Wushu, Western boxing, and ancient Pankration. Explore each style below, learn how it shapes the game, and follow the curated links to dive deeper.</p>
        <div class="hero-act">
          <a class="cta-room" href="../brawler/index.html">Play Brawler Now &rarr;</a>
          <a class="btn-ghost" href="../games/brawler/index.html">Brawler Roster &amp; Frame Data</a>
          <a class="btn-ghost" href="../games/index.html">All ${games.length} Games</a>
        </div>
      </div>
      <div class="hero-shot">
        <div class="bezel">
          <a class="screen" href="../brawler/index.html" aria-label="Play Brawler">
            <img src="../brawler/screenshot.png" alt="Brawler martial arts duel at The Docks">
          </a>
        </div>
      </div>
    </section>

    <nav class="toc" aria-label="Jump to a martial art">
      ${toc}
    </nav>

    <section class="styles" aria-label="Ten martial arts styles">
${styleCards}
    </section>

    <h2 class="sec-h">Real Recorded Motion Capture &amp; Kata Archives</h2>
    <section class="grid3" aria-label="Motion capture sources">
${mocapCards}
    </section>

    <section class="tribute-plaque">
      <span class="panel-kicker">NON-COMMERCIAL TRIBUTE &middot; PURE CRAFT</span>
      <h2>Celebrating martial arts cinema &amp; classic fighting cabinets &mdash; never for profit.</h2>
      <p>Brawler and all of ${SITE_NAME} are built purely for fun with zero ads, zero paywalls, and zero commercial gain. <a href="../brawler/index.html">Step onto the mat and play Brawler &rarr;</a></p>
    </section>

${shareBox({
  kicker: 'PASS THE COIN ALONG',
  heading: 'Know someone who misses real retro arcades?',
  pitch: 'BLIP Arcade has zero ads, zero paywalls, and zero marketing budget &mdash; word of mouth is the only way new players find these cabinets. Drop a link in your group chat or challenge a friend to a 2-player match!',
  url: SITE,
  shareText: `Found BLIP Arcade — ${games.length} free, ad-free retro browser games (including 2-player online & offline Blip-Beep play!):`,
})}

${footer('../', games)}
  </main>

${shareScript()}
</body>
</html>
`;
  writeFileSync(path.join(dir, 'index.html'), html);
}
