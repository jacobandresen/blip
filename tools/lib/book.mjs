// The manual as pages to read: web/book/, one page per chapter and per game, made from the pages the arcade's book
// and the Guide read (web/games.html, history.html, make.html, about.html, controls.html). Those send a visitor to
// the arcade's book at once, so nothing on them can be found by a search; these pages stand on their own, with
// headings, pictures and a link to play.

import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { SITE, SITE_NAME, WEB_DIR, esc, plain, clip, gameInfo } from './page_info.mjs';

const BOOK = path.join(WEB_DIR, 'book');
const source = (name) => readFileSync(path.join(WEB_DIR, name), 'utf8');

/** The words of a manual page: what stands inside its `.page`, without its own title. */
function leaf(name) {
  const html = source(name);
  const body = html.slice(html.indexOf('<div class="page">') + '<div class="page">'.length, html.lastIndexOf('</body>'))
    .replace(/<\/div>\s*<\/div>\s*$/, '');
  const title = plain((body.match(/<h1>([\s\S]*?)<\/h1>/) || [, ''])[1]);
  const subtitle = plain((body.match(/<h2>([\s\S]*?)<\/h2>/) || [, ''])[1]);
  return { title, subtitle, body: body.replace(/<h1>[\s\S]*?<\/h1>/, '').replace(/<h2>[\s\S]*?<\/h2>/, '') };
}

const CHAPTERS = { 'controls.html': 'controls', 'games.html': 'index', 'history.html': 'history', 'make.html': 'make', 'about.html': 'about' };

/** A manual page's markup for a page of its own one folder down: headings in order, links and pictures that still
 * point where they did, the app-only copy left out. */
