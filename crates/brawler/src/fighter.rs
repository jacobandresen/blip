//! One fighter in a round: where they are, what they are doing, and the
//! questions the rules ask of them (how tall, how far, what can they do).

use super::*;

/// What a fighter is doing. One at a time, and each with its own clock
/// (`Fighter::t`).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Act { Idle, Walk, Crouch, Air, Attack, Block, Hitstun, Knockdown, Victory, Defeat, Bow }

/// What a fighter was last drawn doing, which the next thing is eased out of: all that the pose is read off.
#[derive(Copy, Clone)]
pub(crate) struct Seen {
    pub(crate) act: Act,
    pub(crate) mv: MoveId,
    pub(crate) way: u8,
    pub(crate) t: f32,
    pub(crate) air: bool,
    pub(crate) vy: f32,
    pub(crate) struck: Struck,
    /// Of a fall: the blow behind it, how long it takes, from how high, and whether it ended against something.
    pub(crate) by: MoveId,
    pub(crate) fall: f32,
    pub(crate) fell: f32,
    pub(crate) crashed: bool,
}

/// The blow behind a hitstun: to the legs (a knee buckles), the body (it folds over it) or the head (it snaps back), whether it met
/// them down on their haunches, and how hard it was, about 1 for a medium one.
#[derive(Copy, Clone)]
pub(crate) struct Struck {
    pub(crate) legs: bool,
    pub(crate) body: bool,
    pub(crate) low: bool,
    pub(crate) force: f32,
}
impl Default for Struck { fn default() -> Self { Self { legs: false, body: false, low: false, force: 1.0 } } }
impl Default for Seen {
    fn default() -> Self { Self { act: Act::Idle, mv: MoveId::LowPunch, way: 0, t: 0.0, air: false, vy: 0.0, struck: Struck::default(), by: MoveId::LowPunch, fall: FALL, fell: 0.0, crashed: false } }
}

/// A fighter in a round. `Copy`, so the rules can take two out of the game,
/// work on them and put them back.
#[derive(Copy, Clone)]
pub(crate) struct Fighter {
    pub(crate) who: usize,
    pub(crate) x: f32,
    pub(crate) y: f32, // feet
    pub(crate) vy: f32,
    pub(crate) vx: f32, // air momentum only; grounded walking is direct
    pub(crate) facing: f32, // +1 right, -1 left
    pub(crate) health: i32,
    pub(crate) act: Act,
    /// Seconds elapsed inside the current action. Every state machine
    /// here is "this act, this long", which keeps hitstun, recovery and
    /// wakeup the same kind of thing.
    pub(crate) t: f32,
    pub(crate) mv: MoveId,
    /// One attack, one hit. Without this an active window of 4 frames
    /// would land 4 times.
    pub(crate) hit_done: bool,
    /// Whether this attack actually dealt damage, as opposed to being
    /// blocked. Only the flying kick reads it, to decide how much of
    /// its landing it has to pay for.
    pub(crate) hit_clean: bool,
    pub(crate) crouch_block: bool,
    pub(crate) stun: f32,
    pub(crate) rounds: i32,
    /// How long is left to cancel this attack's recovery into another
    /// one — set only when a light attack *lands*. See CANCEL_WINDOW.
    pub(crate) cancel_t: f32,
    /// Whether this attack is the last blow of the fighter's own combo.
    pub(crate) finishing: bool,
    /// The buttons of the combo so far, the latest in the low bit (1 a kick), and how many: every one after the first
    /// was pressed off a blow that landed.
    pub(crate) keys: u8,
    pub(crate) keys_n: u8,
    /// Hits taken without recovering in between — the combo counter,
    /// kept on the receiving end because that is what it scales.
    pub(crate) combo: i32,
    /// An attack pressed while busy, remembered briefly, so a press one frame
    /// before recovery ends still comes out.
    pub(crate) buffered: Option<MoveId>,
    pub(crate) buffer_t: f32,

