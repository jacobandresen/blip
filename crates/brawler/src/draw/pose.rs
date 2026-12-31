//! Poses: where the hips, head, hands and feet are for every action and
//! every frame of it, and the skeleton solved from them. Attack poses are
//! built from the move table, so the drawn fist is where the hitbox is.

use super::keyed::smooth;
use super::*;

/// Every joint that is placed rather than solved.
#[derive(Copy, Clone)]
pub(crate) struct Pose {
    pub(crate) hip: P,
    pub(crate) head: P,
    pub(crate) lead_hand: P,
    pub(crate) rear_hand: P,
    /// The near foot. Attacks with a leg are always thrown with this
    /// one, because the near leg is the one drawn in front of the body.
    pub(crate) lead_foot: P,
    pub(crate) rear_foot: P,
    /// Hands open — a grab, or a palm — rather than closed into fists.
    pub(crate) open: bool,
    /// How far each heel is raised, in radians (see `draw_leg`).
    pub(crate) lead_heel: f32,
    pub(crate) rear_heel: f32,
    /// How far the shoulders are turned: 0 is the open stance, chest to the
    /// viewer, the near shoulder back and the far one forward; 1 has the near
    /// shoulder driven through in front, as at the end of a punch.
    pub(crate) twist: f32,
    /// The whole body in the round, where it is more than the points above (a recorded blow): they follow from it.
    pub(crate) body: Option<Body>,
}

impl Pose {
    /// This point moved `k` of the way to `o`.
    pub(crate) fn to(self, o: Self, k: f32) -> Self {
        Self {
            hip: self.hip.to(o.hip, k),
            head: self.head.to(o.head, k),
            lead_hand: self.lead_hand.to(o.lead_hand, k),
            rear_hand: self.rear_hand.to(o.rear_hand, k),
            lead_foot: self.lead_foot.to(o.lead_foot, k),
            rear_foot: self.rear_foot.to(o.rear_foot, k),
            open: if k < 0.5 { self.open } else { o.open },
            lead_heel: self.lead_heel + (o.lead_heel - self.lead_heel) * k,
            rear_heel: self.rear_heel + (o.rear_heel - self.rear_heel) * k,
            twist: self.twist + (o.twist - self.twist) * k,
            body: (self.body.is_some() || o.body.is_some()).then(|| Body::of(&self).to(&Body::of(&o), k)),
        }
    }
}

pub(crate) const SPINE: f32 = 0.73;
pub(crate) const SHOULDERS_BACK: f32 = 2.4;

/// The neck, derived from the spine: most of the way up it and a little
/// behind.
pub(crate) fn neck_of(q: &Pose) -> P {
    let (dx, du) = (q.head.f - q.hip.f, q.head.u - q.hip.u);
    let len = (dx * dx + du * du).sqrt().max(0.001);
    let (ux, uu) = (dx / len, du / len);
    p(q.hip.f + ux * len * SPINE - uu * SHOULDERS_BACK,
      q.hip.u + uu * len * SPINE + ux * SHOULDERS_BACK)
}

/// How one fighter carries themself: offsets on the shared stance, so the
/// fighters do not stand as one.
pub(crate) struct Style {
    /// The idle bounce: how fast (radians a second) and how big.
    pub(crate) rate: f32,
    pub(crate) amp: f32,
    /// Hips this much lower, feet this much further apart, head this much
    /// further forward.
    pub(crate) sink: f32,
    pub(crate) wide: f32,
    pub(crate) lean: f32,
    /// Where the guard is held, as offsets on the standard hands.
    pub(crate) lead: P,
    pub(crate) rear: P,
    /// Open hands in the guard: a grappler, not a boxer.
    pub(crate) open: bool,
}

/// A `Style`, positionally: what `STYLES` is written in.
pub(crate) const fn style(rate: f32, amp: f32, sink: f32, wide: f32, lean: f32, lead: P, rear: P,
               open: bool) -> Style {
    Style { rate, amp, sink, wide, lean, lead, rear, open }
}

/// The martial art a fighter moves in. Studied from open references and footage (see the notes beside
/// `ARTS`): it decides the stance's extra motion, how a punch is thrown and which kicks come out.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Art {
    /// Shotokan: a long front stance under every punch, the other fist pulled back to the hip (hikite).
    Karate,
    /// A wrestler's crouch: open hands low and forward.
    Wrestling,
    /// Up on the toes, hands low, kicks high with the body laid well back.
    Taekwondo,
    /// Southern tiger-crane: a low horse stance, clawed hands, palm strikes.
    HungGar,
    /// Tall and square, a high guard, the lead foot light; the shin kick with the arm swung down.
    MuayThai,
    /// Chin down behind both fists, elbows in, slipping the head side to side.
    Boxing,
    /// Jeet kune do: strong side forward, bouncing on the balls of the feet, the lead hand low and loose;
    /// the straight lead, the stop kick at the knee, the lead side kick.
    JeetKuneDo,
    /// Everyone else keeps the style they had.
    Own,
}

/// One per fighter, in roster order.
pub(crate) const ARTS: [Art; FIGHTERS.len()] = {
    use Art::*;
    // RYUKA BRUTUS KESTREL JADE REGENT KITE AURELIA MACK DRAKE LANCER
    [Karate, Wrestling, Taekwondo, HungGar, Own, MuayThai, Own, Boxing, JeetKuneDo, Karate]
};

/// One per fighter, in roster order.
pub(crate) const STYLES: [Style; FIGHTERS.len()] = [
    // RYUKA: the textbook karate stance.
    style(4.4, 1.0, 0.0, 0.0, 0.0, p(0.0, 0.0), p(0.0, 0.0), false),
    // BRUTUS: a wrestler, wide and low, open hands ready to grab.
    style(3.0, 0.8, 3.0, 4.0, 2.0, p(-4.0, -8.0), p(-4.0, -13.0), true),
    // KESTREL: taekwondo, light on the toes and side-on, the hands carried low.
    style(6.5, 1.6, 0.0, -3.0, -2.0, p(-3.0, -10.0), p(-4.0, -13.0), false),
    // JADE: Hung Gar, sat low in a wide horse stance, the clawed hands out in front.
    style(2.6, 0.6, 6.0, 5.0, 0.0, p(-1.0, 4.0), p(2.0, -4.0), true),
    style(2.8, 0.5, 2.0, 5.0, 3.0, p(-5.0, -2.0), p(-4.0, -10.0), false),
    // KITE: Muay Thai, tall and square, the guard high by the brow, the lead foot light.
    style(3.6, 0.8, -1.0, -6.0, -3.0, p(-4.0, 13.0), p(-2.0, 14.0), false),
    style(2.7, 0.7, 4.0, 5.0, 1.0, p(-1.0, -3.0), p(-4.0, -9.0), true),
    // MACK: a boxer, chin down behind both fists, elbows in; the head slips side to side (see `stance`).
    style(4.8, 1.1, 2.0, 0.0, 3.0, p(-1.0, 7.0), p(-6.0, 8.0), false),
    // DRAKE: the on-guard of jeet kune do, light and bouncing, the lead hand low, the rear by the chin.
    // (The lead hand at chest height, from Way of the Dragon's on-guard; it was carried low.)
    style(7.0, 1.4, 2.0, -2.0, 2.0, p(0.0, 2.0), p(-6.0, 12.0), false),
    // LANCER: the American karate champion's on-guard from Way of the Dragon: upright, light on his feet, both fists carried at
    // the height of the chest.
    // (Hips level with RYUKA's and feet 3 nearer: higher, the knees locked straight.)
    style(5.0, 1.2, 0.0, -3.0, -2.0, p(-4.0, -4.0), p(-5.0, 3.0), false),
];

/// The stance: weight back, knees bent, both hands up, side on. Everything
/// departs from and returns to this. `bob` is the idle bounce, -1..1: the
/// whole body rides it, the hands a little further.
pub(crate) fn stance(bob: f32, who: usize) -> Pose { stance_by(bob, who, 1.0) }

/// `stance`, with only `own` (0 to 1) of the fighter's own shape on top of the plain one: the moves are built on the
/// plain one, and start and end nearer to it.
fn stance_by(bob: f32, who: usize, own: f32) -> Pose {
    let s = &STYLES[who];
    let bob = bob * s.amp;
    let mut q = Pose {
        // (The bounce is a fighter's: at 1.2 px of hip it read as standing still.)
        hip: p(0.0, HIP_U - 1.0 - s.sink + bob * 1.8),
        head: p(3.0 + s.lean, HEAD_U - 1.0 - s.sink - s.lean * 0.35 + bob * 2.1),
        // The near fist is held back at the chest; the far one leads, out
        // past it and higher, so both show.
        lead_hand: p(22.0 + s.rear.f, 70.0 + s.rear.u - s.sink + bob * 2.6),
        rear_hand: p(35.0 + s.lead.f, 79.0 + s.lead.u - s.sink + bob * 3.0),
        lead_foot: p(24.0 + s.wide, 0.0),
        rear_foot: p(-22.0 - s.wide, 0.0),
        open: s.open,
        // The quick ones (a bounce rate over 5.5) are up on their toes, a heel at a time.
        lead_heel: if s.rate > 5.5 { 0.35 * bob.max(0.0) } else { 0.0 },
        rear_heel: 0.30 + 0.10 * bob + if s.rate > 5.5 { 0.25 * (-bob).max(0.0) } else { 0.0 },
        twist: 0.0, body: None,
    };
    let plain = q;
    silhouette(&mut q, bob, who);
    plain.to(q, own)
}