function bookify(html) {
  return html
    .replace(/<section data-guide="app">[\s\S]*?<\/section>/g, '')
    .replace(/<div class="(?:section|thoughts)-label">\s*(?:&#x25BA;|\u25BA)?\s*([\s\S]*?)<\/div>/g, '<h2>$1</h2>')
    .replace(/<h3([^>]*)>\s*[\d.]+\s*&nbsp;\s*/g, '<h3$1>')
    .replace(/<h3([^>]*)>([\s\S]*?)<\/h3>/g, '<h2$1>$2</h2>')
    .replace(/<h4([^>]*)>([\s\S]*?)<\/h4>/g, '<h3$1>$2</h3>')
    .replace(/(src|href)="(?!https?:|#|\/|data:|mailto:|\.\.\/)([^"]+)"/g, '$1="../$2"')
    .replace(/href="\.\.\/(controls|games|history|make|about)\.html"/g, (_, n) => `href="${CHAPTERS[n + '.html']}.html"`)
    .replace(/href="\.\.\/index\.html\?manual=(\w+)"/g, (_, n) => `href="${CHAPTERS[n + '.html'] || 'index'}.html"`);
}

/** An all-caps manual heading in sentence case, its acronyms kept. */
const sentence = (s) => (s.charAt(0) + s.slice(1).toLowerCase()).replace(/\b(pc|blip|ai|usa?)\b/gi, (w) => w.toUpperCase()).replace(/BLIP arcade/g, 'BLIP Arcade');

const jsonLd = (data) => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;

function page({ file, title, description, image, crumbs, data = [], body }) {
  const url = `${SITE}book/${file === 'index.html' ? '' : file}`;
  const trail = [{ name: SITE_NAME, item: SITE }, { name: 'Manual', item: `${SITE}book/` }, ...crumbs];
  const breadcrumb = { '@context': 'https://schema.org', '@type': 'BreadcrumbList',
    itemListElement: trail.map((c, i) => ({ '@type': 'ListItem', position: i + 1, name: c.name, item: c.item })) };
  writeFileSync(path.join(BOOK, file), `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(title)}</title>
  <meta name="description" content="${esc(description)}">
  <link rel="canonical" href="${url}">
  <meta property="og:type" content="article">
  <meta property="og:site_name" content="${SITE_NAME}">
  <meta property="og:title" content="${esc(title)}">
  <meta property="og:description" content="${esc(description)}">
  <meta property="og:url" content="${url}">
  <meta property="og:image" content="${image}">
  <meta name="twitter:card" content="summary_large_image">
  <link rel="icon" type="image/svg+xml" href="../favicon.svg">
  <link rel="stylesheet" href="../book.css">
  ${[...data, breadcrumb].map(jsonLd).join('\n  ')}
</head>
<body class="book">
  <header class="book-bar">
    <a class="book-logo" href="../"><img src="../blip-logo.svg" alt="${SITE_NAME}" width="96" height="32"></a>
    <nav aria-label="Breadcrumb">${trail.map((c, i) => i === trail.length - 1 ? `<span>${esc(c.name)}</span>` : `<a href="${c.item.replace(SITE, '../')}">${esc(c.name)}</a>`).join(' \u203a ')}</nav>
  </header>
  <main class="book-page">
${body}
  </main>
  <footer class="book-foot">
    <p><a href="./">The manual</a> \u00b7 <a href="history.html">History</a> \u00b7 <a href="make.html">Make your own</a> \u00b7 <a href="controls.html">Controls</a> \u00b7 <a href="about.html">About</a> \u00b7 <a href="make.html#contribute">Contribute</a> \u00b7 <a href="../">Play in the arcade</a></p>
  </footer>
</body>
</html>
`);
  return url;
}

/** Writes web/book/ and returns the addresses it made, for the sitemap. */
export function writeBook(slugs) {
  mkdirSync(BOOK, { recursive: true });
  const games = source('games.html');
  const section = (slug, kind) => (games.match(new RegExp(`<section class="${kind}"[^>]*data-manual-game="${slug}"[^>]*>([\\s\\S]*?)</section>`)) || [, ''])[1];
  const urls = [];
  const infos = slugs.map(gameInfo);
  infos.forEach((g, n) => {
    const notes = bookify(section(g.slug, 'manual-game-notes').replace(/<h3>[\s\S]*?<\/h3>/, ''));
    const how = bookify(section(g.slug, 'manual-game-notes manual-game-controls').replace(/<h4[^>]*>[\s\S]*?<\/h4>/, ''));
    const history = bookify(section(g.slug, 'manual-game-history').replace(/<div class="manual-opener">[\s\S]*?<\/div>/, ''));
    const [prev, next] = [infos[(n + infos.length - 1) % infos.length], infos[(n + 1) % infos.length]];
    const play = `    <p class="book-play"><a class="play-button" href="../${g.slug}/">Play ${esc(g.name)} free</a></p>`;
    const original = g.original ? ` and the story of ${g.original}` : '';
    urls.push(page({
      file: `${g.slug}.html`,
      title: `How to play ${g.name}: controls, tips${g.original ? ' and the story of ' + g.original : ''} | ${SITE_NAME}`,
      description: clip(`How to play ${g.name}, a free ${g.genre.toLowerCase()} in your browser: the controls, the scoring, an operator's tip${original}${g.origin ? ' (' + g.origin.split(' \u00b7 ').slice(0, 3).join(', ') + ')' : ''}.`, 160),
      image: g.image,
      crumbs: [{ name: g.name, item: `${SITE}book/${g.slug}.html` }],
      data: [{ '@context': 'https://schema.org', '@type': 'Article', headline: `How to play ${g.name}`, image: g.image,
        inLanguage: 'en', isPartOf: { '@type': 'WebSite', name: SITE_NAME, url: SITE },
        about: { '@type': 'VideoGame', name: g.name, url: g.url, genre: g.genre, gamePlatform: 'Web browser' } }],
      body: [
        `    <h1>${esc(g.name)}</h1>`,
        `    <p class="book-lede">${esc(g.genre)}${g.original ? ', a tribute to ' + esc(g.original) : ''} \u00b7 free to play in your browser${g.two ? ' \u00b7 alone or with a friend' : ''}</p>`,
        `    <section class="book-notes">${notes}</section>`, play,
        `    <section><h2>How to play</h2>${how}</section>`,
        g.original ? `    <section><h2>The original: ${esc(g.original)}</h2><p class="manual-origin">${esc(g.origin)}</p>${history}</section>` : '',
        play,
        `    <nav class="book-turn"><a href="${prev.slug}.html">\u2039 ${esc(prev.name)}</a><a href="./">Contents</a><a href="${next.slug}.html">${esc(next.name)} \u203a</a></nav>`,
      ].join('\n'),
    }));
  });
  const others = [['history.html', 'history'], ['make.html', 'make'], ['controls.html', 'controls'], ['about.html', 'about']];
  for (const [src, name] of others) {
    const { title, subtitle, body } = leaf(src);
    const titled = sentence(title);
    const intro = plain((body.match(/<section class="intro">([\s\S]*?)<\/section>/) || body.match(/<p>([\s\S]*?)<\/p>/) || [, subtitle])[1]);
    urls.push(page({
      file: `${name}.html`,
      title: `${titled}: ${sentence(subtitle)} | ${SITE_NAME} manual`,
      description: clip(intro || subtitle, 158),
      image: `${SITE}icon-512.png`,
      crumbs: [{ name: titled, item: `${SITE}book/${name}.html` }],
      body: `    <h1>${esc(titled)}</h1>\n    <p class="book-lede">${esc(sentence(subtitle))}</p>\n${bookify(body)}`,
    }));
  }
  const intro = leaf('games.html');
  const cards = infos.map((g) => `      <li><a href="${g.slug}.html"><img src="../${g.slug}/screenshot.png" alt="" width="120" height="135" loading="lazy"><b>${esc(g.name)}</b><span>${esc(g.genre)}${g.original ? ' \u00b7 a tribute to ' + esc(g.original) : ''}</span></a></li>`).join('\n');
  urls.unshift(page({
    file: 'index.html',
    title: `The ${SITE_NAME} manual: how to play every game, and the history behind them`,
    description: clip(`How to play all ${infos.length} free games in the ${SITE_NAME}, with tips, and the story of each original: who made it, how, and what happened next.`, 160),
    image: `${SITE}icon-512.png`,
    crumbs: [],
    body: [
      `    <h1>The ${SITE_NAME} manual</h1>`,
      `    <p class="book-lede">${esc(sentence(intro.subtitle))}</p>`,
      bookify((intro.body.match(/<section class="intro">[\s\S]*?<\/section>/) || [''])[0]),
      `    <h2>The games</h2>`, `    <ul class="book-games">`, cards, `    </ul>`,
      `    <h2>More chapters</h2>`,
      `    <ul class="book-chapters">`,
      ...others.map(([src, name]) => { const l = leaf(src); return `      <li><a href="${name}.html"><b>${esc(sentence(l.title))}</b> \u2014 ${esc(sentence(l.subtitle))}</a></li>`; }),
      `    </ul>`,
    ].join('\n'),
  }).replace(/index\.html$/, ''));
  return urls;
}