    // Drawing goes over from the previous action into the next at each handover.
    pub(crate) shown: Seen,
    pub(crate) shown_x: f32,
    /// How far the last tick took them, and how much their legs walk: 0 standing, 1 in full stride.
    pub(crate) strode: f32,
    pub(crate) tread: f32,
    pub(crate) prev: Seen,
    /// What the last blow found them doing.
    pub(crate) met: Seen,
    /// 1.0 the frame the action changed, falling to 0 over `blend_len`.
    pub(crate) blend: f32,
    /// How long this handover gets: `POSE_BLEND`, or longer for
    /// standing up and landing.
    pub(crate) blend_len: f32,
    /// Seconds left of the give in the knees after a landing, and how
    /// hard the landing was. Drawing state only — nothing in the rules
    /// sees it, so a landing is still actionable on the touchdown frame.
    pub(crate) land: f32,
    pub(crate) land_force: f32,
    /// How much of being out of breath, hurting, fired up and afraid shows on them, each 0 to 1 (`Game::feel`). Drawing state only.
    pub(crate) bearing: [f32; 4],
    /// The blow behind this hitstun. Drawing state only.
    pub(crate) struck: Struck,
    /// The last blow to land on this fighter, for how they fall if they do: a throw turns the body over in the air, a
    /// sweep takes the legs and drops it where it stood, an uppercut launches it. Drawing state only.
    pub(crate) downed_by: MoveId,
    /// The throw this fighter is making or is in.
    pub(crate) toss: Option<Toss>,
    /// Seconds this fall spends in the air, from the arc it was launched on (see `launch`).
    pub(crate) fall: f32,
    /// How high over the floor it began: a blow may find them in the air.
    pub(crate) fell: f32,
    /// This fall ended against what stands at the end of the stage (`Game::crash_walls`), and hurts till they strike again.
    pub(crate) crashed: bool,
    /// Speed along the floor left over from a blow, px/s: it slides a fighter back and bleeds off (see `shove`).
    pub(crate) push: f32,
    /// Bows whatever their own way of opening a round (the beaten, at the ending). Drawing state only.
    pub(crate) bows: bool,
    /// Seconds left of a taunt: DRAKE, having put somebody down, flicks a thumb across his nose and beckons.
    pub(crate) taunt: f32,
    /// How many of the nunchaku's strikes have had their turn (see `stick_strike`).
    pub(crate) strikes: u8,
    /// The facing last drawn, and how much of a turn to face the other way is left to show (1 to 0).
    /// Drawing state only.
    pub(crate) shown_facing: f32,
    pub(crate) turn: f32,
    /// Seconds left of the guard impact window, and whether toward was held
    /// last frame (the window opens on the press, not the hold).
    pub(crate) parry_t: f32,
    /// Seconds for which this fighter cannot be thrown: no throw loops.
    pub(crate) throw_rest: f32,
    /// Seconds in which another special is a tired one (see `SPECIAL_REST`), and whether the last one was.
    pub(crate) special_rest: f32,
    pub(crate) tired: bool,
    /// Tired because it came too soon, not because it was the easy one: that one says so.
    pub(crate) special_worn: bool,
    /// Which of the three tricks this special is.
    pub(crate) trick: u8,
    /// Whether a body in the air can be struck once more before it lands.
    pub(crate) loft: Loft,
    /// The spirit gauge (`spirit.rs`), and whether the blow under way is the super it pays for.
    pub(crate) spirit: f32,
    pub(crate) superb: bool,
    /// The kind of blow that landed last, every kind that has landed this round, and the counters, punishes, turned
    /// blows and combos of the round: what the gauge and the style bonus read.
    pub(crate) last_kind: u32,
    pub(crate) kinds: u32,
    pub(crate) flair: i32,
    /// The blow that just landed met a body in the air.
    pub(crate) juggled: bool,
    /// Punches thrown in quick succession change hands: this one is with the
    /// far hand. `since_punch` is the time since the last one started.
    pub(crate) alt_punch: bool,
    /// Which of the ways that this blow is recorded in it is thrown (`takes.rs`), and which way each kind was last thrown: the next
    /// one is another. Drawing state only.
    pub(crate) way: u8,
    /// (As many as `BLOWS`; written out, since rustc 1.95 breaks down on a constant here.)
    pub(crate) ways: [u8; 14],
    pub(crate) stumble_roll: u8,
    pub(crate) stumble: f32,
    /// How they are stumbling, and how far they have walked since they last tripped. Drawing state only: a stumble
    /// never holds the fighter up, any blow or jump ends it.
    pub(crate) slip: Slip,
    pub(crate) walked: f32,
    /// Seconds left of a stagger: rocked by a heavy blow, unsteady on the feet.
    pub(crate) stagger: f32,
    pub(crate) since_punch: f32,
    /// Punches in the current run (the third is the hook), and the time
    /// since the last low kick (a second one soon after is the roundhouse).
    pub(crate) punch_run: u8,
    /// Low kicks in the current run: the second is the roundhouse, the third the roundkick.
    pub(crate) kick_run: u8,
    pub(crate) since_kick: f32,
    /// When down was last tapped, and whether it is held: twice quickly
    /// changes the leg in front.
    pub(crate) down_tap: f32,
    pub(crate) was_down: bool,
    /// The far leg is the one in front: whichever foot a walk stopped on.
    /// Kicks come off the front leg.
    pub(crate) far_leads: bool,
    /// Blows taken lately (it drains), the seconds of seeing stars left, and
    /// whether this round's one dizzy spell has been had.
    pub(crate) daze: f32,
    pub(crate) dizzy: f32,
    pub(crate) dazed: bool,
    pub(crate) was_toward: bool,
    /// What just happened to this fighter's blow, for `update_fight` to
    /// announce: it landed as a counter, or it was turned by a guard impact.
    pub(crate) countered: bool,
    pub(crate) turned: bool,
    /// This blow has met the other's in the air (`rules::blows_meet`): it is over, and hurt nobody.
    pub(crate) clashed: bool,
    /// The opponent's size, kept up to date by `face_off`: blows are aimed
    /// at the body in front of them.
    pub(crate) foe_size: f32,
    /// How far ahead the opponent's body is at the height of the blow, in the pose's own pixels: a drawn fist or foot
    /// stops there. (The picture's alone: the rules go by the boxes.)
    pub(crate) meets: f32,
    /// Who the opponent is (kept with `foe_size`): DRAKE wins against LANCER as in Way of the Dragon.
    pub(crate) foe: usize,
}