/// Each fighter's own shape at rest, so that they could be told apart as shadows: how high they carry the hips, where
/// the trunk leans, how wide the feet are and where the hands wait. (Before, all of them stood in RYUKA's bent-kneed
/// karate stance with the hands moved a little.) RYUKA keeps his. The hands wait about 30 px from the shoulders, the elbows
/// bent to a right angle or a little more: farther out the arms went straight and read as sticks.
fn silhouette(q: &mut Pose, bob: f32, who: usize) {
    let up = bob.clamp(0.0, 1.0);
    let set = |q: &mut Pose, hip: P, head: P, near: P, far: P, feet: (f32, f32)| {
        (q.hip, q.head, q.lead_hand, q.rear_hand) = (hip, head, near, far);
        (q.lead_foot, q.rear_foot) = (p(feet.0, 0.0), p(feet.1, 0.0));
    };
    match FIGHTERS[who].name {
        // Planted wide with both knees bent and the back straight, the whole of him breathing up and down between his fists.
        "RYUKA" => {
            set(q, p(-1.0 + bob, 49.5 + 1.2 * bob), p(3.0 + 1.5 * bob, 101.0 + 1.6 * bob),
                p(21.0, 71.0 + 2.4 * bob), p(36.0 + bob, 81.0 + 2.8 * bob), (31.0, -27.0));
            q.rear_heel = 0.25;
        }
        // A wrestler's crouch: sat back over both flat feet, trunk pitched forward, both hands out low for the legs,
        // pawing in turn.
        "BRUTUS" => {
            set(q, p(-15.0 + 1.5 * bob, 43.0 + bob), p(17.0 + 3.0 * bob, 84.0 + 1.5 * bob),
                p(33.0 + 5.0 * up, 45.0 + 3.0 * bob), p(48.0 - 4.0 * bob, 64.0 - 2.0 * bob), (22.0, -13.0));
            q.rear_heel = 0.05;
        }
        // Upright and narrow on the back leg, the front foot skipping, the hands down.
        "KESTREL" => {
            set(q, p(-5.0 + 2.0 * bob, 55.0 + 1.5 * bob), p(-6.0 + 2.5 * bob, 108.0 + 2.0 * bob),
                p(12.0 - 2.0 * bob, 60.0), p(24.0 + 3.0 * bob, 67.0 + 2.0 * bob), (14.0, -13.0));
            q.lead_foot.u = 3.0 * up;
            q.lead_heel = 0.55;
        }
        // A long bow stance, the back leg driven straight, one claw high and one low, changing places slowly.
        "JADE" => {
            set(q, p(0.0, 45.0 - bob.abs()), p(1.0, 97.0 - bob.abs()),
                p(24.0 - 2.0 * bob, 61.0 + 4.0 * bob), p(28.0 + 2.0 * bob, 97.0 - 4.0 * bob), (34.0, -34.0));
            q.rear_heel = 0.1;
        }
        // Erect, one arm behind the back, the other hand held out as if to be kissed.
        "REGENT" => {
            set(q, p(0.0, 55.5), p(-2.0 - bob, 109.0 + 0.6 * bob), p(-15.0, 60.0), p(33.0, 83.0 + 2.5 * bob), (12.0, -12.0));
            q.open = true;
            q.rear_heel = 0.05;
        }
        // Tall and square, the guard at the brow, the lead knee beating time.
        "KITE" => {
            set(q, p(-4.0, 55.0 + bob), p(-3.0, 107.0 + 1.2 * bob), p(17.0 - bob, 93.0 + bob), p(27.0 + bob, 99.0 - bob), (14.0, -12.0));
            q.lead_foot.u = 4.0 * up;
            q.lead_heel = 0.4;
        }
        // Behind the bracer as behind a shield, the other hand drawn back to the ribs.
        "AURELIA" => set(q, p(-2.0 + 1.5 * bob, 50.0 + bob), p(1.0 + 1.5 * bob, 102.0 + bob),
            p(4.0 - 2.0 * bob, 71.0 + bob), p(32.0 + 2.0 * bob, 89.0 + 2.0 * bob), (30.0, -26.0)),
        // Peek-a-boo: folded small behind both gloves, the head never where it was.
        "MACK" => set(q, p(-4.0 + 3.0 * bob, 49.5 - 2.0 * bob.abs()), p(9.0 + 7.0 * bob, 95.0 - 4.0 * bob.abs()),
            p(26.0 + 5.0 * bob, 79.0 - 3.0 * bob.abs()), p(32.0 + 5.0 * bob, 90.0 - 3.0 * bob.abs()), (18.0, -16.0)),
        // Side on and springing, the lead hand low and loose, the rear one by the chin.
        "DRAKE" => {
            set(q, p(-2.0 + 4.0 * bob, 50.0 + 3.5 * up), p(-1.0 + 4.5 * bob, 101.0 + 4.0 * up),
                p(17.0 + 4.0 * bob, 86.0 + 3.0 * up), p(34.0 + 6.0 * bob, 65.0 - 3.0 * bob), (24.0 + 2.5 * bob, -20.0 + 2.0 * bob));
            (q.lead_heel, q.rear_heel) = (0.45 * up, 0.55);
        }
        // As in the Colosseum: tall, the chest open, both fists shut and carried low before it, the forearms level; nothing up by
        // the face.
        "LANCER" => set(q, p(-2.0 + 3.0 * bob, 52.0 + 1.6 * bob), p(-5.0 + 3.0 * bob, 104.0 + 2.0 * bob),
            p(16.0 + bob, 73.0 + 1.5 * bob), p(31.0 + 3.0 * bob, 74.0 + 2.0 * bob), (20.0, -20.0)),
        _ => {}
    }
    // The shoulders turn a little with every breath, but for those who bounce.
    if STYLES[who].rate < 5.0 { q.twist = 0.12 * bob.max(0.0); }
}

/// The neutral crouch used for recovery transitions.
pub(crate) fn crouched(bob: f32) -> Pose {
    Pose {
        hip: p(-2.0, C_HIP + bob * 0.5),
        head: p(2.0, C_HEAD + bob * 0.6),
        lead_hand: p(12.0, 34.0 + bob * 0.6),
        rear_hand: p(28.0, 41.0 + bob * 0.8),
        lead_foot: p(18.0, 0.0),
        rear_foot: p(-19.0, 0.0),
        open: false,
        lead_heel: 0.10,
        rear_heel: 0.55,
        twist: 0.0, body: None,
    }
}

/// Each fighter's own crouch, tailored to their martial art and build while staying inside the shared crouch hurtbox.
pub(crate) fn crouched_for(bob: f32, who: usize) -> Pose {
    let mut c = crouch_guard(bob, who);
    // Each folds up in their own way: hips and head moved (forward, up), and the front and back foot (forward).
    let ((hf, hu), (nf, nu), lead, rear) = match FIGHTERS[who].name {
        // Down among the other's legs.
        "BRUTUS" => ((-4.0, 1.0), (10.0, -4.0), 3.0, -4.0),
        // On her toes, narrow and upright.
        "KESTREL" => ((-1.0, 2.0), (-3.0, 4.0), -4.0, 5.0),
        "REGENT" => ((1.0, 2.0), (-3.0, 5.0), -5.0, -6.0),
        // Pu bu: sat on the back leg, the front one long along the floor.
        "JADE" => ((-8.0, 0.0), (-5.0, 1.0), 14.0, 5.0),
        "KITE" => ((0.0, 2.0), (1.0, 3.0), -3.0, 3.0),
        // Braced wide behind the bracer.
        "AURELIA" => ((-1.0, 1.0), (3.0, 0.0), 7.0, -7.0),
        // Folded into his gloves.
        "MACK" => ((-2.0, 0.0), (8.0, -5.0), -2.0, 2.0),
        // Weight back, the front leg ready to go.
        "DRAKE" => ((-6.0, 1.0), (-8.0, 1.0), 9.0, 2.0),
        "LANCER" => ((0.0, 2.0), (-4.0, 4.0), -2.0, -2.0),
        _ => return c,
    };
    c.hip = p(c.hip.f + hf, c.hip.u + hu);
    c.head = p(c.head.f + nf, c.head.u + nu);
    for h in [&mut c.lead_hand, &mut c.rear_hand] { *h = p(h.f + nf.max(0.0) * 0.8, h.u + nu * 0.8); }
    c.lead_foot.f += lead;
    c.rear_foot.f += rear;
    c
}

