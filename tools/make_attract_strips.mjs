// Each machine's attract loop on its arcade screen: a few seconds of the native autopilot's play, as one strip.
//
//   node tools/make_attract_strips.mjs [game ...]     (after a game's look changes)
//   node tools/make_attract_strips.mjs --fallbacks-only [game ...]
// Needs ImageMagick 7 (`magick`) and release game binaries for a fresh capture.
// --fallbacks-only derives PNG strips from the existing WebP captures, with no native playtest.
//
// Runs each game's autopilot in turn (never two at once), keeps FRAMES frames
// from FROM seconds on, and writes web/<slug>/attract.webp: the frames stacked top to bottom. The arcade
// plays FRAMES of them (its card-loop animation) and reads their shape from the image.
// Also writes an indexed PNG strip for browsers without WebP or when decoding fails.
// Generated: edit this file, not its output.

import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, rmSync, statSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { displayCommand } from './lib/process.mjs';
import { GAME_SLUGS as GAMES } from '../test/lib/games.mjs';

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const FRAMES = 12, EVERY = 0.25, WIDTH = 240, LIMIT = 60 * 1024;
// Where the loop starts, past each game's title screen and into play.
const FROM = { rally: 6, bouncer: 6, defender: 8, bubbler: 15, raider: 8, meteors: 9, serpent: 6, brawler: 10, adder: 2, warlock: 5, rounds: 6, kubo: 6, coast: 6, orbit: 9 };
// Games whose loop opens on their title screen: that many frames of it, then play.
// The game's bot waits on the title (BLIP_BOT_TITLE) while they are taken; the
// middle title frame is also the cabinet's still, web/<game>/card.png.
const TITLE = { warlock: 4 };

const args = process.argv.slice(2), fallbacksOnly = args.includes('--fallbacks-only');
const only = args.filter((arg) => arg !== '--fallbacks-only');

// The PNG fallback in 128 colours, or fewer for a detailed picture until it fits the 256 KB the aisle allows.
function writeFallback(inputs, out, width) {
  for (const colors of [128, 96, 64, 48]) {
    execFileSync('magick', [...inputs, ...(width ? ['-filter', 'Box', '-resize', `${width}x`, '-append'] : []),
      '-dither', 'None', '-colors', String(colors), '-strip', `PNG8:${out}`]);
    if (statSync(out).size <= 256 * 1024) break;
  }
  console.log(`${path.relative(ROOT, out)}: ${(statSync(out).size / 1024).toFixed(1)} KB`);
}

for (const slug of GAMES.filter((g) => !only.length || only.includes(g))) {
  if (fallbacksOnly) {
    writeFallback([path.join(ROOT, 'web', slug, 'attract.webp')], path.join(ROOT, 'web', slug, 'attract.png'));
    continue;
  }
  const bin = path.join(ROOT, 'target/release', slug);
  if (!existsSync(bin)) throw new Error(`${bin} is missing: cargo build --release -p ${slug}`);
  const shots = mkdtempSync(path.join(tmpdir(), `blip-attract-${slug}-`));
  try {
    const titled = TITLE[slug] ?? 0;
    const hold = titled ? 1 + titled * EVERY + 0.1 : 0;
    const from = FROM[slug] + hold;
    const [command, args] = displayCommand(bin, [], { cwd: ROOT, screen: '1024x900x24' });
    try {
      execFileSync(command, args, {
        stdio: ['ignore', 'ignore', 'inherit'], timeout: 120000,
        env: { ...process.env, BLIP_BOT: '1', BLIP_CRT: '0', BLIP_SILENT: '1', BLIP_BOT_SHOTS: shots, BLIP_BOT_SHOT_EVERY: String(EVERY), BLIP_BOT_MAXT: String(from + FRAMES * EVERY + 2),
          ...(titled ? { BLIP_BOT_TITLE: String(hold) } : {}) },
      });
    } catch (error) {
      if (error.code === 'ETIMEDOUT') throw error; // the autopilot ends its run with a status of its own
    }
    // Shots are taken from 1 s on, one every EVERY seconds.
    const first = Math.round((from - 1) / EVERY) + 1;
    const names = readdirSync(shots).filter((f) => f.endsWith('.png')).sort();
    const picked = [...names.slice(0, titled), ...names.slice(first - 1, first - 1 + FRAMES - titled)].map((f) => path.join(shots, f));
    if (titled) {
      const card = path.join(ROOT, 'web', slug, 'card.png');
      execFileSync('magick', [picked[Math.floor(titled / 2)], '-strip', '-dither', 'None', '-colors', '256', `PNG8:${card}`]);
      console.log(`${path.relative(ROOT, card)}: ${(statSync(card).size / 1024).toFixed(1)} KB`);
    }
    if (picked.length < FRAMES) throw new Error(`${slug}: only ${names.length} frames`);
    const [w, h] = execFileSync('magick', ['identify', '-format', '%w %h', picked[0]]).toString().split(' ').map(Number);
    const out = path.join(ROOT, 'web', slug, 'attract.webp');
    // The busiest games (stars, scrolling scenery) take a lower quality, then a narrower strip, to stay under the limit.
    let quality = 75, width = WIDTH, size;
    for (;;) {
      execFileSync('magick', [...picked, '-filter', 'Box', '-resize', `${width}x`, '-append', '-quality', String(quality), '-define', 'webp:method=6', out]);
      size = statSync(out).size;
      if (size <= LIMIT) break;
      if (quality > 50) quality -= 5;
      else if (width > 160) width -= 20;
      else if (quality > 30) quality -= 5;
      else if (width > 140) width -= 20;
      else throw new Error(`${slug}: ${size} bytes at ${width}px and quality ${quality}, over ${LIMIT}`);
    }
    console.log(`${slug}: ${FRAMES} frames of ${w}x${h}${titled ? `, ${titled} of the title,` : ''} from ${from} s, ${width}px at quality ${quality}, ${(size / 1024).toFixed(1)} KB`);
    writeFallback(picked, path.join(ROOT, 'web', slug, 'attract.png'), width);
  } finally {
    rmSync(shots, { recursive: true, force: true });
  }
}
