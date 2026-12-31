//! Where each figure is on the sheets that figures.rs photographs and art.rs draws from.

/// A frame's sides in texels; it covers one cell of the board, 32 game pixels.
pub const FRAME: u32 = 64;
/// The sheet's frames across; a figure's frames are counted from its first.
pub const COLS: u32 = 10;

/// A figure's first frame, as (column, row).
pub type At = (u32, u32);

/// Six frames each from the front, the back and the right: standing, four of a stride, casting.
pub const WIZARD: [At; 2] = [(0, 0), (0, 2)];
/// Four beats of its wings.
pub const IMP: At = (0, 4);
/// Three of its drift, and its hands out.
pub const WRAITH: At = (4, 4);
pub const WHELP: At = (8, 4);
/// Standing, and six of a bound.
pub const HOUND: At = (0, 5);
/// Asleep, and two with its wings up.
pub const GARGOYLE: At = (7, 5);
/// Waiting, two aiming, lingering: two cells wide and tall.
pub const WARLOCK: At = (0, 6);
/// Two cells wide.
pub const SKULL: At = (8, 6);
/// Cursed, clean.
pub const STONE: At = (8, 7);
/// Barred, open.
pub const STAIRS: At = (0, 8);
pub const CANDLES: At = (2, 8);
pub const BANNER: At = (3, 8);
pub const SCONCE: At = (4, 8);
pub const HAT: At = (5, 8);
/// Haste, gold, life.
pub const FLASK: At = (7, 8);