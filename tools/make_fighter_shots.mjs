// Capture an in-game action screenshot for each of Brawler's 10 fighters on their own home stage,
// saved into web/martial-arts/<name>.png for the Martial Arts & Brawler guides.
// Needs Rust (`cargo`), and on Linux a display or `xvfb-run`.
//
//   node tools/make_fighter_shots.mjs

import { mkdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { displayCommand, runInherited } from './lib/process.mjs';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const OUT = path.join(ROOT, 'web', 'martial-arts');
mkdirSync(OUT, { recursive: true });

// [slug, who, foe, stage (1-based), trick, atFrame, gap]
const SHOTS = [
  ['ryuka',   0, 1, 7, 0, 16, 150], // Chi Bolt on The Island
  ['brutus',  1, 0, 1, 0, 14, 110], // Bull Rush on The Docks
  ['kestrel', 2, 4, 3, 0, 14, 105], // Talon Kick on The Air Base
  ['jade',    3, 5, 2, 0, 14, 105], // Lotus Kick at Moonlit Temple
  ['regent',  4, 2, 3, 0, 14, 105], // Violet Crush on The Air Base
  ['kite',    5, 3, 4, 0, 14, 105], // Spiral Dive on The Rooftop
  ['aurelia', 6, 4, 1, 6, 12,  82], // High Kick on The Docks
  ['mack',    7, 1, 5, 1, 10,  72], // Skyline uppercut in The Hood
  ['drake',   8, 9, 6, 0, 14,  95], // Nunchaku at The Pagoda
  ['lancer',  9, 8, 8, 0, 14, 105], // Whirlwind at The Colosseum
];

console.log('[fighter shots] building brawler...');
await runInherited('cargo', ['build', '--profile', 'fast', '-p', 'brawler'], { cwd: ROOT });
const bin = path.join(ROOT, 'target', 'fast', process.platform === 'win32' ? 'brawler.exe' : 'brawler');

for (const [slug, who, foe, stage, trick, at, gap] of SHOTS) {
  const out = path.join(OUT, `${slug}.png`);
  const [cmd, args] = displayCommand(bin, [], { cwd: ROOT, screen: '640x400x24' });
  await runInherited(cmd, args, {
    cwd: ROOT,
    env: {
      ...process.env,
      BLIP_SILENT: '1', BLIP_CRT: '0',
      BLIP_SHOT_SCENE: '10',
      BLIP_WHO: String(who), BLIP_FOE: String(foe), BLIP_STAGE: String(stage),
      BLIP_TRICK: String(trick), BLIP_AT: String(at), BLIP_GAP: String(gap),
      BLIP_SCREENSHOT_OUT: out, BLIP_SCREENSHOT_FRAME: '2',
    },
  });
  console.log(`[fighter shots] wrote web/martial-arts/${slug}.png`);
}
