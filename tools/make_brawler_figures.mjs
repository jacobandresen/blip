// Makes Brawler's fighters and bystanders: real bodies, clothes and hair out of MakeHuman's public domain (CC0) assets, dressed as
// each of them, thinned and packed for the game: node tools/make_brawler_figures.mjs <assets> [name ...]
// <assets> holds makehuman-master (github.com/makehumancommunity/makehuman) and, unpacked from files2.makehumancommunity.org,
// makehuman_system_assets_cc0, suits01_cc0, suits02_cc0, hats01_cc0 and bodyparts05_cc0. Needs ImageMagick (`magick`).
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { baked, savePng } from './lib/bake.mjs';
import { wardrobe } from './lib/brawlers.mjs';
import { crowd } from './lib/bystanders.mjs';

const [assets, ...only] = process.argv.slice(2);
if (!assets || !existsSync(assets)) { console.error('usage: node tools/make_brawler_figures.mjs <assets> [name ...]'); process.exit(1); }
const out = fileURLToPath(new URL('../crates/brawler/art/figures', import.meta.url));
mkdirSync(out, { recursive: true });
const people = { ...wardrobe(assets), ...crowd(assets) };
for (const name of only.length ? only : Object.keys(people)) {
  const figure = people[name]();
  const { mesh, px, side, points, tris } = baked(figure, figure.make);
  writeFileSync(join(out, `${name}.bin`), mesh);
  savePng(join(out, `${name}.png`), px, side, figure.make.colours);
  console.log(`${name}: ${points} points, ${tris} triangles, ${mesh.length} bytes`);
}
