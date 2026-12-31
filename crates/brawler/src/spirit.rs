//! The spirit gauge under each health bar. Fighting well fills it: a blow unlike the last, a blow into somebody else's
//! blow or its recovery, a turned guard, a finished combo. Full, both buttons together throw the super: the first trick
//! at twice the damage, out of a frozen, darkened stage. It is kept from round to round, and the player's from fight to
//! fight.

use super::*;

pub(crate) const SPIRIT_FULL: f32 = 100.0;
/// What fills it. The same blow again is worth almost nothing, so hammering one button does not get there.
const FRESH: f32 = 8.0;
const REPEATED: f32 = 1.0;
const COUNTERED: f32 = 12.0;
const PUNISHED: f32 = 10.0;
const TURNED: f32 = 25.0;
const CLASHED: f32 = 12.0;
const FINISHED: f32 = 20.0;
const JUGGLED: f32 = 15.0;
/// A body thrown this fast (px/s) into the wall crashes: this much damage, and it comes back off it open to one more blow.
const CRASH_SPEED: f32 = 85.0;
/// And it has to be off the boards: a sweep only slides a body to the wall.
const CRASH_HEIGHT: f32 = 12.0;
pub(crate) const CRASH_DAMAGE: i32 = 5;
/// How long the frame is held on it, for all to see it.
pub(crate) const CRASH_HOLD: f32 = 0.22;
/// What a blow that meets nothing takes away.
const WASTED: f32 = 8.0;
/// The super against the trick it is made of. The routines (nunchaku, flurry) land six times, so they get less.
pub(crate) const SUPER_DAMAGE: f32 = 2.0;
pub(crate) const SUPER_ROUTINE: f32 = 1.5;
/// How long everything stands still when a super sets off.
pub(crate) const SUPER_FLASH: f32 = 0.55;
/// Points for a knockout with a super.
pub(crate) const SUPER_KO: i32 = 3000;

/// Points for how a round was won: for every kind of blow landed past the second, and for every counter, punished
/// miss, turned blow and combo.
const PER_KIND: i32 = 300;
const PER_FLAIR: i32 = 500;
pub(crate) const STYLE_MOST: i32 = 6000;

/// The style bonus of a round's winner.
pub(crate) fn style_bonus(f: &Fighter) -> i32 {
    ((f.kinds.count_ones() as i32 - 2).max(0) * PER_KIND + f.flair * PER_FLAIR).min(STYLE_MOST)
}

/// The letter a round won for these bonuses (time, vitality, style) is given.
pub(crate) fn grade(bonus: [i32; 3]) -> &'static str {
    match bonus.iter().sum::<i32>() { 9000.. => "S", 6500.. => "A", 4000.. => "B", _ => "C" }
}

/// Survival: points for each foe beaten, times how many that makes, and how much of the bar (in a hundred) a letter
/// gives back.
pub(crate) const SURVIVED: i32 = 500;
pub(crate) fn healed(letter: &str) -> i32 { match letter { "S" => 40, "A" => 28, "B" => 18, _ => 10 } }

impl Fighter {
    pub(crate) fn spirit_full(&self) -> bool { self.spirit >= SPIRIT_FULL }
    /// In the middle of a super.
    pub(crate) fn supering(&self) -> bool { self.superb && self.act == Act::Attack && self.mv == MoveId::Special }
    /// A super cannot be hit on its way out.
    pub(crate) fn unstoppable(&self) -> bool {
        self.supering() && self.t < self.scaled(move_data(MoveId::Special)).startup * F
    }
}

/// Which blow this is, as a bit, to tell a new one from the last and to count the kinds landed in a round.
pub(crate) fn kind_of(f: &Fighter) -> u32 {
    1 << BLOWS.iter().position(|&m| m == f.mv).unwrap_or(BLOWS.len() + f.trick as usize)
}

impl Game {
    /// Spirit for fighter `i`. The first opponents up the ladder (the dial below zero) fight without.
    pub(crate) fn gain_spirit(&mut self, i: usize, amount: f32) {
        let novice = i == 1 && self.mode == Mode::Solo && self.difficulty < 0.0;
        let f = &mut self.p[i];
        if novice || f.supering() || f.spirit_full() { return; }
        f.spirit = (f.spirit + amount).min(SPIRIT_FULL);
        if !f.spirit_full() { return; }
        let (x, y) = (f.x, f.y - STAND_H * f.size() - 42.0);
        self.pop("SPIRIT FULL!", x, y);
        self.snd(Sfx::Ready);
    }

