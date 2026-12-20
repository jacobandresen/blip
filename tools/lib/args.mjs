// Command lines of the scripts that run the games: named options, and the games left over.

import { GAME_SLUGS } from '../../test/lib/games.mjs';

/** The value after `name`, taken out of `args`, or `fallback`. */
export function takeOption(args, name, fallback) {
  const i = args.indexOf(name);
  return i < 0 ? fallback : args.splice(i, 2)[1];
}

/** Whether `name` is among `args`; taken out of them. */
export function takeFlag(args, name) {
  const i = args.indexOf(name);
  return i >= 0 && args.splice(i, 1).length > 0;
}

/** The games named by what is left of `args`: every game when none is, an error for one that does not exist. */
export function gamesNamed(args) {
  for (const game of args) if (!GAME_SLUGS.includes(game)) throw new Error(`no game called ${game}`);
  return args.length ? args : GAME_SLUGS;
}
