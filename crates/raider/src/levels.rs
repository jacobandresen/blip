#[derive(Copy, Clone, PartialEq)]
pub enum BossPattern {
    Fan,
    Aimed,
    Sweep,
    Curtain,
}

pub struct BossSpec {
    pub hp: i32,
    pub speed: f32,
    pub fire_min: f32,
    pub fire_max: f32,
    pub dips: bool,
    pub escorts: bool,
    pub patterns: &'static [BossPattern],
}

pub const BOSS_SPECS: [BossSpec; 7] = [
    BossSpec {
        hp: 80,
        speed: 76.0,
        fire_min: 0.48,
        fire_max: 1.00,
        dips: false,
        escorts: false,
        patterns: &[BossPattern::Fan],
    },
    BossSpec {
        hp: 130,
        speed: 84.0,
        fire_min: 0.44,
        fire_max: 0.92,
        dips: false,
        escorts: false,
        patterns: &[BossPattern::Fan],
    },
    BossSpec {
        hp: 190,
        speed: 92.0,
        fire_min: 0.38,
        fire_max: 0.82,
        dips: true,
        escorts: false,
        patterns: &[BossPattern::Fan, BossPattern::Aimed],
    },
    BossSpec {
        hp: 260,
        speed: 100.0,
        fire_min: 0.34,
        fire_max: 0.72,
        dips: true,
        escorts: false,
        patterns: &[BossPattern::Fan, BossPattern::Aimed, BossPattern::Sweep],
    },
    BossSpec {
        hp: 340,
        speed: 109.0,
        fire_min: 0.30,
        fire_max: 0.64,
        dips: true,
        escorts: true,
        patterns: &[BossPattern::Aimed, BossPattern::Sweep],
    },
    BossSpec {
        hp: 430,
        speed: 118.0,
        fire_min: 0.27,
        fire_max: 0.58,
        dips: true,
        escorts: true,
        patterns: &[BossPattern::Sweep, BossPattern::Aimed, BossPattern::Curtain],
    },
    BossSpec {
        hp: 560,
        speed: 132.0,
        fire_min: 0.22,
        fire_max: 0.47,
        dips: true,
        escorts: true,
        patterns: &[BossPattern::Fan, BossPattern::Aimed, BossPattern::Sweep, BossPattern::Curtain],
    },
];

pub const MAX_LEVEL: i32 = BOSS_SPECS.len() as i32;
// Planes downed before the boss. At 60 (+15 a level) the invulnerable bot reached each boss in 54-63 s; 100 (+25)
// (measured 86-97 s) gives a level the length of a real sortie, with room for every kind of formation to show up.
pub const WAVE_KILL_BASE: i32 = 100;
pub const FLIGHT_BONUS: i32 = 50;
pub const MAX_LASERS: usize = 2;

/// Each level's giant, (span, length) in px: longer and wider each time, the last twice the first.
pub const BOSS_SIZES: [(i32, i32); 7] = [(96, 76), (104, 84), (116, 92), (150, 106), (164, 122), (182, 134), (192, 152)];

/// Its guns, (across in half spans from the middle, back from the nose in lengths): along its back, then out on the wings.
pub const BOSS_GUNS: [&[(f32, f32)]; 7] = [
    &[(0.0, 0.06), (0.0, 0.45), (0.0, 0.97)],
    &[(0.0, 0.06), (0.0, 0.50), (0.0, 0.97), (-0.62, 0.41), (0.62, 0.41)],
    &[(0.0, 0.07), (0.0, 0.36), (-0.09, 0.62), (0.09, 0.62), (0.0, 0.98), (-0.62, 0.42), (0.62, 0.42)],
    &[(0.0, 0.06), (0.0, 0.30), (0.0, 0.60), (0.0, 0.97), (-0.36, 0.41), (0.36, 0.41), (-0.72, 0.41), (0.72, 0.41)],
    &[(0.0, 0.07), (0.0, 0.36), (-0.07, 0.60), (0.07, 0.60), (0.0, 0.97), (-0.31, 0.38), (0.31, 0.38), (-0.62, 0.38), (0.62, 0.38)],
    &[(0.0, 0.06), (0.0, 0.28), (0.0, 0.55), (0.0, 0.97), (-0.32, 0.39), (0.32, 0.39), (-0.6, 0.39), (0.6, 0.39), (-0.8, 0.39), (0.8, 0.39)],
    &[(0.0, 0.05), (0.0, 0.97), (-0.62, 0.38), (0.62, 0.38)],
];

pub const BOSS_LASERS: [&[(f32, f32)]; 7] = [&[], &[], &[], &[], &[], &[(0.0, 0.42)], &[(-0.36, 0.38), (0.36, 0.38)]];
