// The picture a shared link shows (og:image), 1200 x 630: the arcade's room, and for a game its screenshot beside its name.
//
//   node tools/make_share_images.mjs [game ... | arcade]     (after the room or a screenshot changes)
// Needs a Chromium (CHROMIUM=<path>, or Playwright's). Writes web/<game>/share.jpg and web/share.jpg. Generated: edit
// this file, not its output.

import path from 'node:path';
import { GAME_SLUGS } from '../test/lib/games.mjs';
import { gameInfo } from './lib/page_info.mjs';
import { machineReady, startPage, WEB_DIR } from '../test/lib/harness.mjs';

const only = process.argv.slice(2);
/** What you do in the game: its description past the "a free ... and a tribute to ...:". */
const about = (slug) => { const words = gameInfo(slug).description.split(/: (.*)/)[1]; return words[0].toUpperCase() + words.slice(1); };
const SIZE = { width: 1200, height: 630 };
const { page, origin, close } = await startPage({ viewport: SIZE });
try {
  for (const slug of ['arcade', ...GAME_SLUGS].filter((s) => !only.length || only.includes(s))) {
    if (slug === 'arcade') {
      await page.goto(`${origin}/index.html`);
      await machineReady(page);
      await page.addStyleTag({ content: '.card-pick { visibility: hidden !important }' });
      await page.waitForTimeout(2600);
    } else {
      // Over a page of the site, for its fonts and its colours.
      await page.goto(`${origin}/index.html`);
      await page.evaluate(({ slug, about }) => {
        const game = BLIP_GAMES[slug];
        document.body.innerHTML = `<main><div class="shot"><img src="${slug}/screenshot.png" alt=""></div>
          <div class="words"><h1>${game.name}</h1><p>${about}</p><b>PLAY FREE IN YOUR BROWSER</b><img src="blip-logo.svg" alt=""></div></main>`;
        document.body.insertAdjacentHTML('beforeend', `<style>
          body { margin: 0 !important; display: block !important; background: #0d0b16 !important }
          main { position: fixed; inset: 0; z-index: 999; display: flex; align-items: center; gap: 48px; padding: 0 56px; box-sizing: border-box;
            background: radial-gradient(circle at 25% 45%, rgba(${game.accent}, .55), rgba(${game.accent}, .12) 60%, #0d0b16) #0d0b16 }
          .shot { flex: none; width: 620px; height: 540px; display: flex; align-items: center; justify-content: center }
          .shot img { max-width: 100%; max-height: 100%; min-height: ${slug === 'brawler' ? 0 : 400}px; border: 6px solid #14101f; border-radius: 10px; box-shadow: 0 18px 50px #000a }
          .words { color: #f6ecd2; text-align: left }
          h1 { margin: 0 0 22px; font: 400 ${game.name.length > 7 ? 46 : 56}px/1.1 var(--blip-pixel); color: #fff }
          p { margin: 0 0 30px; font: 500 27px/1.35 system-ui, sans-serif }
          b { display: block; margin: 0 0 34px; font: 400 15px/1.5 var(--blip-pixel); color: #ffcc33 }
          .words img { height: 54px }</style>`);
      }, { slug, about: about(slug) });
      await page.evaluate(() => Promise.all([document.fonts.ready, ...[...document.images].map((i) => i.decode())]));
    }
    await page.screenshot({ path: path.join(WEB_DIR, slug === 'arcade' ? '' : slug, 'share.jpg'), type: 'jpeg', quality: 82 });
    console.log(slug);
  }
} finally { await close(); }