    /// Fighter `a`'s blow landed on somebody who was doing `before`.
    pub(crate) fn spirit_of_blow(&mut self, a: usize, before: &Fighter) {
        let f = &mut self.p[a];
        let kind = kind_of(f);
        let fresh = f.last_kind != kind;
        f.last_kind = kind;
        f.kinds |= kind;
        let punished = !f.countered && before.act == Act::Attack;
        let gain = if fresh { FRESH } else { REPEATED } + if f.countered { COUNTERED } else { 0.0 }
            + if punished { PUNISHED } else { 0.0 } + if f.juggled { JUGGLED } else { 0.0 } + if f.finishing { FINISHED } else { 0.0 };
        f.flair += i32::from(f.countered) + i32::from(punished) + i32::from(f.finishing) + i32::from(f.juggled);
        self.gain_spirit(a, gain);
    }

    /// Fighter `i`, who was doing `before`, has just come out of a blow that met nothing.
    pub(crate) fn spirit_of_miss(&mut self, i: usize, before: &Fighter) {
        let f = &mut self.p[i];
        let missed = before.act == Act::Attack && !before.hit_done && !f.hit_done && matches!(f.act, Act::Idle | Act::Walk);
        if missed && !f.spirit_full() { f.spirit = (f.spirit - WASTED).max(0.0); }
    }

    /// Fighter `i`'s blow met the other's in the air.
    pub(crate) fn spirit_of_clash(&mut self, i: usize) { self.gain_spirit(i, CLASHED); }

    /// Fighter `i` turned a blow aside.
    pub(crate) fn spirit_of_turn(&mut self, i: usize) {
        self.p[i].flair += 1;
        self.gain_spirit(i, TURNED);
    }

    /// Bodies in flight that have reached the end of the stage crash into what stands there, once a fall.
    pub(crate) fn crash_walls(&mut self, dt: f32) {
        let (lo, hi) = (WALL_MARGIN, WIN_W as f32 - WALL_MARGIN);
        for i in 0..2 {
            let f = self.p[i];
            // The cry comes as they come off it, and a groan off the floor.
            if f.crashed && f.act == Act::Knockdown {
                if f.reached(F, dt) { self.snd(Sfx::Of(Take::Said(Cry::Hurt), f.who)); }
                if f.reached(f.fall + 0.3, dt) { self.snd_at(Sfx::Of(Take::Said(Cry::Grunt), f.who), 0.7); }
            }
            let into = (f.x <= lo && f.vx < -CRASH_SPEED) || (f.x >= hi && f.vx > CRASH_SPEED);
            if !into || f.act != Act::Knockdown || !f.airborne() || f.toss == Some(Toss::Drive) || f.y > FLOOR_Y - CRASH_HEIGHT { continue; }
            let f = &mut self.p[i];
            f.hurt(CRASH_DAMAGE);
            f.loft = if f.loft == Loft::Spent { Loft::Spent } else { Loft::Open };
            // Back off the wall and up again: about half a second in the air, and no higher than the picture (one went up 100 px
            // behind the health bars).
            let room = (150.0 - (FLOOR_Y - f.y)).max(0.0);
            (f.vx, f.vy, f.toss) = (-f.vx.signum() * 60.0, -(2.0 * GRAVITY * room).sqrt().min(330.0), None);
            (f.t, f.crashed) = (0.0, true);
            f.falls();
            let who = f.who;
            let (x, y) = (if f.x <= lo { SIDE } else { WIN_W as f32 - SIDE }, f.y - STAND_H * f.size() * 0.55);
            let mut hits = self.crash.hits;
            hits[usize::from(x > SIDE)] += 1;
            self.crash = Crash { x, y, at: self.now, hits };
            // (On the floor: over their head it covered the face.)
            self.pop("CRASH!", x, CALL_Y);
            self.hitstop = self.hitstop.max(CRASH_HOLD);
            self.rouse(0.30);
            self.snd(Sfx::Of(Take::Slam, who));
            self.gain_spirit(1 - i, JUGGLED);
            if i == 1 { self.sess.add_score(CRASH_DAMAGE * 100); }
            blip::bot::add("wall_crashes", 1.0);
        }
    }

    /// A super sets off this frame: everything stands still and dark while its name is read.
    pub(crate) fn call_supers(&mut self) {
        for i in 0..2 {
            let f = self.p[i];
            if !f.supering() || f.t > 0.0 { continue; }
            (self.flash, self.flash_by) = (SUPER_FLASH, i);
            self.hitstop = SUPER_FLASH;
            self.view.zoom += 0.12;
            self.nerves[i].yelled = self.now;
            self.snd(Sfx::Super);
            self.snd(Sfx::Of(Take::Said(Cry::Kiai), f.who));
            self.rouse(0.16);
            blip::bot::add(["supers", "cpu_supers"][i], 1.0);
        }
    }
}
