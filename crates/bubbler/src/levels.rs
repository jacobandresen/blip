use std::sync::LazyLock;

use blip::levels::Level;

pub const ROWS: usize = 24;

pub const ROUNDS: usize = 14;
pub const ROCKS_FROM: usize = 3;
pub const SPARKS_FROM: usize = 4;

/// The rooms, as levels.md draws them.
pub static LEVELS: LazyLock<Vec<Level>> = LazyLock::new(|| blip::levels!());

/// Per round: sky top, sky bottom, and bokeh colour.
pub struct Palette {
    pub sky0: (u8, u8, u8),
    pub sky1: (u8, u8, u8),
    pub glow: (u8, u8, u8),
}
pub const PALETTES: [Palette; ROUNDS] = [
    // Dreamy pastel dusks (yume kawaii), kept darker than the pastel toys so they stand out.
    Palette { sky0: (52, 30, 92), sky1: (120, 66, 138), glow: (255, 160, 220) },   // 1: Lavender Dusk
    Palette { sky0: (22, 44, 90), sky1: (50, 104, 150), glow: (150, 230, 255) },   // 2: Frosty Sky
    Palette { sky0: (18, 56, 78), sky1: (46, 126, 146), glow: (160, 250, 255) },   // 3: Aqua Falls
    Palette { sky0: (70, 36, 62), sky1: (150, 86, 96), glow: (255, 210, 130) },    // 4: Peach Parlor
    Palette { sky0: (24, 58, 70), sky1: (60, 124, 110), glow: (170, 255, 190) },   // 5: Mint Splash
    Palette { sky0: (50, 26, 90), sky1: (112, 70, 156), glow: (230, 170, 255) },   // 6: Violet Study
    Palette { sky0: (26, 48, 86), sky1: (64, 112, 162), glow: (180, 225, 255) },   // 7: Cobalt Cascade
    Palette { sky0: (76, 28, 64), sky1: (160, 76, 112), glow: (255, 170, 170) },   // 8: Berry Slope
    Palette { sky0: (30, 56, 66), sky1: (76, 132, 124), glow: (185, 255, 220) },   // 9: Misty Jade
    Palette { sky0: (56, 50, 70), sky1: (132, 120, 80), glow: (250, 240, 150) },   // 10: Honey Twilight
    Palette { sky0: (64, 30, 88), sky1: (144, 72, 148), glow: (255, 185, 245) },   // 11: Cotton Candy
    Palette { sky0: (34, 34, 76), sky1: (82, 78, 138), glow: (205, 200, 255) },    // 12: Starry Library
    Palette { sky0: (20, 54, 74), sky1: (56, 130, 136), glow: (180, 255, 235) },   // 13: Glacier Teal
    Palette { sky0: (58, 24, 82), sky1: (146, 68, 128), glow: (255, 215, 175) },   // 14: Grand Sunset
];
