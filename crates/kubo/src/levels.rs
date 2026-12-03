//! The stages, authored: each board drawn as it looks on screen, the new idea it brings and its dangers. Each stage
//! adds one kind of cube on its own before the mixes (issue #64).
//!
//! A map's rows are the board's rows, top to bottom; a hop goes one row up or down and one character left or right,
//! so neighbouring cubes sit two characters apart. `o` is a plain cube, `@` the plain cube the heroes start on,
//! `L` a lamp, `C` a cracked cube, `S` a switch, `J` a spring; `b` is a balloon beside the board.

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
    pub name: &'static str,
    /// The new idea, said in a line on the stage card.
    pub tip: &'static str,
    pub map: &'static [&'static str],
    pub foes: &'static [Foe],
    /// A bonus round: no dangers and no lives to lose, a clock instead (main.rs BONUS_SECS).
    pub bonus: bool,
}

use Kind::*;

pub const STAGES: &[Stage] = &[
    Stage {
        name: "FIRST LIGHT",
        tip: "HOP ON EVERY CUBE TO LIGHT IT",
        map: &[
            "      @      ",
            "     o o     ",
            "    o o o    ",
            " b o o o o b ",
            "  o o o o o  ",
            " o o o o o o ",
        ],
        foes: &[],
        bonus: false,
    },
    Stage {
        name: "LAMPLIGHT",
        tip: "A LAMP LIGHTS ITS NEIGHBOURS",
        map: &[
            "       @       ",
            "      o o      ",
            "     o L o     ",
            "    o o o o    ",
            " b o L o L o b ",
            "  o o o o o o  ",
            " o o L o L o o ",
        ],
        foes: &[foe(Dice, 6.0, 7.0)],
        bonus: false,
    },
    Stage {
        name: "THIN ICE",
        tip: "CRACKED CUBES TAKE TWO HOPS",
        map: &[
            "    @    ",
            "   o o   ",
            "b o C o  ",
            " o C C o ",
            "o o C o o",
            " o C C o ",
            "  o C o b",
            "   o o   ",
            "    o    ",
        ],
        foes: &[foe(Dice, 8.0, 8.0), foe(Dimmer, 14.0, 12.0)],
        bonus: false,
    },
    Stage {
        name: "NIGHT SHIFT",
        tip: "A SWITCH TURNS ITS ROW OFF",
        map: &[
            "     o @ o     ",
            "    o o o o    ",
            "   o S o o o   ",
            "b o o o o o o b",
            " o o o o S o o ",
        ],
        foes: &[foe(Dimmer, 10.0, 12.0), foe(Shadow, 7.0, 6.0)],
        bonus: false,
    },
    Stage {
        name: "SPRINGTIME",
        tip: "SPRINGS JUMP TWO CUBES ON",
        map: &[
            "      @      ",
            "     o o     ",
            "    J o J    ",
            " b o o o o b ",
            "  o . J . o  ",
            " o o o o o o ",
            "  o o o o o  ",
        ],
        foes: &[foe(Dice, 7.0, 8.0), foe(Glitch, 12.0, 6.0)],
        bonus: false,
    },
    Stage {
        name: "STARLIGHT",
        tip: "BONUS: LIGHT THEM ALL IN 15 SECONDS",
        map: &[
            "   o o @ o o   ",
            "    o L L o    ",
            "   b o o o b   ",
            "    o L L o    ",
            "   o o o o o   ",
        ],
        foes: &[],
        bonus: true,
    },
    Stage {
        name: "MIXTAPE",
        tip: "EVERYTHING AT ONCE",
        map: &[
            "       @       ",
            "      o o      ",
            "     L o L     ",
            "  b o C o C b  ",
            "   o o S o o   ",
            "  o L o o L o  ",
            " o o C o C o o ",
        ],
        foes: &[foe(Dice, 6.0, 6.0), foe(Shadow, 10.0, 6.0), foe(Dimmer, 16.0, 12.0)],
        bonus: false,
    },
    Stage {
        name: "HOURGLASS",
        tip: "MIND THE WAIST",
        map: &[
            " o o @ o o ",
            "  o L o L  ",
            "   o C o   ",
            "  b J o b  ",
            "   o o o   ",
            "  o L S o  ",
            " o o o o o ",
        ],
        foes: &[foe(Dice, 6.0, 6.0), foe(Glitch, 9.0, 5.0), foe(Dimmer, 15.0, 11.0)],
        bonus: false,
    },
    Stage {
        name: "CHECKERS",
        tip: "LAMPS AND SPRINGS",
        map: &[
            "      @      ",
            "     L o     ",
            "    o J o    ",
            " b L o o L b ",
            "  o o C o o  ",
            "   o L o L   ",
            "    o J o    ",
            "     o o     ",
            "      o      ",
        ],
        foes: &[foe(Shadow, 6.0, 5.0), foe(Dice, 8.0, 6.0), foe(Glitch, 12.0, 5.0)],
        bonus: false,
    },
    Stage {
        name: "TWIN PEAKS",
        tip: "TWO TOPS, ONE BOARD",
        map: &[
            "    @       o    ",
            "   o o     o o   ",
            "  o L o   o L o  ",
            " o C o o o o C o ",
            "b o o S o o o o b",
            " o o o o L o o o ",
        ],
        foes: &[foe(Dice, 5.0, 5.0), foe(Shadow, 8.0, 5.0), foe(Dimmer, 12.0, 10.0), foe(Glitch, 14.0, 6.0)],
        bonus: false,
    },
    Stage {
        name: "BRIDGES",
        tip: "COMETS SHOW THEIR LINE FIRST",
        map: &[
            "   @         o   ",
            "  o o       o o  ",
            " o L o C C o L o ",
            "b o o o C o o o b",
            "   o o     o o   ",
        ],
        foes: &[foe(Dice, 5.0, 6.0), foe(Comet, 8.0, 7.0), foe(Dimmer, 12.0, 10.0)],
        bonus: false,
    },
    Stage {
        name: "LANTERNS",
        tip: "ONE LAMP LIGHTS THE NEXT",
        map: &[
            "     @     ",
            "    L L    ",
            "   L o L   ",
            "b o L L o b",
            " L o S o L ",
            "  o L L o  ",
            "   L o L   ",
            "    o o    ",
            "     o     ",
        ],
        foes: &[foe(Dimmer, 6.0, 8.0), foe(Glitch, 9.0, 5.0), foe(Dice, 11.0, 7.0)],
        bonus: false,
    },
    Stage {
        name: "STEPPING STONES",
        tip: "SPRING TO SPRING",
        map: &[
            "      @      ",
            "     o o     ",
            "    o J o    ",
            "   o . . o   ",
            "  o J . J o  ",
            " b o o o o b ",
            "  o o o o o  ",
        ],
        foes: &[foe(Shadow, 6.0, 5.0), foe(Glitch, 8.0, 5.0), foe(Dice, 12.0, 6.0)],
        bonus: false,
    },
    Stage {
        name: "GRAND STAIR",
        tip: "THE WHOLE BAG OF TRICKS",
        map: &[
            "        @        ",
            "       o o       ",
            "      o L o      ",
            "     o C C o     ",
            "  b o o S o o b  ",
            "   o L o o J o   ",
            "  o o C o C o o  ",
            " o L o o S o L o ",
        ],
        foes: &[foe(Dice, 4.0, 5.0), foe(Shadow, 7.0, 5.0), foe(Dimmer, 10.0, 9.0), foe(Glitch, 12.0, 5.0), foe(Comet, 15.0, 8.0)],
        bonus: false,
    },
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
