//! The spell circle, the bonus chamber between floors: five stones light up one by one, and the wizards step on them in
//! that order before the circle fades (BONUS_TIME). A wrong stone ends it.

use super::*;

/// The points of its star, round the hall.
pub(super) const STAR: [Cell; 5] = [Cell { c: 7, r: 3 }, Cell { c: 11, r: 5 }, Cell { c: 9, r: 9 }, Cell { c: 5, r: 9 }, Cell { c: 3, r: 5 }];

impl Game {
    /// Into the circle: a hall with nothing but five stones, the wizards in the middle.
    pub(super) fn start_bonus(&mut self) {
        self.walls = Walls::default();
        for c in 0..COLS as i32 { for r in [0, ROWS as i32 - 1] { self.walls.set(c, r, true); } }
        for r in 0..ROWS as i32 { for c in [0, COLS as i32 - 1] { self.walls.set(c, r, true); } }
        self.enemies.clear();
        self.fires.clear();
        self.bolts.clear();
        self.warlock = None;
        self.sightings.clear();
        self.gates.clear();
        self.runes.clear();
        self.exit_open = false;
        self.torches = self.find_torches();
        self.room_stamp = self.room_stamp.wrapping_add(1);
        self.magic.clear();
        self.player_spawn = Cell { c: 7, r: 6 };
        self.place_wizard(0, self.player_spawn);
        if self.active[1] {
            self.place_wizard(1, self.second_spawn());
        }
        let mut star = STAR.to_vec();
        let stones = STAR.iter().map(|_| star.swap_remove(rand_int(0, star.len() as i32 - 1) as usize)).collect();
        self.bonus = Some(Bonus { stones, done: 0, t: 0.0 });
        self.banner = Some(("SPELL CIRCLE".to_string(), 2.0));
        self.taunt = None;
        blip::bot::set("wing", self.cleared_no_death as f64);
    }

    /// The circle shows its order a stone at a time, then waits for it back until BONUS_TIME runs out.
    pub(super) fn update_bonus(&mut self, dt: f32) {
        self.fx.update(dt);
        self.update_ambience(dt);
        if let Some((_, t)) = &mut self.banner {
            *t -= dt;
        }
        let Some(b) = &mut self.bonus else { return };
        b.t += dt;
        if b.showing() { return; }
        if b.left() <= 0.0 {
            self.banner = Some(("THE CIRCLE FADES".to_string(), 1.6));
            return self.leave_bonus();
        }
        for i in 0..2 {
            if !self.active[i] { continue; }
            self.update_wizard(i, dt);
            if !self.wizards[i].moving { self.step_on_stone(i); }
        }
    }

    /// Wizard `who` may stand on a stone: the next one scores, more for each one further in, and the last one finishes
    /// the round; a wrong one ends it.
    fn step_on_stone(&mut self, who: usize) {
        let Some(b) = &mut self.bonus else { return };
        let tile = self.wizards[who].tile;
        let Some(k) = b.stones.iter().position(|&s| s == tile).filter(|&k| k >= b.done) else { return };
        if k > b.done {
            self.sfx(Sfx::Death);
            return self.leave_bonus();
        }
        b.done += 1;
        let (done, all) = (b.done, b.stones.len());
        let pts = 100 * done as i32;
        self.add_points(pts);
        let (x, y) = center(tile);
        self.magic.cleanse(x, y, RUNE_CLEAN);
        self.fx.popup(x, y - 6.0, &format!("+{pts}"), RUNE_CLEAN);
        if done == all { return self.leave_bonus(); }
        self.sfx(Sfx::Cleanse);
    }

    pub(super) fn leave_bonus(&mut self) {
        self.bonus = None;
        // Back to play, or the next chamber is drawn but never updated.
        self.state = State::Play;
        self.sess.next_level();
        self.load_room();
    }
}
