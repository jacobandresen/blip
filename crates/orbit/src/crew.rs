//! The crew: four friends in the shed who call in over the radio. Each stop has a friend's call, a small aim; answer it
//! and they send help for the next stop.

use blip::{BlipColor, BLIP_GOLD, BLIP_HEART, BLIP_LEAF, BLIP_SEA};

use super::levels::STOPS;

/// What a friend asks for on a stop.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Aim {
    /// Shoot down this many whole swirls.
    Swirls(i32),
    /// Hit rocks fewer times than this.
    SpareRocks(i32),
    /// Open this many gates.
    Gates(i32),
    /// Lose no ship.
    KeepShip,
    FullCannon,
}

impl Aim {
    pub fn words(self) -> String {
        match self {
            Self::Swirls(1) => "GET ONE WHOLE SWIRL".into(),
            Self::Swirls(n) => format!("GET {n} WHOLE SWIRLS"),
            Self::SpareRocks(_) => "LEAVE THE ROCKS ALONE".into(),
            Self::Gates(n) => format!("OPEN {n} GATES"),
            Self::KeepShip => "BRING THE SHIP BACK WHOLE".into(),
            Self::FullCannon => "FIRE ONE FULL CANNON".into(),
        }
    }
}

/// What answered calls bring.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Help {
    /// Coffee: a shield that takes one hit.
    Coffee,
    /// The toolbox: a double shot.
    Toolbox,
    /// A spare fuse: a full cannon.
    Fuse,
    /// A blanket: the next wave flies slower.
    Blanket,
}

pub struct Friend { pub name: &'static str, pub help: Help, pub sends: &'static str, pub color: BlipColor }

pub const FRIENDS: [Friend; 4] = [
    Friend { name: "DOT", help: Help::Coffee, sends: "COFFEE: A SHIELD", color: BLIP_GOLD },
    Friend { name: "OTTO", help: Help::Toolbox, sends: "TOOLBOX: DOUBLE SHOT", color: BLIP_HEART },
    Friend { name: "ADA", help: Help::Fuse, sends: "FUSE: FULL CANNON", color: BLIP_SEA },
    Friend { name: "PIP", help: Help::Blanket, sends: "BLANKET: A SLOWER WAVE", color: BLIP_LEAF },
];

pub fn friend(stop: usize) -> &'static Friend { &FRIENDS[stop % FRIENDS.len()] }

/// What has happened on this stop, for its call.
#[derive(Copy, Clone, Default, Debug)]
pub struct Log { pub swirls: i32, pub rocks: i32, pub gates: i32, pub lost: i32, pub full: i32 }

impl Log {
    /// The call's count so far and its goal, for the corner of the screen.
    pub fn progress(&self, stop: usize) -> (i32, i32) {
        match STOPS[stop].aim {
            Aim::Swirls(n) => (self.swirls.min(n), n),
            Aim::SpareRocks(n) => ((n - self.rocks).max(0), n),
            Aim::Gates(n) => (self.gates.min(n), n),
            Aim::KeepShip => ((1 - self.lost).max(0), 1),
            Aim::FullCannon => (self.full.min(1), 1),
        }
    }

    /// Is the call answered, if the stop ended now?
    pub fn answered(&self, stop: usize) -> bool {
        let (n, of) = self.progress(stop);
        if matches!(STOPS[stop].aim, Aim::SpareRocks(_)) { n > 0 } else { n >= of }
    }
}