/// Where the hands are in a crouch, by art.
fn crouch_guard(bob: f32, who: usize) -> Pose {
    let mut c = crouched(bob);
    let build = FIGHTERS[who].build;
    match ARTS[who] {
        Art::JeetKuneDo => {
            // Low on-guard: lead hand probing forward, rear fist protecting the chin.
            c.rear_hand = p(32.0 + bob * 0.8, 46.0 + bob * 0.8);
            c.lead_hand = p(14.0, 48.0 + bob * 0.6);
            c.lead_foot.f = 20.0;
        }
        Art::Boxing => {
            // Tight duck-and-cover, both gloves tucked high beside the brow.
            c.head = p(4.0 + bob * 0.8, C_HEAD - 1.5 + bob * 0.5);
            c.lead_hand = p(14.0, 46.0 + bob * 0.6);
            c.rear_hand = p(26.0, 50.0 + bob * 0.7);
        }
        Art::MuayThai => {
            // Compact Thai crouch: tall elbows and high hands ready to check or counter.
            c.head = p(1.0, C_HEAD + 0.5 + bob * 0.6);
            c.lead_hand = p(16.0, 48.0 + bob * 0.6);
            c.rear_hand = p(29.0, 52.0 + bob * 0.8);
            c.lead_heel = 0.25;
        }
        Art::HungGar => {
            // Low tiger crouch: wide feet, clawed hands reaching forward in opposition.
            c.open = true;
            c.lead_foot.f = 22.0;
            c.rear_foot.f = -21.0;
            c.lead_hand = p(16.0, 38.0 + bob * 0.6);
            c.rear_hand = p(34.0 + bob * 0.8, 44.0 + bob * 0.8);
        }
        Art::Taekwondo => {
            // Coiled low sparring squat, light on the toes.
            c.lead_hand = p(16.0, 36.0 + bob * 0.6);
            c.rear_hand = p(31.0, 40.0 + bob * 0.8);
            c.lead_heel = 0.30;
            c.rear_heel = 0.65;
        }
        Art::Wrestling => {
            // Wide low shooter's stance, open hands ready to shoot a double-leg.
            c.open = true;
            c.head = p(5.0, C_HEAD - 1.5 + bob * 0.6);
            c.lead_foot.f = 21.0;
            c.rear_foot.f = -22.0;
            c.lead_hand = p(16.0, 30.0 + bob * 0.6);
            c.rear_hand = p(33.0, 35.0 + bob * 0.8);
        }
        Art::Karate => match build {
            // LANCER: poised duelist crouch with high probing lead hand.
            Build::Duelist => {
                c.lead_hand = p(15.0, 40.0 + bob * 0.6);
                c.rear_hand = p(33.0, 47.0 + bob * 0.8);
                c.rear_heel = 0.60;
            }
            // RYUKA: disciplined karate low stance, near fist cocked near hip/ribs.
            _ => {
                c.lead_hand = p(11.0, 35.0 + bob * 0.6);
                c.rear_hand = p(30.0, 45.0 + bob * 0.8);
            }
        },
        Art::Own => match build {
            // REGENT: composed upright-torso kneel-crouch, dignified and unhurried.
            Build::Uniform => {
                c.head = p(0.0, C_HEAD + 1.0 + bob * 0.4);
                c.lead_hand = p(12.0, 36.0 + bob * 0.5);
                c.rear_hand = p(26.0, 42.0 + bob * 0.6);
                c.lead_heel = 0.0;
            }
            // AURELIA: gladiator low brace, wide base, lead forearm raised like a shield.
            Build::Gladiator => {
                c.open = true;
                c.lead_foot.f = 21.0;
                c.rear_foot.f = -21.0;
                c.lead_hand = p(16.0, 38.0 + bob * 0.6);
                c.rear_hand = p(32.0, 46.0 + bob * 0.7);
            }
            _ => {}
        },
    }
    c
}

/// Off the ground, posed from vertical speed: legs trailing at take-off,
/// tucked at the apex, reaching down on the way in, right at every jump
/// height.
pub(crate) fn airborne_pose(vy: f32) -> Pose {
    let r = (-vy / -JUMP_VY).clamp(-1.0, 1.0);
    let rise = r.max(0.0);
    let fall = (-r).max(0.0);
    let tuck = 1.0 - r.abs();
    let tuck = tuck * tuck * (3.0 - 2.0 * tuck);
    Pose {
        hip: p(-2.0 + 2.0 * fall, 48.0 + 4.0 * tuck),
        head: p(-3.0 - 4.0 * rise + 3.0 * fall, 99.0 + 3.0 * tuck),
        lead_hand: p(15.0 + 2.0 * rise + 2.0 * fall, 60.0 + 14.0 * rise - 4.0 * fall),
        rear_hand: p(27.0 + 2.0 * rise + 6.0 * fall, 69.0 + 14.0 * rise - 2.0 * fall),
        lead_foot: p(14.0 + 4.0 * tuck + 6.0 * fall, 8.0 + 24.0 * tuck),
        rear_foot: p(-16.0 + 6.0 * tuck + 2.0 * fall, 4.0 + 24.0 * tuck),
        open: false,
        lead_heel: 0.45,
        rear_heel: 0.55,
        twist: 0.0, body: None,
    }
}


/// Flat on the floor, head away from whoever put them there.
pub(crate) fn floored() -> Pose {
    Pose {
        hip: p(8.0, 13.0),
        head: p(-43.0, 9.5),
        lead_hand: p(30.0, 8.0),
        rear_hand: p(8.0, 26.0),
        lead_foot: p(26.0, 6.0),
        rear_foot: p(62.0, 8.0),
        open: false,
        lead_heel: 0.3,
        rear_heel: 0.3,
        twist: 0.0, body: None,
    }
}

/// How far ahead of `f` the body of `foe` is at the height of the blow `f` is throwing, in the pose's own pixels, and
/// a little into it: flesh gives, a guard hardly.
pub(crate) fn body_ahead(now: f32, f: &Fighter, foe: &Fighter, idx: usize) -> f32 {
    const GIVE: f32 = 5.0;
    let (b, m) = (foe.arch().bulk * foe.size(), f.scaled(move_data(f.mv)));
    let k = skeleton(Rig::upright(foe.x, foe.y, foe.facing, foe.facing, foe.size()), &pose_of(now, foe, 1 - idx));
    let (y, half, chest) = (f.y - m.height, m.thickness / 2.0, along(k.hip, k.neck, CHEST_AT));
    let mut parts = vec![(k.head, k.head, 12.0, GIVE), (chest, chest, CHEST_R, GIVE), (chest, k.hip, 11.5, GIVE), (k.hip_lead, k.knee_lead, 9.0, GIVE),
        (k.knee_lead, k.ankle_lead, 7.0, GIVE), (k.hip_rear, k.knee_rear, 9.0, GIVE), (k.knee_rear, k.ankle_rear, 7.0, GIVE)];
    if foe.act == Act::Block { parts.extend([(k.elbow_lead, k.hand_lead, 5.0, 1.0), (k.elbow_rear, k.hand_rear, 5.0, 1.0)]); }
    let mut near = f32::MAX;
    for (from, to, r, give) in parts {
        for i in 0..=8 {
            let at = along(from, to, i as f32 / 8.0);
            let off = ((at.1 - y).abs() - half).max(0.0);
            if off < r * b { near = near.min((at.0 - f.x) * f.facing - ((r * b).powi(2) - off * off).sqrt() + give); }
        }
    }
    // (A body right up against the chest still leaves the fist in front of it.)
    if near == f32::MAX { near } else { (near / f.size()).max(26.0) }
}

/// The body raised until no leg it stands on looks like a kneeling one: its shin no more than `lean` radians from
/// upright (drawn, with the ankle over a flat foot, a quarter more), or the leg all but straight.
fn off_the_knee(mut q: Pose, lean: f32) -> Pose {
    const MOST: f32 = 9.0;
    let mut raise = 0.0f32;
    for (foot, socket) in [(q.lead_foot, 4.5), (q.rear_foot, 2.0)] {
        let planted = (1.0 - foot.u / 6.0).clamp(0.0, 1.0);
        let back = q.hip.f + socket - foot.f;
        let kneels = |by: f32| {
            let up = q.hip.u + by - foot.u;
            let leg = back.hypot(up);
            leg < 57.0 && (back / up).atan() + (leg / (THIGH + SHIN)).acos() > lean
        };
        if planted == 0.0 || !kneels(0.0) { continue; }
        let (mut lo, mut hi) = (0.0, MOST);
        for _ in 0..8 { let mid = (lo + hi) / 2.0; if kneels(mid) { lo = mid; } else { hi = mid; } }
        raise = raise.max(hi * planted);
    }
    for j in [&mut q.hip, &mut q.head, &mut q.lead_hand, &mut q.rear_hand] { j.u += raise; }
    q
}

/// How far through its own animation an attack is: out through startup,
/// held while it can hit, snapped back through recovery.
pub(crate) fn extension(f: &Fighter, m: &MoveData) -> f32 {
    let start = m.startup * F;
    let end = start + m.active * F;
    if f.t < start {
        let k = (f.t / start.max(0.0001)).clamp(0.0, 1.0);
        const COIL: f32 = 0.28;
        if k < COIL {
            // The slower the blow, the further it is drawn back first: a jab barely, a high kick a lot.
            let draw = (0.08 + 0.01 * m.startup).min(0.24);
            return -draw * (std::f32::consts::PI * k / COIL).sin();
        }
        let k = (k - COIL) / (1.0 - COIL);
        k * k * (3.0 - 2.0 * k)
    } else if f.t <= end {
        // A snap at full stretch: a touch past, and settled back by the end of the hit.
        let k = ((f.t - start) / (m.active * F).max(0.0001)).clamp(0.0, 1.0);
        1.0 + 0.04 * (std::f32::consts::PI * k).sin() * (1.0 - k)
    } else {
        let k = ((f.t - end) / (m.recovery * F).max(0.0001)).clamp(0.0, 1.0);
        // DRAKE's blows snap back home in a third of the recovery, as Bruce Lee's do on film; the rest take six tenths.
        let snap = if formless(f.who) { 0.35 } else { 0.6 };
        let back = (k / snap).min(1.0);
        1.0 - back * back * (3.0 - 2.0 * back)
    }
}

/// How a fighter opens the round, before the guard comes up: DRAKE either way, at random, and always warming up before LANCER, as
/// both men do in the Colosseum.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Intro { Bow, WarmUp, Own }

pub(crate) fn intro_now(f: &Fighter) -> Intro {
    match f.arch().build {
        Build::Gi | Build::Suit | Build::Tunic => Intro::Bow,
        Build::Duelist => Intro::WarmUp,
        _ if formless(f.who) && (f.stumble_roll % 2 == 1 || FIGHTERS[f.foe].build == Build::Duelist) => Intro::WarmUp,
        _ => Intro::Own,
    }
}

/// Are the sticks going round at DRAKE's side, before the fight or after it?
pub(crate) fn twirls(f: &Fighter) -> bool {
    formless(f.who) && match f.act {
        Act::Victory => f.t < 1.6 && f.stumble_roll.is_multiple_of(4) && !over_lancer(f),
        Act::Bow => !f.bows && intro_now(f) == Intro::Own && f.t > 0.15 && f.t < 0.6,
        _ => false,
    }
}

/// DRAKE, having beaten LANCER.
pub(crate) fn over_lancer(f: &Fighter) -> bool { formless(f.who) && f.act == Act::Victory && FIGHTERS[f.foe].build == Build::Duelist }
/// The first round of it: he takes a pinch of chest hair. (The match won, he kneels to him.)
pub(crate) fn plucking(f: &Fighter) -> bool { over_lancer(f) && f.rounds < ROUNDS_TO_WIN }

