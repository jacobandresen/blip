// Search engines and link previews: each game page gets its own title, a description, a canonical
// address, Open Graph and Twitter cards, schema.org VideoGame and breadcrumb data, and a heading with the game's
// story and links to every other game (visually hidden, read by screen readers and crawlers alike: the page itself
// is a canvas; its links stay out of the Tab order). The arcade gets its description, the list of games and real links to them; web/sitemap.xml lists
// every page with its picture.
//
//   node tools/make_page_info.mjs          (npm run build:web runs it after copying the game pages)
//
// No robots.txt: a project site under /blip/ cannot serve one where crawlers look (the domain's root). Submit
// ${SITE}sitemap.xml in Google Search Console instead.
// Generated: edit this file, or tools/lib/page_info.mjs, not its output.

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { MARTIAL_ARTS, SITE, SITE_NAME, SLUGS, WEB_DIR, esc, gameInfo } from './lib/page_info.mjs';
import { renderAiPage, renderGameLandingPages, renderGamesDirectory, renderMartialArtsPage } from './lib/render_pages.mjs';

const jsonLd = (data) => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;
const AUTHOR = { '@type': 'Person', name: 'Jacob Andresen' };

/** Replace what stands between `<!-- name -->` and `<!-- /name -->` in `html`. */
function fill(html, name, body, file) {
  const re = new RegExp(`(<!-- ${name} -->)[\\s\\S]*?(<!-- /${name} -->)`);
  if (!re.test(html)) throw new Error(`${file} has no <!-- ${name} --> markers`);
  return html.replace(re, (_, a, b) => `${a}\n${body}\n  ${b}`);
}

const COUNT = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen',
  'fourteen', 'fifteen', 'sixteen'][SLUGS.length] || String(SLUGS.length);
const ARCADE_DESCRIPTION = `Play ${SLUGS.length} free retro arcade games in your browser with no download: snake, brick breaker, shooters, a 2-player fighter, racing, co-op classics and more.`;
const ARCADE_TITLE = `${SITE_NAME} \u2013 ${SLUGS.length} Free Retro Browser Games (Solo & 2-Player)`;
const GUIDE_URL = `${SITE}games/`;
const GUIDE_TITLE = `All ${SLUGS.length} Free Retro Browser Games & Controls | ${SITE_NAME}`;
const GUIDE_DESCRIPTION = `Browse all ${SLUGS.length} free non-commercial retro arcade tributes in ${SITE_NAME}, with screenshots, controls, and solo or 2-player online play. No ads or download.`;
const AI_URL = `${SITE}ai/`;
const MARTIAL_URL = `${SITE}martial-arts/`;
const games = SLUGS.map(gameInfo);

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

// ---- each game's playable cabinet page ----
for (const g of games) {
  const file = path.join(WEB_DIR, g.slug, 'index.html');
  let html = readFileSync(file, 'utf8');
  html = html.replace(/<title>[^<]*<\/title>/, `<title>${esc(g.title)}</title>`);
  const data = [{
    '@context': 'https://schema.org', '@type': 'VideoGame', name: g.name, url: g.url, image: g.image,
    screenshot: [`${SITE}${g.slug}/screenshot.png`, ...g.shots.map((s) => s.url)],
    description: g.description, genre: g.genre, keywords: g.keywords, inLanguage: 'en', gamePlatform: 'Web browser',
    applicationCategory: 'Game', operatingSystem: 'Any', isAccessibleForFree: true, author: AUTHOR,
    playMode: g.two ? ['SinglePlayer', g.coop ? 'CoOp' : 'MultiPlayer'] : 'SinglePlayer',
    numberOfPlayers: { '@type': 'QuantitativeValue', minValue: 1, maxValue: g.two ? 2 : 1 },
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD', availability: 'https://schema.org/InStock' },
    isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
  }, {
    '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: SITE_NAME, item: SITE },
      { '@type': 'ListItem', position: 2, name: g.name, item: g.url },
    ],
  }];
  html = fill(html, 'page-info', social({ title: g.title, description: g.description, url: g.url, image: g.image, imageAlt: `${g.name} \u2013 ${g.genre} on ${SITE_NAME}` }) +
    '\n  ' + data.map(jsonLd).join('\n  '), file);
  const others = games.filter((o) => o.slug !== g.slug)
    .map((o) => `<a href="../${o.slug}/" tabindex="-1">${esc(o.name)} (${esc(o.genre)})</a>`).join(' \u00b7 ');
  const modeNote = g.two
    ? `solo against CHILL, SHARP or WICKED AI, or ${g.coop ? '2-player co-op' : '2-player versus'} with a friend on two devices via a 4-letter lobby code or offline Blip-Beep sound pairing`
    : 'for one player with CHILL, SHARP and WICKED difficulty levels';
  const body = [
    `  <header class="page-intro">`,
    `    <h1>${esc(g.name)}: ${esc(g.genre.toLowerCase())}, free to play online</h1>`,
    `    <p>${esc(g.description)} A free, non-commercial fan tribute to ${esc(g.guide.tribute)} with its own name, rules and look.</p>`,
    `    <p>Plays in any modern browser on a computer, tablet or phone, with a keyboard, a gamepad or touch, ${modeNote}. No ads, download or sign-up.${g.controls ? ' Controls: ' + esc(g.controls) + '.' : ''}</p>`,
    `    <nav aria-label="More games"><a href="../" tabindex="-1">${SITE_NAME}</a> \u00b7 <a href="../games/${g.slug}/" tabindex="-1">${esc(g.name)} guide</a>${g.slug === 'brawler' ? ' \u00b7 <a href="../martial-arts/" tabindex="-1">Martial Arts of Brawler</a>' : ''} \u00b7 <a href="../games/" tabindex="-1">All ${SLUGS.length} games</a> \u00b7 <a href="../ai/" tabindex="-1">How the AI works</a>: ${others}</nav>`,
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
    '@context': 'https://schema.org', '@type': 'WebSite', name: SITE_NAME, url: SITE, description: ARCADE_DESCRIPTION,
    inLanguage: 'en', author: AUTHOR,
    keywords: 'free retro arcade games, browser games no download, 2 player online browser games, co-op arcade games, play with a friend on two phones',
  }, {
    '@context': 'https://schema.org', '@type': 'ItemList', name: `Games in the ${SITE_NAME}`,
    itemListElement: games.map((g, i) => ({ '@type': 'ListItem', position: i + 1, url: g.url, name: g.name })),
  }];
  html = fill(html, 'page-info', social({ title: ARCADE_TITLE, description: ARCADE_DESCRIPTION, url: SITE, image: `${SITE}share.jpg`, imageAlt: `${SITE_NAME} \u2013 ${SLUGS.length} free retro browser games` }) +
    '\n  ' + data.map(jsonLd).join('\n  '), file);
  const list = games.map((g) => `      <li><a href="${g.slug}/" tabindex="-1">${esc(g.name)} (${esc(g.genre)})</a>: ${esc(g.description)} (<a href="games/${g.slug}/" tabindex="-1">guide</a>)</li>`).join('\n');
  html = fill(html, 'page-intro', [
    `  <header class="page-intro">`,
    `    <h1>${SITE_NAME}: ${COUNT} free retro arcade games in your browser</h1>`,
    `    <p>${esc(ARCADE_DESCRIPTION)} Walk the aisle, insert a coin and play; every game is a non-commercial fan tribute with its own name, rules and look. <a href="games/" tabindex="-1">Browse all ${SLUGS.length} games and controls</a> \u00b7 <a href="ai/" tabindex="-1">How the AI works</a>.</p>`,
    `    <ul>`, list, `    </ul>`,
    `  </header>`,
  ].join('\n'), file);
  writeFileSync(file, html);
}