/// How long a pose takes to hand over to the next one. Four frames:
/// long enough that nothing teleports, short enough that a jab still
/// lands on the frame the rules say it does.
pub(crate) const POSE_BLEND: f32 = 4.0 * F;
/// How long turning round to face the other way takes to show.
pub(crate) const TURN_BLEND: f32 = 6.0 * F;

/// How long the knees take to absorb a landing and push back out of it.
pub(crate) const LAND_ABSORB: f32 = 12.0 * F;

/// How long standing up from a crouch takes to show (crouching down is
/// quick). Hitboxes change on the frame the action does; this is only the
/// picture.
pub(crate) const RISE_BLEND: f32 = 9.0 * F;
/// The opening bow (rei), seconds: attention, bow, hold, rise, attention.
pub(crate) const BOW_TIME: f32 = 1.6;

/// DRAKE's nunchaku, a long sequence that steps in, trick after trick, until it is blocked or the opponent is down: a whirl, then up to six strikes a fifth of a second apart, a step forward with each; a
/// blocked one ends it, the sixth knocks down. In frames.
pub(crate) const STICK_WHIRL: f32 = 12.0;
pub(crate) const STICK_EVERY: f32 = 12.0;
pub(crate) const STICK_HIT: f32 = 4.0;
pub(crate) const STICK_STRIKES: u8 = 6;
pub(crate) const STICK_RECOVER: f32 = 14.0;
/// Rising out of the bow into the guard: unhurried.
pub(crate) const BOW_TO_GUARD: f32 = 0.35;
/// The round intro: the bow, then the guard coming up as FIGHT shows.
pub(crate) const ROUND_INTRO: f32 = BOW_TIME + FIGHT_CALL;
/// How long FIGHT shows before the bell.
pub(crate) const FIGHT_CALL: f32 = 0.7;
/// The intro of every round after the first: no bow, only the call (a bow each round was a tenth of a fight).
pub(crate) const NEXT_INTRO: f32 = 0.5 + FIGHT_CALL;
/// The end of a round: the knockout, the tally and its letter.
pub(crate) const ROUND_END: f32 = 2.2;
/// What a continue takes off the difficulty dial, up to three times over.
pub(crate) const MERCY: f32 = 0.12;
/// How long a beaten player has to decide to try that fight again.
pub(crate) const CONTINUE_SECS: f32 = 9.0;
/// How long a new screen takes to come up out of black.
pub(crate) const FADE: f32 = 0.3;
/// How long the two fighters are shown off before a match.
pub(crate) const VS_SECS: f32 = 2.6;

