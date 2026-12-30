//! One fighter in a round: where they are, what they are doing, and the
//! questions the rules ask of them (how tall, how far, what can they do).

use super::*;

/// What a fighter is doing. One at a time, and each with its own clock
/// (`Fighter::t`).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Act { Idle, Walk, Crouch, Air, Attack, Block, Hitstun, Knockdown, Victory, Defeat, Bow }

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

    // Drawing blends from the previous action and timer at each handover.
    pub(crate) shown: Act,
    pub(crate) shown_t: f32,
    pub(crate) shown_mv: MoveId,
    /// Whether the last-seen action was off the ground, and how fast.
    /// The airborne pose is read off vertical speed, so remembering the
    /// action without the speed remembers nothing.
    pub(crate) shown_air: bool,
    pub(crate) shown_vy: f32,
    pub(crate) prev_act: Act,
    pub(crate) prev_mv: MoveId,
    pub(crate) prev_t: f32,
    pub(crate) prev_air: bool,
    pub(crate) prev_vy: f32,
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
    /// The blow behind this hitstun: to the legs (a knee buckles), the body (it folds over it) or the
    /// head (it snaps back), and how hard, about 1 for a medium blow. Drawing state only.
    pub(crate) struck_legs: bool,
    pub(crate) struck_body: bool,
    pub(crate) struck_force: f32,
    /// The blow that put this fighter down, for how they fall: a throw turns the body over in the air, a
    /// sweep takes the legs and drops it where it stood, an uppercut launches it. Drawing state only.
    pub(crate) downed_by: MoveId,
    /// Carried up and coming down head first under whoever has hold of them (BRUTUS' and GAMMA's grabs).
    pub(crate) driven: bool,
    /// Seconds this fall spends in the air, from the arc it was launched on (see `launch`).
    pub(crate) fall: f32,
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
    /// How far a flier has tipped over into level flight, 0 to 1, eased so
    /// the picture does not snap with the stick. Drawing state only.
    pub(crate) soar: f32,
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
    /// Seconds left wrapped in a web, the blows taken in it, and the time
    /// after it during which another web will not hold.
    pub(crate) webbed: f32,
    pub(crate) web_hits: u8,
    pub(crate) web_rest: f32,
    /// Punches thrown in quick succession change hands: this one is with the
    /// far hand. `since_punch` is the time since the last one started.
    pub(crate) alt_punch: bool,
    /// Alternating high-kick leg, including while standing still.
    pub(crate) alt_kick: bool,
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
    /// This round's call for the other turtles has been made; and whether
    /// the special now under way is that call.
    pub(crate) called: bool,
    pub(crate) calling: bool,
    /// Where the laser will go: where the opponent stood when the stare began.
    pub(crate) aim: Option<(f32, f32)>,
    pub(crate) was_toward: bool,
    /// A rage jump is on its way down: the landing shakes the floor.
    pub(crate) stomp: bool,
    /// What just happened to this fighter's blow, for `update_fight` to
    /// announce: it landed as a counter, or it was turned by a guard impact.
    pub(crate) countered: bool,
    pub(crate) turned: bool,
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

