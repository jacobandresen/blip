//! The stages: the new idea each brings and its dangers. levels.md draws their boards. Each stage adds one kind of cube
//! on its own before the mixes (issue #64).
//!
//! A map's rows are the board's rows, top to bottom; a hop goes one row up or down and one character left or right,
//! so neighbouring cubes sit two characters apart.

use std::sync::LazyLock;

use blip::levels::Level;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Follows the hero's own hops, a beat behind.
    Shadow,
    /// Drops on the top and bounces down, its pips counting the hops it has left.
    Dice,
    /// A slow moth that turns lit cubes off; harmless, and shooed for points.
    Dimmer,
    /// Flickers onto a cube for a second, then bites for a few.
    Glitch,
    /// Shows its line across the board, then streaks down it.
    Comet,
}

/// A danger a stage sends: its first after `first` seconds, then another `every` seconds after one is gone.
#[derive(Copy, Clone, Debug)]
pub struct Foe {
    pub kind: Kind,
    pub first: f32,
    pub every: f32,
}

const fn foe(kind: Kind, first: f32, every: f32) -> Foe { Foe { kind, first, every } }

pub struct Stage {
    /// The new idea, said in a line on the stage card.
    pub tip: &'static str,
    pub foes: &'static [Foe],
    /// A bonus round: no dangers and no lives to lose, a clock instead (main.rs BONUS_SECS).
    pub bonus: bool,
}

use Kind::*;

const fn stage(tip: &'static str, foes: &'static [Foe]) -> Stage { Stage { tip, foes, bonus: false } }

/// The boards, a stage each.
pub static BOARDS: LazyLock<Vec<Level>> = LazyLock::new(|| blip::levels!());

pub const STAGES: &[Stage] = &[
    stage("HOP ON EVERY CUBE TO LIGHT IT", &[]),
    stage("A LAMP LIGHTS ITS NEIGHBOURS", &[foe(Dice, 6.0, 7.0)]),
    stage("CRACKED CUBES TAKE TWO HOPS", &[foe(Dice, 8.0, 8.0), foe(Dimmer, 14.0, 12.0)]),
    stage("A SWITCH TURNS ITS ROW OFF", &[foe(Dimmer, 10.0, 12.0), foe(Shadow, 7.0, 6.0)]),
    stage("SPRINGS JUMP TWO CUBES ON", &[foe(Dice, 7.0, 8.0), foe(Glitch, 12.0, 6.0)]),
    Stage { tip: "BONUS: LIGHT THEM ALL IN 15 SECONDS", foes: &[], bonus: true },
    stage("EVERYTHING AT ONCE", &[foe(Dice, 6.0, 6.0), foe(Shadow, 10.0, 6.0), foe(Dimmer, 16.0, 12.0)]),
    stage("MIND THE WAIST", &[foe(Dice, 6.0, 6.0), foe(Glitch, 9.0, 5.0), foe(Dimmer, 15.0, 11.0)]),
    stage("LAMPS AND SPRINGS", &[foe(Shadow, 6.0, 5.0), foe(Dice, 8.0, 6.0), foe(Glitch, 12.0, 5.0)]),
    stage("TWO TOPS, ONE BOARD", &[foe(Dice, 5.0, 5.0), foe(Shadow, 8.0, 5.0), foe(Dimmer, 12.0, 10.0), foe(Glitch, 14.0, 6.0)]),
    stage("COMETS SHOW THEIR LINE FIRST", &[foe(Dice, 5.0, 6.0), foe(Comet, 8.0, 7.0), foe(Dimmer, 12.0, 10.0)]),
    stage("ONE LAMP LIGHTS THE NEXT", &[foe(Dimmer, 6.0, 8.0), foe(Glitch, 9.0, 5.0), foe(Dice, 11.0, 7.0)]),
    stage("SPRING TO SPRING", &[foe(Shadow, 6.0, 5.0), foe(Glitch, 8.0, 5.0), foe(Dice, 12.0, 6.0)]),
    stage("THE WHOLE BAG OF TRICKS", &[foe(Dice, 4.0, 5.0), foe(Shadow, 7.0, 5.0), foe(Dimmer, 10.0, 9.0), foe(Glitch, 12.0, 5.0), foe(Comet, 15.0, 8.0)]),
];

/// After the last stage the mixes come round again, from here, a little faster each lap.
pub const LOOP_FROM: usize = 5;
/// Each lap after the first speeds the dangers by this share.
pub const LAP_SPEEDUP: f32 = 0.15;

/// The stage played at stage number `n` (from 1), and the lap it is on (0 the first time through).
pub fn stage_at(n: i32) -> (usize, i32) {
    let i = (n.max(1) - 1) as usize;
    if i < STAGES.len() { return (i, 0); }
    let span = STAGES.len() - LOOP_FROM;
    let k = i - STAGES.len();
    (LOOP_FROM + k % span, 1 + (k / span) as i32)
}

/// The tune for each stretch of stages: from these stage numbers on (main.rs Game::track).
pub const TUNE_FROM: [i32; 3] = [1, 4, 7];