impl Fighter {
    /// Fighter `who` standing at `x`, facing `facing`, at full health.
    pub(crate) fn new(who: usize, x: f32, facing: f32) -> Self {
        Self {
            who, x, y: FLOOR_Y, vy: 0.0, vx: 0.0, facing,
            health: FIGHTERS[who].health,
            act: Act::Idle, t: 0.0, mv: MoveId::LowPunch, hit_done: false, hit_clean: false,
            crouch_block: false, stun: 0.0, rounds: 0,
            cancel_t: 0.0, combo: 0, keys: 0, keys_n: 0, finishing: false,
            buffered: None, buffer_t: 0.0,
            shown: Seen::default(), shown_x: x, strode: 0.0, tread: 1.0, prev: Seen::default(), met: Seen::default(), blend: 0.0,
            blend_len: POSE_BLEND, land: 0.0, land_force: 0.0, bearing: [0.0; 4], struck: Struck::default(),
            downed_by: MoveId::LowPunch, toss: None, fall: FALL, fell: 0.0, crashed: false, push: 0.0, bows: false, taunt: 0.0, strikes: 0, shown_facing: facing, turn: 0.0,
            parry_t: 0.0, throw_rest: 0.0, special_rest: 0.0, tired: false, special_worn: false, trick: 0,
            loft: Loft::Closed, spirit: 0.0, superb: false, last_kind: 0, kinds: 0, flair: 0, juggled: false,
            alt_punch: false, way: 0, ways: [0; 14], stumble_roll: 0, stumble: 0.0, slip: Slip::Wobble, walked: 0.0, stagger: 0.0,
            since_punch: 9.0, far_leads: false, punch_run: 0, kick_run: 0, since_kick: 9.0, down_tap: 9.0, was_down: false,
            daze: 0.0, dizzy: 0.0, dazed: false, was_toward: false, countered: false, turned: false, clashed: false,
            foe_size: FIGHTERS[who].size,
            meets: f32::MAX,
            foe: who,
        }
    }

    /// Knocked off their feet: thrown `height` px up and back at `speed` px/s toward `dir`, both less for a heavier
    /// body, and falling under the same gravity as a jump.
    pub(crate) fn launch(&mut self, dir: f32, height: f32, speed: f32) {
        let a = self.arch();
        let weight = (a.bulk * a.size.sqrt()).clamp(0.8, 1.4);
        self.vy = -(2.0 * GRAVITY * height / weight).sqrt();
        self.vx = dir * speed / weight;
        self.push = 0.0;
        (self.toss, self.crashed) = (None, false);
        self.falls();
    }

    /// The fall begins here, at the speed they have.
    pub(crate) fn falls(&mut self) { (self.fall, self.fell) = (self.air_time(), FLOOR_Y - self.y); }

    /// How high over the floor they are `t` seconds into their fall.
    pub(crate) fn height_at(&self, t: f32) -> f32 {
        let left = (self.fall - t).max(0.0);
        0.5 * GRAVITY * t * left + self.fell * left / self.fall.max(F)
    }

    /// Lose their footing as `slip`, unless already doing so.
    pub(crate) fn lose_footing(&mut self, slip: Slip) {
        if self.stumble > 0.0 { return; }
        (self.slip, self.stumble, self.walked) = (slip, slip.secs(), 0.0);
        if slip != Slip::Wobble { blip::bot::add("slips", 1.0); }
    }

    /// This fighter's entry in the roster.
    pub(crate) fn arch(&self) -> Archetype { FIGHTERS[self.who] }
    /// Off the floor.
    pub(crate) fn airborne(&self) -> bool { self.y < FLOOR_Y - 0.01 }
    /// Seconds until the feet touch, from where they are and how fast
    /// they are moving. Solves the same fall `advance` integrates.
    pub(crate) fn air_time(&self) -> f32 {
        let d = (FLOOR_Y - self.y).max(0.0);
        ((-self.vy + (self.vy * self.vy + 2.0 * GRAVITY * d).sqrt()) / GRAVITY).max(0.0)
    }
    /// Low: crouched, or guarding low.
    pub(crate) fn crouching(&self) -> bool { Self::is_low(self.act, self.mv, self.crouch_block) }
    /// Whether an action is played from down on the haunches. Off
    /// `self` so the drawing can ask about a past action too.
    pub(crate) fn is_low(act: Act, mv: MoveId, crouch_block: bool) -> bool {
        act == Act::Crouch || (act == Act::Block && crouch_block)
            || (act == Act::Attack && matches!(mv, MoveId::Sweep))
    }
    /// Whether this fighter's clock passed `at` seconds into the current action during the last `dt`.
    pub(crate) fn reached(&self, at: f32, dt: f32) -> bool { self.t >= at && self.t - dt < at }

