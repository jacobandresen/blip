//! The journey: eight stops on the way home, three waves each, every stop adding one idea.

use super::crew::Aim;

pub const WAVES_PER_STOP: usize = 3;
pub const WAVES: usize = STOPS.len() * WAVES_PER_STOP;

/// The flights a swirl can take from its entry to the middle (swirl.rs `along`).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Path { Spiral, Loop, Eight, Edge }

/// What a stop adds to the swirls.
pub struct Stop {
    pub name: &'static str,
    /// The tempo of its music (tunes.rs), which the swirls, dives and shots keep.
    pub bpm: f32,
    /// What is new here, said as the first wave begins.
    pub hint: &'static str,
    pub aim: Aim,
    /// Seconds between rocks and between gates; 0 for none.
    pub rocks: f32,
    pub gates: f32,
    /// Swirls come as two halves, mirrored.
    pub mirror: bool,
    /// Swirls come two at a time.
    pub pairs: bool,
    /// The ring draws in as the wave goes on.
    pub narrow: bool,
    /// Dust hides the middle.
    pub dust: bool,
    pub paths: [Path; 4],
}

const PLAIN: Stop = Stop { name: "", bpm: 120.0, hint: "", aim: Aim::Swirls(1), rocks: 0.0, gates: 0.0, mirror: false, pairs: false,
    narrow: false, dust: false, paths: [Path::Spiral, Path::Loop, Path::Spiral, Path::Eight] };

pub const STOPS: [Stop; 8] = [
    Stop { name: "THE LAST LAMP", bpm: 124.0, hint: "SHOOT DOWN THE SWIRLS", aim: Aim::Swirls(1), ..PLAIN },
    Stop { name: "GRAVEL PIT", bpm: 126.0, hint: "ROCKS: GO ROUND THEM", aim: Aim::SpareRocks(6), rocks: 4.2,
        paths: [Path::Loop, Path::Edge, Path::Spiral, Path::Eight], ..PLAIN },
    Stop { name: "TOLL GATE", bpm: 128.0, hint: "SHOOT A POST, OPEN THE GATE", aim: Aim::Gates(3), gates: 5.0,
        paths: [Path::Spiral, Path::Eight, Path::Edge, Path::Loop], ..PLAIN },
    Stop { name: "MIRROR LAKE", bpm: 122.0, hint: "EVERY SWIRL HAS A TWIN", aim: Aim::KeepShip, mirror: true, rocks: 7.0,
        paths: [Path::Eight, Path::Spiral, Path::Edge, Path::Loop], ..PLAIN },
    Stop { name: "THE NARROWS", bpm: 130.0, hint: "THE RING DRAWS IN", aim: Aim::FullCannon, narrow: true, gates: 8.0,
        paths: [Path::Spiral, Path::Loop, Path::Eight, Path::Spiral], ..PLAIN },
    Stop { name: "DUST ROAD", bpm: 120.0, hint: "WATCH THE DUST GLOW", aim: Aim::Swirls(3), dust: true, rocks: 6.0,
        paths: [Path::Loop, Path::Spiral, Path::Edge, Path::Eight], ..PLAIN },
    Stop { name: "ROUNDABOUT", bpm: 132.0, hint: "TWO SWIRLS AT ONCE", aim: Aim::KeepShip, pairs: true, gates: 7.0,
        paths: [Path::Spiral, Path::Eight, Path::Loop, Path::Edge], ..PLAIN },
    Stop { name: "HOME", bpm: 136.0, hint: "THE LIGHT IS ON IN THE SHED", aim: Aim::Gates(3), pairs: true, mirror: true, rocks: 7.0,
        gates: 6.0, paths: [Path::Edge, Path::Spiral, Path::Eight, Path::Loop], ..PLAIN },
];

/// Swirls in a wave and ships in a swirl.
pub const SWIRLS: usize = 4;
pub const PER_SWIRL: usize = 8;
pub const PER_WAVE: usize = SWIRLS * PER_SWIRL;

/// How hard wave `w` (from 0) presses.
#[derive(Copy, Clone, Debug)]
pub struct Press {
    /// How fast everything flies.
    pub speed: f32,
    /// Seconds between dives, and how many dive together.
    pub dive_every: f32,
    pub divers: usize,
    /// Enemy shots in the air at once.
    pub shots: usize,
    /// Swirls fire as they come in.
    pub entry_fire: bool,
}

pub fn press(w: usize) -> Press {
    let k = (w as f32 / (WAVES - 1) as f32).min(1.0);
    Press {
        speed: 0.92 + 0.42 * k,
        dive_every: (2.5 - 1.1 * k) * blip::ai_level().pick(4.0 / 3.0, 1.0, 0.75),
        divers: 1 + (k * 2.4) as usize,
        shots: 2 + (k * 5.0) as usize,
        // The first wave holds its fire on the way in, to learn the ring by.
        entry_fire: w > 0,
    }
}
