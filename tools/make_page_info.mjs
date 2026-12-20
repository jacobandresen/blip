// Search engines and link previews: each game page gets its own title, a description from the manual, a canonical
// address, Open Graph and Twitter cards, schema.org VideoGame and breadcrumb data, and a heading with the game's
// story and links to every other game (visually hidden, read by screen readers and crawlers alike: the page itself
// is a canvas; its links stay out of the Tab order). The arcade gets its description, the list of games and real links to them; web/sitemap.xml lists
// every page with its picture.
//
//   node tools/make_page_info.mjs          (npm run build:web runs it after copying the game pages)
//
// No robots.txt: a project site under /blip/ cannot serve one where crawlers look (the domain's root). Submit
// ${SITE}sitemap.xml in Google Search Console instead.
// Generated: edit this file, tools/lib/page_info.mjs or the manual's blurbs (web/games.html), not its output.

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { SITE, SITE_NAME, SLUGS, WEB_DIR, esc, gameInfo } from './lib/page_info.mjs';
import { writeBook } from './lib/book.mjs';

const jsonLd = (data) => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;

/** Replace what stands between `<!-- name -->` and `<!-- /name -->` in `html`. */
function fill(html, name, body, file) {
  const re = new RegExp(`(<!-- ${name} -->)[\\s\\S]*?(<!-- /${name} -->)`);
  if (!re.test(html)) throw new Error(`${file} has no <!-- ${name} --> markers`);
  return html.replace(re, (_, a, b) => `${a}\n${body}\n  ${b}`);
}

const COUNT = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen',
  'fourteen', 'fifteen', 'sixteen'][SLUGS.length] || String(SLUGS.length);
const ARCADE_DESCRIPTION = `${COUNT.charAt(0).toUpperCase() + COUNT.slice(1)} free arcade games in your browser, tributes to the classics with rules of ` +
  'their own: snake, brick breaker, shooters, a fighter, a cube-hopper and more.';
const ARCADE_TITLE = `${SITE_NAME} \u2013 free retro arcade games to play in your browser`;
const games = SLUGS.map(gameInfo);

function social({ title, description, url, image, type = 'website' }) {
  return [
    `<meta name="description" content="${esc(description)}">`,
    `<link rel="canonical" href="${url}">`,
    `<meta property="og:type" content="${type}">`,
    `<meta property="og:site_name" content="${SITE_NAME}">`,
    `<meta property="og:title" content="${esc(title)}">`,
    `<meta property="og:description" content="${esc(description)}">`,
    `<meta property="og:url" content="${url}">`,
    `<meta property="og:image" content="${image}">`,
    '<meta property="og:image:width" content="1200">', '<meta property="og:image:height" content="630">',
    `<meta name="twitter:card" content="summary_large_image">`,
    `<meta name="twitter:title" content="${esc(title)}">`,
    `<meta name="twitter:description" content="${esc(description)}">`,
    `<meta name="twitter:image" content="${image}">`,
  ].map((l) => '  ' + l).join('\n');
}

// ---- each game's page ----
for (const g of games) {
  const file = path.join(WEB_DIR, g.slug, 'index.html');
  let html = readFileSync(file, 'utf8');
  html = html.replace(/<title>[^<]*<\/title>/, `<title>${esc(g.title)}</title>`);
  const data = [{
    '@context': 'https://schema.org', '@type': 'VideoGame', name: g.name, url: g.url, image: g.image,
    description: g.blurb, genre: g.genre, inLanguage: 'en', gamePlatform: 'Web browser', applicationCategory: 'Game',
    operatingSystem: 'Any', playMode: g.two ? ['SinglePlayer', g.coop ? 'CoOp' : 'MultiPlayer'] : 'SinglePlayer',
    numberOfPlayers: { '@type': 'QuantitativeValue', minValue: 1, maxValue: g.two ? 2 : 1 },
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD', availability: 'https://schema.org/InStock' },
    isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
  }, {
    '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
      { '@type': 'ListItem', position: 2, name: g.name, item: g.url },
    ],
  }];
  html = fill(html, 'page-info', social({ title: g.title, description: g.description, url: g.url, image: g.image }) +
    '\n  ' + data.map(jsonLd).join('\n  '), file);
  const others = games.filter((o) => o.slug !== g.slug)
    .map((o) => `<a href="../${o.slug}/" tabindex="-1">${esc(o.name)}</a>`).join(' \u00b7 ');
  const inspired = g.original ? ` A tribute to ${esc(g.original)}${g.origin ? ' (' + esc(g.origin) + ')' : ''}, with its own name, rules and look.` : '';
  const body = [
    `  <header class="page-intro">`,
    `    <h1>${esc(g.name)}: ${esc(g.genre.toLowerCase())}, free to play online</h1>`,
    `    <p>${esc(g.blurb)}${inspired}</p>`,
    `    <p>Plays in any modern browser on a computer, tablet or phone, with a keyboard, a gamepad or touch, ${g.two ? 'alone or with a friend on their own device' : 'for one player'}. No download or sign-up.${g.controls ? ' Controls: ' + esc(g.controls) + '.' : ''}</p>`,
    `    <p><a href="../book/${g.slug}.html" tabindex="-1">How to play ${esc(g.name)}, with tips and the story of ${esc(g.original || 'the original')}</a></p>`,
    `    <nav aria-label="More games"><a href="../" tabindex="-1">${SITE_NAME}</a>: ${others}</nav>`,
    `  </header>`,
  ].join('\n');
  html = fill(html, 'page-intro', body, file);
  writeFileSync(file, html);
}