    /// How big, as a multiple of a grown fighter.
    pub(crate) fn size(&self) -> f32 { self.arch().size }
    /// Down to the last quarter of the bar (see `RAGE`).
    pub(crate) fn enraged(&self) -> bool {
        let a = self.arch();
        self.health > 0 && self.health * 4 <= a.health
    }
    /// Remember how a blow landed, for the picture: at `height` px off the floor, for `damage`.
    pub(crate) fn struck(&mut self, height: f32, damage: i32) {
        let low = self.crouching() || (self.act == Act::Hitstun && self.struck.low);
        let legs = height < self.height() * 0.30;
        let body = !legs && height < self.height() * 0.62;
        // A jab rocks a fighter a little (5 damage, 0.6), a heavy kick a lot (17 and more, 1.4).
        // Each blow more of a combo rocks them a little further (combo is counted before this is called).
        let run = 1.0 + 0.08 * (self.combo - 1).clamp(0, 4) as f32;
        self.struck = Struck { legs, body, low, force: ((0.35 + damage as f32 / 16.0) * run).clamp(0.6, 1.5) };
    }
    pub(crate) fn hurt(&mut self, damage: i32) {
        self.health = (self.health - damage).max(0);
    }
    /// Body width in pixels.
    pub(crate) fn width(&self) -> f32 { BODY_W * self.size() }
    /// Body height in pixels for what they are doing: standing, crouched or
    /// flat.
    pub(crate) fn height(&self) -> f32 {
        self.size() * if self.act == Act::Knockdown { PRONE_H }
            else if self.crouching() { CROUCH_H }
            else { STAND_H }
    }

    /// The box that can be hit. Deliberately the same box the fighter is
    /// drawn in: a hurtbox that does not match the picture is how a
    /// player learns to stop trusting their eyes.
    pub(crate) fn hurt_box(&self) -> (f32, f32, f32, f32) {
        let h = self.height();
        let w = self.width();
        (self.x - w / 2.0, self.y - h, w, h)
    }

    /// How fast this fighter can walk just now: slower while staggering.
    pub(crate) fn pace(&self) -> f32 {
        if self.stagger > 0.0 { STAGGER_PACE } else { 1.0 }
    }

    /// Can this fighter act at all right now?
    pub(crate) fn free(&self) -> bool {
        matches!(self.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block)
    }

    /// The kind of trick this special is.
    pub(crate) fn special(&self) -> Special { self.arch().trick(self.trick as usize).0 }
    pub(crate) fn special_name(&self) -> &'static str { self.arch().trick(self.trick as usize).1 }
    /// Throwing a special of this kind now.
    pub(crate) fn throwing(&self, kind: Special) -> bool {
        self.act == Act::Attack && self.mv == MoveId::Special && self.special() == kind
    }
    /// Throwing a fist that goes up and takes them off the boards with it.
    pub(crate) fn rising(&self) -> bool { (self.act == Act::Attack && self.mv == MoveId::Uppercut) || self.throwing(Special::Rise) }
    /// How this fighter throws somebody with the grab under way: each has a way of their own, and one behind them only with `room`.
    pub(crate) fn toss_of(&self, room: bool) -> Toss {
        match self.arch().build {
            Build::Bare if self.mv == MoveId::Special => Toss::Drive,
            Build::Gi if room => Toss::Over,
            Build::Duelist if room && self.mv == MoveId::Special => Toss::Over,
            Build::Gi | Build::Duelist | Build::Suit => Toss::Reap,
            Build::Tunic | Build::Track => Toss::Trip,
            Build::Bare | Build::Gladiator => Toss::Heave,
            Build::Uniform => Toss::Lift,
            Build::Commando | Build::Ganger => Toss::Sling,
        }
    }
    /// A special that strikes again and again: the nunchaku, or a flurry of fists or feet.
    pub(crate) fn routine(&self) -> bool {
        self.mv == MoveId::Special && matches!(self.special(), Special::Nunchaku | Special::Flurry)
    }
    /// Standing in a counter, ready for the blow.
    pub(crate) fn countering(&self) -> bool {
        let m = trick_data(Special::Counter, move_data(MoveId::Special));
        self.throwing(Special::Counter) && (m.startup * F..(m.startup + m.active) * F).contains(&self.t)
    }
    /// Taking hold of the other: no guard stops it.
    pub(crate) fn grabbing(&self) -> bool { self.mv == MoveId::Throw || (self.mv == MoveId::Special && self.special() == Special::Grab) }

    /// Which of the nunchaku's strikes the sticks are on (from 0), and whether its window to land is open: a whirl
    /// of `STICK_WHIRL` frames, then a strike every `STICK_EVERY`, each landing for `STICK_HIT`.
    pub(crate) fn stick_strike(&self) -> Option<(u8, bool)> {
        let at = self.t / F - STICK_WHIRL;
        if !self.routine() || at < 0.0 { return None; }
        let k = (at / STICK_EVERY) as u8;
        if k >= STICK_STRIKES { return None; }
        Some((k, at - k as f32 * STICK_EVERY < STICK_HIT))
    }

