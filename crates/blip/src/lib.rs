//! Blip: a small 2D arcade engine on [macroquad]. A game keeps its rules, pictures and sounds in its own crate; Blip
//! gives it the rest, and the same code runs in a window and as WebAssembly in the arcade page.
//!
//! # Where things are
//!
//! | Need | Module |
//! |---|---|
//! | The canvas, the frame loop, the camera | [`ctx`] ([`Blip`]) and its drawing methods (`draw`, [`font`]) |
//! | The CRT the canvas is shown through | `glass`, its shaders in `crt` |
//! | Score, lives, level, game over | [`session`] ([`Session`]) |
//! | The high-score table and its initials | `board` |
//! | Keys, whatever the controller | [`input`] |
//! | Delays, cooldowns, blinking | [`timer`] ([`Timer`]) |
//! | Sparks, popups, screen shake | [`fx`] |
//! | Many things of one kind | [`pool`] |
//! | Geometry, collisions, randomness | [`math`]; 3D vectors in [`vec3`] |
//! | Levels drawn as text, and paths on a tile map | [`levels`], [`grid`] |
//! | Opponent AI (`blip-ai`) and CHILL / SHARP / WICKED tiers | [`ai`], [`ai_level`] ([`AiLevel`]) |
//! | The shared look: palette, outlines, lighting, HUD | [`look`], [`color`], [`lit`], `frame`, `hud` |
//! | Playing sounds and music | [`audio`] |
//! | Making pictures at build time | [`image`] |
//! | Making sounds and music at build time | [`wav`](mod@wav), [`song`], [`cosy`], [`techno`] |
//! | The web page: coins, best score, touch | [`web`] |
//! | Play with a friend on two devices | [`net`] |
//! | Playtest bots, specs, and unit-test helpers | [`bot`], [`spec`], [`testing`] |
//!
//! # A game in four files
//!
//! - `build.rs` is `blip::build_script!();`: at build time it runs `src/gfx.rs` (pictures) and `src/tunes.rs`
//!   (effects and music), and [`png!`] and [`sound!`] embed what they made.
//! - `main.rs` holds the state and the loop: update by [`Blip::delta_time`], clear, draw, [`Blip::next_frame`].
//! - `draw.rs` draws the state; `bot.rs` plays the game through the same keys a player presses.

#![warn(missing_docs)]

// Generating pictures and sounds: what each game's gfx.rs and tunes.rs build on.
pub mod cosy;
mod glyphs;
pub mod image;
pub mod look;
pub mod pack;
pub mod song;
pub mod techno;
pub mod wav;

pub use glyphs::text_width;

/// A picture its build script made (see `build_assets`), built into the game.
#[macro_export]
macro_rules! png {
    ($name:expr) => {
        (include_bytes!(concat!(env!("OUT_DIR"), "/assets/images/", $name, ".png")) as &[u8])
    };
}

/// An effect its build script made, built into the game packed (see [`pack`]).
#[macro_export]
macro_rules! wav {
    ($name:expr) => {
        (include_bytes!(concat!(env!("OUT_DIR"), "/assets/sounds/", $name, ".blp")) as &[u8])
    };
}

/// An effect its build script made, loaded and ready to play: `blip::sound!("eat")`, in an async fn.
#[macro_export]
macro_rules! sound {
    ($name:expr) => {
        $crate::audio::load_sound($crate::wav!($name)).await
    };
}

