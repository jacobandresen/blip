//! How well whoever plays against you thinks: three levels of AI, one choice for a whole game. The stick turns it on a title
//! and on the screen a game ends on ([`Blip::draw_ai_choice`]), and a press on a name there chooses it.

use std::cell::Cell;

use crate::input::Stick;
use crate::{shade, Blip, BLIP_BLACK, BLIP_CREAM, BLIP_GOLD};

/// A level of AI: [`ai_level`] says which.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AiLevel {
    /// Sees late, aims wide, takes its time.
    Chill,
    /// What a game starts with.
    Sharp,
    /// For whoever beats the others.
    Wicked,
}

/// The levels, and what players and specs call them.
const LEVELS: [(AiLevel, &str); 3] = [(AiLevel::Chill, "CHILL"), (AiLevel::Sharp, "SHARP"), (AiLevel::Wicked, "WICKED")];

// A thread's own, so that tests side by side each have theirs.
thread_local! { static NOW: Cell<AiLevel> = Cell::new(first()); }

/// The level a game starts with; `BLIP_AI_LEVEL=wicked` names another one natively.
fn first() -> AiLevel {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(level) = std::env::var("BLIP_AI_LEVEL").ok().and_then(|name| AiLevel::named(&name)) { return level; }
    AiLevel::Sharp
}

/// The level this game is played at. Two devices agree on it: in a match it is what their sticks chose, not the page's.
pub fn ai_level() -> AiLevel {
    #[cfg(target_arch = "wasm32")]
    if !crate::net::active() { return LEVELS[crate::web::ai_level().min(2)].0; }
    NOW.get()
}

pub(crate) fn set(level: AiLevel) {
    NOW.set(level);
    if crate::net::active() { crate::net::mix(&[level as u8 as f32]); } else { crate::web::keep_ai_level(level as usize); }
}

/// A new game's level again.
pub(crate) fn reset() { NOW.set(first()); }

/// The stick, where the levels are shown.
pub(crate) fn turn() {
    let at = ai_level() as usize as i32 + Stick::Right.pressed() as i32 - Stick::Left.pressed() as i32;
    let to = LEVELS[at.clamp(0, 2) as usize].0;
    if to != ai_level() { set(to); }
}

impl AiLevel {
    /// What a number of the game is at this level.
    pub fn pick<T>(self, chill: T, sharp: T, wicked: T) -> T {
        match self { Self::Chill => chill, Self::Sharp => sharp, Self::Wicked => wicked }
    }

    /// The level with this name, in capitals or not.
    pub(crate) fn named(name: &str) -> Option<Self> { LEVELS.iter().find(|l| l.1.eq_ignore_ascii_case(name)).map(|l| l.0) }
}

impl Blip {
    /// The three levels in a row, the chosen one in gold; while they are shown, left and right on the stick choose.
    /// `draw_start_prompt` and the shared end screens do this for a game.
    pub fn draw_ai_choice(&self, y: f32) {
        const GAP: f32 = 18.0;
        self.choosing.set(true);
        let width = |s: &str| crate::text_width(s, 2.0);
        let all: f32 = width("AI") + LEVELS.iter().map(|l| GAP + width(l.1)).sum::<f32>();
        let mut x = ((self.width as f32 - all) / 2.0).round();
        self.draw_text_outlined("AI", x, y, 2.0, BLIP_CREAM, BLIP_BLACK);
        x += width("AI") + GAP;
        for (level, name) in LEVELS {
            self.draw_text_outlined(name, x, y, 2.0, if level == ai_level() { BLIP_GOLD } else { shade(BLIP_CREAM, 0.7) }, BLIP_BLACK);
            if level == AiLevel::Sharp { crate::web::ai_row(y + 7.0, x - GAP / 2.0, x + width(name) + GAP / 2.0); }
            x += width(name) + GAP;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{BLIP_KEY_LEFT, BLIP_KEY_RIGHT};
    use crate::testing;

    #[test]
    fn the_stick_turns_the_level_a_step_a_push_and_stops_at_the_ends() {
        let _desk = testing::desk();
        let push = |key| {
            for keys in [&[key][..], &[key], &[]] { testing::frame(keys, testing::DT); turn(); }
            ai_level()
        };
        assert_eq!(ai_level(), AiLevel::Sharp, "a game starts in the middle");
        assert_eq!([push(BLIP_KEY_RIGHT), push(BLIP_KEY_RIGHT), push(BLIP_KEY_LEFT), push(BLIP_KEY_LEFT), push(BLIP_KEY_LEFT)],
            [AiLevel::Wicked, AiLevel::Wicked, AiLevel::Sharp, AiLevel::Chill, AiLevel::Chill]);
    }
}