    /// Off with the rush, the leap or the slide of a special: is it one?
    pub(crate) fn goes_off(&mut self) -> bool {
        let (vx, vy) = match self.special() {
            Special::BullRush => (430.0, 0.0),
            Special::Slide => (SLIDE_SPEED, 0.0),
            Special::TalonKick => (150.0, JUMP_VY * 0.82),
            Special::Rise => (70.0, RISE_VY),
            _ => return false,
        };
        self.vx = self.facing * vx;
        if vy < 0.0 { (self.vy, self.y) = (vy, self.y - 0.5); }
        true
    }

    /// A move as this fighter throws it: their power and reach, aimed no
    /// higher than the opponent stands.
    pub(crate) fn scaled(&self, m: MoveData) -> MoveData {
        let own = m == move_data(MoveId::Special);
        let m = if own { trick_data(self.special(), m) } else { m };
        let sticks = own && matches!(self.special(), Special::Nunchaku | Special::Flurry);
        // The nunchaku's sequence: the whirl, the strikes, a short recovery. Every strike but the last is light and
        // holds the opponent for the next (hitstun past the gap between strikes); the last knocks them down.
        let m = if sticks {
            let last = self.stick_strike().is_some_and(|(k, _)| k + 1 >= STICK_STRIKES);
            let mut s = MoveData { startup: STICK_WHIRL, active: STICK_EVERY * STICK_STRIKES as f32, recovery: STICK_RECOVER, ..m };
            if !last {
                // (4 a strike: 61% of DRAKE's CPU rounds; at 5, 68%, against 58% before the routine.)
                s.damage = 4;
                s.knockdown = false;
                s.hitstun = STICK_EVERY + 6.0;
                s.blockstun = 10.0;
            }
            s
        } else { m };
        let m = if self.superb && own {
            let more = if sticks { SUPER_ROUTINE } else { SUPER_DAMAGE };
            MoveData { damage: (m.damage as f32 * more).round() as i32, ..m }
        } else if self.tired && own { MoveData { damage: m.damage / 2, ..m } }
        else if self.clashed { MoveData { active: 1.0, recovery: CLASH_BACK, ..m } } else { m };
        let a = self.arch();
        // Reach is the fighter's own; height is where the blow is aimed, and
        // nobody strikes over the head of a smaller opponent.
        let aim = a.size.min(self.foe_size);
        let rage = if self.enraged() { RAGE } else { 1.0 };
        // The one-inch punch: jab's reach, quicker out than the shared special (7 frames against 11). Its
        // danger is its range: only from touching distance.
        let one_inch = own && self.special() == Special::OneInch;
        let (startup, reach) = if one_inch { (7.0, move_data(MoveId::LowPunch).reach) } else { (m.startup, m.reach) };
        // Economy of motion: DRAKE's blows come out 15% sooner (a frame or two), no wind-up to read.
        // (Not the nunchaku's whirl, which `stick_strike` times.)
        let startup = if formless(self.who) && !sticks { startup * 0.85 } else { startup };
        let startup = if self.finishing && matches!(self.mv, MoveId::Roundkick | MoveId::Haymaker) { startup * COMBO_SPEED } else { startup };
        MoveData {
            startup,
            damage: ((m.damage as f32) * a.power * rage).round() as i32,
            reach: reach * a.reach * a.size,
            height: m.height * aim,
            thickness: m.thickness * aim,
            ..m
        }
    }

    /// Where the current attack can hit, during its active window only.
    pub(crate) fn hit_box(&self) -> Option<(f32, f32, f32, f32)> {
        // DRAKE's nunchaku land strike after strike: each window open once, in turn.
        if self.routine() {
            if self.act != Act::Attack || self.hit_done { return None; }
            let (k, open) = self.stick_strike()?;
            if !open || k < self.strikes { return None; }
            let m = self.scaled(move_data(self.mv));
            let half = self.width() / 2.0;
            let x = if self.facing > 0.0 { self.x + half } else { self.x - half - m.reach };
            return Some((x, self.y - m.height - m.thickness / 2.0, m.reach, m.thickness));
        }
        if self.act != Act::Attack || self.hit_done || self.throwing(Special::Counter) { return None; }
        let m = self.scaled(move_data(self.mv));
        let (start, end) = (m.startup * F, (m.startup + m.active) * F);
        if self.t < start || self.t > end { return None; }
        let len = m.reach;
        let half = self.width() / 2.0;
        let x = if self.facing > 0.0 { self.x + half } else { self.x - half - len };
        Some((x, self.y - m.height - m.thickness / 2.0, len, m.thickness))
    }

