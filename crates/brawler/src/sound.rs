//! Effects are generated at build time; what the two fighters sound like is made on the device for each fight (`kit.rs`).

use crate::DRAKE;
use crate::kit::{Kit, Take};
use crate::voice::Cry;

/// A sound the rules ask for. They only name it and the main loop plays it,
/// so a round can be run, and tested, with no audio device.
#[derive(Copy, Clone, PartialEq, Debug)]
pub(crate) enum Sfx {
    /// One of the fight's own: a take of this kind, by this fighter.
    Of(Take, usize),
    Cheer, Roar, Bell, Ko, Projectile, Quake,
    Parry, Counter, Fruit, Tick, Gong, Drums, Smash, Tweet, Win, Lose,
    /// The spirit gauge full, and a super setting off.
    Ready, Super,
    /// The Colosseum's kitten, at a knockout.
    Meow,
}

/// What a sound asks of the ear, which follows two things at once and hears a third as noise: which of the two it is (0 what the
/// bodies do, 1 what is heard of somebody), who goes first, how long it is listened to, and how late it may still come (seconds).
fn claim(s: Sfx) -> (usize, u8, f32, f32) {
    match s {
        Sfx::Ko | Sfx::Super | Sfx::Bell | Sfx::Gong | Sfx::Drums | Sfx::Win | Sfx::Lose | Sfx::Smash => (0, 5, 0.4, 0.0),
        Sfx::Of(Take::Slam | Take::Uzi, _) => (0, 5, 0.4, 0.0),
        Sfx::Parry | Sfx::Counter | Sfx::Projectile | Sfx::Quake | Sfx::Tick => (0, 4, 0.05, 0.0),
        Sfx::Of(Take::Heavy | Take::BigKick | Take::Kick | Take::Jab(_) | Take::Block, _) => (0, 3, 0.05, 0.0),
        Sfx::Of(Take::Fall | Take::Car | Take::BigAir, _) => (0, 2, 0.25, 0.0),
        Sfx::Of(Take::Air | Take::Cloth | Take::Land | Take::Step, _) => (0, 1, 0.12, 0.0),
        // (With the blow, and the cry straight after it.)
        Sfx::Of(Take::Crack, _) => (1, 6, 0.08, 0.0),
        Sfx::Of(Take::Said(Cry::Last), _) => (1, 5, 0.9, 0.5),
        Sfx::Of(Take::Said(Cry::Hurt), _) => (1, 4, 0.5, 0.3),
        Sfx::Of(Take::Said(Cry::Kiai), _) | Sfx::Ready | Sfx::Fruit => (1, 3, 0.45, 0.1),
        Sfx::Of(Take::Said(Cry::Grunt), _) => (1, 2, 0.2, 0.1),
        Sfx::Of(Take::Said(_), _) | Sfx::Tweet => (1, 1, 0.5, 0.0),
        Sfx::Of(Take::Crowd, _) | Sfx::Cheer | Sfx::Roar | Sfx::Meow => (1, 1, 0.9, 1.5),
        Sfx::Of(Take::Around(_) | Take::Bed, _) => (1, 0, 0.9, 6.0),
    }
}

/// What is left of the band while a sound is heard: a blow is louder than any music, and the room goes quiet for a shout. The first
/// tenth of a second is what the ear judges them by (the band is back in a quarter: `main.rs`).
pub(crate) fn hush(s: Sfx) -> f32 {
    match s {
        Sfx::Of(Take::Crack | Take::Heavy | Take::BigKick | Take::Slam, _) | Sfx::Parry | Sfx::Counter => 0.45,
        Sfx::Of(Take::Said(Cry::Kiai), DRAKE) => 0.4,
        Sfx::Of(Take::Kick | Take::Jab(_) | Take::Said(Cry::Kiai | Cry::Last), _) => 0.6,
        _ => 1.0,
    }
}

/// Who is being listened to and for how much longer, and who waits for a turn and how much longer.
#[derive(Default)]
pub(crate) struct Floor { held: [(u8, f32); 2], waiting: Vec<(Sfx, f32, f32)> }