// ---- the arcade ----
{
  const file = path.join(WEB_DIR, 'index.html');
  let html = readFileSync(file, 'utf8');
  html = html.replace(/<title>[^<]*<\/title>/, `<title>${esc(ARCADE_TITLE)}</title>`);
  const data = [{
    '@context': 'https://schema.org', '@type': 'WebSite', name: SITE_NAME, url: SITE, description: ARCADE_DESCRIPTION, inLanguage: 'en',
  }, {
    '@context': 'https://schema.org', '@type': 'ItemList', name: `Games in the ${SITE_NAME}`,
    itemListElement: games.map((g, i) => ({ '@type': 'ListItem', position: i + 1, url: g.url, name: g.name })),
  }];
  html = fill(html, 'page-info', social({ title: ARCADE_TITLE, description: ARCADE_DESCRIPTION, url: SITE, image: `${SITE}share.jpg` }) +
    '\n  ' + data.map(jsonLd).join('\n  '), file);
  const list = games.map((g) => `      <li><a href="${g.slug}/" tabindex="-1">${esc(g.name)}</a>: ${esc(g.description)}</li>`).join('\n');
  html = fill(html, 'page-intro', [
    `  <header class="page-intro">`,
    `    <h1>${SITE_NAME}: free retro arcade games in your browser</h1>`,
    `    <p>${esc(ARCADE_DESCRIPTION)} Walk the aisle, insert a coin and play; each game is a tribute with its own name, rules and look.</p>`,
    `    <ul>`, list, `    </ul>`,
    `    <p><a href="book/" tabindex="-1">The manual: how to play every game, and the history behind them</a></p>`,
    `  </header>`,
  ].join('\n'), file);
  writeFileSync(file, html);
}

// ---- the manual, as pages to read ----
const book = writeBook(SLUGS);

// ---- the sitemap ----
const lastmod = (p) => {
  try { return execFileSync('git', ['log', '-1', '--format=%cs', '--', p], { cwd: WEB_DIR, encoding: 'utf8' }).trim() || null; }
  catch { return null; }
};
const entry = (url, p, image, title) => [
  '  <url>', `    <loc>${url}</loc>`, ...(lastmod(p) ? [`    <lastmod>${lastmod(p)}</lastmod>`] : []),
  ...(image ? [`    <image:image><image:loc>${image}</image:loc><image:title>${esc(title)}</image:title></image:image>`] : []),
  '  </url>'].join('\n');
writeFileSync(path.join(WEB_DIR, 'sitemap.xml'), [
  '<?xml version="1.0" encoding="UTF-8"?>',
  '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">',
  entry(SITE, '.', null),
  ...games.map((g) => entry(g.url, g.slug, g.image, `${g.name} \u2013 ${g.genre}`)),
  // A chapter changes with the manual page it is made from.
  ...book.map((url) => { const name = url.split('/book/')[1]; return entry(url, ['history.html', 'make.html', 'controls.html', 'about.html'].includes(name) ? name : 'games.html', null); }),
  entry(`${SITE}guide.html`, 'guide.html', null),
  '</urlset>', ''].join('\n'));
console.log(`[page info] ${games.length} game pages, the arcade and web/sitemap.xml`);