/// DRAKE's nunchaku (the user asked for a long sequence that steps in, trick after trick, until it is blocked or
/// the opponent is down): a whirl, then up to six strikes a fifth of a second apart, a step forward with each; a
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
            shown: Act::Idle, shown_t: 0.0, shown_mv: MoveId::LowPunch,
            shown_air: false, shown_vy: 0.0, prev_air: false, prev_vy: 0.0,
            prev_act: Act::Idle, prev_mv: MoveId::LowPunch, prev_t: 0.0, blend: 0.0,
            blend_len: POSE_BLEND, land: 0.0, land_force: 0.0, struck_legs: false, struck_body: false, struck_force: 1.0,
            downed_by: MoveId::LowPunch, driven: false, fall: FALL, push: 0.0, bows: false, taunt: 0.0, strikes: 0, shown_facing: facing, turn: 0.0,
            soar: 0.0, stomp: false, parry_t: 0.0, throw_rest: 0.0, special_rest: 0.0, tired: false, special_worn: false, trick: 0,
            loft: Loft::Closed, spirit: 0.0, superb: false, last_kind: 0, kinds: 0, flair: 0, juggled: false,
            webbed: 0.0, web_hits: 0, web_rest: 0.0, called: false, calling: false, aim: None,
            alt_punch: false, alt_kick: false, stumble_roll: 0, stumble: 0.0, slip: Slip::Wobble, walked: 0.0, stagger: 0.0,
            since_punch: 9.0, far_leads: false, punch_run: 0, kick_run: 0, since_kick: 9.0, down_tap: 9.0, was_down: false,
            daze: 0.0, dizzy: 0.0, dazed: false, was_toward: false, countered: false, turned: false,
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
        self.driven = false;
        self.stomp = false;
        self.fall = self.air_time();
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
    /// How big, as a multiple of a grown fighter.
    /// Whether this fighter's clock passed `at` seconds into the current action during the last `dt`.
    pub(crate) fn reached(&self, at: f32, dt: f32) -> bool { self.t >= at && self.t - dt < at }

    pub(crate) fn size(&self) -> f32 { self.arch().size }
    /// How fast a ground attack throws the body forward. Nothing for a
    /// full-size fighter; a small one has half the reach and has to leap in
    /// behind every blow, which leaves them in the other's face if it misses.
    pub(crate) fn lunge(&self) -> f32 { (1.0 - self.size()).max(0.0) * LUNGE }
    /// Down to the last quarter of the bar (see `RAGE`).
    pub(crate) fn enraged(&self) -> bool {
        let a = self.arch();
        self.health > 0 && self.health * 4 <= a.health
    }
    /// A turtle guarding low is inside its shell, where nothing chips it.
    pub(crate) fn shelled(&self) -> bool {
        self.arch().build == Build::Turtle && self.act == Act::Block && self.crouch_block
    }
    /// Flies instead of jumping: up rises, down lands, no gravity between.
    pub(crate) fn flies(&self) -> bool { self.arch().build == Build::Caped }
    /// In the air under their own power, as opposed to falling.
    pub(crate) fn soaring(&self) -> bool {
        self.flies() && self.airborne() && matches!(self.act, Act::Air | Act::Attack)
    }
    /// The punch that sends them flying, whatever it hits.
    pub(crate) fn epic_punch(&self) -> bool {
        self.flies() && matches!(self.mv, MoveId::HighPunch | MoveId::LowPunch | MoveId::JumpPunch | MoveId::Uppercut)
    }
    /// Lose health to a blow; webbing ends after two landed hits.
    /// Remember how a blow landed, for the picture: at `height` px off the floor, for `damage`.
    pub(crate) fn struck(&mut self, height: f32, damage: i32) {
        self.struck_legs = height < self.height() * 0.30;
        self.struck_body = !self.struck_legs && height < self.height() * 0.62;
        // A jab rocks a fighter a little (5 damage, 0.6), a heavy kick a lot (17 and more, 1.4).
        // Each blow more of a combo rocks them a little further (combo is counted before this is called).
        let run = 1.0 + 0.08 * (self.combo - 1).clamp(0, 4) as f32;
        self.struck_force = ((0.35 + damage as f32 / 16.0) * run).clamp(0.6, 1.5);
    }
    pub(crate) fn hurt(&mut self, damage: i32) {
        // A web takes two blows and no more, whatever they cost.
        if self.webbed > 0.0 && damage > 0 {
            self.web_hits += 1;
            if self.web_hits >= WEB_HITS { self.unweb(); }
        }
        self.health = (self.health - damage).max(0);
    }
    /// Wrap this fighter up, unless a web has only just come off.
    pub(crate) fn web(&mut self) -> bool {
        if self.webbed > 0.0 || self.web_rest > 0.0 { return false; }
        self.webbed = WEB_SECS;
        self.web_hits = 0;
        self.vx = 0.0;
        true
    }
    /// Out of the web, and safe from another for a while.
    pub(crate) fn unweb(&mut self) {
        self.webbed = 0.0;
        self.web_rest = WEB_REST;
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
        } else if self.tired && own { MoveData { damage: m.damage / 2, ..m } } else { m };
        let a = self.arch();
        // Reach is the fighter's own; height is where the blow is aimed, and
        // nobody strikes over the head of a smaller opponent.
        let aim = a.size.min(self.foe_size);
        let rage = if self.enraged() { RAGE } else { 1.0 };
        // The laser's stare is its tell, and the laser ends the round: it lasts long enough to see and get
        // out of a blow already thrown. At 11 frames the bot, caught mid-kick, lost both rounds to it in 4 of 4 fights; at 24, one.
        let startup = if own && self.special() == Special::LaserVision { LASER_STARE } else { m.startup };
        // The one-inch punch: jab's reach, quicker out than the shared special (7 frames against 11). Its
        // danger is its range: only from touching distance.
        let one_inch = own && self.special() == Special::OneInch;
        let (startup, reach) = if one_inch { (7.0, move_data(MoveId::LowPunch).reach) } else { (startup, m.reach) };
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
        if self.act != Act::Attack || self.hit_done || self.calling || self.throwing(Special::Counter) { return None; }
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
    /// started (the chain hand, the call, the lunge, the flying arc).
    pub(crate) fn start_attack(&mut self, id: MoveId) {
        let follows = self.can_cancel();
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
        self.calling = false;
        // (Never the call for help: a super is one blow of the fighter's own.)
        self.superb = id == MoveId::Special && !with_stick && self.has_spirit() && self.spirit_full();
        if self.superb {
            (self.spirit, self.tired, self.special_worn) = (0.0, false, false);
            self.special_rest = SPECIAL_REST;
        } else if id == MoveId::Special {
            // GIOTTO's first special of the round calls the others in, if it can; after that it is the star.
            if self.arch().more[0].0 == Special::Call && (self.trick == 1 || !with_stick) { self.trick = !self.called as u8; }
            self.calling = self.special() == Special::Call;
            if self.calling { self.called = true; }
            // (The laser ends the round.)
            self.tired = (!with_stick || self.special_rest > 0.0) && self.special() != Special::LaserVision;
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
        if id == MoveId::HighKick {
            self.alt_kick = !self.alt_kick;
        }
        self.aim = None;
        self.stumble = 0.0;
        self.act = Act::Attack;
        self.mv = id;
        self.t = 0.0;
        self.hit_done = matches!(self.special(), Special::DriveBy | Special::Counter) && id == MoveId::Special;
        self.hit_clean = false;
        self.countered = false;
        self.juggled = false;
        self.strikes = 0;
        self.stomp = id == MoveId::JumpKick && self.arch().build == Build::Giant;
        self.cancel_t = 0.0;
        // A blow that follows one that landed steps in after the body it pushed back (18 px a blow): without the step
        // the second punch of a combo fell 9 px short.
        if self.finishing { self.vx = self.facing * 170.0; }
        else if follows && !self.airborne() && button_of(id).is_some() { self.vx = self.facing * self.lunge().max(130.0); }
        else if !self.airborne() && matches!(id, MoveId::LowPunch | MoveId::HighPunch
            | MoveId::LowKick | MoveId::HighKick | MoveId::Sweep | MoveId::Uppercut) {
            self.vx = self.facing * self.lunge();
        }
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

/// A way to lose one's footing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Slip {
    /// The small sway anybody gives now and then after a miss.
    Wobble,
    /// A toe caught on the boards mid-walk: pitched forward, the arms going round, caught on the front foot.
    Trip,
    /// A punch that met nothing: teetering over the toes.
    Topple,
    /// A kick that met nothing: hopping, the shin held.
    Hop,
    /// A sweep or a special that met nothing: the feet sliding apart.
    Skid,
}

impl Slip {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 5] = [Self::Wobble, Self::Trip, Self::Topple, Self::Hop, Self::Skid];
    /// How long it lasts.
    pub(crate) fn secs(self) -> f32 { if self == Self::Wobble { 0.34 } else { 0.8 } }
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