impl Floor {
    /// What is heard, `dt` later, of what is `asked` for and what still waits: one of the bodies' and one of the voices', the first by rank.
    pub(crate) fn give(&mut self, asked: impl IntoIterator<Item = (Sfx, f32)>, dt: f32) -> Vec<(Sfx, f32)> {
        for left in self.held.iter_mut().map(|h| &mut h.1).chain(self.waiting.iter_mut().map(|w| &mut w.2)) { *left -= dt; }
        self.waiting.extend(asked.into_iter().map(|(s, volume)| (s, volume, claim(s).3)));
        self.waiting.sort_by_key(|w| std::cmp::Reverse(claim(w.0).1));
        let (held, mut heard) = (&mut self.held, vec![]);
        self.waiting.retain(|&(s, volume, wait)| {
            let (ear, rank, secs, _) = claim(s);
            // (The place itself, the lowest rank, is heard in a lull of 1.5 s.)
            let free = if rank == 0 { held.iter().all(|h| h.1 < -1.5) } else { held[ear].1 <= 0.0 || rank > held[ear].0 };
            if free { held[ear] = (rank, secs); heard.push((s, volume)); }
            !free && wait > 0.0
        });
        heard
    }
}

/// A different number each call, the same series each run: which take plays, and how loud, without drawing on
/// the game's random numbers (a bot run must repeat).
fn shuffle(n: &std::cell::Cell<u32>) -> u32 {
    let v = n.get().wrapping_add(0x9E37_79B9);
    n.set(v);
    let x = v ^ (v >> 15);
    x.wrapping_mul(0x2C1B_3C6D) >> 8
}

blip::sounds!(
    /// Every effect, loaded once at startup.
    pub(crate) Sounds {
        kit: std::cell::RefCell<Kit> = Default::default(),
        dice: std::cell::Cell<u32> = std::cell::Cell::new(0),
        floor: std::cell::RefCell<Floor> = Default::default(),
        /// The crowd that has been drawn watching every round in silence.
        cheer,
        roar,
        bell,
        ko,
        projectile,
        /// A stamp that shakes the floor.
        quake,
        /// A guard impact: nothing else in the fight rings.
        parry,
        counter,
        fruit,
        /// The menus: a wood block for a step, a gong for a choice.
        tick,
        gong,
        /// The round called, a barrel broken, a head full of birds.
        drums,
        smash,
        tweet,
        /// Looped while a fighter is nearly out.
        heart,
        ready,
        super_blow,
        /// The match decided: played alone, the stage music stopped under it.
        win,
        lose,
        meow,
    }
);

impl Sounds {
    /// A number from 0 to 1, for the ear only.
    pub(crate) fn roll(&self) -> f32 { (shuffle(&self.dice) % 1024) as f32 / 1023.0 }

    /// Play what there is room for of what is `asked` for, `dt` after the last time, and say what that leaves of the band.
    pub(crate) fn hear(&self, asked: impl IntoIterator<Item = (Sfx, f32)>, dt: f32) -> f32 {
        self.floor.borrow_mut().give(asked, dt).into_iter().fold(1.0, |left, (s, volume)| { self.play(s, volume); left.min(hush(s)) })
    }

    /// Play one effect at `volume` (1.0 is as recorded).
    fn play(&self, s: Sfx, volume: f32) {
        // (Two land together, over the music: at 0.7 a heavy kick's peak was 1.6 of all there is.)
        let volume = volume * 0.6;
        let sound = match s {
            Sfx::Of(kind, who) => {
                // No two blows land alike: up to an eighth either way.
                let (roll, loud) = (shuffle(&self.dice), shuffle(&self.dice) % 256);
                return self.kit.borrow().play(kind, who, roll as usize, volume * (0.88 + 0.24 * loud as f32 / 255.0));
            }
            Sfx::Cheer => &self.cheer,
            Sfx::Roar => &self.roar,
            Sfx::Bell => &self.bell,
            Sfx::Ko => &self.ko,
            Sfx::Projectile => &self.projectile,
            Sfx::Quake => &self.quake,
            Sfx::Parry => &self.parry,
            Sfx::Counter => &self.counter,
            Sfx::Fruit => &self.fruit,
            Sfx::Tick => &self.tick,
            Sfx::Gong => &self.gong,
            Sfx::Drums => &self.drums,
            Sfx::Smash => &self.smash,
            Sfx::Tweet => &self.tweet,
            Sfx::Ready => &self.ready,
            Sfx::Super => &self.super_blow,
            Sfx::Win => &self.win,
            Sfx::Lose => &self.lose,
            Sfx::Meow => &self.meow,
        };
        blip::audio::play_sfx_volume(sound, volume);
    }
}