/// How far the nunchaku's sticks reach past the fist when they crack out in line: two sticks and the chain.
pub(crate) const NUNCHAKU: f32 = 30.0;

/// One trick of DRAKE's nunchaku: where the near fist is at the strike (forward and up of where it cracks out
/// level), and the sticks' sweep through the strike, in radians from level forward, up positive.
#[derive(Clone, Copy)]
struct Trick { df: f32, du: f32, from: f32, to: f32 }

const fn tr(df: f32, du: f32, from: f32, to: f32) -> Trick { Trick { df, du, from, to } }

/// Three routines, one picked per throw: Enter the Dragon's figure of eight, forehand and backhand at the head;
/// Fist of Fury's chops, high and low; Game of Death's pokes between whips over the shoulder. Each ends on a big
/// overhead smash, the strike that knocks down.
const ROUTINES: [[Trick; 6]; 3] = [
    [tr(0.0, 4.0, 1.0, -0.6), tr(-4.0, -6.0, -1.0, 0.6), tr(0.0, 4.0, 1.0, -0.6), tr(-4.0, -6.0, -1.0, 0.6),
     tr(0.0, 2.0, 1.1, -0.7), tr(-2.0, 10.0, 1.7, -0.4)],
    [tr(-2.0, 8.0, 1.3, -0.5), tr(-4.0, -10.0, -1.3, 0.3), tr(-2.0, 8.0, 1.3, -0.5), tr(0.0, -14.0, 0.4, -1.1),
     tr(-4.0, -8.0, -1.2, 0.5), tr(-2.0, 10.0, 2.0, -0.6)],
    [tr(4.0, 0.0, 0.08, -0.08), tr(-6.0, 8.0, 1.4, -0.4), tr(4.0, -4.0, 0.08, -0.08), tr(-6.0, 8.0, 1.4, -0.4),
     tr(4.0, 2.0, 0.08, -0.08), tr(-2.0, 10.0, 1.8, -0.5)],
];

/// Where DRAKE's nunchaku routine has the near fist (forward and up of the level strike) and the sticks (radians
/// up from level forward), in the middle of the strikes; `None` in the whirl and the recovery. Through a strike's
/// window the sticks sweep through it; between strikes they twirl on round, half a turn or more, to the next.
pub(crate) fn stick_trick(f: &Fighter) -> Option<(f32, f32, f32)> {
    let (k, _) = f.stick_strike()?;
    let r = &ROUTINES[(f.stumble_roll / 3 % 3) as usize];
    let at = f.t / F - STICK_WHIRL - k as f32 * STICK_EVERY;
    let a = r[k as usize];
    let sweep = STICK_HIT + 1.0;
    if at < sweep {
        let s = at / sweep;
        return Some((a.df, a.du, a.from + (a.to - a.from) * s * s * (3.0 - 2.0 * s)));
    }
    let Some(b) = r.get(k as usize + 1) else { return Some((a.df, a.du, a.to)) };
    let s = ((at - sweep) / (STICK_EVERY - sweep)).clamp(0.0, 1.0);
    let sense = if a.to < a.from { -1.0 } else { 1.0 };
    let mut d = b.from - a.to;
    while d * sense < std::f32::consts::PI { d += sense * std::f32::consts::TAU; }
    let e = s * s * (3.0 - 2.0 * s);
    Some((a.df + (b.df - a.df) * e, a.du + (b.du - a.du) * e, a.to + d * s))
}

/// Jeet kune do has no fixed technique: which one this attack is comes from the fighter's own per-attack
/// roll (`stumble_roll`, a 16-step cycle that every attack advances), so DRAKE never shows the same answer twice
/// in a row and a run still plays the same every time.
pub(crate) fn jkd_pick(f: &Fighter, n: usize) -> usize {
    let m = move_data(f.mv);
    (f.stumble_roll as usize + (m.startup + m.reach) as usize) % n
}

/// What is done with something in the hand: DRAKE's sticks, and MACK's arm out for his car.
fn armed(q: &mut Pose, f: &Fighter) {
    let m = f.scaled(move_data(f.mv));
    let e = extension(f, &m).max(0.0);
    q.open = false;
    if f.special() == Special::DriveBy {
        // It stays out after the car for half the recovery.
        let k = (f.t / F - m.startup - m.active) / m.recovery;
        let e = if k > 0.0 { let back = ((k - 0.5) / 0.45).clamp(0.0, 1.0); 1.0 - back * back * (3.0 - 2.0 * back) } else { e };
        // Waved high to hail it, then pointed straight at whoever it is for.
        q.open = e < 0.55;
        if q.open {
            let k = e / 0.55;
            q.hip = q.hip.to(p(-2.0, HIP_U + 1.0), k);
            q.head = q.head.to(p(-3.0, HEAD_U + 1.0), k);
            q.lead_hand = q.lead_hand.to(p(24.0, 118.0), k);
            q.rear_hand = q.rear_hand.to(p(16.0, 62.0), k);
            q.twist = 0.25 * k;
        } else {
            let k = ((e - 0.55) / 0.45).clamp(0.0, 1.0);
            q.hip = p(-2.0 + 7.0 * k, HIP_U + 1.0 - 2.0 * k);
            q.head = p(-3.0 + 13.0 * k, HEAD_U + 1.0 - 1.0 * k);
            q.lead_foot.f += 7.0 * k;
            q.lead_hand = p(24.0, 118.0).to(p(58.0, 82.0), k);
            q.rear_hand = p(16.0, 62.0).to(p(14.0, 56.0), k);
            q.rear_heel = 0.5 * k;
            q.twist = 0.25 + 0.65 * k;
        }
        return;
    }
    // Through the startup the near hand whirls the sticks round the shoulder; then the arm whips out level and they crack out in
    // line beyond the fist (drawn in `draw_sticks`).
    let tip = p((BODY_W / 2.0 + m.reach / f.size()).min(f.meets) - FIST * f.arch().bulk, m.height / f.size());
    let sh = p(q.head.f + 2.0, q.head.u - 20.0);
    q.lead_hand = if f.t < m.startup * F {
        let a = f.t * 26.0;
        // (Forward of the face and low enough to clear it at the top of the circle.)
        p(sh.f + 20.0 + 6.0 * a.cos(), sh.u - 2.0 + 5.0 * (2.0 * a).sin())
    } else if let Some((df, du, _)) = stick_trick(f) {
        p(tip.f - NUNCHAKU + df, tip.u + du)
    } else {
        p(sh.f + 20.0, sh.u - 2.0).to(p(tip.f - NUNCHAKU, tip.u), e)
    };
    q.rear_hand = p(q.head.f + 14.0, q.head.u - 30.0);
    // Stepping in on every strike: the front foot reaches and lands as the sticks crack, the back foot follows it up in the gap.
    if let Some((k, _)) = f.stick_strike() {
        let at = (f.t / F - STICK_WHIRL - k as f32 * STICK_EVERY) / STICK_EVERY;
        q.lead_foot.u += 5.0 * (at * std::f32::consts::PI * 2.0).sin().max(0.0) * (1.0 - at);
        q.rear_foot.f += 6.0 * (at * std::f32::consts::PI).sin();
        // The guard hand swaps from cheek to chest from strike to strike.
        if k % 2 == 1 { q.rear_hand = p(q.head.f + 10.0, q.head.u - 44.0); }
    }
    q.head.f += 5.0 * e;
    q.hip.f += 3.0 * e;
    q.lead_foot.f += 8.0 * e;
    q.twist = e;
}

/// How loose a body hangs: `pace`, the springs of the head and arms (over 1 quicker home); `slack`, how far they may stray.
pub(crate) struct Supple { pub(crate) pace: f32, pub(crate) slack: f32 }

pub(crate) fn supple(who: usize) -> Supple {
    let (pace, slack) = match FIGHTERS[who].name {
        "BRUTUS" => (0.78, 1.2),
        "AURELIA" => (0.90, 1.0),
        // Quick and loose.
        "KESTREL" => (1.10, 1.1),
        "JADE" => (1.10, 0.9),
        "LANCER" => (1.05, 0.9),
        // Tight: nothing moves that need not.
        "KITE" => (1.25, 0.6),
        "MACK" => (1.25, 0.7),
        "DRAKE" => (1.45, 0.6),
        "REGENT" => (1.30, 0.35),
        _ => (1.0, 1.0),
    };
    Supple { pace, slack }
}

/// The body behind a standing guard: the hips (forward, up), the head (forward, up), and how much wider the feet stand.
type Carry = (f32, f32, f32, f32, f32);
const BLOCK_CARRY: [Carry; FIGHTERS.len()] = [
    (0.0, -4.0, 0.0, -4.0, 6.0),    // RYUKA: rooted
    (0.0, -7.0, 10.0, -12.0, 4.0),  // BRUTUS: the shoulder put into it
    (0.0, 3.0, -4.0, 3.0, -12.0),   // KESTREL: tall, ready to be gone
    (0.0, -9.0, 5.0, -8.0, 10.0),   // JADE: the horse stance
    (2.0, 4.0, 5.0, 6.0, -14.0),    // REGENT: heels together
    (0.0, 3.0, 3.0, 1.0, -10.0),    // KITE: light on the front foot
    (0.0, -7.0, 5.0, -7.0, 6.0),    // AURELIA: braced behind the bracer
    (2.0, -6.0, 12.0, -14.0, -6.0), // MACK: chin on his chest
    (0.0, -1.0, -5.0, -2.0, 2.0),   // DRAKE: leaning out of range
    (0.0, 2.0, -2.0, 3.0, -6.0),    // LANCER: upright
];

