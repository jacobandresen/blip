//! What the game tells a player in passing: a tip on the billing before each fight, and after a lost one what to do
//! about whatever hurt most.

use super::*;

/// One for each fight up the ladder: the guard and the gauge first, and the last two about who is waiting there.
const TIPS: [&str; RUNGS] = [
    "HOLD AWAY FROM THEM TO GUARD",
    "CHANGE YOUR BLOWS TO FILL THE BLUE BAR",
    "BLUE BAR FULL? PUNCH AND KICK TOGETHER",
    "GUARD CROUCHING AGAINST SWEEPS",
    "TAP TOWARD THEM TO TURN A BLOW ASIDE",
    "DOWN AND PUNCH MEETS WHOEVER JUMPS IN",
    "HIT THEM ONCE MORE ON THE WAY DOWN",
    "THEY ONLY GUARD? PUNCH UP CLOSE THROWS",
    "THE WALL THROWS THEM BACK TO YOU",
    "STRIKE WHEN THEY MISS, NOT BEFORE",
    "LOW KICK THREE TIMES: A SPINNING KICK",
    "BE IN THE AIR WHEN THE GIANT LANDS",
    "CROUCH UNDER THE LASER",
];

pub(crate) fn tip(fight: usize) -> &'static str { TIPS[fight % RUNGS] }

/// The ways to be hurt that have different answers.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Harm { Low, High, Any, Throw, Bolt }

/// How a blow that landed could have been stopped.
pub(crate) fn harm_of(f: &Fighter) -> Harm {
    if unblockable(f) { return Harm::Throw; }
    match f.scaled(move_data(f.mv)).level { Level::Low => Harm::Low, Level::Overhead => Harm::High, Level::Mid => Harm::Any }
}

/// What to do next time, for the damage taken in a fight by each kind of harm.
pub(crate) fn advice(taken: &[i32; 5]) -> &'static str {
    let worst = (0..taken.len()).max_by_key(|&k| taken[k]).unwrap_or(0);
    [
        "LOW BLOWS GOT YOU: GUARD CROUCHING",
        "HIGH BLOWS GOT YOU: GUARD STANDING",
        "HOLD AWAY FROM THEM TO GUARD",
        "THROWS GOT YOU: JUMP, OR STRIKE FIRST",
        "BOLTS GOT YOU: JUMP OVER THEM",
    ][worst]
}
