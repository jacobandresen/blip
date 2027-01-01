// Capture 3 distinct in-game action screenshots for every game:
//   web/<slug>/shot-1.png, web/<slug>/shot-2.png, web/<slug>/shot-3.png
// Together with web/<slug>/screenshot.png, every game has 4 distinct screenshots for its guide and SEO.
//
//   node tools/make_guide_shots.mjs [game ...]
// Needs ImageMagick 7 (`magick`), native binaries (`cargo build --release`), and on Linux a display or `xvfb-run`.

import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { displayCommand } from './lib/process.mjs';
import { GAME_SLUGS as GAMES } from '../test/lib/games.mjs';

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const EVERY = 0.5;

// Per-game capture recipes: 3 distinct moments across levels/seeds.
const RECIPES = {
  adder:    [{ level: 1, at: 5,  seed: 11 }, { level: 2, at: 7,  seed: 22 }, { level: 3, at: 8,  seed: 33 }],
  bouncer:  [{ level: 1, at: 6,  seed: 11 }, { level: 3, at: 7,  seed: 22 }, { level: 5, at: 8,  seed: 33 }],
  brawler:  [{ level: 1, at: 10, seed: 11 }, { level: 4, at: 11, seed: 22 }, { level: 7, at: 12, seed: 33 }],
  bubbler:  [{ level: 1, at: 11, seed: 11 }, { level: 3, at: 12, seed: 22 }, { level: 6, at: 12, seed: 33 }],
  coast:    [{ level: 1, at: 6,  seed: 11 }, { level: 2, at: 8,  seed: 22 }, { level: 3, at: 9,  seed: 33 }],
  defender: [{ level: 1, at: 8,  seed: 11 }, { level: 2, at: 10, seed: 22 }, { level: 4, at: 11, seed: 33 }],
  kubo:     [{ level: 1, at: 6,  seed: 11 }, { level: 4, at: 7,  seed: 22 }, { level: 8, at: 8,  seed: 33 }],
  meteors:  [{ level: 1, at: 8,  seed: 11 }, { level: 2, at: 10, seed: 22 }, { level: 3, at: 11, seed: 33 }],
  orbit:    [{ level: 1, at: 8,  seed: 11 }, { level: 2, at: 10, seed: 22 }, { level: 3, at: 11, seed: 33 }],
  raider:   [{ level: 1, at: 7,  seed: 11 }, { level: 2, at: 9,  seed: 22 }, { level: 3, at: 10, seed: 33 }],
  rally:    [{ level: 1, at: 5,  seed: 11 }, { level: 1, at: 9,  seed: 22 }, { level: 1, at: 13, seed: 33 }],
  serpent:  [{ level: 1, at: 6,  seed: 11 }, { level: 2, at: 8,  seed: 22 }, { level: 3, at: 9,  seed: 33 }],
  warlock:  [{ level: 1, at: 6,  seed: 11 }, { level: 3, at: 7,  seed: 22 }, { level: 5, at: 8,  seed: 33 }],
};

const TRUECOLOR = new Set(['brawler', 'warlock']);
const only = process.argv.slice(2);

function findBin(slug) {
  const ext = process.platform === 'win32' ? '.exe' : '';
  for (const profile of ['release', 'fast']) {
    const p = path.join(ROOT, 'target', profile, `${slug}${ext}`);
    if (existsSync(p)) return p;
  }
  throw new Error(`Missing native binary for ${slug}: run cargo build --release -p ${slug}`);
}

for (const slug of GAMES.filter((g) => !only.length || only.includes(g))) {
  const bin = findBin(slug);
  const recipe = RECIPES[slug];
  for (let i = 0; i < recipe.length; i++) {
    const { level, at, seed } = recipe[i];
    const shots = mkdtempSync(path.join(tmpdir(), `blip-guide-${slug}-${i + 1}-`));
    try {
      const [command, args] = displayCommand(bin, [], { cwd: ROOT, screen: '1024x900x24' });
      try {
        execFileSync(command, args, {
          stdio: ['ignore', 'ignore', 'inherit'],
          timeout: 120000,
          env: {
            ...process.env,
            BLIP_BOT: '1',
            BLIP_CRT: '0',
            BLIP_SILENT: '1',
            BLIP_BOT_LEVEL: String(level),
            BLIP_BOT_SEED: String(seed),
            BLIP_BOT_SHOTS: shots,
            BLIP_BOT_SHOT_EVERY: String(EVERY),
            BLIP_BOT_MAXT: String(at + 2),
          },
        });
      } catch (err) {
        if (err.code === 'ETIMEDOUT') throw err;
      }
      const names = readdirSync(shots).filter((f) => f.endsWith('.png')).sort();
      if (!names.length) throw new Error(`${slug} shot ${i + 1}: no frames captured`);
      // Shots start at t=1s, every EVERY seconds. Pick the target frame, or the last safe frame before game-over.
      const wanted = Math.max(0, Math.round((at - 1) / EVERY));
      const idx = Math.min(wanted, Math.max(0, names.length - 2));
      const src = path.join(shots, names[idx]);
      const out = path.join(ROOT, 'web', slug, `shot-${i + 1}.png`);
      if (TRUECOLOR.has(slug)) {
        execFileSync('magick', [src, '-strip', out]);
      } else {
        execFileSync('magick', [src, '-strip', '-dither', 'None', '-colors', '256', `PNG8:${out}`]);
      }
      console.log(`${path.relative(ROOT, out)} (L${level} @${at}s, frame ${idx + 1}/${names.length}): ${(statSync(out).size / 1024).toFixed(1)} KB`);
    } finally {
      rmSync(shots, { recursive: true, force: true });
    }
  }
}
