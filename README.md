# Blip Arcade

An 80s arcade hall with thirteen games in the browser, written in Rust on the small `blip` engine and compiled to WebAssembly.

**[Play →](https://jacobandresen.github.io/blip/)** · [All Games](https://jacobandresen.github.io/blip/games/) · [How the AI Works](https://jacobandresen.github.io/blip/ai/) · [Home Screen](https://jacobandresen.github.io/blip/home.html) · [Play with a friend](https://jacobandresen.github.io/blip/lobby.html) · [Rules](https://github.com/jacobandresen/blip-spec) · **[Contribute](CONTRIBUTING.md)**

[![The Blip arcade: Rally between Orbit and Bouncer, under a neon sign](docs/screenshots/arcade-front.png)](https://jacobandresen.github.io/blip/)

## Games

| Game | What it is |
|---|---|
| [Rally](https://jacobandresen.github.io/blip/rally/) | Table tennis, one or two players |
| [Serpent](https://jacobandresen.github.io/blip/serpent/) | A snake that grows in a meadow, and a golden mouse to chase |
| [Adder](https://jacobandresen.github.io/blip/adder/) | Vipers in a pit, up to six, two humans, and eggs to race for |
| [Bouncer](https://jacobandresen.github.io/blip/bouncer/) | Bricks, pickups, multi-ball and a bell behind the wall |
| [Defender](https://jacobandresen.github.io/blip/defender/) | Alien formations and motherships, and a lance for a steady aim |
| [Meteors](https://jacobandresen.github.io/blip/meteors/) | Thrust and shoot through asteroids, and gather crystals in a row |
| [Raider](https://jacobandresen.github.io/blip/raider/) | A carrier-launched fighter sweep: aces, bosses, medals and a wingman in formation |
| [Brawler](https://jacobandresen.github.io/blip/brawler/) | Ten fighters with three tricks and a super each, nine fights to the title, survival, training |
| [Bubbler](https://jacobandresen.github.io/blip/bubbler/) | Trap monsters in bubbles and catch the letters of BLIP, one or two players |
| [Warlock](https://jacobandresen.github.io/blip/warlock/) | A maze shooter in candlelit cellars |
| [Kubo](https://jacobandresen.github.io/blip/kubo/) | Hop a staircase of cubes and light every one |
| [Coast](https://jacobandresen.github.io/blip/coast/) | Race the clock on a summer road trip, left or right at every fork |
| [Orbit](https://jacobandresen.github.io/blip/orbit/) | Fly the rim of a tunnel of stars, a hundred light-hours home on one coin, with shooting stars to catch |

The arcade is a neon-lit hall of cabinets: insert a coin and play. The Home Screen is the same games as phone apps, free to play. A good score puts your three initials in the game's high-score table, which stays in your browser.

## Play with a friend

Eight games (**Adder**, **Brawler**, **Bubbler**, **Kubo**, **Orbit**, **Raider**, **Rally**, and **Warlock**) can be played with a friend on two devices via [blip-net](https://github.com/jacobandresen/blip-net). Open a game, tap **Play with a friend** → **Start a game** to get a 4-letter code, and your friend enters it in the game or on the [Lobby page](https://jacobandresen.github.io/blip/lobby.html) — works across different networks and guest Wi-Fi over public WebRTC servers, with no account or custom backend. If WebRTC servers aren't reachable, Blip automatically offers **Blip-Beep** (offline audio pairing on the same Wi-Fi).

[![Rally lobby showing a 4-letter code to share with a friend](docs/screenshots/play-with-a-friend.png)](https://jacobandresen.github.io/blip/lobby.html)

## Build

```sh
cargo run --release -p rally              # play natively
rustup target add wasm32-unknown-unknown  # once
npm install                               # once, for the tests
npm run build:web                         # every game to web/<game>/
node tools/serve_web.mjs                  # serve web/ locally
```

[AGENTS.md](AGENTS.md) covers layout, tests and conventions. What each game does is written in
[blip-spec](https://github.com/jacobandresen/blip-spec), and the tests hold the games to it.

## Test

```sh
cargo test --profile fast   # Rust rules and engine
npm test               # fast unit tests
```

The first Rust run downloads the games' rules from [blip-spec](https://github.com/jacobandresen/blip-spec) and the AI library from [blip-ai](https://github.com/jacobandresen/blip-ai) (needs git and a connection); set `BLIP_SPEC` or `BLIP_AI` to a checkout's absolute path to use local copies instead.

The browser suites, the bots' playthroughs and the fun report are in [AGENTS.md](AGENTS.md#tests).

## Deploy

A push to `main` publishes `web/` to GitHub Pages. Each pull request gets a preview at `pr-preview/pr-<number>/`.

## Credits

Brawler's fighters strike with recorded motion, fitted to their bodies ([every file by name](crates/brawler/CREDITS.md)): from the
[CMU Graphics Lab Motion Capture Database](http://mocap.cs.cmu.edu) (created with funding from NSF EIA-0196217) and
"Male2" of the [Open Motion Project](https://accad.osu.edu/research/motion-lab/mocap-system-and-data) by ACCAD, The Ohio
State University ([CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)). Their bodies are made from
[MakeHuman](http://www.makehumancommunity.org)'s public domain (CC0) assets.