// ---- human-visible directory, per-game landing pages, AI page, and Martial Arts overview ----
renderGamesDirectory(games, { guideUrl: GUIDE_URL, guideTitle: GUIDE_TITLE, guideDescription: GUIDE_DESCRIPTION });
renderGameLandingPages(games);
renderAiPage(games);
renderMartialArtsPage(games);

// ---- the sitemap ----
const lastmod = (p) => {
  try { return execFileSync('git', ['log', '-1', '--format=%cs', '--', p], { cwd: WEB_DIR, encoding: 'utf8' }).trim() || null; }
  catch { return null; }
};
const entry = (url, p, images) => [
  '  <url>', `    <loc>${url}</loc>`, ...(lastmod(p) ? [`    <lastmod>${lastmod(p)}</lastmod>`] : []),
  ...images.map(([img, title]) => `    <image:image><image:loc>${img}</image:loc><image:title>${esc(title)}</image:title></image:image>`),
  '  </url>'].join('\n');
const fighterImages = MARTIAL_ARTS.map((s) => [`${SITE}martial-arts/${s.slug}.png`, `${s.fighters[0]} – ${s.name} in Brawler`]);
writeFileSync(path.join(WEB_DIR, 'sitemap.xml'), [
  '<?xml version="1.0" encoding="UTF-8"?>',
  '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">',
  entry(SITE, '.', [[`${SITE}share.jpg`, `${SITE_NAME} \u2013 Free Retro Browser Games`]]),
  entry(GUIDE_URL, 'games/index.html', [[`${SITE}share.jpg`, GUIDE_TITLE]]),
  entry(AI_URL, 'ai/index.html', [[`${SITE}share.jpg`, `How the AI Works in ${SITE_NAME}`]]),
  entry(MARTIAL_URL, 'martial-arts/index.html', [[`${SITE}brawler/share.jpg`, `Martial Arts of Brawler | ${SITE_NAME}`], ...fighterImages]),
  ...games.map((g) => entry(g.url, g.slug, [[g.image, `${g.name} \u2013 ${g.genre}`]])),
  ...games.map((g) => entry(g.guideUrl, `games/${g.slug}/index.html`, [
    [g.image, `${g.name} Guide \u2013 ${g.genre}`],
    [`${SITE}${g.slug}/screenshot.png`, `${g.name} gameplay screenshot`],
    ...g.shots.map((s, i) => [s.url, `${g.name} screenshot ${i + 2}: ${s.caption}`]),
    ...(g.slug === 'brawler' ? fighterImages : []),
  ])),
  '</urlset>', ''].join('\n'));
console.log(`[page info] ${games.length} cabinets, ${games.length} landing pages, web/games/index.html, web/ai/index.html and web/sitemap.xml`);
