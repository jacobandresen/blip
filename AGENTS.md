# Agent guide

Keep changes small, follow the nearest game's conventions, and verify what you touch. Write repository
scripts in Node.js `.mjs`, cross-platform, documenting any external tool they need; no Bash or Python
wrappers. Do not publish or push unless asked.

## Layout

| Area | Where |
|---|---|
| A game: rules, drawing, sound, bot | `crates/<game>/src/`: `main.rs` (state and loop), `draw.rs`, `gfx.rs` pictures, `tunes.rs` sound, `bot.rs` playtest bot, `tests.rs`, and a module per part of the game (`use super::*`) |
| Shared engine | `crates/blip/src/` — put anything two games need here; every public item has a doc comment (`missing_docs` warns) |
| Thinking for bots and opponents: ways, steering, choosing | `crates/blip-ai`: safe Rust over the C of the separate blip-ai repository, which knows nothing of Blip. `build.rs` names the release and fetches it; to change the C, build with `BLIP_AI` set to the absolute path of your checkout until it is released, then name the new release |
| Game list, controls, front ends, fullscreen, coins | `web/blip_core.js` (`BLIP_GAMES`) |
| Game page | `web/game.html` (copied to each `web/<game>/index.html`), `web/game.js` |
| Styles shared by the arcade, game pages and decks | `web/blip.css` |
| The arcade room | `web/index.html`, `web/arcade.css`, `web/arcade.js`, `web/aisle.js`, `web/room.js`, `web/cabinet.js` |
| The control deck (stick, pad, buttons) | `<blip-deck>` from jsDelivr (below), `web/controller.js`, `web/machine-deck.html` |
| Home Screen | `web/home.*` |
| Play with a friend (#107, #109) | blip-net (below); `crates/blip/src/net.rs` (keys and seats on its lockstep), `web/friend.js` (the card, words, lobby, coins, hand-off), `web/lobby.html` |
| Tests | `test/*.mjs` (`node:test`), helpers in `test/lib/` |
| Tools | `tools/*.mjs`; `tools/lib/args.mjs` reads their options, `tools/lib/process.mjs` runs programs |

## The shared deck

The deck is the `<blip-deck>` element of the separate blip-deck repository (breadbin uses it too): it draws itself,
reports presses as `blip-input` events and is tested there. Change it there and tag a release; `game.html`,
`machine-deck.html` and `sw.js` (`DECK`) load `dist/blip-deck.js` from jsDelivr at that tag, and the service worker
caches it. To try an untagged build, run the tests with `BLIP_DECK=../blip-deck/dist/blip-deck.js`. Blip keeps the
rest: `blipBuildDeck` (`web/blip_core.js`) sets the deck up from `BLIP_GAMES` and adds the touch strip,
`web/controller.js` turns its events (and the keyboard, a gamepad and Rally's dials) into the game's keys, and
`web/blip.css` ("Around the control deck") styles what is around it and the deck's panel, through its custom
properties and `::part()`.

## The shared link

Lobby pairing (4-letter codes over public WebRTC servers via `RelaySignal` and `checkLobby`), offline pairing by sound
(the blip-beep via `BeepSignal`), the WebRTC link, and the lockstep live in the separate blip-net repository, with no
ties to Blip, and are tested there: every connectivity case (public relays, STUN/TURN discovery, the air, microphones,
networks that keep devices apart, IPv6, several networks, drops, hostile peers, going on together). `game.html`, `lobby.html` and `sw.js` (`NET`) load
its `dist/blip-net.js` from jsDelivr at a tag, and the workspace's `blip-net` crate is pinned to the same tag. Blip's
own net tests are gameplay: real games paired end to end. To try an untagged build, run them with
`BLIP_NET=../blip-net/dist/blip-net.js`.

## Generated files

Never edit these by hand; regenerate them:

- `web/<game>/index.wasm`, `index.html`: `npm run build:web`
- Search-engine text (titles, descriptions, structured data, the hidden heading and links) in the game pages and
  `web/index.html`, and `web/sitemap.xml`: `node tools/make_page_info.mjs` (run by `build:web`); a game's description is
  in `tools/lib/page_info.mjs`
- `web/<game>/music/*.blp`: packed sound (`crates/blip/src/pack.rs`), built from `tunes.rs` by the game's `build.rs`; a background loop too big for the download goes there too (`blip::LateSound`, as in Coast) — do not read, inspect, or analyze sound files; work in `tunes.rs` instead (Brawler: `tunes/songs.rs`, and `kit.rs` for what the device makes itself before a fight)
- `web/<game>/icon-*`, `manifest.json`: `node tools/make_game_icons.mjs`
- `web/<game>/share.jpg`, `web/share.jpg` (what a shared link shows): `node tools/make_share_images.mjs [game]`
- `web/<game>/shot-1.png..shot-3.png` (guide gallery action shots): `node tools/make_guide_shots.mjs [game]`
- `web/martial-arts/<fighter>.png` (Brawler fighter action shots): `node tools/make_fighter_shots.mjs`
- `docs/screenshots/arcade-front.png`, `docs/screenshots/play-with-a-friend.png` (README screenshots): `node tools/make_readme_shots.mjs`
- `web/<game>/attract.webp`: `node tools/make_attract_strips.mjs <game>`
- `web/marquee.svg` (the pictures beside the marquees' names): `node tools/make_marquee_art.mjs`
- Brawler's card, poster and the fighters on it (`crates/brawler/art/*.png`): `node tools/make_brawler_art.mjs`
- `crates/brawler/art/figures/*` (the bodies of its fighters and bystanders): `node tools/make_brawler_figures.mjs <assets> [name ...]`; who wears what is in `tools/lib/brawlers.mjs` and `bystanders.mjs`
- `crates/brawler/art/moves.bin` (the recorded motion they strike with) and `crates/brawler/CREDITS.md` (whose it is, file by file): `node
  tools/make_brawler_moves.mjs <recordings>`; who strikes how is in `tools/lib/brawler_moves.mjs`. Credit every new recording there

A change under `web/` needs `node tools/bump_web_versions.mjs` (before a push; it compares with `origin/main`: the service worker's cache
and the `?v=` links), then `npm run build:web` to copy `game.html` to the game pages.

## A new game

Copy the smallest similar game (Serpent is compact).

1. Add `crates/<slug>` to the workspace, with `macroquad` and `blip` dependencies and `blip` (default features
   off) as a build dependency. `build.rs` is `blip::build_script!();`.
2. Write `main.rs`, `draw.rs`, `gfx.rs`, `tunes.rs` and `bot.rs`; levels are drawn in `levels.md`, the spec's own file, read with `blip::levels!()`. `main.rs`
   starts with `blip::game!("<SLUG>", WIN_W, WIN_H, run_game);`, and `run_game(blip)` loads and loops. `tunes.rs` makes its
   sounds from `blip::cosy` and `blip::wav` (`lay`, `samples`, `sweep`). Draw it in the blip look (Conventions). Keep score, lives and
   level in `blip::Session` (`lose_life_after` starts the respawn or game-over wait and reports the score); name the
   effects once with `blip::sounds!`. Every game has three levels of AI, CHILL, SHARP and WICKED: `blip::ai_level().pick(a, b, c)`
   makes its opponents and dangers think better or worse (the title and the page have the choice already). SHARP is the game its other
   rules describe; WICKED must stay winnable, and no level shortens a danger's warning.
3. Add it to `BLIP_GAMES` in `web/blip_core.js`; the build, the tests and the arcade read the list from there.
   Add its marquee colours to `web/blip.css` and its description to `tools/lib/page_info.mjs`.
   Write its spec ("The games' rules").
4. Add its card crop to `tools/make_game_icons.mjs`, its attract capture to `tools/make_attract_strips.mjs`,
   and its start keys to `test/visual.mjs`.
5. Build, generate icons, attract art and the share picture, and run its tests. `rg` the slug of another game to find any
   registry left.

## Tests

```sh
cargo test --profile fast -p <game>   # rules
npm test                         # unit tests, seconds
npm run test:changed             # only what the changes since origin/main can break (-- --list shows the plan)
npm run test:web                 # browser suites, two lanes; node test/run-web.mjs home touch runs those named
npm run test:visual              # every game starts and responds (BLIP_VISUAL_GAME=BRAWLER for one)
npm run test:playthrough         # every bot playthrough (BLIP_PLAYTHROUGH_GAME=serpent for one)
node tools/fun_report.mjs [game] # fun score per game; CI fails a PR that lowers one (crates/blip/src/bot/FUN.md)
node tools/bot_bench.mjs <game>  # mean RESULT stats over seeds, to measure a bot change
node <blip-spec>/tools/spec.mjs fun --games tools/players.mjs [game] # fun and simple, by the players that weigh breadbin's versions too
npm run test:net                 # Play with a friend: real games paired end to end (also in test:web)
node tools/net_replay.mjs [game] # a match recorded and replayed natively plays the same
```

Run the narrowest check while working (`npm run test:changed`), then the whole set before a push. `blip::testing` holds what the Rust tests
share: `seeded(n)`, taken first by a test that depends on the random numbers (they are global; tests run in parallel),
`climbs` and `never_falls` for difficulty ramps, and `assert_grid` for authored maps. Browser tests are headless and
muted; native playtests set `BLIP_SILENT=1` and on Linux use `xvfb-run` when there is no display.
[`test/visual.md`](test/visual.md) explains what the visual check does and does not prove.

### The games' rules

What a game does is written in `games/<game>/` in the [blip-spec](https://github.com/jacobandresen/blip-spec) repository:
its rules in `rules.md` and its levels, drawn, in `levels.md`. breadbin's C64 versions are held to them as well.
Bubbler, Kubo and Warlock play the drawings themselves, from the copy in `crates/<game>/levels.md` (the test compares it with the
spec's); natively `BLIP_LEVELS=<file>` plays another version of them.
`crates/<game>/src/spec.rs` connects a spec's words to the game, and its `keeps_the_rules` test plays every rule. The tests
fetch the release named by `VERSION` in `crates/blip/src/spec.rs`. A change to a game's rules starts in its spec: run the tests
with `BLIP_SPEC` set to the absolute path of your checkout until it is released, then name the new release. Do not repeat a
spec's rule in another test. What several games do alike is one file in blip-spec's `shared/`; a game's spec says what its
words are there (`- shares: second chance`).

A new mechanic starts as a rule in the game's spec, and is weighed there: the fun it brings against what there is to learn (blip-spec's FUN.md).
Players from blip-spec and blip-ai play the real game for that, through its ignored test `plays` (`crates/blip/src/play.rs`; Linux): the scene of
`spec.rs` with nothing held back, and where the player is.

`npm run test:changed` knows that `spec.rs` and `tests.rs` change no play, and that another blip-spec release asks only for the
rules of the games whose spec changed.

## Two devices

There is no local two-player: a second player is always on their own device ("Play with a friend").

A match runs both copies of the game in lockstep: every tick each device sends its keys and finger, and a tick plays
once both seats' inputs are in (`net::DELAY` ticks after the press). Players see this as "Play with a friend": by
default, starting or joining checks WebRTC server reachability (`checkLobby`) and pairs by a 4-letter code over public
signaling relays and discovered STUN/TURN servers (`RelaySignal`, so it works across networks and client-isolated Wi-Fi).
When WebRTC servers are unreachable, Blip offers offline **Blip-Beep** pairing by sound (`BeepSignal`, host candidates
only, `iceServers: []`, zero servers).

A game offered for two devices (`net: true` in `BLIP_GAMES`) must play the same on both:

- Rules read input only through `blip::input` and `web::touch_fraction`, time only through `delta_time` and
  `timer`, and randomness only through macroquad's `rand`: the engine fills these from the match. Nothing the page
  says about this device (`web::controls`, `high_score`, `low_power`) may change the rules; drawing and sound may.
- Call `blip::net::mix` once a tick from the update with the state that matters (positions, scores, the phase): the
  devices compare checksums every second and end a match that differs.
- Host and guest each play on their own keys; `net::seat_keys` maps them to player one's and player two's (the default
  fits WASD + F/G for one and the arrows + J/K for two).

Check a game with `node tools/net_replay.mjs <game>` (record, replay and a tampered replay must differ), `npm test`
(includes `test/lobby.test.mjs`), and `npm run test:net` (real games paired end to end over both Lobby and Blip-Beep:
own sides, cards, coins, kiosk, lobby, desync).

## Playtest bots

Each `bot.rs` plays its game through normal input, on the toolkit in `crates/blip/src/bot/`: a `Pad`
(`steer`, `tap_fire`, `press_start`, …), `grid` path finding and `predict`. Keep each tactic a small named
function and the module comment a plain description of the game.

`PLAYTHROUGHS` are named runs ("the snake eats food and grows into level 2") with a start level, time limit,
settings and goals on the bot's stats; a run ends when its goals are met. Runs are deterministic per seed
(`BLIP_BOT_SEED=n` overrides); try a new one on several seeds. Record events with `blip::bot::add`;
`Session` records `score`, `deaths` and `level`, and `web::report_score` ends a run (call
`blip::bot::finish("won")` first on a win).

Natively, `BLIP_BOT=1` plays and prints a `RESULT` line (`BLIP_AI_LEVEL=wicked` at that level of AI); the other `BLIP_BOT_*` switches (start level, frames, random
input, reaction time, near-miss frames, …) are listed atop `crates/blip/src/bot/mod.rs`. A refactor that must not change play: the same `BLIP_BOT=1 BLIP_BOT_SEED=n` run prints the same `RESULT` line
before and after, and one that must not change the picture saves the same `BLIP_BOT_SHOTS` frames (a bot run
animates by its own clock). `node tools/playtest_levels.mjs [game ...]` plays every level and fails on a panic
or a level the bot cannot start.

Every bot run also reports fun measures (`fun_*`; [FUN.md](crates/blip/src/bot/FUN.md)): a game whose player can be hit
gives its bot a `blip::bot::near` hook with the hit boxes its collision code tests (one named source for both). A mechanic tweak carries a brief comment with
the measured reason.

## Conventions

- The blip look, in every game (`crates/blip/src/look.rs`, `frame.rs`): the shared palette (`BLIP_INK`, `BLIP_CREAM`,
  `BLIP_GOLD`, …), ink outlines on sprites (`Image::outline`), soft shadows (`draw_shadow`), `draw_hud` (coin, score,
  hearts), `draw_logo` for titles and big calls, `draw_message`/`draw_panel` for every banner and box, and
  `draw_attract_bar` and `draw_how_to` (the goal and the controls in a few short lines; no page explains them) on a title, `Shake` with `Blip::shaken` for a screen shake. Keep the arcade feel: score up front, fast readable play, space stays dark (`BLIP_NIGHT`).
- The arcade's cabinet is its game page's machine seen from farther (`arcade.js` fitDecks, gameMachine): change the
  game page's monitor or deck and the cabinet follows; starting a game walks the eye up to it (arcadeWalk) and the
  pages cross-fade. Room props (`web/room.js`) are simple CSS solids with SVG textures, kept clear of the machines by
  `test/room.test.mjs`.
- Pixel text at whole-number sizes, 2 or more where it must read on a phone.
- Generate changing details at runtime; PNGs are still images.
- CSS: few, general rules. A one-line rule fits a screen line (`node tools/format_css.mjs <file>` expands
  longer ones). Check a CSS change with `node tools/css_check.mjs`: snapshot before and after and compare
  (nothing should differ); `dead` and `prune` remove declarations that never take effect.
- Comments are brief and factual: measured constants and constraints, not what the next line does.