/// A game's effects, named once: the struct and its async `load`. A field plays the sound of its own name, the one
/// after `=`, or holds what a `: Type = expression` makes (takes, say):
/// `blip::sounds!(Sounds { eat, kill = "defeated", hits: [BlipSound; 2] = [sound!("hit"), sound!("hit2")] });`
/// then `let sfx = Sounds::load().await;`. Doc comments and a visibility (`pub(crate) Sounds`) carry over.
#[macro_export]
macro_rules! sounds {
    ($(#[$doc:meta])* $vis:vis $name:ident { $($(#[$meta:meta])* $field:ident $(= $file:literal)? $(: $ty:ty = $init:expr)?),* $(,)? }) => {
        $(#[$doc])*
        #[cfg_attr(test, derive(Default))] // silence, for tests
        $vis struct $name { $($(#[$meta])* $vis $field: $crate::sounds!(@type $($ty)?)),* }
        impl $name {
            $vis async fn load() -> Self {
                Self { $($field: $crate::sounds!(@load $field $(init $init)? $(file $file)?)),* }
            }
        }
    };
    (@type $ty:ty) => { $ty };
    (@type) => { $crate::BlipSound };
    (@load $field:ident init $init:expr) => { $init };
    (@load $field:ident file $file:literal) => { $crate::sound!($file) };
    (@load $field:ident) => { $crate::sound!(stringify!($field)) };
}

/// A generated picture (PNG) or sound (WAV): its name, as [`png!`] and [`sound!`] take it, and its bytes.
pub type Asset = (String, Vec<u8>);

/// Generated files listed by name: `blip::assets([("eat", eat_sfx()), ("lost", lost_sfx())])`.
pub fn assets<N: Into<String>>(list: impl IntoIterator<Item = (N, Vec<u8>)>) -> Vec<Asset> {
    list.into_iter().map(|(name, bytes)| (name.into(), bytes)).collect()
}

/// A game's whole build script (`blip::build_script!();`): its pictures (src/gfx.rs) and its effects and music
/// (src/tunes.rs) become its assets, through `build_assets`. `blip::build_script!("art")` also rebuilds them when
/// the files under `art` change.
#[macro_export]
macro_rules! build_script {
    ($($watch:literal),*) => {
        #[path = "src/gfx.rs"]
        mod gfx;
        #[path = "src/tunes.rs"]
        mod tunes;

        fn main() {
            for path in ["src/gfx.rs", "src/tunes.rs" $(, $watch)*] {
                println!("cargo:rerun-if-changed={path}");
            }
            $crate::build_assets(gfx::generate(), tunes::sounds(), tunes::music());
        }
    };
}

/// A game's whole start (`blip::game!("SERPENT", WIN_W, WIN_H, run_game);`): its window, its bot's playthroughs
/// (`bot::PLAYTHROUGHS`), and `run_game(blip)`, the async function that loads the game and loops for ever.
#[macro_export]
macro_rules! game {
    ($title:literal, $width:expr, $height:expr, $run:path) => {
        fn conf() -> $crate::macroquad::window::Conf { $crate::window_conf($title, $width, $height) }

        #[$crate::macroquad::main(conf)]
        async fn main() {
            $crate::bot::playthroughs(bot::PLAYTHROUGHS);
            $run($crate::Blip::new($width, $height)).await;
        }
    };
}

/// A game's build script: the pictures and effects go to OUT_DIR/assets for the
/// game to embed, and the music to `web/<game>/music`, beside the game's page,
/// for it to load while it plays. Sounds (`.wav`) are written packed, as `.blp`.
pub fn build_assets(pictures: Vec<Asset>, sounds: Vec<Asset>, music: Vec<Asset>) {
    use std::{env, fs, path::PathBuf};
    let var = |name| env::var(name).expect(name);
    let out = PathBuf::from(var("OUT_DIR")).join("assets");
    let web = PathBuf::from(var("CARGO_MANIFEST_DIR")).join("../../web").join(var("CARGO_PKG_NAME"));
    // Writes each file as `folder/NAME.ext` and says where they went.
    let write_all = |folder: PathBuf, ext: &str, files: Vec<Asset>| -> Vec<PathBuf> {
        fs::create_dir_all(&folder).expect("make the folder");
        // Each file on a thread of its own: packing is the slow part.
        std::thread::scope(|s| {
            let writers: Vec<_> = files.into_iter().map(|(name, bytes)| {
                let path = folder.join(name).with_extension(ext);
                s.spawn(move || {
                    fs::write(&path, if ext == "blp" { pack::pack(&bytes) } else { bytes }).expect("write the file");
                    path
                })
            }).collect();
            writers.into_iter().map(|w| w.join().expect("write the file")).collect()
        })
    };
    write_all(out.join("images"), "png", pictures);
    write_all(out.join("sounds"), "blp", sounds);
    // The folder ends up holding exactly the music the game makes now; emptied first, a game played from this checkout
    // was silent while it built.
    let made = write_all(web.join("music"), "blp", music);
    for old in fs::read_dir(web.join("music")).into_iter().flatten().flatten().map(|f| f.path()).filter(|f| !made.contains(f)) {
        fs::remove_file(old).expect("remove old music");
    }
}

/// Items that need the game engine (macroquad); a build script builds without them.
macro_rules! engine {
    ($($item:item)*) => { $(#[cfg(feature = "engine")] $item)* };
}

pub mod math;
pub mod vec3;

engine! {
    /// May a second player join on this device? Only as the other half of a match (Play with a friend, or its record
    /// and replay) and in a bot run; two players at one screen are gone.
    pub fn two_players_allowed() -> bool {
        net::active() || bot::active() || testing::clock().is_some()
    }

    /// Is the frame being drawn one that is never shown: a playtest's (`bot::unseen`), or a tick that a match behind the
    /// clock catches up with? It is drawn onto one pixel; a game whose drawing draws no random numbers can leave it out.
    /// (Drawn in full, a slow device in a Brawler match lost three quarters of its time to them.)
    pub fn unseen() -> bool { bot::unseen() || net::due() }

    mod ai_level;
    pub mod audio;
    mod board;
    pub mod bot;
    pub mod color;
    pub mod ctx;
    mod crt;
    mod hud;
    mod draw;
    mod frame;
    mod glass;
    pub mod font;
    pub mod fx;
    pub mod grid;
    pub mod input;
    pub mod levels;
    pub mod lit;
    pub mod net;
    pub mod pool;
    pub mod session;
    #[cfg(target_os = "linux")]
    pub mod play;
    pub mod spec;
    pub mod testing;
    pub mod timer;
    pub mod web;

    pub use ai_level::{ai_level, AiLevel};
    pub use audio::{
        play_alert, tune_from, play_ambient, play_sfx, play_sfx_volume, play_streak, stop_alert, stop_ambient,
        BlipSound, Jukebox, LateSound, LoopVoice, Stems,
    };
    pub use color::{
        blend, hsv, shade, with_alpha, BLIP_BLACK, BLIP_BLUE, BLIP_CREAM, BLIP_CYAN, BLIP_DUSK, BLIP_GOLD, BLIP_GRAY,
        BLIP_GREEN, BLIP_HEART, BLIP_INK, BLIP_LEAF, BLIP_NIGHT, BLIP_ORANGE, BLIP_PLUM, BLIP_RED,
        BLIP_SEA, BLIP_SHADOW, BLIP_WHITE, BLIP_YELLOW,
    };
    pub use ctx::{window_conf, Blip};
    pub use draw::{load_png, load_png_shrunk, load_png_smooth, load_tile, SheetPoint};
    pub use fx::{draw_fireworks, EffectParticle, EffectParticles, Fx, Shake};
    pub use math::{
        angle_diff, clamp, distance, ease_out_cubic, frame_starts, lerp, rand_int, rand_item, rand_range_f32,
        rects_overlap, scatter, segment_circle_overlap, segment_rect_overlap, smoothstep01, spool, sweep_hits,
        swept_from, wrap,
    };
    pub use pool::{pool_iter, pool_iter_mut, pool_spawn, Pooled};
    pub use session::{Continue, LifeResult, Session, Streak, GAME_OVER_MIN_WAIT};
    pub use timer::{blink, blink_at, now, Timer};

    /// Thinking for opponents and bots (the blip-ai library).
    pub use blip_ai as ai;
    /// macroquad's colour, as the games name it.
    pub use macroquad::color::Color as BlipColor;
    /// macroquad re-export for the few items games call directly.
    pub use macroquad;
}
