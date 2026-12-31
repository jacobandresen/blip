//! Drawing. Fighters are posed from the same numbers the rules use: the reach
//! and height a punch is judged by are the reach and height it is drawn at.

use super::*;

mod stage;
mod parts;
mod pose;
mod bearing;
mod body;
mod figure;
mod takes;
mod keyed;
mod limp;
mod moments;
mod sweep;
mod throws;
mod tricks;
mod effects;
mod hud;
mod screens;
mod lesson;
#[cfg(feature = "gallery")]
mod gallery;

pub(crate) use stage::*;
pub(crate) use parts::*;
pub(crate) use pose::*;
pub(crate) use body::*;
pub(crate) use figure::*;
pub(crate) use takes::*;
pub(crate) use effects::*;
pub(crate) use hud::*;
pub(crate) use screens::*;
pub(crate) use lesson::*;
#[cfg(feature = "gallery")]
pub(crate) use gallery::*;
use blip::{blend, scatter, shade, with_alpha};

/// An opaque colour from a roster triple.
pub(crate) use blip::color::from_floats as rgb;

pub(crate) use blip::font::text_width as text_w;
/// A roster triple at alpha `a`.
pub(crate) fn rgba(c: (f32, f32, f32), a: f32) -> BlipColor { with_alpha(rgb(c), a) }

/// Draw the frame: whichever screen the game is on, and the fade over it.
pub(crate) fn draw(blip: &Blip, g: &Game) {
    // BLIP_SELECT=n shows the select screen, cursor on fighter n, instead of
    // the pose sheet.
    #[cfg(feature = "gallery")]
    {
        match std::env::var("BLIP_SELECT").ok().and_then(|v| v.parse::<usize>().ok()) {
            Some(pick) => draw_select(blip, &Game { pick: pick % ROSTER, now: g.now, ..Game::new() }),
            None => draw_gallery(blip, g.now),
        }
    }
    #[cfg(not(feature = "gallery"))]
    {
        if g.poster { return draw_poster(blip, g); }
        draw_screen(blip, g);
        if g.demo {
            stamp(blip, "DEMO", 64.0, 2.0, PALE);
            if blip::blink_at(g.now, 1.6) { stamp(blip, "PRESS PUNCH TO PLAY", 360.0, 3.0, BLIP_YELLOW); }
        }
        if g.fade > 0.0 {
            blip.fill_rect(0.0, 0.0, WIN_W as f32, WIN_H as f32, with_alpha(BLIP_BLACK, (g.fade / FADE).min(1.0)));
        }
    }
}

/// The screen for the current state.
pub(crate) fn draw_screen(blip: &Blip, g: &Game) {
    match g.state {
        State::Title => draw_title(blip, g),
        State::Select => draw_select(blip, g),
        State::Vs => draw_vs(blip, g),
        State::Won => draw_ending(blip, g),
        State::Bonus => draw_bonus(blip, g),
        _ => {
            // The stage's own light on everyone in it (see `tint_light`).
            tint_light(Some((g.stage, g.now)));
            draw_stage(blip, g);
            draw_fight(blip, g);
            draw_before(blip, g);
            tint_light(None);
            blip.set_offset(0.0, 0.0);
            blip.smooth_edges();
            draw_words(blip, g);
            draw_super(blip, g);
            if g.state == State::Training { return draw_lesson(blip, g); }
            draw_hud(blip, g);
            draw_banner(blip, g);
        }
    }
}
