// What search engines and link previews are told about the site and each game; the who-and-how comes from the
// registry (BLIP_GAMES).

import { fileURLToPath } from 'node:url';
import { GAMES } from '../../test/lib/games.mjs';

export const WEB_DIR = fileURLToPath(new URL('../../web/', import.meta.url));
/** Where the arcade is published (GitHub Pages). */
export const SITE = 'https://jacobandresen.github.io/blip/';
export const SITE_NAME = 'BLIP Arcade';

/** What kind of game each is, in the words a player would search for. */
const GENRE = {
  serpent: 'Snake game', bouncer: 'Brick breaker', defender: 'Space shooter', rally: 'Tennis game',
  meteors: 'Space rock shooter', brawler: 'Fighting game', bubbler: 'Bubble platformer', raider: "Shoot 'em up",
  adder: 'Multiplayer snake arena', warlock: 'Maze shooter', rounds: 'Paper round bike game', kubo: 'Cube-hopping game', coast: 'Road-trip racing game',
  orbit: 'Tube shooter',
};
/** What a search result shows under the title: what you do, what makes it its own, that it is free. About 150
 * characters. Each game is a tribute with its own name, rules and look, never a copy: an original is named only as
 * what it pays tribute to. */
const DESCRIPTION = {
  serpent: 'Serpent, a free snake game in your browser: eat to grow, chase a golden mouse that runs from you, and dodge your own tail as obstacles arrive.',
  bouncer: 'Bouncer, a free brick breaker in your browser and a tribute to Breakout: a paddle that dashes, power-ups that split the ball, bricks that explode.',
  defender: 'Defender, a free space shooter and a tribute to Space Invaders: hold the line under crumbling shields against divers, death-ray saucers and motherships.',
  rally: 'Rally, a free tennis game in your browser and a tribute to Pong: two bats, one ball, first to seven, every return faster. Play the computer or a friend.',
  meteors: 'Meteors, a free space rock shooter and a tribute to Asteroids: coast and spin, split rocks, fly out to crystals, outgun the saucers, jump to hyperspace.',
  brawler: 'Brawler, a free fighting game in your browser and a tribute to Street Fighter II: fourteen cartoon fighters of its own, special moves, training and versus play.',
  bubbler: 'Bubbler, a free bubble platformer for kids and a tribute to Bubble Bobble: trap plush monsters in bubbles, pop them for sweets, alone or with a friend.',
  raider: 'Raider, a free vertical shoot \'em up and a tribute to 1942: fly from the carrier over sea and islands, keep your throttle up and beat each stage boss.',
  adder: 'Adder, a free multiplayer snake arena and a tribute to the Amiga game Viper: steer freely, thread the gaps in the trails and be the last one moving.',
  warlock: 'Warlock, a free maze shooter and a tribute to Wizard of Wor: clear a candlelit tower of monsters, reveal invisible wraiths, alone or with a friend.',
  rounds: 'Rounds, a free paper round game set in Copenhagen and a tribute to Paperboy: ride a cargo bike at dawn and throw papers into letterboxes.',
  kubo: 'Kubo, a free cube-hopping game and a tribute to Q*bert: hop the pyramid, light every cube, dodge dice and shadows, ride springs and balloons.',
  coast: 'Coast, a free road-trip racing game and a tribute to OutRun: race the clock along a sunny coast in an open-top roadster, left or right at every fork.',
  orbit: 'Orbit, a free tube shooter and a tribute to Gyruss: fly the rim of a tunnel of stars, chain swirls to a live techno beat and get home on one coin.',
};
/** Games played with a friend together rather than against each other. */
const COOP = new Set(['bubbler', 'warlock', 'rounds', 'kubo', 'orbit']);

/** Text for an attribute or element. */
export function esc(s) {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** One game as the outside world sees it. */
export function gameInfo(slug) {
  const game = GAMES.find((g) => g.slug === slug);
  if (!game) throw new Error(`no game ${slug}`);
  const name = game.name.charAt(0) + game.name.slice(1).toLowerCase();
  if (!DESCRIPTION[slug]) throw new Error(`no description of ${slug}: add it to DESCRIPTION`);
  const two = !!game.net; // with a friend, each on their own device
  const controls = (game.controls || []).map(([label, keys, alt]) =>
    `${label.charAt(0) + label.slice(1).toLowerCase()}: ${keys.join(' ')}${alt ? ' or ' + alt.join(' ') : ''}`).join('; ');
  const genre = GENRE[slug] || 'Arcade game';
  return {
    slug, name, genre, two, controls, coop: COOP.has(slug),
    url: `${SITE}${slug}/`, image: `${SITE}${slug}/share.jpg`,
    title: `${name} \u2013 ${genre}, free online | ${SITE_NAME}`,
    description: DESCRIPTION[slug],
  };
}

export const SLUGS = GAMES.map((g) => g.slug);