/// The pose a fighter is drawn in, including the tail of the one before it: actions change on
/// one frame, so the hand-over is eased across four frames (the hitbox still follows the move).
pub(crate) fn pose_of(now: f32, f: &Fighter, idx: usize) -> Pose {
    let q = blended_pose(now, f, idx);
    if f.turn <= 0.0 { return q; }
    // Turning round: from the pose as it was, seen from the new side (every point mirrored), to the pose
    // now. Halfway through, the body is side on.
    let mut was = q;
    for j in [&mut was.hip, &mut was.head, &mut was.lead_hand, &mut was.rear_hand, &mut was.lead_foot, &mut was.rear_foot] {
        j.f = -j.f;
    }
    was.body = was.body.map(|b| b.about());
    let k = 1.0 - f.turn;
    was.to(q, k * k * (3.0 - 2.0 * k))
}

/// The pose with the tail of the action before it, which runs on while this one takes over: nothing stops on the way.
pub(crate) fn blended_pose(now: f32, f: &Fighter, idx: usize) -> Pose {
    let q = pose_now(now, f, idx);
    if f.blend <= 0.0 || reeling(f) || down_time(f).is_some() { return q; }
    let was = as_seen(f, Seen { t: f.prev.t + (1.0 - f.blend) * f.blend_len, ..f.prev });
    let k = (1.0 - f.blend).clamp(0.0, 1.0);
    pose_now(now, &was, idx).to(q, k * k * (3.0 - 2.0 * k))
}

fn as_seen(f: &Fighter, Seen { act, mv, way, t, air, vy, struck, by, fall, fell, crashed }: Seen) -> Fighter {
    Fighter { act, mv, way, t, vy, struck, downed_by: by, fall, fell, crashed, y: if air { FLOOR_Y - 1.0 } else { FLOOR_Y }, blend: 0.0, ..*f }
}

/// Knocked about on their feet by a blow (not dizzy from it).
fn reeling(f: &Fighter) -> bool { f.act == Act::Hitstun && f.dizzy <= 0.0 && !f.airborne() }

/// The body the last blow found, whatever it was doing: what the blow does starts from there. (From the guard, each hit of a run
/// stood them up as far as it knocked them down, and they did not move at all.)
fn found(now: f32, f: &Fighter, idx: usize) -> Body {
    Body::of(&pose_now(now, &Fighter { met: Seen::default(), ..as_seen(f, f.met) }, idx))
}

pub(crate) fn bounce_of(now: f32, who: usize, idx: usize) -> f32 {
    (now * STYLES[who].rate + idx as f32 * 2.3).sin()
}

/// Time into a fall if this fighter is down: knocked down, or beaten by KO
/// (who stays flat instead of kneeling; a time-up loser kneels).
pub(crate) fn down_time(f: &Fighter) -> Option<f32> {
    match f.act {
        Act::Knockdown => Some(f.t),
        Act::Defeat if f.health <= 0 => Some(f.t),
        _ => None,
    }
}

/// A plain jump in the fighter's own shape, fullest at the top; turning over in a somersault all of them tuck.
fn jump_pose(q: Pose, f: &Fighter) -> Pose {
    let still = (f.vy / JUMP_VY).abs().min(1.0);
    let k = (0.25 + 0.75 * (1.0 - still * still)) * (1.0 - (flip_of(f) * 0.5).sin().abs());
    let to = |head: P, near: P, far: P, lead: P, rear: P| Pose { head, lead_hand: near, rear_hand: far, lead_foot: lead, rear_foot: rear, ..q };
    let own = match FIGHTERS[f.who].name {
        // All of him spread, to come down on somebody.
        "BRUTUS" => Pose { open: true, ..to(p(6.0, 97.0), p(24.0, 62.0), p(42.0, 86.0), p(24.0, 22.0), p(-24.0, 20.0)) },
        // One knee up, the other leg long under her.
        "KESTREL" => to(p(-3.0, 103.0), p(9.0, 64.0), p(33.0, 82.0), p(12.0, 32.0), p(-14.0, 2.0)),
        // The crane: a knee high, the claws spread.
        "JADE" => Pose { open: true, ..to(p(-1.0, 102.0), p(17.0, 70.0), p(33.0, 91.0), p(18.0, 38.0), p(-16.0, 8.0)) },
        // Arms folded and legs together, as if lifted.
        "REGENT" => to(p(-3.0, 103.0), p(13.0, 72.0), p(24.0, 64.0), p(7.0, 3.0), p(-6.0, 5.0)),
        // Behind the knee, the guard kept up.
        "KITE" => to(p(-3.0, 101.0), p(20.0, 86.0), p(31.0, 93.0), p(17.0, 30.0), p(-20.0, 8.0)),
        // One arm thrown up, the legs long.
        "AURELIA" => to(p(0.0, 102.0), p(16.0, 66.0), p(36.0, 106.0), p(14.0, 12.0), p(-19.0, 14.0)),
        // Small, behind his gloves.
        "MACK" => to(p(6.0, 94.0), p(23.0, 74.0), p(34.0, 84.0), p(16.0, 30.0), p(-8.0, 28.0)),
        // The front leg half out already.
        "DRAKE" => to(p(-6.0, 100.0), p(14.0, 80.0), p(34.0, 68.0), p(34.0, 34.0), p(-6.0, 22.0)),
        // Long and upright, the lead arm out.
        "LANCER" => to(p(-4.0, 103.0), p(14.0, 72.0), p(32.0, 87.0), p(12.0, 10.0), p(-13.0, 5.0)),
        _ => q,
    };
    q.to(own, k)
}

/// The guard `f` stands in when nothing is going on.
fn guard_of(now: f32, f: &Fighter, idx: usize) -> Pose {
    pose_now(now, &Fighter { act: Act::Idle, t: 1.0, taunt: 0.0, stumble: 0.0, y: FLOOR_Y, ..*f }, idx)
}

/// The pose for exactly what `f` is doing now, before any blend from the
/// action before.
pub(crate) fn pose_now(now: f32, f: &Fighter, idx: usize) -> Pose {
    let bob = bounce_of(now, f.who, idx);

    if let Some(t) = down_time(f) { return limp::fallen(f, t, f.act == Act::Defeat, &found(now, f, idx), &Body::of(&guard_of(now, f, idx))).pose(true); }
    if f.act == Act::Attack {
        let m = f.scaled(move_data(f.mv));
        let end = p((BODY_W / 2.0 + m.reach / f.size()).min(f.meets), m.height / f.size());
        // Out of the guard they were waiting in and back to it.
        let (stood, jump) = (guard_of(now, f, idx), jump_pose(airborne_pose(f.vy), &Fighter { vx: 0.0, ..*f }));
        // (A rising fist takes the one who throws it off the boards, and is thrown from them.)
        let guard = if f.airborne() && !f.rising() { jump } else { stood };
        if f.grabbing() { return throws::throwing(f, &m, &Body::of(&guard), end).pose(true); }
        if f.mv == MoveId::Sweep {
            let guard = Body::of(&crouched_for(bob, f.who));
            return sweep::swept(f, &m, &if f.far_leads { guard.mirrored() } else { guard }, end).pose(false);
        }
        if let Some((b, open)) = tricks::trick(f, &m, &Body::of(&guard), end) { return b.pose(open); }
        if let Some(b) = blow_of(f, &m, &guard, end) {
            if !f.rising() { return b.pose(false); }
            // Up after the fist: the legs hang, and it goes on over the head once it has hit.
            let on = f.t - (m.startup + m.active * 0.5) * F;
            let up = smooth(on / 0.09) * (1.0 - smooth((on - 0.24) / 0.16));
            return b.raised(striker(f), up).hanging(&Body::of(&jump), (FLOOR_Y - f.y) / 40.0).pose(false);
        }
    }

    if matches!(f.act, Act::Victory | Act::Bow | Act::Defeat) {
        let guard = Body::of(&guard_of(now, f, idx));
        let deed = if f.act == Act::Victory { Some(Deed::Win) } else if f.bows || intro_now(f) == Intro::Bow { Some(Deed::Bow) } else { None };
        if let Some(b) = deed.filter(|_| f.act != Act::Defeat).and_then(|deed| played(f, deed, f.t, &guard, now)) {
            return b.pose(f.act == Act::Victory && matches!(FIGHTERS[f.who].name, "JADE" | "KITE"));
        }
        if let Some((b, open)) = moments::moment(f, &guard) { return if f.act == Act::Defeat { b } else { swayed(f, &b, now) }.pose(open); }
    }

    let low = f.crouching() || (f.act == Act::Hitstun && f.struck.low);
    let mut q = if f.airborne() {
        airborne_pose(f.vy)
    } else if low {
        crouched_for(bob, f.who)
    } else {
        stance_by(bob, f.who, match f.act {
            _ if f.stumble > 0.0 => 0.15,
            Act::Idle => 1.0,
            // (More of it on the move put a raised hand through the head and straightened the tall ones' knees.)
            Act::Walk => match f.arch().build { Build::Bare => 0.35, Build::Uniform | Build::Gladiator => 0.2, _ => 0.5 },
            Act::Attack => 0.0,
            _ => 0.2,
        })
    };

    q = match f.act {
        Act::Block => block_pose(q, f, bob),
        Act::Hitstun => hitstun_pose(q, f, low, now),
        Act::Attack => { armed(&mut q, f); q }
        Act::Air => jump_pose(q, f),
        _ => q,
    };
    let q = finishing_touches(q, f, now, idx, low);
    if !low && !f.airborne() && f.tread > 0.0 && matches!(f.act, Act::Walk | Act::Block) {
        let way = if f.act == Act::Walk { Deed::Walk } else { Deed::Back };
        let guard = Body::of(&off_the_knee(q, 0.78));
        return strode(f, &if f.act == Act::Block { parried(f, &guard) } else { guard }, way).pose(q.open);
    }
    if reeling(f) {
        // (Winded or kicked in the shins, the knees give.)
        let aim = if low { q } else { off_the_knee(q, if f.struck.body || f.struck.legs { 0.93 } else { 0.78 }) };
        return limp::flinch(f, &found(now, f, idx), &Body::of(&aim)).pose(q.open);
    }
    if !low && !f.airborne() && f.stumble <= 0.0 && matches!(f.act, Act::Idle | Act::Walk | Act::Block | Act::Hitstun) {
        let q = off_the_knee(q, 0.78);
        if f.act == Act::Block {
            let guard = parried(f, &Body::of(&q));
            return if f.stun > 0.0 { limp::jolted(f, &guard) } else { guard }.pose(q.open);
        }
        if f.act == Act::Idle { return swayed(f, &Body::of(&q), now + idx as f32 * 1.7).nodding(bearing::nod(f, now, idx)).pose(q.open); }
        q
    } else if f.act == Act::Block && f.stun > 0.0 { limp::jolted(f, &Body::of(&q)).pose(q.open) } else { q }
}

