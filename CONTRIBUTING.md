# Contributing to Blip

Blip is an arcade of small tribute games, and there is room for more: new games, new ideas for the ones here, fixes,
better words in the manual. You do not need to know Rust to help, and many of the games here were made in
conversation with a coding agent.

## Ways to help

| You have… | Do this |
|---|---|
| Five minutes | **Play** a game at [jacobandresen.github.io/blip](https://jacobandresen.github.io/blip/) and [report a bug](https://github.com/jacobandresen/blip/issues/new?template=bug_report.md) or something that was not fun. |
| A favourite old game | **Suggest a tribute**: [open a game tribute issue](https://github.com/jacobandresen/blip/issues/new?template=game_tribute.md) with its own name and what it adds. |
| An evening | **Pick up an issue**: the [open issues](https://github.com/jacobandresen/blip/issues), especially those labelled [`good first issue`](https://github.com/jacobandresen/blip/issues?q=is%3Aopen+label%3A%22good+first+issue%22) or [`game tribute`](https://github.com/jacobandresen/blip/issues?q=is%3Aopen+label%3A%22game+tribute%22). |
| A weekend | **Make a game**: copy the smallest similar game and follow [A new game](AGENTS.md#a-new-game). |
| A good eye for words | **Improve the manual**: `web/games.html`, `history.html` and `make.html` (sources and freely licensed photos welcome). |

## Start in four commands

```sh
cargo run --release -p serpent            # play a game natively
rustup target add wasm32-unknown-unknown  # once
npm install && npm run build:web          # every game for the web
node tools/serve_web.mjs                  # the arcade at localhost
```

[AGENTS.md](AGENTS.md) is the map: where things live, the conventions, the tests and the playtest bots. It is written
for coding agents and people alike, so you can hand it to Claude Code or Codex and describe the game you want.

## Tributes, not copies

Every game here is a tribute to a classic, never a reproduction:

- Write mechanics, art and sound from scratch; never copy proprietary code, graphics or audio.
- Give it a name of its own: Rally, not Pong; Serpent, not Snake; Kubo, not Q\*bert.
- Add something of your own beyond the original, and design its levels, rules and scoring yourself.
- In words too: say "a tribute to" the original; never present the game as the original.

## What a pull request needs

- The narrowest tests while you work, then the wider ones for shared code
  ([Tests](AGENTS.md#tests)): `cargo test --release -p <game>`, `npm test`, and `npm run test:web` for web changes.
- A game's bot playthroughs pass (`npm run test:playthrough`). CI also plays every changed game before and after
  the change and fails a pull request that makes a game measurably less fun (`node tools/fun_report.mjs`,
  [how fun is measured](crates/blip/src/bot/FUN.md)).
- Generated files regenerated, not edited (listed in [AGENTS.md](AGENTS.md#generated-files)).
- Every pull request gets a playable preview at `pr-preview/pr-<number>/`.

Questions are welcome as issues too.