    /// Count `id` into the combo (a new one unless it came off a blow that landed): whether it completes the
    /// fighter's own.
    fn completes_combo(&mut self, id: MoveId) -> bool {
        if !self.can_cancel() { (self.keys, self.keys_n) = (0, 0); }
        let Some(kick) = button_of(id) else { self.keys_n = COMBO_LEN; return false };
        self.keys = self.keys << 1 | kick as u8;
        self.keys_n += 1;
        self.keys_n == COMBO_LEN && combo_keys(self.who).is_some_and(|own| own == self.keys)
    }

    /// What a press becomes in a run: the third quick punch is the hook, a
    /// second quick low kick the roundhouse, and a third the roundkick.
    fn in_a_run(&mut self, id: MoveId) -> MoveId {
        match id {
            MoveId::LowPunch | MoveId::HighPunch => {
                self.punch_run = if self.since_punch < CHAIN_PUNCH { self.punch_run + 1 } else { 1 };
                if self.punch_run < 3 { return id; }
                self.punch_run = 0;
                blip::bot::add("hooks", 1.0);
                MoveId::Hook
            }
            MoveId::LowKick => {
                let quick = self.since_kick < if self.kick_run == 2 { CHAIN_ROUND } else { CHAIN_KICK };
                self.kick_run = if quick { self.kick_run % 3 + 1 } else { 1 };
                // After a roundkick the next kick starts a new run.
                self.since_kick = if self.kick_run == 3 { 9.0 } else { 0.0 };
                match self.kick_run {
                    1 => id,
                    2 => { blip::bot::add("roundhouses", 1.0); MoveId::Roundhouse }
                    _ => { blip::bot::add("roundkicks", 1.0); MoveId::Roundkick }
                }
            }
            _ => id,
        }
    }

    /// Down pressed: twice within SWITCH_TAP, standing free, changes the leg
    /// in front. Kicks come off the front leg, so it changes how they come.
    pub(crate) fn tap_down(&mut self) {
        if self.down_tap < SWITCH_TAP && self.free() && !self.airborne() {
            self.far_leads = !self.far_leads;
            self.down_tap = 9.0;
            blip::bot::add("stance_switches", 1.0);
        } else {
            self.down_tap = 0.0;
        }
    }

    /// Begin move `id`: reset the clocks, and set what depends on how it
    /// started (the chain hand, the step in, the flying arc).
    pub(crate) fn start_attack(&mut self, id: MoveId) {
        let follows = self.can_cancel();
        (self.toss, self.crashed) = (None, false);
        self.finishing = self.completes_combo(id);
        let id = if !self.finishing { self.in_a_run(id) }
            else if self.keys & 1 == 1 { MoveId::Roundkick } else { MoveId::Haymaker };
        if self.finishing {
            blip::bot::add("combos", 1.0);
            (self.punch_run, self.kick_run, self.since_kick) = (0, 0, 9.0);
        }
        self.stumble_roll = self.stumble_roll.wrapping_mul(5).wrapping_add(3) % 17;
        // Both buttons throw the first trick at half strength; the stick's own move throws any of the three at full.
        let (id, with_stick) = if let MoveId::Trick(n) = id { self.trick = n; (MoveId::Special, true) }
            else { self.trick = 0; (id, false) };
        self.superb = id == MoveId::Special && !with_stick && self.spirit_full();
        if self.superb {
            (self.spirit, self.tired, self.special_worn) = (0.0, false, false);
            self.special_rest = SPECIAL_REST;
        } else if id == MoveId::Special {
            self.tired = !with_stick || self.special_rest > 0.0;
            self.special_worn = self.special_rest > 0.0;
            self.special_rest = SPECIAL_REST;
            blip::bot::add("specials", 1.0);
            if with_stick { blip::bot::add(["trick_1", "trick_2", "trick_3"][self.trick as usize], 1.0); }
        }
        if matches!(id, MoveId::LowPunch | MoveId::HighPunch) {
            self.alt_punch = self.since_punch < CHAIN_PUNCH && !self.alt_punch;
            self.since_punch = 0.0;
        }
        // The hook is thrown with the near hand, after the cross.
        if id == MoveId::Hook { self.alt_punch = false; }
        if let Some(kind) = BLOWS.iter().position(|&m| m == id) {
            self.ways[kind] = self.ways[kind].wrapping_add(1);
            self.way = self.ways[kind];
        }
        self.stumble = 0.0;
        self.act = Act::Attack;
        self.mv = id;
        self.t = 0.0;
        self.hit_done = matches!(self.special(), Special::DriveBy | Special::Counter) && id == MoveId::Special;
        self.hit_clean = false;
        (self.countered, self.clashed) = (false, false);
        self.juggled = false;
        self.strikes = 0;
        self.cancel_t = 0.0;
        // A blow that follows one that landed steps in after the body it pushed back (18 px a blow): without the step
        // the second punch of a combo fell 9 px short.
        if self.finishing { self.vx = self.facing * 170.0; }
        else if follows && !self.airborne() && button_of(id).is_some() { self.vx = self.facing * 130.0; }
        // The flying kick sets its own arc, flatter and faster than a jump;
        // thrown early in a jump it levels that jump off.
        if id == MoveId::FlyingKick {
            let launch = FLY_VY * self.arch().jump_scale;
            if self.airborne() {
                // Thrown mid-jump it must peak where it would off the floor,
                // so the rise already spent counts against the arc.
                let peak = launch * launch / (2.0 * GRAVITY);
                let risen = (FLOOR_Y - self.y).max(0.0);
                self.vy = -(2.0 * GRAVITY * (peak - risen).max(0.0)).sqrt();
            } else {
                self.vy = launch;
                self.y -= 0.5;
            }
            self.vx = self.facing * FLY_SPEED;
        }
    }