/// The acrobats' way up, `k` of it: knees pulled over the chest, hands by the head, then the whole body springs off the boards and
/// lands in the crouch.
pub(super) fn kip_up(f: &Fighter, k: f32) -> Pose {
    let down = floored();
    let tuck = Pose {
        hip: p(2.0, 14.0),
        head: p(-36.0, 12.0),
        lead_hand: p(-30.0, 26.0),
        rear_hand: p(-22.0, 30.0),
        // Up but still forward of the hips: over them, the knees flipped from one bend to the other.
        lead_foot: p(24.0, 40.0),
        rear_foot: p(16.0, 34.0),
        open: true,
        lead_heel: 0.6,
        rear_heel: 0.6,
        twist: 0.0, body: None,
    };
    let spring = Pose {
        hip: p(0.0, 52.0),
        head: p(-4.0, 100.0),
        lead_hand: p(14.0, 74.0),
        rear_hand: p(24.0, 82.0),
        // (Feet well forward: the hips rising straight past an ankle flipped the knee in one frame.)
        lead_foot: p(24.0, 16.0),
        rear_foot: p(16.0, 12.0),
        open: false,
        lead_heel: 0.5,
        rear_heel: 0.5,
        twist: 0.0, body: None,
    };
    let ease = |a: f32, b: f32| { let x = ((k - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    down.to(tuck, ease(0.0, 0.30)).to(spring, ease(0.30, 0.58)).to(crouched(0.0), ease(0.58, 0.78))
        .to(stance(0.0, f.who), ease(0.78, 1.0))
}

/// Turtled up: weight off the front foot, forearms stacked before head or belly.
fn block_pose(mut q: Pose, f: &Fighter, bob: f32) -> Pose {
    let b = bob;
    if f.crouch_block {
        // (As far out as the head is, or a low lean puts it behind the fist.)
        let out = (q.head.f - 2.0).max(0.0) * 0.8;
        q.lead_hand = p(12.0 + out, 31.0 + b * 0.5);
        q.rear_hand = p(27.0 + out, 42.0 + b * 0.7);
        q.head.f -= 4.0;
    } else {
        q.hip = p(-4.0, HIP_U - 2.0 + b * 0.6);
        q.head = p(-8.0 - b * 0.7, HEAD_U - 2.0 + b * 0.4);
        q.lead_hand = p(13.0 + b * 0.4, 73.0 + b * 0.6);
        q.rear_hand = p(26.0 + b * 0.6, 88.0 + b * 0.8);
        q.lead_foot = p(17.0, 0.0);
        q.rear_foot = p(-20.0, 0.0);
        q.rear_heel = 0.3;
        // Each art and build guards its own way.
        let build = f.arch().build;
        let (near, far, open) = match ARTS[f.who] {
            // Soto-uke: the near forearm upright across the face, the other fist back at the hip.
            Art::Karate => (p(20.0, 92.0), p(q.hip.f + 7.0, q.hip.u + 15.0), false),
            // The shell: both gloves to the face, elbows tight to the ribs.
            Art::Boxing => (p(9.0, 86.0), p(25.0, 96.0), false),
            // Forearms up like a wall either side of the head.
            Art::MuayThai => (p(11.0, 90.0), p(29.0, 101.0), false),
            // The bridge: the far arm thrown out to meet the blow, the near claw at the chest.
            Art::HungGar => (p(16.0, 84.0), p(35.0, 81.0), true),
            // Taekwondo: double forearm parry — far arm high, near fist angled low to sweep kicks.
            Art::Taekwondo => (p(18.0, 68.0), p(28.0, 94.0), false),
            // Wrestling (BRUTUS): heavy shoulder-shell and open collar-block bracing low and wide.
            Art::Wrestling => (p(16.0, 74.0), p(31.0, 86.0), true),
            // Pak sao: the far hand out slapping the blow aside, the near one cocked at the chin to answer;
            // or (his roll) the blow slipped, leaning back out of it with both hands up.
            Art::JeetKuneDo if f.stumble_roll % 2 == 1 => {
                q.hip.f -= 4.0;
                q.head = p(q.head.f - 10.0, q.head.u - 3.0);
                (p(10.0, 86.0), p(22.0, 92.0), false)
            }
            Art::JeetKuneDo => (p(14.0, 90.0), p(34.0, 86.0), true),
            Art::Own => match build {
                // REGENT: arms crossed before the chin, upright: a guard that looks down on you.
                Build::Uniform => (p(18.0, 88.0), p(30.0, 78.0), false),
                // AURELIA: gladiator bronze-arm shield wall braced diagonally across brow and ribs.
                Build::Gladiator => (p(19.0, 90.0), p(28.0, 74.0), false),
                _ => (q.lead_hand, q.rear_hand, q.open),
            },
        };
        q.lead_hand = near;
        q.rear_hand = far;
        q.open = open;
        let by = BLOCK_CARRY[f.who];
        (q.hip, q.head) = (p(q.hip.f + by.0, q.hip.u + by.1), p(q.head.f + by.2, q.head.u + by.3));
        (q.lead_foot.f, q.rear_foot.f) = (q.lead_foot.f + by.4 * 0.5, q.rear_foot.f - by.4 * 0.5);
        for h in [&mut q.lead_hand, &mut q.rear_hand] { *h = p(h.f + by.2 * 0.9, h.u + by.3 * 0.9); }
        // A Thai fighter checks a blow with the shin: the lead knee comes up to meet it.
        if ARTS[f.who] == Art::MuayThai && f.stun > 0.0 {
            let k = (f.stun / (6.0 * F)).clamp(0.0, 1.0);
            q.lead_foot = q.lead_foot.to(p(18.0, 26.0), k);
            q.lead_heel = 0.3 * k;
        }
    }
    q
}

/// How far a blow moves a fighter's body, and how far it throws the arms (drawing only: the stun is the same for all).
pub(super) fn give_of(who: usize) -> (f32, f32) {
    match FIGHTERS[who].name {
        "BRUTUS" => (0.50, 0.60),
        // (Annoyed, not hurt: the arms stay down.)
        "REGENT" => (0.65, 0.30),
        "AURELIA" => (0.70, 0.80),
        // The gloves stay up whatever happens to the head.
        "MACK" => (1.00, 0.20),
        "KITE" | "DRAKE" => (1.15, 1.00),
        "KESTREL" => (1.30, 1.40),
        _ => (1.0, 1.0),
    }
}

/// Snapped back off the blow: head first, back foot skidding out.
fn hitstun_pose(mut q: Pose, f: &Fighter, low: bool, now: f32) -> Pose {
    // The head goes first and furthest, and comes back last.
    let k = (1.0 - f.t * 3.4).clamp(0.40, 1.0);
    let drop = if low { 0.5 } else { 1.0 };
    let (give, loose) = give_of(f.who);
    // (Doubled over or off a shin, the light ones go no further than the rest: the head met the hands.)
    let give = if f.struck.body || f.struck.legs { give.min(1.0) } else { give };
    let force = f.struck.force * give;
    let fling = ((k - 0.4) / 0.6).max(0.0) * loose;
    if f.struck.legs && !low {
        // Kicked in the shins: the front knee gives and the foot is swept back under, the body
        // dropping over it and the arms out for balance.
        // (The feet stay put: swept back, the weight went past them.)
        let give = k * force;
        q.hip = p(q.hip.f + 1.0 * give, q.hip.u - 6.0 * give);
        q.head = p(q.head.f + 3.0 * give, q.head.u - 7.0 * give);
        q.lead_foot = p(q.lead_foot.f - 3.0 * give, 0.0);
        q.lead_heel = 0.5 * give;
        q.lead_hand = p(q.lead_hand.f - 8.0 * fling, q.lead_hand.u - 4.0 * give);
        q.rear_hand = p(q.rear_hand.f + 6.0 * fling, q.rear_hand.u - 8.0 * give);
    } else if f.struck.body && !low {
        // Winded: doubled over the blow, the hips pushed back, both hands to the gut, the knees giving.
        let fold = k * force;
        q.hip = p(q.hip.f - 9.0 * fold, q.hip.u - 7.0 * fold);
        q.head = p(q.head.f + 10.0 * fold, q.head.u - 22.0 * fold);
        // (Held further out than the belly itself: a heavy's forward lean put the far hand
        // through his back.)
        let belly = q.hip.f.max(q.head.f - 10.0);
        q.lead_hand = q.lead_hand.to(p(belly + 18.0, q.hip.u + 4.0), 0.85 * k);
        q.rear_hand = q.rear_hand.to(p(belly + 26.0, q.hip.u + 11.0), 0.85 * k);
    } else {
        q.hip = p(q.hip.f - 6.0 * k * force, q.hip.u - 3.0 * k * give);
        q.head = p(q.head.f - (24.0 + 8.0 * fling) * k * drop * force, q.head.u - 1.6 + 3.0 * fling * (force - 1.0).max(0.0));
        // The arms are thrown up and out by it, and drop back in.
        q.lead_hand = p(q.lead_hand.f - 11.0 * give - 4.0 * fling * force, q.lead_hand.u - 5.0 * loose + 9.0 * fling * force);
        // (No farther out than a bent arm reaches from the shoulder thrown back.)
        q.rear_hand = p(q.rear_hand.f - 15.0 * give + 3.0 * fling, q.rear_hand.u - 4.0 * loose + 12.0 * fling * force);
    }
    q.lead_foot = p(q.lead_foot.f - 10.0, 0.0);
    q.rear_foot = p(q.rear_foot.f - 6.0 * force, 0.0);
    // Seeing stars: swaying on the spot, arms hanging.
    if f.dizzy > 0.0 {
        let sway = (now * 5.0).sin();
        q.head = p(q.head.f + 6.0 * sway, q.head.u - 2.0);
        q.hip.f += 2.0 * sway;
        q.lead_hand = p(10.0 + 3.0 * sway, 50.0);
        q.rear_hand = p(20.0 + 3.0 * sway, 52.0);
    }
    // Rocked back onto flat feet, the hands knocked open (not the fists of the ones it hardly moves).
    q.open = loose >= 0.5 || f.dizzy > 0.0;
    q.lead_heel = 0.0;
    q.rear_heel = 0.0;
    q
}

/// What is laid over any pose: the knees giving on landing, rage, DRAKE shaking off a blow, feinting and taunting, a
/// stumble and a stagger, the lead foot switched, and the spin of a jump.
fn finishing_touches(mut q: Pose, f: &Fighter, now: f32, idx: usize, low: bool) -> Pose {
    if f.land > 0.0 && !f.airborne()
        && matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block) {
        let k = 1.0 - (f.land / LAND_ABSORB).clamp(0.0, 1.0);
        let room = if low { 0.3 } else { 1.0 };
        // (The heavy sink deeper: BRUTUS half as far again as the light ones.)
        let weight = if low { 1.0 } else { (f.arch().bulk * f.size()).clamp(0.85, 1.3) };
        let dip = (std::f32::consts::PI * k).sin() * (1.0 - k) * f.land_force * room * weight;
        q.hip.u -= 9.0 * dip;
        q.head.u -= 6.5 * dip;
        q.lead_hand.u -= 6.0 * dip;
        q.rear_hand.u -= 6.0 * dip;
        q.lead_foot.f += 2.0 * dip;
        q.rear_foot.f -= 2.0 * dip;
        q.lead_heel *= 1.0 - dip.min(1.0);
        q.rear_heel *= 1.0 - dip.min(1.0);
    }

    if !low && !f.airborne() && f.health > 0 { bearing::bear(&mut q, f, now, idx); }

    // Struck, DRAKE shakes it off: a quick shake of the head as he comes out of it (a third of a second).
    if formless(f.who) && f.act == Act::Idle && f.prev.act == Act::Hitstun && f.t < 0.35 {
        let k = 1.0 - f.t / 0.35;
        q.head.f += 2.5 * (f.t * 40.0).sin() * k;
    }
    // DRAKE feints even standing still: every two seconds or so the lead hand flicks out a fake jab and back,
    // the head dipping behind it (a tenth of the cycle, about a fifth of a second).
    if formless(f.who) && f.act == Act::Idle && f.taunt <= 0.0 && !f.airborne() {
        let ph = (now * 0.43 + idx as f32 * 0.37).fract();
        if ph < 0.1 {
            let k = (ph / 0.1 * std::f32::consts::PI).sin();
            q.rear_hand.f += 14.0 * k;
            q.rear_hand.u += 3.0 * k;
            q.head.f += 3.0 * k;
            q.head.u -= 1.5 * k;
        }
    }
    // DRAKE's taunt over somebody he has put down: the thumb flicked across the nose, then the far hand out
    // palm up, curling: come on.
    // Or, as often, the nunchaku twirled at his side (drawn in `draw_sticks`).
    if f.taunt > 0.0 && f.act == Act::Idle && !f.airborne() && f.stumble_roll % 2 == 1 {
        let age = 1.4 - f.taunt;
        let on = (age / 0.2).min(1.0) * (f.taunt / 0.25).min(1.0);
        let a = age * 24.0;
        let sh = p(q.head.f + 2.0, q.head.u - 20.0);
        q.lead_hand = q.lead_hand.to(p(sh.f + 20.0 + 6.0 * a.cos(), sh.u - 2.0 + 5.0 * (2.0 * a).sin()), on);
    } else if f.taunt > 0.0 && f.act == Act::Idle && !f.airborne() {
        let age = 1.4 - f.taunt;
        let on = (age / 0.2).min(1.0) * (f.taunt / 0.25).min(1.0);
        let k = ((age - 0.7) / 0.2).clamp(0.0, 1.0);
        let turn = k * k * (3.0 - 2.0 * k);
        let flick = (age * 12.0).sin().max(0.0);
        let curl = ((age - 0.8).max(0.0) * 10.0).sin().max(0.0);
        // Torn and bleeding, the thumb goes to the lip instead: he tastes it.
        let lip = if (f.health as f32) < f.arch().health as f32 * 0.45 { -12.0 } else { -8.0 };
        q.lead_hand = q.lead_hand.to(p(q.head.f + 16.0 + 4.0 * flick, q.head.u + lip), on * (1.0 - turn));
        q.rear_hand = q.rear_hand.to(p(40.0 - 3.0 * curl, 84.0 + 2.0 * curl), on * turn);
        if on * turn > 0.5 { q.open = true; }
    }
    if !f.airborne() && f.act != Act::Knockdown {
        q.lead_foot.u = q.lead_foot.u.max(0.0);
        q.rear_foot.u = q.rear_foot.u.max(0.0);
    }
    // (Walking on out of a miss puts them right again; only a trip is made walking.)
    if f.stumble > 0.0 && !f.airborne() && (f.act == Act::Idle || (f.act == Act::Walk && f.slip == Slip::Trip)) {
        slip_pose(&mut q, f);
    }
    if f.act == Act::Idle && f.stumble <= 0.0 && f.stagger <= 0.0 && !f.airborne() { fidget(&mut q, f); }
    // Staggering: rocked off balance. The body sways slowly back and forth
    // over the feet and bobs out of time with it, the guard sags, and the
    // feet shuffle to catch the weight; it all settles as the stagger ends.
    if f.stagger > 0.0 && !f.airborne()
        && matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block | Act::Attack) {
        let left = (f.stagger / 0.5).min(1.0);
        let k = if f.act == Act::Attack { 0.4 * left } else { left };
        let (sway, bob) = ((now * 5.2).sin(), (now * 8.3 + 1.0).sin());
        q.hip.f += 6.0 * sway * k;
        q.hip.u -= (3.0 + 2.0 * bob) * k;
        q.head.f += 13.0 * sway * k;
        q.head.u -= (4.0 + 3.0 * bob) * k;
        q.lead_hand.u -= 14.0 * k;
        q.lead_hand.f -= 4.0 * k;
        q.rear_hand.u -= 10.0 * k;
        q.rear_hand.f += 5.0 * sway * k;
        q.lead_foot.f += 5.0 * sway * k;
        q.rear_foot.f -= 4.0 * sway * k;
        q.lead_heel = q.lead_heel.max(0.4 * (sway.max(0.0)) * k);
    }
    // The other foot forward. (A walk is already on both; the bow and the end of the round stand square.)
    if f.far_leads && !f.airborne()
        && matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block | Act::Hitstun | Act::Attack) {
        std::mem::swap(&mut q.lead_foot, &mut q.rear_foot);
        std::mem::swap(&mut q.lead_heel, &mut q.rear_heel);
    }
    if f.act == Act::Air { q = spun(q, flip_of(f)); }
    q
}

