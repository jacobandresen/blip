// Capture the two README screenshots:
//   docs/screenshots/arcade-front.png       (1280 x 800, the arcade hall)
//   docs/screenshots/play-with-a-friend.png (1024 x 640, Rally's 4-letter lobby code card)
//
//   node tools/make_readme_shots.mjs
// Needs Playwright's Chromium (`npm install`).

import { mkdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { machineReady, startPage } from '../test/lib/harness.mjs';
import { startLocalRelay } from '../test/lib/relay.mjs';

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(ROOT, 'docs', 'screenshots');
mkdirSync(OUT, { recursive: true });

// 1. Arcade front (1280 x 800)
{
  const { page, origin, close } = await startPage({ viewport: { width: 1280, height: 800 } });
  try {
    await page.goto(`${origin}/index.html`);
    await machineReady(page);
    await page.waitForTimeout(1800);
    await page.screenshot({ path: path.join(OUT, 'arcade-front.png') });
    console.log('docs/screenshots/arcade-front.png');
  } finally {
    await close();
  }
}

// 2. Play with a friend (1024 x 640, Rally lobby showing a 4-letter code)
{
  const relay = await startLocalRelay();
  const { page, origin, close } = await startPage({ viewport: { width: 1024, height: 640 } });
  try {
    await page.route('**/*.wasm', (r) => r.abort());
    await page.addInitScript((url) => {
      window.blipNetRelays = [{ kind: 'ws', url }];
      window.blipNetIceServers = [];
    }, relay.url);
    await page.goto(`${origin}/rally/index.html?table=ACDE&seat=1&mode=code`);
    await page.waitForSelector('#net-card .net-tile', { timeout: 10000 });
    await page.waitForTimeout(500);
    await page.screenshot({ path: path.join(OUT, 'play-with-a-friend.png') });
    console.log('docs/screenshots/play-with-a-friend.png');
  } finally {
    await close();
    await relay.close();
  }
}
