// Each page tells search engines what it is (tools/make_page_info.mjs): its own title and description, a canonical
// address, structured data that parses, a heading, and a place in the sitemap.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { GAME_SLUGS } from './lib/games.mjs';
import { SITE, WEB_DIR } from '../tools/lib/page_info.mjs';

const page = (p) => readFileSync(path.join(WEB_DIR, p), 'utf8');
const meta = (html, name) => (html.match(new RegExp(`<meta (?:name|property)="${name}" content="([^"]*)"`)) || [])[1];

test('every game page has its own title, description, canonical address and structured data', () => {
  const titles = new Set(), descriptions = new Set();
  for (const slug of GAME_SLUGS) {
    const html = page(`${slug}/index.html`);
    const title = html.match(/<title>([^<]*)<\/title>/)[1];
    const description = meta(html, 'description');
    assert.ok(title.length <= 70 && !titles.has(title), `${slug}: a short title of its own: ${title}`);
    assert.ok(description && description.length >= 70 && description.length <= 160 && !descriptions.has(description),
      `${slug}: a description of its own, 70-160 characters`);
    titles.add(title); descriptions.add(description);
    assert.match(html, new RegExp(`<link rel="canonical" href="${SITE}${slug}/">`));
    assert.equal(meta(html, 'og:image'), `${SITE}${slug}/share.jpg`);
    assert.ok(existsSync(path.join(WEB_DIR, slug, 'share.jpg')), `${slug}: its share picture (tools/make_share_images.mjs)`);
    const data = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]));
    assert.deepEqual(data.map((d) => d['@type']), ['VideoGame', 'BreadcrumbList'], slug);
    assert.equal(data[0].offers.price, '0');
    assert.equal((html.match(/<h1>/g) || []).length, 1, `${slug}: one heading`);
    for (const other of GAME_SLUGS.filter((s) => s !== slug)) assert.ok(html.includes(`href="../${other}/"`), `${slug} links to ${other}`);
  }
});

test('the manual stands as pages of its own: a chapter per game with a way to play, linked and in the sitemap', () => {
  const sitemap = page('sitemap.xml');
  const contents = page('book/index.html');
  for (const slug of GAME_SLUGS) {
    const html = page(`book/${slug}.html`);
    assert.match(html, new RegExp(`<link rel="canonical" href="${SITE}book/${slug}.html">`));
    assert.equal((html.match(/<h1>/g) || []).length, 1, `${slug}: one heading`);
    assert.ok(html.includes(`href="../${slug}/"`), `${slug}: a link to play`);
    assert.ok(/<h2>How to play<\/h2>/.test(html), `${slug}: how to play`);
    assert.ok(!/location\.replace/.test(html), `${slug}: no redirect away`);
    assert.ok(contents.includes(`href="${slug}.html"`), `the contents list ${slug}`);
    assert.ok(sitemap.includes(`<loc>${SITE}book/${slug}.html</loc>`), `the sitemap has ${slug}'s chapter`);
    assert.ok(page(`${slug}/index.html`).includes(`href="../book/${slug}.html"`), `${slug}'s page links its chapter`);
    for (const [, src] of html.matchAll(/<img src="([^"]+)"/g)) {
      assert.ok(existsSync(path.join(WEB_DIR, 'book', src)), `${slug}: picture ${src} is there`);
    }
  }
  for (const name of ['history', 'make', 'controls', 'about']) {
    const html = page(`book/${name}.html`);
    assert.match(meta(html, 'description') || '', /.{60,}/, `${name}: a description`);
    assert.ok(sitemap.includes(`<loc>${SITE}book/${name}.html</loc>`), name);
  }
  // The pages the arcade's book reads send visitors on; search engines are pointed at the pages above instead.
  for (const src of ['games', 'history', 'make', 'controls', 'about']) assert.match(page(`${src}.html`), /<meta name="robots" content="noindex, follow">/);
});

test('the arcade lists and links every game, and the sitemap has every page', () => {
  const html = page('index.html');
  const list = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]))
    .find((d) => d['@type'] === 'ItemList');
  assert.deepEqual(list.itemListElement.map((i) => i.url), GAME_SLUGS.map((s) => `${SITE}${s}/`));
  for (const slug of GAME_SLUGS) assert.ok(html.includes(`href="${slug}/"`), `the arcade links to ${slug}`);
  const sitemap = page('sitemap.xml');
  for (const url of [SITE, ...GAME_SLUGS.map((s) => `${SITE}${s}/`)]) assert.ok(sitemap.includes(`<loc>${url}</loc>`), url);
});
