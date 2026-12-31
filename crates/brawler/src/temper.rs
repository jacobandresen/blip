//! How a fighter feels: out of breath after a flurry, hurting, fired up or afraid. It decides what they let out between the blows,
//! what they strike with and how they stand (`draw::bearing`). Nothing in the rules asks for it.

use super::*;

#[derive(Copy, Clone, PartialEq, Debug)]
pub(crate) enum Temper { Steady, Winded, Hurting, Fired, Scared }

/// What a fighter's temper comes from, beside their health.
#[derive(Copy, Clone, Default)]
pub(crate) struct Nerves {
    /// How much of their breath is gone, 0 to 1.
    pub(crate) spent: f32,
    /// How long their blood is still up, seconds.
    pub(crate) fire: f32,
    /// Seconds till they next let something out.
    next: f32,
    /// When they last shouted or were hit (`now`): one cry at a time.
    pub(crate) yelled: f32,
}

/// Those whom trouble makes angry; the rest it frightens.
fn bold(who: usize) -> bool { matches!(FIGHTERS[who].name, "BRUTUS" | "AURELIA" | "DRAKE" | "LANCER") }

/// A blow with the whole body behind it.
pub(crate) fn big(mv: MoveId) -> bool {
    matches!(mv, MoveId::Sweep | MoveId::HighKick | MoveId::HighPunch | MoveId::Uppercut
        | MoveId::FlyingKick | MoveId::JumpKick | MoveId::Roundkick | MoveId::Haymaker)
}

impl Game {
    pub(crate) fn temper(&self, i: usize) -> Temper {
        let left = |f: &Fighter| f.health as f32 / f.arch().health as f32;
        let (f, n, mine, theirs) = (&self.p[i], &self.nerves[i], left(&self.p[i]), left(&self.p[1 - i]));
        let trouble = mine < 0.35 && theirs > mine + 0.2;
        if n.fire > 0.0 || f.spirit_full() || (trouble && bold(f.who) && mine > 0.12) { Temper::Fired }
        else if trouble { Temper::Scared }
        else if n.spent > 0.6 { Temper::Winded }
        else if mine < 0.45 { Temper::Hurting }
        else { Temper::Steady }
    }

    /// Fighter `i` has just laid the other out, or a string of blows into them: their blood is up.
    pub(crate) fn fire_up(&mut self, i: usize) { self.nerves[i].fire = 4.0; }

    /// Between the blows: the breath comes back in some eight seconds, and what they feel is let out now and then.
    pub(crate) fn feel(&mut self, dt: f32) {
        for i in 0..2 {
            let (f, temper) = (self.p[i], self.temper(i));
            let n = &mut self.nerves[i];
            n.spent = (n.spent - 0.12 * dt).max(0.0);
            n.fire = (n.fire - dt).max(0.0);
            n.next -= dt;
            if f.act == Act::Knockdown { n.fire = 0.0; }
            // It shows on them within a third of a second, and so does short breath beside whatever else they feel.
            let short = ((n.spent - 0.35) / 0.45).clamp(0.0, 1.0);
            let felt = |t| (t == temper) as u8 as f32;
            let to = [short, felt(Temper::Hurting), felt(Temper::Fired), felt(Temper::Scared)];
            for (shows, to) in self.p[i].bearing.iter_mut().zip(to) { *shows += (to - *shows) * (8.0 * dt).min(1.0); }
            let free = matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Victory) && f.stun <= 0.0;
            if !free || n.next > 0.0 || self.now - n.yelled < 0.8 { continue; }
            // (No two waits alike, and no drawing on the game's random numbers.)
            let roll = ((self.now * 60.0) as u32).wrapping_mul(0x9E37_79B9) >> 16;
            let (cry, loud, wait) = match temper {
                // Whoever has breath to catch catches it between whatever else they feel.
                Temper::Hurting | Temper::Scared if n.spent > 0.35 && roll.is_multiple_of(2) => (Cry::Pant, 0.7, 1.1),
                Temper::Winded => (Cry::Pant, 0.5 + 0.5 * n.spent, 1.0),
                Temper::Hurting => (Cry::Groan, 0.7, 2.8),
                Temper::Fired => (Cry::Growl, 0.75, 2.6),
                Temper::Scared => (Cry::Fear, 0.8, 1.6),
                Temper::Steady => (Cry::Breath, 0.35, 2.2),
            };
            n.next = wait * (0.8 + 0.5 * (roll % 256) as f32 / 255.0);
            self.snd_at(Sfx::Of(Take::Said(cry), f.who), loud);
        }
    }

    /// Heard as a blow sets off: a shout behind every special and every big blow, the breath let go behind a quick one. A new
    /// shout waits 0.7 s (one on every jab, four a second, piled up into a henhouse) and a breath waits for the shout. Whoever is fired
    /// up shouts sooner, at any blow, and growls half of it; out of breath or afraid, half the shouts do not come out.
    pub(crate) fn shout(&mut self, i: usize) {
        let (f, temper) = (self.p[i], self.temper(i));
        let strong = big(f.mv) || f.mv == MoveId::Special;
        let n = &mut self.nerves[i];
        n.spent = (n.spent + if strong { 0.16 } else { 0.07 }).min(1.0);
        let since = self.now - n.yelled;
        let fired = temper == Temper::Fired;
        let wait = if fired { 0.5 } else { 0.7 };
        if since > wait && (strong || fired) {
            n.yelled = self.now;
            let half = ((self.now * 60.0) as u32).is_multiple_of(2) && f.mv != MoveId::Special;
            let cry = match temper { Temper::Fired if half => Cry::Growl, Temper::Winded if half => Cry::Pant, Temper::Scared if half => Cry::Fear, _ => Cry::Kiai };
            self.snd(Sfx::Of(Take::Said(cry), f.who));
        } else if since > 0.45 {
            self.snd_at(Sfx::Of(Take::Said(Cry::Breath), f.who), 0.8);
        }
    }
}
