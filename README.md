# Blip Arcade

Fourteen arcade games in the browser, written in Rust on the small `blip` engine and compiled to WebAssembly.

**[Play →](https://jacobandresen.github.io/blip/)** · [Home Screen](https://jacobandresen.github.io/blip/home.html) · [Play with a friend](https://jacobandresen.github.io/blip/lobby.html) · [Manual](https://jacobandresen.github.io/blip/book/) · [API](https://jacobandresen.github.io/blip/api.html) · **[Contribute](CONTRIBUTING.md)**

[![The Blip arcade: Rally between Rounds and Bouncer, the manual in its holder on the top bar](docs/screenshots/arcade-front.png)](https://jacobandresen.github.io/blip/)

## Games

| Game | What it is |
|---|---|
| [Rally](https://jacobandresen.github.io/blip/rally/) | Table tennis, one or two players |
| [Serpent](https://jacobandresen.github.io/blip/serpent/) | A snake that grows through a maze |
| [Adder](https://jacobandresen.github.io/blip/adder/) | Vipers in a pit, up to six, two humans |
| [Bouncer](https://jacobandresen.github.io/blip/bouncer/) | Bricks, pickups and multi-ball |
| [Defender](https://jacobandresen.github.io/blip/defender/) | Alien formations and motherships |
| [Meteors](https://jacobandresen.github.io/blip/meteors/) | Thrust and shoot through asteroids |
| [Raider](https://jacobandresen.github.io/blip/raider/) | A carrier-launched fighter sweep: aces, bosses and a wingman in formation |
| [Brawler](https://jacobandresen.github.io/blip/brawler/) | Fourteen fighters with three tricks each, a thirteen-match ladder, training |
| [Bubbler](https://jacobandresen.github.io/blip/bubbler/) | Trap monsters in bubbles, one or two players |
| [Warlock](https://jacobandresen.github.io/blip/warlock/) | A maze shooter in candlelit cellars |
| [Rounds](https://jacobandresen.github.io/blip/rounds/) | A paper round on a cargo bike, a week of weather |
| [Kubo](https://jacobandresen.github.io/blip/kubo/) | Hop a staircase of cubes and light every one |
| [Coast](https://jacobandresen.github.io/blip/coast/) | Race the clock on a summer road trip, left or right at every fork |
| [Orbit](https://jacobandresen.github.io/blip/orbit/) | Fly the rim of a tunnel of stars, a hundred light-hours home on one coin |

**Want to add one?** Suggest a [game tribute](https://github.com/jacobandresen/blip/issues/new?template=game_tribute.md), pick up an [open issue](https://github.com/jacobandresen/blip/issues), or make a game: [CONTRIBUTING.md](CONTRIBUTING.md) shows how, by hand or with a coding agent.

The arcade is a room of cabinets: insert a coin and play. The Home Screen is the same games as phone apps, free to play. Best scores stay in your browser.

## Play with a friend

Nine games (**Adder**, **Brawler**, **Bubbler**, **Kubo**, **Orbit**, **Raider**, **Rally**, **Rounds**, and **Warlock**) can be played with a friend on two devices via [blip-net](https://github.com/jacobandresen/blip-net). Open a game, tap **Play with a friend** → **Start a game** to get a 4-letter code, and your friend enters it in the game or on the [Lobby page](https://jacobandresen.github.io/blip/lobby.html) — works across different networks and guest Wi-Fi over public WebRTC servers, with no account or custom backend. If WebRTC servers aren't reachable, Blip automatically offers **Blip-Beep** (offline audio pairing on the same Wi-Fi).

[![Rally lobby showing a 4-letter code to share with a friend](docs/screenshots/play-with-a-friend.png)](https://jacobandresen.github.io/blip/lobby.html)

## The manual

Lift the manual from its holder on the top bar. It covers how to play each game, the history of the game it pays tribute to (the people, the studios and a few true stories, with sources and freely licensed photographs), and how to make a game of your own with Blip, by hand or with a coding agent.

[![The manual open at Rally's chapter: the story of Pong](docs/screenshots/manual.png)](https://jacobandresen.github.io/blip/history.html)

Its chapters are plain pages in `web/` (`controls.html`, `games.html`, `history.html`, `make.html`, `about.html`); the arcade sets them as a book and the Home Screen's Guide reads the same text.

## Build

```sh
cargo run --release -p rally              # play natively
rustup target add wasm32-unknown-unknown  # once
npm install                               # once, for the tests
npm run build:web                         # every game to web/<game>/
node tools/serve_web.mjs                  # serve web/ locally
```

[docs/blip.md](docs/blip.md) explains the engine; [AGENTS.md](AGENTS.md) covers layout, tests and conventions.

## Test

```sh
cargo test --release   # Rust rules and engine
npm test               # fast unit tests
```

The browser suites, the bots' playthroughs and the fun report are in [AGENTS.md](AGENTS.md#tests).

## Deploy

A push to `main` publishes `web/` to GitHub Pages. Each pull request gets a preview at `pr-preview/pr-<number>/`.

## Contributing

New games, fixes and better words are welcome: [CONTRIBUTING.md](CONTRIBUTING.md) lists the ways to help, from a
bug report to a whole new tribute.
