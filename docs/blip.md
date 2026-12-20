# The Blip engine

Blip is a small 2D arcade engine in Rust, on [macroquad](https://macroquad.rs). Every game in the Blip Arcade stands
on it. A game keeps its rules, its pictures and its sounds; Blip gives it the rest:

- a canvas of fixed size, scaled to any window or phone, shown through an optional CRT glass;
- drawing, a 5×7 pixel font and the shared look: palette, ink outlines, HUD, banners, end screens;
- pictures, effects and music written as code and made when the game is built;
- score, lives and level, timers, particles, popups and screen shake;
- keys that are the same whatever the player holds: keyboard, gamepad, arcade stick or touch;
- the bridge to the web page (coins, best score) and play with a friend on a second device;
- a bot that playtests the game and measures how much fun it is.

The same code runs in a window while you work and as WebAssembly in the arcade. Building and running are in the
[README](../README.md#build); the module map is on the crate's front page (`cargo doc -p blip --open`).

## 1. A game in five files

| File | What it holds |
|---|---|
| `build.rs` | `blip::build_script!();`, nothing else |
| `src/main.rs` | the state and the loop |
| `src/draw.rs` | how the state looks |
| `src/gfx.rs`, `src/tunes.rs` | the pictures, the effects and the music, made at build time |
| `src/bot.rs` | a bot that plays the game, and the runs it must pass |

The quickest start is a copy of Serpent (`crates/serpent`), the smallest game, renamed. `AGENTS.md` has the
checklist that puts a new game in the arcade.

## 2. The loop

A game is one loop: update by the seconds since the last frame, clear the canvas, draw, wait for the next frame.

```rust
use blip::{window_conf, Blip, BLIP_NIGHT};

fn conf() -> blip::macroquad::window::Conf { window_conf("SERPENT", 480, 540) }

#[blip::macroquad::main(conf)]
async fn main() {
    let mut blip = Blip::new(480, 540);    // the canvas, in game pixels
    let sfx = Sounds::load().await;
    let mut g = Game::new();
    loop {
        g.update(blip.delta_time, &sfx);   // seconds, at most 0.1
        blip.clear(BLIP_NIGHT);
        g.draw(&blip);
        blip.next_frame().await;
    }
}
```

The screens of a game are an enum (`Title`, `Play`, `Dead`, `Over`) with an update and a draw for each. Keep
everything the rules depend on in `Game`; then a bot, a test or a second device can run the same rules.

## 3. Drawing

Coordinates are canvas pixels from the top left; Blip scales the canvas to the screen.

```rust
blip.fill_rect(x, y, w, h, BLIP_RED);
blip.fill_circle(cx, cy, r, BLIP_GOLD);
blip.draw_line(x1, y1, x2, y2, BLIP_CREAM);
blip.draw_texture(&food, x, y, 16.0, 16.0);
blip.draw_text("READY", x, y, 2.0, BLIP_CREAM);     // size: screen pixels per font pixel
blip.draw_centered("GAME OVER", y, 3.0, BLIP_GOLD);
```

`blip::color::with_alpha(BLIP_GOLD, 0.5)` fades a colour.

Use whole-number text sizes, 2 or more where it must read on a phone. For a camera, `set_view_rect` pans and zooms,
`set_view_pivot` turns, and `blip.shaken(&shake, || draw_world())` shakes; `set_offset(0.0, 0.0)` restores the view.

### The blip look

Every game shares one look, so the arcade reads as one place: the palette (`BLIP_INK`, `BLIP_CREAM`, `BLIP_GOLD`,
`BLIP_NIGHT`, …), dark ink outlines on sprites, soft round shadows and one style of box and banner.

```rust
blip.draw_hud(sess.score, sess.lives);              // coin, score, best, hearts
blip.draw_shadow(x, y + 8.0, 14.0);                 // under anything that stands on the ground
blip.draw_message("LEVEL 2", cx, cy, 3.0, BLIP_GOLD, 1.0);
blip.draw_game_over(score, web::high_score(), BLIP_RED, BLIP_GOLD, BLIP_CREAM, ready);
```

## 4. Pictures and sound are code

At build time `build.rs` runs the game's `gfx.rs` and `tunes.rs`. Each returns files by name, and the game embeds
them. Change a number, build again, and the picture or the tune changes.

```rust
// gfx.rs: paint on an RGBA image, outline it in ink, save it.
use blip::{image::Image, look::{rgba, HEART, INK}, Asset};
pub fn generate() -> Vec<Asset> {
    let mut img = Image::new(16, 16);
    img.circle(8.0, 8.0, 6.0, rgba(HEART, 255));
    img.outline(INK);
    vec![("images/food.png", img.encode_png())]
}

// main.rs: load it.
let food = load_png(blip::png!("food"));
```

Effects are short WAVs made the same way (`blip::wav`, and the instruments in `blip::cosy` and `blip::techno`). A game
names them once:

```rust
blip::sounds!(Sounds { eat, game_over, crash = "hit" });   // crash plays hit.wav
blip::play_sfx(&sfx.eat);
```

Helpers the games share: `cosy::held` walks a written line as (when, how long, note), `wav::lay` adds a sound to a
buffer at a time, and `wav::Rng::noise` is the hiss in every hat and snare.

Music is written as notes (`blip::song`): MIDI numbers, one row to a bar, `H` to hold and `R` to rest. It is
rendered to `web/<game>/music/` and loaded while the game plays. Both are packed to about a third (`pack`), the noise 42 dB under the sound:

```rust
let mut music = Jukebox::new("serpent", &["MEADOW", "STROLL", "BURROW"]);
music.play(0);
music.play(blip::tune_from(level, &[4, 7]));   // or a new tune from level 4, and another from 7
```

## 5. Score, lives and time

```rust
let mut sess = Session::new(3).extend_at(10_000, 20_000);  // three lives; a fourth at 10k, then every 20k
sess.add_score(50);
g.state = match sess.lose_life_after(&mut g.wait, 1.5) {  // 1.5 s to the next life, or the game-over wait
    LifeResult::StillAlive => State::Dead,
    LifeResult::GameOver => State::Over,                   // the score has gone to the page
};
```

`Timer` counts down delays and cooldowns (`start`, `tick`, `active`); `Streak` turns a run of hits into a score
multiple; `Fx` draws popups, bursts and rings; `Shake` shakes the screen; `pool_spawn` and `pool_iter` keep many
things of one kind in a fixed array. `blip::math` has the collisions (`rects_overlap`, swept tests) and the random
numbers (`rand_int`, `rand_item`); `blip::vec3` has the vectors for drawing solids.

## 6. Input

Keyboard, gamepad, the cabinet's stick and buttons, touch and the bot all arrive as the same keys, so a game asks only
whether a key is down or was just pressed. Player one moves with the arrows or WASD and has two buttons.

```rust
use blip::input::{key_active, key_pressed, Stick, BLIP_KEY_SPACE};
if Stick::Left.active() { x -= SPEED * dt; }          // held, or a tap shorter than a frame
if key_pressed(BLIP_KEY_SPACE) { fire(); }
```

For a paddle under a finger, `blip.touch(0)` gives the point in canvas pixels.

## 7. The arcade page

```rust
use blip::web;
blip::input::coin_start();   // fire on the title screen: a coin spent, a game started
sess.report();               // game over: the page keeps the best
web::high_score();           // that best, 0 before there is one
web::controls().pick("PRESS SPACE", "PRESS FIRE", "TAP TO START");
```

The cabinet around the game (its marquee, button labels and touch hints) is one entry in `BLIP_GAMES` in
`web/blip_core.js`. Natively these calls do nothing.

## 8. Play with a friend

A game marked `net: true` can be played on two devices in lockstep: both run the same rules on the same inputs.
For that, the rules read input only through `blip::input`, time only through `delta_time` and `Timer`, and
randomness only through macroquad's `rand`; and the update calls `blip::net::mix` once a tick with the state that
matters, so the devices can see that they agree. `AGENTS.md` ("Two devices") has the details.

## 9. A bot that playtests

Each game's `bot.rs` plays it through the same keys a player presses, and lists the runs it must pass:

```rust
pub const PLAYTHROUGHS: &[Playthrough] = &[Playthrough {
    name: "the snake eats food and grows into level 2",
    goals: &[AtLeast("food", 5.0), AtLeast("level", 2.0)],
    ..Playthrough::DEFAULT
}];

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    pad.steer(g.head.x, g.food.x, 0.5).climb(g.head.y, g.food.y, 0.5);
    pad.send();
}
```

`BLIP_BOT=1 cargo run --release -p serpent` plays and prints one `RESULT` line: score, deaths, level and how much fun
the run was. Change one thing, run the same seeds (`BLIP_BOT_SEED`), and compare; `node tools/bot_bench.mjs <game>`
does that over many seeds. The switches are listed atop `crates/blip/src/bot/mod.rs`, the fun measures in
[FUN.md](../crates/blip/src/bot/FUN.md).

## 10. Checks

```sh
cargo test --release -p <game>     # rules
npm run test:playthrough           # every bot run (BLIP_PLAYTHROUGH_GAME=<game> for one)
npm run test:visual                # every game starts and responds in the browser
```