/// Losing their footing (`Slip`): the weight goes on past the front foot, a step catches it, and the guard comes back.
fn slip_pose(q: &mut Pose, f: &Fighter) {
    let k = (1.0 - f.stumble / f.slip.secs()).clamp(0.0, 1.0);
    // How far the front foot steps and the back one is left behind, how far the head goes over, and how deep the knees give.
    let (step, left, lean, drop) = match f.slip {
        Slip::Wobble => (0.0, 0.0, 5.0, 2.5),
        Slip::Topple => (12.0, 0.0, 12.0, 5.0),
        Slip::Trip => (14.0, 4.0, 18.0, 8.0),
        Slip::Skid => (13.0, 13.0, 5.0, 11.0),
    };
    let on = smooth(k / 0.3) * (1.0 - smooth((k - 0.4) / 0.6));
    // (Off the boards as it steps out and as it steps back; a foot that skids stays on them.)
    let lifted = |from: f32| (std::f32::consts::PI * ((k - from) / 0.28).clamp(0.0, 1.0)).sin();
    let up = if f.slip == Slip::Skid { 0.0 } else { step * 0.35 };
    q.lead_foot.f += step * on;
    q.lead_foot.u += up * (lifted(0.0) + lifted(0.62));
    q.rear_foot.f -= left * on;
    q.rear_foot.u += if f.slip == Slip::Trip { 9.0 * lifted(0.0) } else { 0.0 };
    q.rear_heel += 0.045 * lean * on;
    q.hip.f += (step - left) * 0.5 * on;
    q.hip.u -= drop * on;
    q.head.f += ((step - left) * 0.5 + lean) * on;
    q.head.u -= (drop + lean * 0.3) * on;
    // One hand goes ahead of the weight, the other stays back to balance it.
    q.rear_hand.f += lean * 1.1 * on;
    q.rear_hand.u -= (drop + lean) * on;
    q.lead_hand.f -= lean * 0.2 * on;
    q.lead_hand.u -= (drop + lean * 0.5) * on;
}

