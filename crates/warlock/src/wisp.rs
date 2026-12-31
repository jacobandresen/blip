//! The wisp, a light that shows what to do. The light of whatever gets done (a stone cleaned, a monster slain, a ward
//! broken) flies to the way down, and the number there goes down as it lands. When nothing gets done for a while, it
//! goes from the wizard to what is next.

use super::*;
use std::f32::consts::{PI, TAU};

/// Seconds without a deed before it comes: at once in the first chamber, where the game is learnt; later when it takes
/// longer than 95 of 100 deeds do (7.8 s apart, for a player a quarter of a second late).
const WAIT: [f32; 2] = [1.0, 10.0];
/// Seconds it flies, and how long it then dances over its goal before it comes from the wizard again.
const FLIGHT: f32 = 0.7;
const DANCE: f32 = 2.4;

#[derive(Default)]
pub(super) struct Wisp {
    /// Seconds since something got done.
    idle: f32,
    /// Where the lights now on their way down come from, and for how long they have flown.
    lights: Vec<((f32, f32), f32)>,
}

/// Where a light is after `t` seconds of flight, in a low arc.
fn flight(from: (f32, f32), to: (f32, f32), t: f32) -> (f32, f32) {
    let k = (t / FLIGHT).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    (lerp(from.0, to.0, k), lerp(from.1, to.1, k) - (k * PI).sin() * 24.0)
}

impl Game {
    /// The stones, monsters and wards between the wizard and the way down, and the whelp.
    pub(super) fn left_to_do(&self) -> i32 {
        let stones = self.runes.iter().filter(|r| !r.cleansed).count();
        let monsters = self.enemies.iter().filter(|e| !e.gone).count() + usize::from(self.whelp.is_some());
        (stones + monsters) as i32 + self.warlock.as_ref().map_or(0, |wl| wl.wards)
    }

    /// Something got done at `x, y`: its light flies to the way down, which opens after the last.
    pub(super) fn got_done(&mut self, x: f32, y: f32) {
        self.wisp.idle = 0.0;
        self.wisp.lights.push(((x, y), 0.0));
        self.exit_open = self.left_to_do() == 0;
    }

    /// The way down as it looks: the last light has landed.
    pub(super) fn way_is_lit(&self) -> bool { self.exit_open && self.wisp.lights.is_empty() }

    /// The number on the way down, which a light takes one from as it lands.
    pub(super) fn number_on_the_way_down(&self) -> i32 { self.left_to_do() + self.wisp.lights.len() as i32 }

    pub(super) fn update_wisp(&mut self, dt: f32) {
        self.wisp.idle += dt;
        for (_, t) in &mut self.wisp.lights { *t += dt; }
        let flying = self.wisp.lights.len();
        self.wisp.lights.retain(|&(_, t)| t < FLIGHT);
        if self.wisp.lights.len() == flying { return; }
        let (x, y) = center(self.exit);
        if self.way_is_lit() {
            self.magic.open(x, y, RUNE_CLEAN);
            self.banner = Some(("THE WAY DOWN IS OPEN".to_string(), 2.2));
            self.sfx(Sfx::Open);
        } else {
            self.magic.wave(x, y, 26.0, 0.4, 2.0, RUNE_CLEAN, false);
            self.sfx(Sfx::Light);
        }
    }

    /// What the wisp shows, once it comes: the nearest stone, else the nearest monster, the Warlock, or the way down.
    pub(super) fn wisp_goal(&self) -> Option<(f32, f32)> {
        if self.state != State::Play || self.wisp.idle < WAIT[usize::from(self.sess.level > 1)] { return None; }
        let me = self.wizards[usize::from(!self.active[0])].tile;
        let stone = self.runes.iter().filter(|r| !r.cleansed).map(|r| r.tile).min_by_key(|&t| steps_apart(t, me));
        let monster = self.enemies.iter().filter(|e| !e.gone).min_by_key(|e| steps_apart(e.tile, me));
        let warlock = self.warlock.as_ref().filter(|wl| wl.wards > 0).map(|wl| wl.circles[wl.circle]);
        Some(stone.map(center).or_else(|| monster.map(enemy_px)).unwrap_or_else(|| center(warlock.unwrap_or(self.exit))))
    }

    /// Where every light in the air was `ago` seconds ago: a trail, for whoever asks again and again.
    pub(super) fn lights_px(&self, ago: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
        let down = self.wisp.lights.iter().map(move |&(from, t)| flight(from, center(self.exit), t - ago));
        let wisp = self.wisp_goal().map(|(x, y)| {
            let t = self.wisp.idle.rem_euclid(FLIGHT + DANCE) - ago;
            let turn = t * TAU * 0.8;
            flight(self.wizard_px(usize::from(!self.active[0])), (x + turn.cos() * 12.0, y - 20.0 + turn.sin() * 5.0), t)
        });
        down.chain(wisp)
    }

    /// The cursed stone beside wizard `idx`, which reveal cleans.
    pub(super) fn stone_beside(&self, idx: usize) -> Option<usize> {
        self.runes.iter().position(|r| !r.cleansed && distance_lt(self.wizards[idx].tile, r.tile, 1.5))
    }
}