    /// Is this fighter inside the window where a landed light attack can
    /// be cancelled into something else?
    pub(crate) fn can_cancel(&self) -> bool {
        self.act == Act::Attack && self.cancel_t > 0.0 && self.keys_n < COMBO_LEN
    }
}

/// A body sent up by an uppercut or a rising fist, or thrown back by the wall, is open to one more blow on its way down.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Loft { Closed, Open, Spent }

/// A way to throw somebody (`draw/throws.rs` shows them).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Toss {
    /// Over the shoulder, down behind where the thrower was looking.
    Over,
    /// A leg reaped from under them.
    Reap,
    /// The feet swept away.
    Trip,
    /// Heaved to the chest and flung.
    Heave,
    /// Up by the collar in one hand.
    Lift,
    /// Swung round the hip.
    Sling,
    /// Up into the air together and down head first.
    Drive,
}

impl Toss {
    /// How high the body goes, and how fast along.
    pub(crate) fn flight(self) -> (f32, f32) {
        match self {
            Self::Over => (40.0, 0.0),
            Self::Heave => (60.0, 98.0),
            // (At 60 px/s they landed at the thrower's feet and a crouched guard outlived standing still by 7% of
            // rounds, not the 9% it had been.)
            _ => (34.0, 130.0),
        }
    }
}

/// A way to lose one's footing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Slip {
    /// The small sway anybody gives now and then after a miss.
    Wobble,
    /// A toe caught on the boards mid-walk: pitched forward, and caught on the front foot.
    Trip,
    /// A big blow that met nothing: carried on over the front foot.
    Topple,
    /// A sweep or a special that met nothing: the feet sliding apart.
    Skid,
}

impl Slip {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 4] = [Self::Wobble, Self::Trip, Self::Topple, Self::Skid];
    /// How long it lasts.
    pub(crate) fn secs(self) -> f32 { if self == Self::Wobble { 0.34 } else { 0.6 } }
}

/// Which button a move is thrown with: false punch, true kick; none for a special or a throw, which end a combo.
fn button_of(id: MoveId) -> Option<bool> {
    match id {
        MoveId::LowPunch | MoveId::HighPunch | MoveId::Uppercut => Some(false),
        MoveId::LowKick | MoveId::HighKick | MoveId::Sweep => Some(true),
        _ => None,
    }
}

/// The fighter's own combo as `Fighter::keys` counts it.
pub(crate) fn combo_keys(who: usize) -> Option<u8> {
    let keys = FIGHTERS[who].combo.0;
    (!keys.is_empty()).then(|| keys.bytes().fold(0, |k, b| k << 1 | (b == b'K') as u8))
}

/// The next button of `f`'s own combo (true a kick), while a blow that landed leaves it open.
pub(crate) fn next_in_combo(f: &Fighter) -> Option<bool> {
    let own = combo_keys(f.who)?;
    if !f.can_cancel() || f.keys != own >> (COMBO_LEN - f.keys_n) { return None; }
    Some(own >> (COMBO_LEN - f.keys_n - 1) & 1 == 1)
}