/// Left standing a while, each fighter has a habit: after 1.2 s, and every 4.5 s from then, for nine tenths of a second.
fn fidget(q: &mut Pose, f: &Fighter) {
    let at = (f.t - 1.2).rem_euclid(4.5) / 0.9;
    if f.t < 1.2 || at >= 1.0 || f.taunt > 0.0 { return; }
    let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let on = ease(at / 0.25) * ease((1.0 - at) / 0.25);
    let beat = (at * std::f32::consts::TAU * 2.0).sin();
    let (hip, head) = (q.hip, q.head);
    let mut hands = |lead: P, rear: P| {
        q.lead_hand = q.lead_hand.to(lead, on);
        q.rear_hand = q.rear_hand.to(rear, on);
    };
    match f.arch().build {
        // The belt pulled tight.
        Build::Gi => hands(p(hip.f + 8.0 - 2.0 * beat, hip.u + 11.0), p(hip.f + 28.0 + 3.0 * beat, hip.u + 12.0)),
        // Fist into palm, twice.
        Build::Bare | Build::Gladiator => hands(p(head.f + 13.0 - 3.0 * beat, head.u - 28.0), p(head.f + 32.0 + 2.0 * beat, head.u - 25.0)),
        // The front knee up and down, checking a kick.
        Build::Suit | Build::Commando => {
            q.lead_foot = q.lead_foot.to(p(hip.f + 16.0, hip.u - 24.0 + 4.0 * beat), on);
        }
        // Waving the other on.
        Build::Ganger => {
            hands(p(head.f + 11.0, head.u - 30.0), p(head.f + 34.0 - 5.0 * beat.max(0.0), head.u - 22.0 + 5.0 * beat));
            q.open = on > 0.5;
        }
        // The tiger's claws drawn round one another.
        Build::Tunic => hands(p(head.f + 17.0 + 8.0 * beat, head.u - 31.0), p(head.f + 31.0 - 6.0 * beat, head.u - 16.0)),
        // Dust flicked off the shoulder.
        Build::Uniform => {
            hands(p(hip.f + 9.0, hip.u + 12.0), p(head.f + 19.0 + 4.0 * beat, head.u - 22.0));
            q.head.f -= 2.0 * on;
        }
        // Shaking out the wrists.
        Build::Duelist => hands(p(hip.f + 15.0, hip.u + 14.0 + 4.0 * beat), p(hip.f + 30.0, hip.u + 16.0 - 4.0 * beat)),
        _ => {}
    }
}

/// The acrobats: everyone but the chargers.
pub(crate) fn nimble(f: &Fighter) -> bool {
    let a = f.arch();
    a.special != Special::BullRush
}

/// How far round a jump has turned the fighter, in radians (back, below zero): the light ones somersault through it,
/// tucked, from just after take-off to just past the top; the heavies and a jump straight up do not.
/// Read off vertical speed, like the airborne pose, so a blend from it agrees.
pub(crate) fn flip_of(f: &Fighter) -> f32 {
    if !nimble(f) || f.vx == 0.0 || !f.airborne() { return 0.0; }
    // Forward, head over heels; away, a backflip.
    let way = (f.vx * f.facing).signum();
    let vy0 = JUMP_VY * f.arch().jump_scale;
    let k = ((f.vy - vy0) / (-2.0 * vy0)).clamp(0.0, 1.0);
    // Round and done by just past the top, where a jump kick is usually thrown: one thrown mid-turn
    // blends out of it.
    let k = ((k - 0.08) / 0.50).clamp(0.0, 1.0);
    way * std::f32::consts::TAU * k * k * (3.0 - 2.0 * k)
}

/// The whole pose turned `a` radians forward (head over heels) about the middle of the body.
pub(crate) fn spun(mut q: Pose, a: f32) -> Pose {
    if a == 0.0 { return q; }
    let c = q.hip.to(q.head, 0.35);
    let (s, co) = a.sin_cos();
    for j in [&mut q.hip, &mut q.head, &mut q.lead_hand, &mut q.rear_hand, &mut q.lead_foot, &mut q.rear_foot] {
        let (df, du) = (j.f - c.f, j.u - c.u);
        *j = p(c.f + df * co + du * s, c.u - df * s + du * co);
    }
    q
}

/// Every joint of one fighter in screen coordinates, after the solver. The
/// fighter is drawn from it and the anatomy tests run against it.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Skeleton {
    pub hip: V,
    pub neck: V,
    pub head: V,
    pub hip_lead: V,
    pub hip_rear: V,
    pub sh_lead: V,
    pub sh_rear: V,
    pub knee_lead: V,
    pub knee_rear: V,
    pub ankle_lead: V,
    pub ankle_rear: V,
    pub elbow_lead: V,
    pub elbow_rear: V,
    pub hand_lead: V,
    pub hand_rear: V,
}

impl Skeleton {
    /// The solved bones, with the length each one is supposed to be.
    /// A bone whose ends are not that far apart is a bone that got
    /// stretched, and a stretched bone is a joint in the wrong place.
    pub fn bones(&self) -> [(&'static str, V, V, f32); 8] {
        [
            ("thigh-lead", self.hip_lead, self.knee_lead, THIGH),
            ("shin-lead", self.knee_lead, self.ankle_lead, SHIN),
            ("thigh-rear", self.hip_rear, self.knee_rear, THIGH),
            ("shin-rear", self.knee_rear, self.ankle_rear, SHIN),
            ("upperarm-lead", self.sh_lead, self.elbow_lead, UARM),
            ("forearm-lead", self.elbow_lead, self.hand_lead, FARM),
            ("upperarm-rear", self.sh_rear, self.elbow_rear, UARM),
            ("forearm-rear", self.elbow_rear, self.hand_rear, FARM),
        ]
    }

    #[cfg(test)]
    /// Each hinge, as (name, the joint, its two neighbours, how far it
    /// is allowed to shut).
    pub fn hinges(&self) -> [(&'static str, V, V, V, f32); 4] {
        [
            ("knee-lead", self.knee_lead, self.hip_lead, self.ankle_lead, KNEE_SHUT),
            ("knee-rear", self.knee_rear, self.hip_rear, self.ankle_rear, KNEE_SHUT),
            ("elbow-lead", self.elbow_lead, self.sh_lead, self.hand_lead, ELBOW_SHUT),
            ("elbow-rear", self.elbow_rear, self.sh_rear, self.hand_rear, ELBOW_SHUT),
        ]
    }
}

/// Solve one fighter's pose into joints. `rig` maps pose space to the screen.
pub(crate) fn skeleton(rig: Rig, q: &Pose) -> Skeleton {
    if let Some(b) = &q.body { return b.skeleton(rig); }
    let hip = rig.at(q.hip);
    let neck = rig.at(neck_of(q));
    let head = rig.at(q.head);

    // Sockets hang off the spine and turn with it; fixed screen offsets put
    // the arm out of the wrong side of a leaning chest.
    let (sx, sy) = unit(hip, neck);
    let (px, py) = (-sy, sx); // across the body, square to the spine
    let socket = |at: V, half: f32, up: f32| {
        (V(at.0 + px * half * rig.fwd + sx * up, at.1 + py * half * rig.fwd + sy * up),
         V(at.0 - px * half * rig.fwd + sx * up, at.1 - py * half * rig.fwd + sy * up))
    };
    // Sockets well out from the spine: that span plus the deltoids is the
    // shoulders, the wedge a fighting sprite is drawn as.
    let z = rig.scale;
    // An open stance, as every 2D fighter stands: the chest is turned to the
    // viewer, the near shoulder at the back edge of it and the far one at
    // the front. A punch turns the near shoulder through to the front.
    let t = q.twist.clamp(0.0, 1.0);
    let (sh_lead, _) = socket(neck, (-7.0 + 15.6 * t) * z, -8.5 * z);
    let (sh_rear, _) = socket(neck, (8.0 - 10.0 * t) * z, -8.5 * z);
    // The leading leg is on the far side, as the leading arm is: hips and chest are turned one way, and a punch from
    // the near shoulder takes the hips round with it.
    let (hip_lead, _) = socket(hip, (4.5 - 4.0 * t) * z, 0.0);
    let (hip_rear, _) = socket(hip, (-3.5 + 5.0 * t) * z, 0.0);

    // Apply parallax to far-limb targets to preserve bone lengths; the far foot stands a little nearer the horizon.
    let hand_back = |v: V| V(v.0 - rig.fwd * 3.0 * z, v.1 + z);
    let foot_back = |v: V, u: f32| V(v.0, v.1 - 2.0 * z * (1.0 - u / 12.0).clamp(0.0, 1.0));

    let leg_at = |root: V, want: V| {
        // Derive the knee bend side from the thigh direction; a fixed forward vector inverted high kicks.
        let (dx, dy) = unit(root, want);
        let anterior = V(dy * rig.fwd, -dx * rig.fwd);
        solve(root, want, THIGH * z, SHIN * z, KNEE_SHUT, anterior)
    };
    let arm_at = |root: V, want: V| {
        // Bend elbows behind the arm; a fixed direction caused mirrored-solution flips.
        // Push hands away from shoulders when a near-closed elbow has no stable solution.
        let (dx, dy) = unit(root, want);
        let reach = dist(root, want).max(ARM_MIN * z);
        let want = V(root.0 + dx * reach, root.1 + dy * reach);
        let posterior = V(-dy * rig.fwd, dx * rig.fwd);
        solve(root, want, UARM * z, FARM * z, ELBOW_SHUT, posterior)
    };

    let (knee_lead, ankle_lead) = leg_at(hip_lead, foot_back(rig.at(q.lead_foot), q.lead_foot.u));
    let (knee_rear, ankle_rear) = leg_at(hip_rear, rig.at(q.rear_foot));
    let (elbow_lead, hand_lead) = arm_at(sh_lead, rig.at(q.lead_hand));
    let (elbow_rear, hand_rear) = arm_at(sh_rear, hand_back(rig.at(q.rear_hand)));

    Skeleton {
        hip, neck, head, hip_lead, hip_rear, sh_lead, sh_rear,
        knee_lead, knee_rear, ankle_lead, ankle_rear,
        elbow_lead, elbow_rear, hand_lead, hand_rear,
    }
}

/// The unit vector from `a` to `b`.
pub(crate) fn unit(a: V, b: V) -> (f32, f32) {
    let d = dist(a, b).max(0.001);
    ((b.0 - a.0) / d, (b.1 - a.1) / d)
}
