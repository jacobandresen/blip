// blip-net (github.com/jacobandresen/blip-net) for the tests: BLIP_NET names a local build (its dist/blip-net.js);
// otherwise the file at the tag the game page loads, fetched from jsDelivr once and kept in node_modules/.cache.

import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';

const page = readFileSync(new URL('../../web/game.html', import.meta.url), 'utf8');
/** The jsDelivr URL the game page loads. */
export const NET_URL = page.match(/https:\/\/cdn\.jsdelivr\.net\/gh\/jacobandresen\/blip-net@[^/"]+\/dist\/blip-net\.js/)[0];

/** The source of blip-net's dist/blip-net.js. */
export async function blipNetSource() {
  if (process.env.BLIP_NET) return readFileSync(process.env.BLIP_NET, 'utf8');
  const tag = NET_URL.match(/@([^/]+)\//)[1];
  const dir = new URL('../../node_modules/.cache/blip-net/', import.meta.url), file = new URL(tag + '.js', dir);
  if (existsSync(file)) return readFileSync(file, 'utf8');
  const res = await fetch(NET_URL);
  if (!res.ok) throw new Error(`blip-net ${tag}: ${res.status} from ${NET_URL}`);
  const text = await res.text();
  mkdirSync(dir, { recursive: true });
  writeFileSync(file, text);
  return text;
}
