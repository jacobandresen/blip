//! Poses: where the hips, head, hands and feet are for every action and
//! every frame of it, and the skeleton solved from them. Attack poses are
//! built from the move table, so the drawn fist is where the hitbox is.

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
        }
    }
}

/// The walk: one foot's (forward, lift) through a stride. Planted, it slides
/// back at exactly the body's speed, so on the boards it stays put.
pub(crate) const STRIDE: f32 = std::f32::consts::PI / (2.0 * STEP);  // radians of cycle per pixel travelled
pub(crate) const STEP: f32 = 18.0;
/// A walking foot through one stride at phase `ph`: how far forward of its
/// centre, and how high. Planted for half the cycle, swung for the other.
pub(crate) fn foot_cycle(ph: f32, lift: f32) -> (f32, f32) {
    let u = (ph / std::f32::consts::TAU).rem_euclid(1.0);
    if u < 0.5 {
        (STEP * (1.0 - 4.0 * u), 0.0)
    } else {
        let k = (u - 0.5) * 2.0;
        let e = k * k * (3.0 - 2.0 * k);
        (-STEP + 2.0 * STEP * e, lift * (k * std::f32::consts::PI).sin())
    }
}

/// The heel through the same stride: it peels off the floor as the foot
/// pushes away, hangs toes-down through the swing, and the toes come up just
/// before the foot is set down again.
pub(crate) fn heel_cycle(ph: f32) -> f32 {
    let u = (ph / std::f32::consts::TAU).rem_euclid(1.0);
    if u < 0.5 {
        let k = ((u - 0.28) / 0.22).clamp(0.0, 1.0);
        0.7 * k * k * (3.0 - 2.0 * k)
    } else {
        let k = (u - 0.5) * 2.0;
        0.7 * (1.0 - k) * (1.0 - k) - 0.3 * k * (k * std::f32::consts::PI).sin()
    }
}

/// The neck, derived from the spine: most of the way up and a little behind, square to it.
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
    /// How they celebrate a win.
    pub(crate) win: Win,
}

/// A `Style`, positionally: what `STYLES` is written in.
pub(crate) const fn style(rate: f32, amp: f32, sink: f32, wide: f32, lean: f32, lead: P, rear: P,
               open: bool, win: Win) -> Style {
    Style { rate, amp, sink, wide, lean, lead, rear, open, win }
}

/// A win, each fighter's own.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Win {
    /// One fist straight up.
    Fist,
    /// Both arms in the air.
    Both,
    /// Both arms bent, showing the muscle, and a roar.
    Flex,
    /// Too pleased to keep still: hopping on the spot, both arms up.
    Hop,
    /// A fist pumped down at the hip, again and again.
    Pump,
    /// The kung fu salute: the right fist pressed into the left palm before the chest, a small bow over it.
    Salute,
    /// The Thai wai: palms pressed together under the chin, the head bowed to them.
    Wai,
    /// A thumb flicked across the nose, twice, the head tipped back.
    Thumb,
    /// The far hand out palm up, curling: come back for more.
    Beckon,
    /// The karate bow, heels together and hands at the thighs, then the ready stance, fists before the belt.
    Rei,
    /// The pinched fingers held up before the lips, and a blow: the chest hair plucked and blown away (DRAKE over
    /// LANCER, Way of the Dragon).
    Pluck,
    /// The knee raised high and the foot stamped down, the face screwed up in that anguished cry (Enter the Dragon).
    Stamp,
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
    /// Swinging hooks, the shoulders rolling into them.
    Brawling,
    /// Narrow and upright, both hands on the centre line, vertical-fist chain punches.
    WingChun,
    /// The ginga: rocking a foot back and forward, the arms crossing in front of the face.
    Capoeira,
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
    // RYUKA BRUTUS KESTREL GIOTTO WEBBER GAMMA ZENITH JADE REGENT KITE AURELIA MACK DRAKE LANCER, then the called turtles
    // TITIAN VERMEER BOSCH
    [Karate, Wrestling, Taekwondo, Karate, Own, Own, Own, HungGar, Own,
     MuayThai, Own, Boxing, JeetKuneDo, Karate, Brawling, WingChun, Capoeira]
};

/// One per fighter, in roster order.
pub(crate) const STYLES: [Style; FIGHTERS.len()] = [
    // RYUKA: the textbook karate stance.
    style(4.4, 1.0, 0.0, 0.0, 0.0, p(0.0, 0.0), p(0.0, 0.0), false, Win::Fist),
    // BRUTUS: a wrestler, wide and low, open hands ready to grab.
    style(3.0, 0.8, 3.0, 4.0, 2.0, p(-4.0, -8.0), p(-4.0, -13.0), true, Win::Flex),
    // KESTREL: taekwondo, light on the toes and side-on, the hands carried low.
    style(6.5, 1.6, 0.0, -3.0, -2.0, p(4.0, -10.0), p(-4.0, -13.0), false, Win::Hop),
    // GIOTTO: the disciplined one, rear fist by the chin.
    style(4.0, 0.9, 1.0, 0.0, 0.0, p(2.0, -2.0), p(3.0, -4.0), false, Win::Fist),
    // WEBBER: low to the floor, fingers spread.
    style(5.5, 1.2, 7.0, 8.0, 8.0, p(-2.0, -18.0), p(8.0, -32.0), true, Win::Hop),
    // GAMMA: hunched, the arms hanging heavy.
    style(2.6, 1.2, 4.0, 6.0, 9.0, p(-8.0, -14.0), p(-4.0, -20.0), false, Win::Flex),
    // ZENITH: upright and unbothered, the fists low.
    style(3.2, 0.7, 0.0, -3.0, -3.0, p(-8.0, -14.0), p(-5.0, -22.0), false, Win::Fist),
    // JADE: Hung Gar, sat low in a wide horse stance, the clawed hands out in front.
    style(2.6, 0.6, 6.0, 5.0, 0.0, p(6.0, 0.0), p(2.0, -4.0), true, Win::Salute),
    style(2.8, 0.5, 2.0, 5.0, 3.0, p(-5.0, -2.0), p(-4.0, -10.0), false, Win::Both),
    // KITE: Muay Thai, tall and square, the guard high by the brow, the lead foot light.
    style(3.6, 0.8, -1.0, -6.0, -3.0, p(6.0, 12.0), p(-2.0, 14.0), false, Win::Wai),
    style(2.7, 0.7, 4.0, 5.0, 1.0, p(-1.0, -3.0), p(-4.0, -9.0), true, Win::Flex),
    // MACK: a boxer, chin down behind both fists, elbows in; the head slips side to side (see `stance`).
    style(4.8, 1.1, 2.0, 0.0, 3.0, p(2.0, 6.0), p(-6.0, 8.0), false, Win::Pump),
    // DRAKE: the on-guard of jeet kune do, light and bouncing, the lead hand low, the rear by the chin.
    // (The lead hand at chest height, from Way of the Dragon's on-guard; it was carried low.)
    style(7.0, 1.4, 2.0, -2.0, 2.0, p(8.0, 4.0), p(-6.0, 12.0), false, Win::Thumb),
    // LANCER: the American karate champion's on-guard from Way of the Dragon: upright and side-on, light on his feet,
    // both fists carried high in front.
    // (Hips level with RYUKA's and feet 3 nearer: higher, the knees locked straight.)
    // (The lead arm reaching well out at shoulder height, the rear fist at the chest, as in the film's stills.)
    style(5.0, 1.2, 0.0, -3.0, -2.0, p(14.0, 8.0), p(0.0, 0.0), false, Win::Rei),
    // TITIAN: the hothead, hunched with the fists low.
    style(3.6, 1.0, 4.0, 3.0, 7.0, p(-6.0, -6.0), p(-2.0, -10.0), false, Win::Pump),
    // VERMEER: wing chun, narrow and upright; the far hand out on the centre line, the near one behind its elbow.
    style(3.4, 0.6, 2.0, -9.0, -4.0, p(10.0, 2.0), p(10.0, 4.0), true, Win::Salute),
    // BOSCH: capoeira, never still: the ginga's rocking step (see `stance`).
    style(3.0, 1.0, 7.0, 0.0, 3.0, p(-2.0, 6.0), p(2.0, 4.0), true, Win::Hop),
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
        twist: 0.0,
    };
    let build = FIGHTERS[who].build;
    match ARTS[who] {
        // Shotokan / duelist / shinobi karate: each breathes and holds their line differently.
        Art::Karate => match build {
            // LANCER: coiled Way of the Dragon champion bounce, lead hand probing at shoulder height.
            Build::Duelist => {
                q.hip.f += 2.2 * bob;
                q.head.f += 2.0 * bob;
                q.rear_hand.f += 3.5 * bob;
                q.rear_hand.u += 1.5 * bob;
                q.lead_hand.f -= 1.5 * bob;
                q.rear_heel = (0.38 + 0.18 * bob).max(0.0);
            }
            // GIOTTO: disciplined ninja guard, tight weight shift and subtle probing lead hand.
            Build::Turtle => {
                q.hip.f += 1.8 * bob;
                q.rear_hand.f += 3.0 * bob;
                q.rear_hand.u += 2.0 * (bob * bob - 0.5);
                q.lead_hand.f -= 1.4 * bob;
                q.twist = 0.08 * bob.max(0.0);
            }
            // RYUKA: textbook karate breathing — chest settles and fists tighten/rotate on each breath.
            _ => {
                q.hip.f += 1.4 * bob;
                q.lead_hand.f += 2.2 * bob;
                q.rear_hand.f -= 1.8 * bob;
                q.twist = 0.10 * bob.max(0.0);
            }
        },
        // Taekwondo: springy footwork rocking forward and back on the balls of the feet.
        Art::Taekwondo => {
            q.hip.f += 3.2 * bob;
            q.head.f += 2.4 * bob;
            q.lead_foot.f += 2.2 * bob;
            q.rear_foot.f += 1.8 * bob;
            q.rear_hand.f += 3.0 * bob;
            q.lead_hand.u -= 2.0 * bob;
            q.lead_heel = 0.42 * bob.max(0.0);
            q.rear_heel = 0.32 + 0.30 * (-bob).max(0.0);
        }
        // Brawling (TITIAN): impatient swagger, hunched shoulders rolling and fists pumping cleanly apart.
        Art::Brawling => {
            q.head.f += 1.8 * bob;
            q.lead_hand.f += 1.8 * bob;
            q.lead_hand.u -= 2.2 * bob.abs();
            q.rear_hand.f += 2.4 * bob;
            q.rear_hand.u += 2.4 * bob;
            q.twist = 0.16 * bob.max(0.0);
        }
        // Wing Chun (VERMEER): torso calm on the centreline while open hands trace tight trapping arcs.
        Art::WingChun => {
            q.rear_hand.f += 2.8 * bob;
            q.rear_hand.u += 3.2 * (1.0 - bob * bob);
            q.lead_hand.f -= 2.0 * bob;
            q.lead_hand.u -= 2.2 * bob;
        }
        // Hung Gar (JADE): deep horse-stance breath with clawed hands circling in opposition.
        Art::HungGar => {
            q.hip.u -= 1.4 * bob.abs();
            q.rear_hand.f += 3.5 * bob;
            q.rear_hand.u += 3.5 * (bob * bob - 0.5);
            q.lead_hand.f -= 2.8 * bob;
            q.lead_hand.u += 2.5 * bob;
            q.twist = 0.12 * bob.max(0.0);
        }
        // The ginga: the back foot rocks back and forward under a body that sways with it, the arms crossing
        // in front of the face in turn.
        Art::Capoeira => {
            q.rear_foot.f -= 8.0 * bob;
            q.hip.f -= 4.5 * bob;
            q.head.f -= 5.5 * bob;
            q.rear_hand = p(q.rear_hand.f - 7.0 * bob, q.rear_hand.u + 9.0 * bob);
            q.lead_hand = p(q.lead_hand.f + 3.0 * bob, q.lead_hand.u - 6.5 * bob);
            q.rear_heel = (0.35 + 0.25 * bob).max(0.0);
        }
        // In and out on the bounce: jeet kune do's footwork, the whole body rocking toward range and away.
        Art::JeetKuneDo => {
            // The lead hand never quite still: it paws, small and loose, on the bounce.
            q.rear_hand.f += 3.4 * bob * bob;
            q.rear_hand.u -= 2.4 * bob;
            q.hip.f += 2.8 * bob;
            q.head.f += 3.2 * bob;
            q.lead_foot.f += 2.2 * bob;
            q.rear_foot.f += 1.6 * bob;
            q.lead_hand.f += 2.5 * bob;
            q.rear_hand.f += 3.2 * bob;
        }
        // Slipping (MACK): the head dips and rolls under an imagined jab while shoulders weave.
        Art::Boxing => {
            q.head.f += 3.0 * bob;
            q.head.u -= 1.8 * bob.abs();
            q.hip.f += 1.4 * bob;
            q.lead_hand.f += 1.5 * bob;
            q.lead_hand.u -= 1.4 * bob.abs();
            q.rear_hand.f += 2.0 * (-bob);
            q.twist = 0.14 * bob.max(0.0);
        }
        // Muay Thai (KITE): stadium rhythm — lead heel lifting light and high guard swaying.
        Art::MuayThai => {
            q.lead_heel = 0.52 * bob.max(0.0);
            q.lead_foot.u = 2.4 * bob.max(0.0);
            q.rear_hand.f += 2.6 * bob;
            q.lead_hand.f -= 1.6 * bob;
            q.rear_hand.u += 2.0 * bob.abs();
        }
        // Wrestling (BRUTUS): heavy prowling shift, open hands pawing forward in turn for a collar-tie.
        Art::Wrestling => {
            q.hip.f += 2.2 * bob;
            q.head.f += 2.8 * bob;
            q.lead_hand.f += 6.5 * bob.max(0.0);
            q.lead_hand.u += 2.2 * bob.max(0.0);
            q.rear_hand.f += 6.5 * (-bob).max(0.0);
            q.rear_hand.u += 2.0 * (-bob).max(0.0);
            q.twist = 0.14 * bob.max(0.0);
        }
        // Fighters with their own style: each gets an unmistakable idle rhythm.
        Art::Own => match build {
            // WEBBER: predatory low spider sway, open hands flexing low to the boards.
            Build::Spider => {
                q.hip.f -= 2.2 * bob.max(0.0);
                q.hip.u -= 1.2 * bob.abs();
                q.head.f -= 2.4 * bob.max(0.0);
                q.head.u -= 1.6 * bob.abs();
                q.lead_hand.f += 2.6 * bob;
                q.lead_hand.u += 2.5 * bob.abs();
                q.rear_hand.f += 3.6 * bob;
                q.rear_hand.u += 3.5 * bob.abs();
                q.lead_heel = 0.28 * bob.max(0.0);
            }
            // GAMMA: massive slow chest heave, heavy head nod and swaying fists.
            Build::Giant => {
                q.head.u += 2.2 * bob;
                q.head.f += 2.5 * (-bob);
                q.lead_hand.f += 3.5 * bob;
                q.lead_hand.u -= 2.0 * bob;
                q.rear_hand.f -= 3.0 * bob;
                q.rear_hand.u += 1.5 * bob;
            }
            // ZENITH: imperious calm hover-poise, chest lifted and chin proud.
            Build::Caped => {
                q.hip.u -= 0.8 * (1.0 - bob);
                q.head.u += 1.4 * bob;
                q.head.f -= 1.5 * bob;
                q.rear_heel = 0.36 + 0.16 * bob;
                q.lead_heel = 0.14 * bob.max(0.0);
            }
            // REGENT: cold authoritarian poise, measured shoulder-turn and clenched power.
            Build::Uniform => {
                q.head.f -= 1.5 * bob;
                q.lead_hand.f += 2.6 * bob;
                q.rear_hand.f -= 2.2 * bob;
                q.twist = 0.12 * bob.max(0.0);
            }
            // AURELIA: arena champion breath — lead forearm braced like a shield, rear fist cocked.
            Build::Gladiator => {
                q.hip.f += 1.8 * bob;
                q.rear_hand.f += 3.4 * bob;
                q.lead_hand.u += 2.4 * bob;
                q.lead_hand.f -= 2.0 * bob;
                q.twist = 0.12 * bob.max(0.0);
            }
            _ => {}
        },
    }
    let plain = q;
    silhouette(&mut q, bob, who);
    plain.to(q, own)
}

/// Each fighter's own shape at rest, so that they could be told apart as shadows: how high they carry the hips, where
/// the trunk leans, how wide the feet are and where the hands wait. (Before, all fourteen stood in RYUKA's bent-kneed
/// karate stance with the hands moved a little.) RYUKA and the called turtles keep theirs.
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
                p(12.0 - 2.0 * bob, 60.0), p(27.0 + 3.0 * bob, 66.0 + 2.0 * bob), (14.0, -13.0));
            q.lead_foot.u = 3.0 * up;
            q.lead_heel = 0.55;
        }
        // Low on both legs, the near hand feeling ahead, the far fist up in front: his mask stays in sight.
        "GIOTTO" => set(q, p(-9.0 + 2.0 * bob, 42.0 + bob), p(4.0 + 2.0 * bob, 91.0 + 1.5 * bob),
            p(36.0 + 3.0 * bob, 67.0 + 2.0 * bob), p(35.0 - 2.0 * bob, 88.0 - 2.0 * bob), (24.0, -12.0)),
        // Nearly on all fours, one hand to the boards.
        "WEBBER" => set(q, p(-18.0 - 2.0 * bob, 33.0 + 2.0 * bob), p(22.0 + 2.0 * bob, 67.0 - 2.0 * bob),
            p(34.0, 14.0), p(46.0 + 3.0 * bob, 38.0 + 4.0 * bob), (20.0, -10.0)),
        // An ape's hunch: the shoulders over the knees and the knuckles hanging, heaving with each breath.
        "GAMMA" => {
            set(q, p(-11.0, 46.0 + bob), p(20.0 - 2.0 * bob, 88.0 + 2.5 * bob),
                p(24.0 + 2.0 * bob, 31.0 + 3.0 * bob), p(38.0 - 2.0 * bob, 36.0 + 3.0 * bob), (22.0, -13.0));
            q.rear_heel = 0.05;
        }
        // At his full height, chest out, fists at his sides: he does not think he needs a guard.
        "ZENITH" => {
            set(q, p(0.0, 55.5 + 0.8 * bob), p(-3.0, 109.0 + 1.4 * bob), p(4.0, 54.0 + bob), p(24.0, 58.0 + bob), (13.0, -11.0));
            q.rear_heel = 0.10;
        }
        // A long bow stance, the back leg driven straight, one claw high and one low, changing places slowly.
        "JADE" => {
            set(q, p(0.0, 45.0 - bob.abs()), p(1.0, 97.0 - bob.abs()),
                p(30.0 - 2.0 * bob, 58.0 + 4.0 * bob), p(36.0 + 2.0 * bob, 105.0 - 4.0 * bob), (34.0, -34.0));
            q.rear_heel = 0.1;
        }
        // Erect, one arm behind the back, the other hand held out as if to be kissed.
        "REGENT" => {
            set(q, p(0.0, 55.5), p(-2.0 - bob, 109.0 + 0.6 * bob), p(-15.0, 58.0), p(37.0, 80.0 + 2.5 * bob), (12.0, -12.0));
            q.open = true;
            q.rear_heel = 0.05;
        }
        // Tall and square, the guard at the brow, the lead knee beating time.
        "KITE" => {
            set(q, p(-4.0, 55.0 + bob), p(-3.0, 107.0 + 1.2 * bob), p(20.0 - bob, 95.0 + bob), p(29.0 + bob, 101.0 - bob), (14.0, -12.0));
            q.lead_foot.u = 4.0 * up;
            q.lead_heel = 0.4;
        }
        // Behind the bracer as behind a shield, the other hand drawn back to the ribs.
        "AURELIA" => set(q, p(-2.0 + 1.5 * bob, 50.0 + bob), p(1.0 + 1.5 * bob, 102.0 + bob),
            p(4.0 - 2.0 * bob, 71.0 + bob), p(36.0 + 2.0 * bob, 91.5 + 2.0 * bob), (30.0, -26.0)),
        // Peek-a-boo: folded small behind both gloves, the head never where it was.
        "MACK" => set(q, p(-4.0 + 3.0 * bob, 49.5 - 2.0 * bob.abs()), p(9.0 + 7.0 * bob, 95.0 - 4.0 * bob.abs()),
            p(26.0 + 5.0 * bob, 80.0 - 3.0 * bob.abs()), p(36.0 + 5.0 * bob, 91.0 - 3.0 * bob.abs()), (18.0, -16.0)),
        // Side on and springing, the lead hand low and loose, the rear one by the chin.
        "DRAKE" => {
            set(q, p(-2.0 + 4.0 * bob, 50.0 + 3.5 * up), p(-1.0 + 4.5 * bob, 101.0 + 4.0 * up),
                p(17.0 + 4.0 * bob, 86.0 + 3.0 * up), p(41.0 + 6.0 * bob, 59.0 - 3.0 * bob), (24.0 + 2.5 * bob, -20.0 + 2.0 * bob));
            (q.lead_heel, q.rear_heel) = (0.45 * up, 0.55);
        }
        // Upright and side on, a long lead arm held out at the shoulder to measure with.
        "LANCER" => set(q, p(-3.0 + 2.5 * bob, 51.0 + 1.2 * bob), p(-6.0 + 2.5 * bob, 102.5 + 1.6 * bob),
            p(15.0, 71.0 + bob), p(42.0 + 3.0 * bob, 90.0 + 2.0 * bob), (22.0, -22.0)),
        _ => {}
    }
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
        twist: 0.0,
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
        "GIOTTO" => ((-2.0, 0.0), (4.0, -4.0), 2.0, -3.0),
        // Flat along the boards.
        "WEBBER" => ((-8.0, 1.0), (14.0, -11.0), 3.0, -13.0),
        "GAMMA" => ((-5.0, 2.0), (9.0, -3.0), 2.0, -4.0),
        // Down on one knee, no more than that.
        "ZENITH" => ((0.0, 2.0), (-2.0, 5.0), -1.0, -8.0),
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
        Art::WingChun => {
            // Compact centreline crouch, open palms stacked ahead of the chest.
            c.open = true;
            c.head = p(0.0, C_HEAD + 0.5 + bob * 0.5);
            c.lead_hand = p(18.0, 43.0 + bob * 0.5);
            c.rear_hand = p(32.0, 47.0 + bob * 0.6);
            c.lead_foot.f = 15.0;
            c.rear_foot.f = -16.0;
        }
        Art::Capoeira => {
            // Cocorinha: tucked dodge crouch, far arm shielding high and near hand braced low.
            c.open = true;
            c.hip = p(-4.0 - bob * 0.6, C_HIP - 1.0 + bob * 0.5);
            c.head = p(0.0 - bob * 0.8, C_HEAD - 2.0 + bob * 0.6);
            c.lead_hand = p(14.0, 26.0 + bob * 0.5);
            c.rear_hand = p(26.0, 48.0 + bob * 0.7);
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
        Art::Brawling => {
            // Hunched street-brawler's duck, chin forward behind heavy fists.
            c.head = p(5.0, C_HEAD - 2.0 + bob * 0.6);
            c.lead_hand = p(13.0, 38.0 + bob * 0.6);
            c.rear_hand = p(28.0, 43.0 + bob * 0.8);
        }
        Art::Karate => match build {
            // LANCER: poised duelist crouch with high probing lead hand.
            Build::Duelist => {
                c.lead_hand = p(15.0, 40.0 + bob * 0.6);
                c.rear_hand = p(33.0, 47.0 + bob * 0.8);
                c.rear_heel = 0.60;
            }
            // GIOTTO: compact ninja crouch, alert and springy.
            Build::Turtle => {
                c.head = p(4.0, C_HEAD - 1.0 + bob * 0.6);
                c.lead_hand = p(14.0, 36.0 + bob * 0.6);
                c.rear_hand = p(30.0, 44.0 + bob * 0.8);
            }
            // RYUKA: disciplined karate low stance, near fist cocked near hip/ribs.
            _ => {
                c.lead_hand = p(11.0, 35.0 + bob * 0.6);
                c.rear_hand = p(30.0, 45.0 + bob * 0.8);
            }
        },
        Art::Own => match build {
            // WEBBER: ultra-low spider perch, wide spread fingers close to the boards.
            Build::Spider => {
                c.open = true;
                c.hip = p(-2.0 + bob * 0.6, C_HIP + bob * 0.5);
                c.head = p(3.5 + bob * 0.6, C_HEAD - 2.0 + bob * 0.5);
                c.lead_foot.f = 21.0;
                c.rear_foot.f = -20.0;
                c.lead_hand = p(14.0, 24.0 + bob * 0.5);
                c.rear_hand = p(34.0, 30.0 + bob * 0.6);
                c.lead_heel = 0.35;
            }
            // GAMMA: massive heavy squat, fists braced wide and low.
            Build::Giant => {
                c.head = p(6.0, C_HEAD - 2.0 + bob * 0.6);
                c.lead_foot.f = 22.0;
                c.rear_foot.f = -22.0;
                c.lead_hand = p(15.0, 28.0 + bob * 0.6);
                c.rear_hand = p(33.0, 36.0 + bob * 0.8);
            }
            // ZENITH / REGENT: composed upright-torso kneel-crouch, dignified and unhurried.
            Build::Caped | Build::Uniform => {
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
        twist: 0.0,
    }
}

/// A flier in the air: hanging upright with the fists on the hips, or laid
/// out level behind one fist, `level` of the way between.
pub(crate) fn flying_pose(level: f32) -> Pose {
    let hover = Pose {
        hip: p(0.0, 54.0),
        head: p(2.0, 106.0),
        lead_hand: p(11.0, 50.0),
        rear_hand: p(22.0, 57.0),
        lead_foot: p(12.0, 12.0),
        rear_foot: p(-8.0, 0.0),
        open: false,
        lead_heel: 0.5,
        rear_heel: 0.6,
        twist: 0.0,
    };
    let fly = Pose {
        hip: p(-10.0, 56.0),
        head: p(38.0, 72.0),
        lead_hand: p(78.0, 76.0),
        rear_hand: p(8.0, 50.0),
        lead_foot: p(-66.0, 46.0),
        rear_foot: p(-62.0, 56.0),
        open: false,
        lead_heel: 0.7,
        rear_heel: 0.7,
        twist: 1.0,
    };
    hover.to(fly, level * level * (3.0 - 2.0 * level))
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
        twist: 0.0,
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

/// The intro this fighter is giving: their own, or for DRAKE the warm-up one round in two, and always against LANCER,
/// as both men limber up before the duel in Way of the Dragon.
pub(crate) fn intro_now(f: &Fighter) -> Intro {
    if formless(f.who) && (f.stumble_roll % 2 == 1 || FIGHTERS[f.foe].build == Build::Duelist) { Intro::WarmUp }
    else { intro_of(f.who) }
}

/// DRAKE winning over LANCER: the pluck, in place of the win his roll would pick.
pub(crate) fn plucking(f: &Fighter) -> bool {
    formless(f.who) && f.act == Act::Victory && FIGHTERS[f.foe].build == Build::Duelist
}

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

/// Every number a kick is made of, in one place.
pub(crate) struct KickShape {
    /// How far the hips drive forward over the support foot.
    pub(crate) hip_drive: f32,
    /// How much they rise doing it. Up, not down: you push off.
    pub(crate) hip_rise: f32,
    /// How far the shoulders fall back to pay for the hips.
    pub(crate) lean: f32,
    /// The same lean in the air, as a fraction — there is nothing to
    /// counterbalance against up there, and a jump kick thrown lying
    /// back is a fighter falling.
    pub(crate) air_lean: f32,
    /// Where the support foot ends up relative to the hips.
    pub(crate) plant: f32,
    /// How far in front of the hip the chambered knee points.
    pub(crate) knee_lead: f32,
}

pub(crate) const KICK: KickShape = KickShape {
    hip_drive: 12.0,
    hip_rise: 2.2,
    lean: 19.0,
    air_lean: 0.62,
    plant: 4.0,
    knee_lead: 21.0,
};

/// How a fighter kicks high (the roundhouse button is a roundhouse for all but the stompers; the low kick a snap).
/// Studied from SF2 footage: a roundhouse turns the hip over and swings the instep round in an arc, the body
/// tipping away; a side kick is cocked at the chest and driven out heel first; a crescent swings a straight leg
/// up and over; a heavy's push kick leans into it.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum KickStyle {
    Snap, Round, Side, Crescent, Push,
    /// Taekwondo's axe kick: a straight leg raised past the head and brought down heel first.
    Axe,
    /// Muay Thai's round kick: no chamber, the leg swung up from the floor like a bat and landing with the shin,
    /// the hip turned right over and the kicking-side arm thrown down to drive it.
    Thai,
    /// The spinning back kick: through the chamber the body turns its back on the opponent (the pose mirrored,
    /// `spin_turn`) and comes round to drive the heel out like a side kick.
    Spin,
    /// High whipping hook kick: chambered across and lashed out high and back onto the mark (WEBBER, KESTREL).
    Hook,
    /// Capoeira's meia-lua: torso dips low while the kicking leg sweeps up in a wide high circular arc (BOSCH).
    MeiaLua,
    /// Crushing heavyweight stomp-kick: knee raised high then driven straight through (GAMMA, AURELIA).
    Stomp,
}

/// Each fighter's own high kick, in roster order.
pub(crate) const KICKS: [KickStyle; FIGHTERS.len()] = {
    use KickStyle::*;
    // RYUKA BRUTUS KESTREL GIOTTO WEBBER GAMMA ZENITH JADE REGENT KITE AURELIA MACK DRAKE LANCER, then the called turtles
    // TITIAN VERMEER BOSCH
    [Round, Push, Axe, Snap, Hook, Stomp, Side, Crescent, Side,
     Thai, Stomp, Snap, Side, Round, Push, Side, MeiaLua]
};

/// The high kick each throws off the other leg, so two running are two techniques: in roster order as `KICKS`.
const OTHER_KICKS: [KickStyle; FIGHTERS.len()] = {
    use KickStyle::*;
    [Side, Stomp, Hook, Crescent, Round, Push, Side, Axe, Axe, Push, Round, Round, Side, Crescent,
     Round, Snap, Round]
};

/// Jeet kune do has no fixed technique: which one this attack is comes from the fighter's own per-attack
/// roll (`stumble_roll`, a 16-step cycle that every attack advances), so DRAKE never shows the same answer twice
/// in a row and a run still plays the same every time.
pub(crate) fn jkd_pick(f: &Fighter, n: usize) -> usize {
    let m = move_data(f.mv);
    (f.stumble_roll as usize + (m.startup + m.reach) as usize) % n
}

/// The kick `f` is throwing.
pub(crate) fn kick_style(f: &Fighter) -> KickStyle {
    let own = if f.mv == MoveId::HighKick && !f.alt_kick { OTHER_KICKS[f.who] } else { KICKS[f.who] };
    // The roundkick: the leg swung right round, as each swings it.
    if f.mv == MoveId::Roundkick {
        return match KICKS[f.who] {
            KickStyle::Hook | KickStyle::Axe => KickStyle::Hook,
            KickStyle::MeiaLua | KickStyle::Crescent => KickStyle::MeiaLua,
            KickStyle::Thai => KickStyle::Thai,
            _ => KickStyle::Round,
        };
    }
    // LANCER's special is the spinning heel kick, and every other high kick of his is too.
    if f.arch().build == Build::Duelist {
        match f.mv {
            MoveId::Special => return KickStyle::Spin,
            MoveId::HighKick if f.stumble_roll % 2 == 1 => return KickStyle::Spin,
            _ => {}
        }
    }
    if ARTS[f.who] == Art::JeetKuneDo {
        use KickStyle::*;
        return match f.mv {
            // The stop kick at the knee, a snap to the shin, a push to the belly.
            MoveId::LowKick => [Side, Snap, Push][jkd_pick(f, 3)],
            // The lead side kick, the hook kick, a front snap to the chin, an axe. (A crescent swung through
            // his standing foot from this stance.)
            // (And the spinning back kick.)
            MoveId::HighKick => [Side, Round, Snap, Axe, Spin][jkd_pick(f, 5)],
            MoveId::Roundhouse => [Round, Crescent, Side][jkd_pick(f, 3)],
            _ => own,
        };
    }
    match f.mv {
        // One low kick in two is another: a stamp at the knee from the linear kickers, a snap from the rest.
        MoveId::LowKick if f.stumble_roll % 2 == 1 => match own {
            KickStyle::Round | KickStyle::Snap | KickStyle::Crescent => KickStyle::Side,
            KickStyle::Hook | KickStyle::Side => KickStyle::Round,
            _ => KickStyle::Snap,
        },
        // The teep / stomp: heavies and Muay Thai push with heel or ball of the foot.
        MoveId::LowKick if matches!(own, KickStyle::Push | KickStyle::Thai | KickStyle::Stomp) => KickStyle::Push,
        // The low kick by art: taekwondo whips a low round kick, wing chun stamps a side kick at the knee,
        // Hung Gar and capoeira push with the heel, spider whips a low hook.
        MoveId::LowKick => match ARTS[f.who] {
            Art::Taekwondo => KickStyle::Round,
            Art::WingChun | Art::JeetKuneDo => KickStyle::Side,
            Art::HungGar | Art::Capoeira => KickStyle::Push,
            Art::Own if f.arch().build == Build::Spider => KickStyle::Hook,
            _ => KickStyle::Snap,
        },
        MoveId::Roundhouse if matches!(own, KickStyle::Push | KickStyle::Thai | KickStyle::Stomp | KickStyle::MeiaLua) => own,
        MoveId::Roundhouse if ARTS[f.who] == Art::Taekwondo => KickStyle::Hook,
        MoveId::Roundhouse => KickStyle::Round,
        _ => own,
    }
}

/// How each fighter strikes with the hands: straight karate thrust, slipping boxer jab, Wing Chun palm,
/// overhand brawler hammer, martial backfist, wrestling chop, ninja knife-hand (shuto), Hung Gar tiger claw,
/// spider lash (whip), dictator backhand, Muay Thai slashing elbow, or gladiator shield-bash.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum PunchStyle {
    Straight, Boxer, Palm, Hammer, Backfist,
    Chop, Shuto, Claw, Whip, Backhand, Elbow, ShieldBash,
}

/// Each fighter's own punch, in roster order.
pub(crate) const PUNCHES: [PunchStyle; FIGHTERS.len()] = {
    use PunchStyle::*;
    // RYUKA BRUTUS KESTREL GIOTTO WEBBER GAMMA ZENITH JADE REGENT KITE AURELIA MACK DRAKE LANCER, then the called turtles
    // TITIAN VERMEER BOSCH
    [Straight, Chop, Backfist, Shuto, Whip, Hammer, Straight, Claw, Backhand,
     Elbow, ShieldBash, Boxer, Straight, Backfist, Hammer, Palm, Boxer]
};

/// The high punch each brings down over a low guard, in roster order.
const HIGH_PUNCHES: [PunchStyle; FIGHTERS.len()] = {
    use PunchStyle::*;
    [Shuto, Hammer, Backfist, Chop, Whip, Hammer, Straight, Claw, Chop, Elbow, Hammer, Hammer, Straight, Chop,
     Hammer, Palm, Boxer]
};

/// The punch `f` is throwing: the fighter's own, or for DRAKE whichever of the straight lead, the backfist and
/// the finger jab (an open hand) this one is. (His fourth is the hook, see `jkd_hook`.)
pub(crate) fn punch_style(f: &Fighter) -> PunchStyle {
    if ARTS[f.who] == Art::JeetKuneDo {
        if f.mv == MoveId::Special { return PunchStyle::Straight; }
        return [PunchStyle::Straight, PunchStyle::Backfist, PunchStyle::Palm, PunchStyle::Straight][jkd_pick(f, 4)];
    }
    if f.mv == MoveId::HighPunch { HIGH_PUNCHES[f.who] } else { PUNCHES[f.who] }
}

/// DRAKE's fourth punch: a lead hook.
pub(crate) fn jkd_hook(f: &Fighter) -> bool {
    ARTS[f.who] == Art::JeetKuneDo && f.mv != MoveId::Special && jkd_pick(f, 4) == 3
}

/// A point on the curve from `a` to `c` pulled toward `b`.
fn bend(a: P, b: P, c: P, t: f32) -> P { a.to(b, t).to(b.to(c, t), t) }

/// Kick progress: 0..1 for the chamber, 1..2 for the extension. The knee drives up fast into a crisp chamber
/// (the frame a defender reads), then snaps out decisively into full extension.
pub(crate) fn kick_curve(ext: f32) -> f32 {
    const SPLIT: f32 = KICK_SNAP;
    let ext = ext.max(0.0);
    if ext < SPLIT {
        let k = ext / SPLIT;
        1.0 - (1.0 - k) * (1.0 - k)
    } else {
        let k = ((ext - SPLIT) / (1.0 - SPLIT)).clamp(0.0, 1.15);
        1.0 + k * (0.85 + 0.15 * k)
    }
}

/// Move `q` into the attack `f` is throwing, `ext` of the way out: -1..0
/// winding up, 0..1 extending.
pub(crate) fn attack_pose(q: &mut Pose, f: &Fighter, m: &MoveData, ext: f32) {
    q.open = false;
    // A special that kicks its way up keeps the leg out for as long as the body still rises, and folds it coming down.
    let ext = if f.throwing(Special::TalonKick) && f.airborne() && f.t > (m.startup + m.active) * F {
        ext.max((1.0 - f.vy / 260.0).clamp(0.0, 1.0))
    } else if f.throwing(Special::ChiBolt) || f.throwing(Special::DriveBy) {
        // What throws a shot stays reached out after it for half the recovery: the picture everyone remembers.
        let k = (f.t / F - m.startup - m.active) / m.recovery;
        if k > 0.0 { let back = ((k - 0.5) / 0.45).clamp(0.0, 1.0); 1.0 - back * back * (3.0 - 2.0 * back) } else { ext }
    } else { ext };
    // The move is in screen pixels; the pose is a full-size fighter's.
    let z = f.size();
    // (Out to its full reach, or to the body on the way; arms that take hold go round it.)
    let meets = if f.grabbing() { f32::MAX } else { f.meets };
    let end = p((BODY_W / 2.0 + m.reach / z).min(meets), m.height / z);
    let bulk = f.arch().bulk;
    let tip = p(end.f - FIST * bulk, end.u);
    let toe_tip = p(end.f - FOOT * bulk, end.u);

    enum Shape { Punch(bool), Kick(bool, f32), Upper, Fly, Sweep, Throw, Bolt, Laser, Rush, Call, Sticks, Stance, Slam, Flurry }
    let shape = match f.mv {
        MoveId::LowPunch | MoveId::HighPunch | MoveId::Hook | MoveId::Haymaker => Shape::Punch(false),
        MoveId::JumpPunch => Shape::Punch(true),
        MoveId::Uppercut => Shape::Upper,
        MoveId::LowKick => Shape::Kick(false, 0.7),
        MoveId::HighKick => Shape::Kick(false, 1.25),
        MoveId::Roundhouse => Shape::Kick(false, 0.95),
        MoveId::Roundkick => Shape::Kick(false, 1.1),
        MoveId::JumpKick => Shape::Kick(true, 1.0),
        MoveId::FlyingKick => Shape::Fly,
        MoveId::Sweep => Shape::Sweep,
        MoveId::Throw => Shape::Throw,
        MoveId::Special | MoveId::Trick(_) => match f.special() {
            Special::Call => Shape::Call,
            Special::Rise => Shape::Upper,
            Special::Counter => Shape::Stance,
            Special::Grab => Shape::Throw,
            Special::Quake => Shape::Slam,
            Special::Flurry => Shape::Flurry,
            Special::Slide => Shape::Sweep,
            Special::Step => Shape::Punch(false),
            Special::ChiBolt => Shape::Bolt,
            Special::LaserVision => Shape::Laser,
            Special::BullRush => Shape::Rush,
            Special::TalonKick if f.arch().build == Build::Commando => Shape::Fly,
            // DRAKE's is the classic flying side kick: leaned back along the straight leg, the other knee tucked.
            Special::TalonKick if f.arch().build == Build::Track => Shape::Kick(true, 1.0),
            Special::Nunchaku => Shape::Sticks,
            Special::OneInch => Shape::Punch(false),
            Special::DriveBy => Shape::Bolt,
            Special::TalonKick => Shape::Kick(false, 1.25),
        },
    };

    match shape {
        // The epic punch: the fist drawn right back, then the whole body
        // thrown after it, back foot off the floor.
        Shape::Punch(air) if f.flies() => {
            let reach = if ext < 0.0 { ext * 5.0 } else { ext };
            let drive = ext.max(0.0);
            q.hip.f += 14.0 * drive;
            q.head.f += 30.0 * drive - 6.0 * (reach.min(0.0)).abs();
            if !air {
                q.lead_foot.f += 8.0 * drive;
                q.rear_foot = p(q.rear_foot.f - 12.0 * drive, 9.0 * drive);
            }
            q.rear_hand = q.rear_hand.to(p(q.head.f + 6.0, q.head.u - 30.0), drive);
            q.lead_hand = q.lead_hand.to(tip, reach);
            q.rear_heel = 0.9 * drive;
            q.twist = drive;
        }
        Shape::Punch(true) => {
            let e = ext.max(0.0);
            let build = f.arch().build;
            q.hip.f += 12.0 * ext;
            q.head.f += 24.0 * ext;
            q.lead_foot = p(q.hip.f + 14.0, q.lead_foot.u);
            q.rear_foot = p(q.hip.f - 10.0, q.rear_foot.u.min(24.0));
            match build {
                // Heavies throw a downward clubbing air hammer.
                Build::Bare | Build::Giant | Build::Gladiator => {
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 8.0, q.head.u - 22.0), e);
                    q.lead_hand = bend(q.lead_hand, p(q.head.f + 14.0, q.head.u + 12.0), tip, e);
                }
                // Kung fu & Spider lash out open-handed in mid-air.
                Build::Tunic | Build::Spider => {
                    q.open = e > 0.35;
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 12.0, q.head.u - 24.0), e);
                    q.lead_hand = q.lead_hand.to(tip, ext);
                }
                // Boxing & Muay Thai tuck the off-glove tight to the jaw.
                Build::Ganger | Build::Commando => {
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 10.0, q.head.u - 16.0), e);
                    q.lead_hand = q.lead_hand.to(tip, ext);
                }
                _ => {
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 6.0, q.head.u - 30.0), e);
                    q.lead_hand = q.lead_hand.to(tip, ext);
                }
            }
            q.twist = e;
        }
        Shape::Punch(false) => punch_pose(q, f, tip, ext),
        Shape::Kick(air, lift) => kick_pose(q, f, toe_tip, ext, air, lift),
        // The nunchaku: through the startup the near hand whirls the sticks round the shoulder; then the arm
        // whips out level and the sticks crack out in line beyond the fist (drawn in `draw_sticks`).
        Shape::Sticks => {
            let e = ext.max(0.0);
            let sh = p(q.head.f + 2.0, q.head.u - 20.0);
            let whirl = f.t < m.startup * F;
            let trick = stick_trick(f);
            q.lead_hand = if whirl {
                let a = f.t * 26.0;
                // (Forward of the face and low enough to clear it at the top of the circle.)
                p(sh.f + 20.0 + 6.0 * a.cos(), sh.u - 2.0 + 5.0 * (2.0 * a).sin())
            } else if let Some((df, du, _)) = trick {
                p(tip.f - NUNCHAKU + df, tip.u + du)
            } else {
                p(sh.f + 20.0, sh.u - 2.0).to(p(tip.f - NUNCHAKU, tip.u), e)
            };
            q.rear_hand = p(q.head.f + 14.0, q.head.u - 30.0);
            // Stepping in on every strike: the front foot reaches and lands as the sticks crack, the back foot
            // follows it up in the gap.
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
        Shape::Fly => {
            let dive = f.mv == MoveId::Special && f.arch().build == Build::Commando;
            let e = ext.max(0.0);
            if dive {
                // KITE's Spiral Dive: sharper downward-angled commando dive kick, body pitched taut behind the heel.
                q.hip = p(q.hip.f + 22.0 * ext, q.hip.u + 11.0 * ext);
                q.head = p(q.head.f - 18.0 * ext, q.head.u - 9.0 * ext);
                q.rear_foot = p(q.hip.f - 14.0, (q.hip.u - 21.0).max(24.0));
                q.lead_foot = q.lead_foot.to(toe_tip, ext);
                q.lead_heel = -1.20 * e;
                q.rear_heel = -0.35 * e;
                q.rear_hand = q.rear_hand.to(p(q.hip.f + 20.0, q.hip.u + 26.0), ext);
                let chest = q.hip.to(q.head, 0.5);
                q.lead_hand = q.lead_hand.to(p(chest.f + 8.0, chest.u + 7.0), ext);
                q.twist = 0.75 * e;
            } else {
                // Classic flying side kick: body laid taut behind a heel-first thrust, support knee tucked tight.
                q.hip = p(q.hip.f + 21.0 * ext, q.hip.u + 7.0 * ext);
                q.head = p(q.head.f - 23.0 * ext, q.head.u - 14.0 * ext);
                q.rear_foot = p(q.hip.f - 15.0, (q.hip.u - 20.0).max(24.0));
                q.lead_foot = q.lead_foot.to(toe_tip, ext);
                q.lead_heel = -1.25 * e;
                q.rear_heel = -0.30 * e;
                q.rear_hand = q.rear_hand.to(p(q.hip.f + 20.0, q.hip.u + 22.0), ext);
                let chest = q.hip.to(q.head, 0.5);
                q.lead_hand = q.lead_hand.to(p(chest.f + 6.0, chest.u + 6.0), ext);
                q.twist = 0.45 * e;
                // Each flies as they kick on a jump.
                let (lean, up, rear) = AIR_KICK[f.who];
                q.head = p(q.head.f + lean * e, q.head.u + up * e);
                for h in [&mut q.lead_hand, &mut q.rear_hand] { *h = p(h.f + lean.max(0.0) * 0.6 * e, h.u + up * 0.6 * e); }
                if let Some((rf, ru)) = rear { q.rear_foot = q.rear_foot.to(p(q.hip.f + rf, (q.hip.u + ru).max(3.0)), e); }
            }
        }
        Shape::Sweep => {
            let e = ext.max(0.0);
            // A slide is thrown from standing: down here the hands belong to the crouch, or they come back over the face.
            if f.mv == MoveId::Special {
                let low = crouched_for(0.0, f.who);
                (q.lead_hand, q.rear_hand, q.lead_foot) = (low.lead_hand, low.rear_hand, low.lead_foot);
            }
            // Place the hips far enough back that the sweeping leg extends long and straight along the
            // boards (~55 px out of 59 px) instead of buckling its knee up like an arch, while keeping
            // enough vertical clearance at the hip for spinning sweeps.
            let leg = THIGH + SHIN - 3.5;
            let hip_u = C_HIP + 3.0 * e;
            let dy = (toe_tip.u - hip_u).abs().min(leg - 1.0);
            let horiz = (leg * leg - dy * dy).sqrt();
            let hip_f = (toe_tip.f - horiz - 4.5).clamp(2.0, 18.0);
            let art = ARTS[f.who];
            let build = f.arch().build;
            q.hip = p(hip_f * ext, hip_u);
            // Counter-lean torso back over the planted support foot so the sweep carries real martial leverage.
            q.head = p(q.head.f + (hip_f * 0.65 - 6.0) * ext, C_HEAD - 7.0 * ext);
            q.rear_foot = p((hip_f - 10.0) * e + (-16.0) * (1.0 - e), 0.0);
            q.lead_foot = q.lead_foot.to(toe_tip, e);
            q.rear_heel = 0.60 * e;
            q.lead_heel = -0.55 * e;
            // Each fighting style sweeps with its own upper-body balance and guard.
            match art {
                // Capoeira Rasteira: near hand braces low near the boards, far arm guards forward.
                Art::Capoeira => {
                    q.open = true;
                    q.head.u -= 3.5 * e;
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 8.0, 12.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 28.0, 44.0), ext);
                }
                // Muay Thai: crisp low shin-chop, near arm swung back behind hip and far glove high.
                Art::MuayThai => {
                    q.head.u += 2.0 * e;
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 8.0, 18.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 26.0, 48.0), ext);
                    q.twist = 0.85 * e;
                }
                // Wing Chun: compact upright centreline stamp with open wu-sau palms.
                Art::WingChun => {
                    q.open = true;
                    q.head.u += 2.5 * e;
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 12.0, 26.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 28.0, 46.0), ext);
                }
                // Hung Gar: iron-broom low sweep, tiger-claw hands sweeping open.
                Art::HungGar => {
                    q.open = true;
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 10.0, 16.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 28.0, 46.0), ext);
                    q.twist = 0.75 * e;
                }
                // Boxing: tight low foot-sweep keeping both gloves clear of the chin and apart.
                Art::Boxing => {
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 10.0, 26.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 28.0, 44.0), ext);
                }
                // Spider: ultra-low open-handed slide-sweep close to the boards.
                Art::Own if build == Build::Spider => {
                    q.open = true;
                    q.head.u -= 3.5 * e;
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 8.0, 12.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 26.0, 38.0), ext);
                }
                _ => {
                    q.lead_hand = q.lead_hand.to(p(q.hip.f + 14.0, 24.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 28.0, 44.0), ext);
                    q.twist = 0.25 * e;
                }
            }
            // Laid back from the leg or sat up over it, as in the fighter's high kick.
            let by = KICK_CARRY[f.who];
            q.head = p(q.head.f + by.2 * 0.8 * e, q.head.u + (by.3 * 0.8).max(-7.0) * e);
            q.rear_hand.f += by.2.max(0.0) * 0.6 * e;
        }
        Shape::Throw => {
            let e = ext.max(0.0);
            let art = ARTS[f.who];
            let build = f.arch().build;
            q.open = true;
            q.hip.f += 4.0 * ext;
            q.head.f += 8.0 * ext;
            q.lead_foot.f += 7.0 * ext;
            q.rear_hand = q.rear_hand.to(p(tip.f, tip.u + 6.0), ext);
            q.lead_hand = q.lead_hand.to(p(tip.f - 6.0, tip.u - 8.0), ext);
            q.twist = 0.5 * e;
            // A throw that caught someone hoists and hurls them in the fighter's own style.
            let held = (m.startup + m.active) * F;
            if f.hit_clean && f.t > held {
                let k = ((f.t - held) / (m.recovery * F * 0.7)).clamp(0.0, 1.0);
                let dip = (k * std::f32::consts::PI).sin() * (1.0 - k);
                let hurl = k * k * (3.0 - 2.0 * k);
                let (hip_u, head_u) = (q.hip.u.max(HIP_U - 4.0), q.head.u.max(HEAD_U - 4.0));
                match build {
                    // Off the boards with them, hugged to the chest, knees drawn up.
                    Build::Bare | Build::Giant if f.airborne() => {
                        q.lead_hand = p(26.0, 62.0);
                        q.rear_hand = p(30.0, 74.0);
                        q.hip = p(0.0, 50.0);
                        q.head = p(6.0, 98.0);
                        q.lead_foot = p(20.0, 14.0);
                        q.rear_foot = p(-14.0, 8.0);
                    }
                    // BRUTUS / GAMMA: deep wrestling/giant dip then towering high overhead slam-hurl.
                    Build::Bare | Build::Giant => {
                        let top = p(tip.f + 4.0, 118.0);
                        q.rear_hand = p(tip.f, tip.u + 6.0).to(top, hurl);
                        q.lead_hand = p(tip.f - 6.0, tip.u - 8.0).to(p(top.f - 12.0, top.u - 12.0), hurl);
                        q.hip = p(3.0 + 4.0 * hurl, hip_u - 12.0 * dip + 4.0 * hurl);
                        q.head = p(q.head.f + 6.0 - 8.0 * hurl, head_u - 10.0 * dip + 5.0 * hurl);
                    }
                    // ZENITH / REGENT: imperious upright toss — lead arm flings high while off-arm stays composed.
                    Build::Caped | Build::Uniform => {
                        let top = p(tip.f + 8.0, 112.0);
                        q.lead_hand = p(tip.f - 6.0, tip.u - 8.0).to(top, hurl);
                        q.rear_hand = p(tip.f, tip.u + 6.0).to(p(q.hip.f + 16.0, hip_u + 16.0), hurl);
                        q.hip = p(4.0 + 2.0 * hurl, hip_u - 3.0 * dip + 3.0 * hurl);
                        q.head = p(q.head.f + 5.0 - 4.0 * hurl, head_u - 2.0 * dip + 3.0 * hurl);
                    }
                    // RYUKA / JADE / DRAKE: over the shoulder and down, the body bowing right over after them.
                    Build::Gi | Build::Tunic | Build::Track => {
                        q.rear_hand = bend(p(tip.f, tip.u + 6.0), p(tip.f + 6.0, 128.0), p(40.0, 50.0), hurl);
                        q.lead_hand = bend(p(tip.f - 6.0, tip.u - 8.0), p(tip.f - 6.0, 112.0), p(28.0, 40.0), hurl);
                        q.hip = p(4.0 - 8.0 * hurl, hip_u - 8.0 * dip - 5.0 * hurl);
                        q.head = p(q.head.f + 6.0 + 8.0 * hurl, head_u - 6.0 * dip - 22.0 * hurl);
                    }
                    // KITE: Muay Thai clinch pull and snapping hip-whip.
                    Build::Commando => {
                        let top = p(tip.f + 10.0, 102.0);
                        q.rear_hand = p(tip.f, tip.u + 6.0).to(top, hurl);
                        q.lead_hand = p(tip.f - 6.0, tip.u - 8.0).to(p(top.f - 18.0, top.u - 18.0), hurl);
                        q.hip = p(5.0 + 4.0 * hurl, hip_u - 7.0 * dip + 3.0 * hurl);
                        q.head = p(q.head.f + 8.0 - 5.0 * hurl, head_u - 6.0 * dip + 3.0 * hurl);
                    }
                    // WEBBER / BOSCH: agile low squat-and-catapult toss.
                    _ if build == Build::Spider || art == Art::Capoeira => {
                        let top = p(tip.f + 8.0, 108.0);
                        q.rear_hand = p(tip.f, tip.u + 6.0).to(top, hurl);
                        q.lead_hand = p(tip.f - 6.0, tip.u - 8.0).to(p(top.f - 16.0, top.u - 18.0), hurl);
                        q.hip = p(2.0 + 4.0 * hurl, hip_u - 11.0 * dip + 5.0 * hurl);
                        q.head = p(q.head.f + 9.0 - 7.0 * hurl, head_u - 9.0 * dip + 5.0 * hurl);
                    }
                    _ => {
                        let top = p(tip.f + 6.0, 112.0);
                        q.rear_hand = p(tip.f, tip.u + 6.0).to(top, hurl);
                        q.lead_hand = p(tip.f - 6.0, tip.u - 8.0).to(p(top.f - 16.0, top.u - 16.0), hurl);
                        q.hip = p(4.0 + 3.0 * hurl, hip_u - 8.0 * dip + 3.0 * hurl);
                        q.head = p(q.head.f + 8.0 - 6.0 * hurl, head_u - 6.0 * dip + 4.0 * hurl);
                    }
                }
                q.lead_foot.f = q.lead_foot.f.max(14.0);
                q.rear_heel = 0.3 + 0.5 * hurl;
                q.twist = 0.5 + 0.5 * hurl;
            }
        }
        Shape::Bolt => {
            // Once it is thrown the arms come straight home: run back through the wind-up, MACK pointed, waved and only
            // then put his guard up.
            let (home, back) = (*q, ext.clamp(0.0, 1.0));
            let thrown = f.t > m.startup * F;
            let ext = if thrown { 1.0 } else { ext };
            let e = ext.max(0.0);
            let build = f.arch().build;
            let sp_name = f.arch().special_name;
            if f.special() == Special::DriveBy {
                // MACK ("YO! HOMIES!"): waves his arm high to hail the lowrider, then points straight at the foe.
                q.open = ext < 0.55;
                if ext < 0.55 {
                    let k = (e / 0.55).clamp(0.0, 1.0);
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
            } else if build == Build::Spider {
                // WEBBER (WEB SHOT): crouched spider wrist-flick, lead arm whipped straight out open-handed.
                q.open = true;
                if ext < 0.50 {
                    let k = (e / 0.50).clamp(0.0, 1.0);
                    q.hip = q.hip.to(p(-4.0, HIP_U - 11.0), k);
                    q.head = q.head.to(p(6.0, HEAD_U - 14.0), k);
                    q.lead_foot.f += 6.0 * k;
                    q.rear_foot.f -= 4.0 * k;
                    q.lead_hand = q.lead_hand.to(p(12.0, 52.0), k);
                    q.rear_hand = q.rear_hand.to(p(28.0, 44.0), k);
                } else {
                    let k = ((e - 0.50) / 0.50).clamp(0.0, 1.0);
                    q.hip = p(-4.0 + 12.0 * k, HIP_U - 11.0 + 3.0 * k);
                    q.head = p(6.0 + 14.0 * k, HEAD_U - 14.0 + 2.0 * k);
                    q.lead_foot.f += 6.0 + 6.0 * k;
                    q.rear_foot.f -= 4.0 + 4.0 * k;
                    q.lead_hand = p(12.0, 52.0).to(p(62.0, 63.0), k);
                    q.rear_hand = p(28.0, 44.0).to(p(14.0, 50.0), k);
                    q.rear_heel = 0.65 * k;
                    q.twist = k;
                }
            } else if sp_name == "SHURIKEN" {
                // GIOTTO (SHURIKEN): crisp ninja sidearm whip — coiled at the shoulder, snapped out open-handed.
                q.open = ext >= 0.45;
                if ext < 0.50 {
                    let k = (e / 0.50).clamp(0.0, 1.0);
                    q.hip = q.hip.to(p(-3.0, HIP_U - 3.0), k);
                    q.head = q.head.to(p(-2.0, HEAD_U - 2.0), k);
                    q.lead_hand = q.lead_hand.to(p(6.0, 86.0), k);
                    q.rear_hand = q.rear_hand.to(p(32.0, 76.0), k);
                } else {
                    let k = ((e - 0.50) / 0.50).clamp(0.0, 1.0);
                    q.hip = p(-3.0 + 10.0 * k, HIP_U - 3.0 - 2.0 * k);
                    q.head = p(-2.0 + 15.0 * k, HEAD_U - 2.0 - 2.0 * k);
                    q.lead_foot.f += 8.0 * k;
                    q.rear_foot.f -= 5.0 * k;
                    q.lead_hand = p(6.0, 86.0).to(p(60.0, 78.0), k);
                    q.rear_hand = p(32.0, 76.0).to(p(16.0, 62.0), k);
                    q.rear_heel = 0.55 * k;
                    q.twist = k;
                }
            } else if sp_name == "PIZZA TOSS" {
                // BOSCH (PIZZA TOSS): playful capoeira frisbee spin-toss — dips across the chest and whips out flat.
                q.open = true;
                if ext < 0.50 {
                    let k = (e / 0.50).clamp(0.0, 1.0);
                    q.hip = q.hip.to(p(-5.0, HIP_U - 8.0), k);
                    q.head = q.head.to(p(0.0, HEAD_U - 9.0), k);
                    q.lead_hand = q.lead_hand.to(p(8.0, 58.0), k);
                    q.rear_hand = q.rear_hand.to(p(24.0, 78.0), k);
                } else {
                    let k = ((e - 0.50) / 0.50).clamp(0.0, 1.0);
                    q.hip = p(-5.0 + 12.0 * k, HIP_U - 8.0 + 4.0 * k);
                    q.head = p(12.0 * k, HEAD_U - 9.0 + 4.0 * k);
                    q.lead_foot.f += 7.0 * k;
                    q.rear_foot.f -= 4.0 * k;
                    q.lead_hand = p(8.0, 58.0).to(p(60.0, 74.0), k);
                    q.rear_hand = p(24.0, 78.0).to(p(14.0, 68.0), k);
                    q.rear_heel = 0.6 * k;
                    q.twist = k;
                }
            } else {
                // RYUKA (CHI BOLT): classic double-palm hadouken, sunk deep into a martial charge then thrust forward.
                q.open = true;
                q.hip = p(2.0, 50.0);
                q.lead_foot = p(22.0, 0.0);
                q.rear_foot = p(-23.0, 0.0);
                let charge = p(1.0 + STYLES[f.who].lean, 55.0);
                let cup = p(charge.f + 16.0, charge.u + 7.0);
                let out = p(63.0, 55.0);
                if ext < 0.55 {
                    let k = ext / 0.55;
                    q.hip.u -= 3.5 * k.max(0.0);
                    q.head.u -= 3.0 * k.max(0.0);
                    q.lead_hand = q.lead_hand.to(charge, k);
                    q.rear_hand = q.rear_hand.to(cup, k);
                    q.head.f -= 7.0 * k;
                } else {
                    let k = (ext - 0.55) / 0.45;
                    q.hip = p(2.0 + 10.0 * k, 46.5 + 2.5 * k);
                    q.lead_foot.f += 8.0 * k;
                    q.rear_foot.f -= 5.0 * k;
                    q.rear_heel = 0.65 * k;
                    q.lead_hand = charge.to(out, k);
                    q.rear_hand = cup.to(p(out.f - 5.0, out.u + 11.0), k);
                    q.head.f += -7.0 + 26.0 * k;
                    q.twist = k;
                }
            }
            if thrown { *q = home.to(*q, back); }
            // The bolt leaves with a kick back through the arms: hands, head and hips jolt back for a
            // few frames after it goes, then settle into the recovery.
            let gone = f.t - m.startup * F;
            if gone > 0.0 {
                let r = (1.0 - gone / (8.0 * F)).max(0.0);
                let r = r * r;
                q.lead_hand.f -= 9.0 * r;
                q.rear_hand.f -= 5.0 * r;
                q.head.f -= 5.0 * r;
                q.hip.f -= 2.0 * r;
            }
        }
        // ZENITH (LASER VISION): fists on hips, chest proud, chin dipping slightly as the beam locks on.
        Shape::Laser => {
            let e = ext.max(0.0);
            let sweep = ((f.t - m.startup * F) / (m.active * F).max(0.01)).clamp(0.0, 1.0);
            q.hip = q.hip.to(p(-1.0, HIP_U + 2.5), e);
            q.head = q.head.to(p(8.0 + 3.0 * sweep, HEAD_U - 1.0 - 2.5 * sweep), e);
            q.lead_hand = q.lead_hand.to(p(11.0, 49.0), e);
            q.rear_hand = q.rear_hand.to(p(23.0, 56.0), e);
            q.lead_heel = 0.25 * e;
            q.rear_heel = 0.45 * e;
        }
        // The uppercut: each martial art rises into it their own way — karate drives the front knee and pulls
        // hikite, boxers roll tight behind the chin guard, kung fu drives an open rising palm, heavies coil deep.
        Shape::Upper => {
            // (The fist that rises ends over the brow, at the top of what it hits.)
            let tip = if f.mv == MoveId::Special { p(tip.f - 8.0, tip.u + 27.0) } else { tip };
            let wind = (-ext).max(0.0);
            let e = ext.max(0.0);
            let rise = e * e;
            let art = ARTS[f.who];
            let build = f.arch().build;
            let heavy = matches!(build, Build::Bare | Build::Giant | Build::Gladiator);
            let dip = if heavy { 15.0 } else { 12.0 };
            let lift = if matches!(art, Art::Taekwondo | Art::Capoeira | Art::JeetKuneDo) || build == Build::Spider {
                11.0
            } else {
                9.0
            };
            q.hip = p(q.hip.f + 6.0 * e, q.hip.u - dip * wind + lift * rise);
            q.head = p(q.head.f + 5.0 * e - 3.0 * rise, q.head.u - dip * wind + (lift + 2.0) * rise);
            q.lead_foot.f += 6.0 * e;
            // Karate's shoryuken drives the lead knee slightly up on the apex; nimble fighters spring high on toes.
            if art == Art::Karate {
                q.lead_foot.u = 8.0 * rise;
            }
            let low = p(q.hip.f + 12.0, q.hip.u - 6.0);
            q.lead_hand = if ext < 0.0 { q.lead_hand.to(low, wind) } else { low.to(tip, e) };
            let off_hand = match art {
                // Karate pulls hikite tight to the hip.
                Art::Karate => p(q.hip.f + 8.0, q.hip.u + 16.0),
                // Boxing & Muay Thai glue the off-glove tight to the jaw/brow.
                Art::Boxing | Art::MuayThai => p(q.head.f + 10.0, q.head.u - 16.0),
                // Kung fu guards the sternum with an open palm.
                Art::HungGar | Art::WingChun => {
                    q.open = e > 0.35;
                    p(q.head.f + 14.0, q.head.u - 26.0)
                }
                _ => p(q.head.f + 4.0, q.head.u - 30.0),
            };
            q.rear_hand = q.rear_hand.to(off_hand, e.sqrt());
            q.twist = e;
            q.lead_heel = (if art == Art::Karate { 0.35 } else { 0.55 }) * rise;
            q.rear_heel = 0.3 + 0.6 * rise;
        }
        // A fist in the air and a shout over the shoulder: the others are
        // coming.
        Shape::Call => {
            let e = ext.max(0.0);
            q.head = p(q.head.f - 4.0 * e, q.head.u + 2.0 * e);
            // Up over the head at once, and waving them in.
            let up = (e * 3.0).min(1.0);
            let wave = (f.t * 16.0).sin() * up;
            q.lead_hand = q.lead_hand.to(p(q.head.f + 13.0 + 9.0 * wave, 134.0 - 3.0 * wave.abs()), up);
            q.rear_hand = q.rear_hand.to(p(10.0, 46.0), up);
            q.twist = e;
        }
        // Down on the haunches a little, both palms out in front, waiting.
        Shape::Stance => {
            let e = ext.max(0.0);
            q.open = true;
            q.hip.u -= 7.0 * e;
            q.head = p(q.head.f - 3.0 * e, q.head.u - 7.0 * e);
            q.lead_foot.f += 8.0 * e;
            q.lead_hand = q.lead_hand.to(p(q.hip.f + 37.0, q.hip.u + 33.0), e);
            q.rear_hand = q.rear_hand.to(p(q.hip.f + 26.0, q.hip.u + 12.0), e);
            q.twist = 0.35 * e;
        }
        // Both fists up in front of the brow, then brought down on the boards with the whole body.
        Shape::Slam => {
            let k = (ext.max(0.0) / 0.55).min(1.0);
            let down = ((ext - 0.6) / 0.4).clamp(0.0, 1.0);
            let top = p(q.head.f + 25.0, q.head.u + 12.0);
            q.hip.u -= 16.0 * down * down;
            q.head = p(q.head.f + 14.0 * down, q.head.u + 2.0 * k - 28.0 * down * down);
            q.lead_foot.f += 8.0 * down;
            q.lead_hand = q.lead_hand.to(top, k).to(p(44.0, 12.0), down);
            q.rear_hand = q.rear_hand.to(p(top.f + 14.0, top.u - 7.0), k).to(p(58.0, 14.0), down);
            q.rear_heel = 0.7 * down;
            q.twist = 0.5 * k;
        }
        // Blow after blow, one hand and then the other (KESTREL: the one foot, pecking).
        Shape::Flurry => {
            let out = f.stick_strike().map_or(0.0, |(k, _)| {
                let at = (f.t / F - STICK_WHIRL - k as f32 * STICK_EVERY) / STICK_EVERY;
                1.0 - (at * 2.6 - 0.35).clamp(0.0, 1.0)
            });
            if f.arch().build == Build::Suit { return kick_pose(q, f, toe_tip, (0.45 + 0.55 * out) * ext.clamp(0.0, 1.0), false, 0.9); }
            let odd = f.stick_strike().is_some_and(|(k, _)| k % 2 == 1);
            let home = p(q.head.f + 17.0, q.head.u - 26.0);
            (q.hip.f, q.head.f) = (q.hip.f + 4.0 * out, q.head.f + 5.0 * out);
            q.lead_foot.f += 6.0;
            let (near, far) = if odd { (0.0, out) } else { (out, 0.0) };
            q.lead_hand = home.to(tip, near);
            q.rear_hand = p(home.f - 2.0, home.u - 13.0).to(tip, far);
            q.twist = if odd { 0.1 } else { out };
        }
        // REGENT's Violet Crush: the whole body thrown level behind both fists, off the boards.
        Shape::Rush if f.arch().build == Build::Uniform => {
            let level = Pose {
                hip: p(4.0, 65.0),
                head: p(50.0, 74.0),
                lead_hand: tip,
                rear_hand: p(tip.f - 13.0, tip.u + 10.0),
                lead_foot: p(-54.0, 62.0),
                rear_foot: p(-52.0, 52.0),
                open: false,
                lead_heel: 0.7,
                rear_heel: 0.7,
                twist: 0.8,
            };
            // Down on his haunches first, then off them.
            let coil = (-ext).max(0.0);
            q.hip.u -= 40.0 * coil;
            q.head.u -= 46.0 * coil;
            *q = q.to(level, ext.clamp(0.0, 1.0));
        }
        Shape::Rush => {
            let e = ext.max(0.0);
            match f.arch().build {
                // BRUTUS (BULL RUSH): heavy wrestling bull-lariat — crouched low, broad shoulder and hooked arm driving.
                Build::Bare => {
                    q.hip = p(7.0 * ext, HIP_U - 9.0 * e);
                    q.head = p(q.head.f + 22.0 * ext, q.head.u - 10.0 * e);
                    q.lead_foot = p(16.0 + 17.0 * ext, 4.0 * e);
                    q.rear_foot.f -= 13.0 * ext;
                    q.lead_hand = q.lead_hand.to(p(tip.f, tip.u - 6.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 10.0, q.head.u - 34.0), e);
                    q.rear_heel = 0.85 * e;
                    q.twist = e;
                }
                // GAMMA (RAMPAGE): feral two-fisted giant plough — massive forward hunch, both arms hammering ahead.
                Build::Giant => {
                    q.hip = p(9.0 * ext, HIP_U - 8.0 * e);
                    q.head = p(q.head.f + 24.0 * ext, q.head.u - 9.0 * e);
                    q.lead_foot = p(16.0 + 18.0 * ext, 6.0 * e);
                    q.rear_foot.f -= 12.0 * ext;
                    q.lead_hand = q.lead_hand.to(p(tip.f, tip.u - 4.0), ext);
                    q.rear_hand = q.rear_hand.to(p(tip.f - 8.0, tip.u + 10.0), ext);
                    q.rear_heel = 0.85 * e;
                    q.twist = 0.65 * e;
                }
                // AURELIA (BRONZE BREAKER): gladiator armoured shield-bash — tucked tight behind her bronze forearm, driving up.
                Build::Gladiator => {
                    q.hip = p(8.0 * ext, HIP_U - 7.0 * e);
                    q.head = p(q.head.f + 19.0 * ext, q.head.u - 7.0 * e);
                    q.lead_foot = p(16.0 + 16.0 * ext, 4.0 * e);
                    q.rear_foot.f -= 12.0 * ext;
                    q.lead_hand = q.lead_hand.to(p(tip.f - 2.0, tip.u + 6.0), ext);
                    q.rear_hand = q.rear_hand.to(p(q.hip.f + 12.0, q.hip.u + 18.0), e);
                    q.rear_heel = 0.8 * e;
                    q.twist = 0.85 * e;
                }
                // TITIAN (SHELL RAM startup): coils low before snapping into the spinning shell.
                _ => {
                    q.hip = p(6.0 * ext, HIP_U - 8.0 * e);
                    q.head = p(q.head.f + 16.0 * ext, q.head.u - 9.0 * e);
                    q.lead_foot = p(15.0 + 14.0 * ext, 4.0 * e);
                    q.rear_foot.f -= 10.0 * ext;
                    q.lead_hand = q.lead_hand.to(tip, ext);
                    q.rear_hand = q.rear_hand.to(p(q.head.f + 6.0, q.head.u - 28.0), e);
                    q.rear_heel = 0.75 * e;
                    q.twist = e;
                }
            }
        }
    }
}

/// How a body hands a blow on and how loose it hangs: `chain`, how far the hips run ahead of the fist (0 all at once,
/// 1 RYUKA's); `pace`, the springs of the head and arms (over 1 quicker home); `slack`, how far they may stray.
pub(crate) struct Supple { pub(crate) chain: f32, pub(crate) pace: f32, pub(crate) slack: f32 }

pub(crate) fn supple(who: usize) -> Supple {
    let (chain, pace, slack) = match FIGHTERS[who].name {
        // Weight: the body goes, and the arm comes along after it.
        "GAMMA" => (1.25, 0.70, 1.3),
        "BRUTUS" => (0.95, 0.78, 1.2),
        "AURELIA" => (1.1, 0.90, 1.0),
        // Quick and loose.
        "KESTREL" => (0.9, 1.10, 1.1),
        "WEBBER" => (0.9, 1.05, 1.35),
        "JADE" => (1.0, 1.10, 0.9),
        "LANCER" => (0.9, 1.05, 0.9),
        // Tight: nothing moves that need not.
        "VERMEER" => (0.5, 1.0, 1.0),
        "KITE" => (0.8, 1.25, 0.6),
        "MACK" => (1.1, 1.25, 0.7),
        "DRAKE" => (0.9, 1.45, 0.6),
        "ZENITH" => (0.5, 1.20, 0.4),
        "REGENT" => (0.4, 1.30, 0.35),
        _ => (1.0, 1.0, 1.0),
    };
    Supple { chain, pace, slack }
}

/// Is this a blow thrown standing, one limb after another?
fn in_turn(f: &Fighter) -> bool {
    !f.airborne() && matches!(f.mv, MoveId::LowPunch | MoveId::HighPunch | MoveId::Hook | MoveId::Haymaker
        | MoveId::Uppercut | MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::Roundkick)
}

/// `attack_pose`, the power coming up from the floor: the feet are there first, then the hips, the trunk, and the
/// fist last and fastest; and home again the other way, fist first. All of them are where the move says at full
/// stretch, so the blow lands when and where it did.
fn blow_in_turn(q: &mut Pose, f: &Fighter, m: &MoveData, ext: f32) {
    let from = *q;
    attack_pose(q, f, m, ext);
    if !(0.0..1.0).contains(&ext) { return; }
    // The pose with the blow `early` (over 1) or late (under 1) on its way.
    let chain = supple(f.who).chain;
    let at = |early: f32| {
        let early = early.powf(chain);
        let mut o = from;
        attack_pose(&mut o, f, m, if early >= 1.0 { 1.0 - (1.0 - ext).powf(early) } else { ext.powf(1.0 / early) });
        o
    };
    if matches!(f.mv, MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::Roundkick) {
        // The hip turns over ahead of the leg, and the arms swing after it. (The legs hang from the hips: any
        // further ahead and the kicking knee folds.)
        let (hip, arms) = (at(1.35), at(0.7));
        q.hip = hip.hip;
        q.head = at(1.15).head;
        (q.lead_hand, q.rear_hand) = (arms.lead_hand, arms.rear_hand);
    } else {
        let (feet, hip, fist) = (at(2.6), at(1.9), at(0.6));
        (q.lead_foot, q.rear_foot, q.rear_heel) = (feet.lead_foot, feet.rear_foot, feet.rear_heel);
        q.hip = hip.hip;
        // A haymaker comes round past the face: sooner or later than its own path and it is drawn over it.
        if f.mv == MoveId::Haymaker { return; }
        // (The guard goes with the head it covers: as late as the fist, it was drawn over the face.)
        let trunk = at(1.3);
        q.head = trunk.head;
        q.twist = hip.twist;
        (q.lead_hand, q.rear_hand) = if f.alt_punch { (trunk.lead_hand, fist.rear_hand) } else { (fist.lead_hand, trunk.rear_hand) };
    }
}

/// A punch thrown from the ground: the fist driven out to `tip` as the move extends (`ext`), the body stepping in behind it.
fn punch_pose(q: &mut Pose, f: &Fighter, tip: P, ext: f32) {
    let e = ext.max(0.0);
    let inch = f.mv == MoveId::Special && f.special() == Special::OneInch;
    // Step in and sit into it; a low one is reached by sinking at the
    // knees, not by folding over.
    let low = ((60.0 - tip.u) / 30.0).clamp(0.0, 1.0) * e;
    let art = ARTS[f.who];
    // Karate lunges into a long front stance, the back leg driven straight; Hung Gar drops into its horse.
    let (step, brace, sit) = match art {
        Art::Karate => (14.0, 9.0, 4.0),
        Art::HungGar => (6.0, 4.0, 4.0),
        Art::WingChun => (6.0, 1.0, 0.0),
        _ => (8.0, 3.0, 0.0),
    };
    q.hip = p(q.hip.f + 4.0 * ext, q.hip.u - 2.0 * e - 9.0 * low - sit * e);
    q.head.u -= 1.5 * e + 10.0 * low + sit * e;
    q.lead_foot.f += step * ext;
    q.rear_foot.f -= brace * ext;
    // The shoulder goes where a straight arm puts it: the body turns
    // and leans just far enough for the fist to land at full reach,
    // and no further.
    const ARM: f32 = UARM + FARM - 3.0;
    let drop = q.hip.u + SPINE * (q.head.u - q.hip.u) - 8.5 - tip.u;
    let shoulder = tip.f - (ARM * ARM - drop * drop).max(0.0).sqrt();
    let lean = (q.hip.f + (shoulder - 7.0 - q.hip.f) / SPINE - q.head.f).clamp(2.0, 24.0);
    q.head.f += lean * ext;
    if f.alt_punch {
        // A chain: the far fist goes straight down the middle from
        // the shoulder that is already forward, and the near one
        // comes back to the chest under it.
        q.rear_hand = q.rear_hand.to(tip, ext);
        q.lead_hand = q.lead_hand.to(p(q.head.f + 9.0, tip.u - 16.0), e.sqrt());
        q.head.f -= lean * 0.45 * ext;
    } else {
        // The far fist snaps back to guard the chin, out of the way
        // before the punch comes through where it was.
        q.rear_hand = q.rear_hand.to(p(q.head.f + 6.0, q.head.u - 22.0), e.sqrt());
        // The one-inch punch starts with the fist already an inch off the mark.
        let start = if inch { p(tip.f - 9.0, tip.u) } else { q.lead_hand };
        let pstyle = punch_style(f);
        let swung = matches!(f.mv, MoveId::Hook | MoveId::Haymaker);
        q.lead_hand = match pstyle {
            // Up over the head and brought down onto the mark, the body bowing into it.
            PunchStyle::Hammer if !swung => {
                q.head.f += 4.0 * e;
                // (Out in front on its way up: straight up, it hid the face.)
                bend(start, p(start.f + 20.0, (tip.u + 30.0).max(start.u + 14.0)), tip, e)
            }
            // Pro-wrestling wide open-hand chest chop: drawn wide and high, then cleaved straight across.
            PunchStyle::Chop if !swung => {
                q.open = e > 0.25;
                q.head.f += 3.0 * e;
                bend(start, p(start.f - 4.0, (tip.u + 22.0).max(start.u + 12.0)), tip, e)
            }
            // Ninja knife-hand (shuto): crisp downward diagonal edge-of-hand slash.
            PunchStyle::Shuto if !swung => {
                q.open = e > 0.30;
                bend(start, p(tip.f - 18.0, tip.u + 16.0), tip, e)
            }
            // Hung Gar tiger claw: lunging upward-then-downward raking claw strike.
            PunchStyle::Claw if !swung => {
                q.open = e > 0.25;
                q.hip.u -= 3.0 * e;
                bend(start, p(tip.f - 14.0, tip.u + 12.0), tip, e)
            }
            // Spider lash: low-coiled springing upward whip from near the hip, fingers spread.
            PunchStyle::Whip if !swung => {
                q.open = e > 0.35;
                q.hip.u -= 3.5 * (1.0 - e) * e;
                bend(start, p(tip.f - 18.0, (tip.u - 12.0).max(24.0)), tip, e)
            }
            // Dictator backhand/psycho-palm: cool upright thrust flicked out disdainfully.
            PunchStyle::Backhand if !swung => {
                q.open = e > 0.45;
                q.head.f -= 3.0 * e;
                bend(start, p(tip.f - 14.0, tip.u + 8.0), tip, e)
            }
            // Muay Thai slashing elbow/forearm drive: drops low then whips horizontally across.
            PunchStyle::Elbow if !swung => {
                q.head.u -= 2.5 * e;
                bend(start, p(tip.f - 14.0, tip.u + 11.0), tip, e)
            }
            // Gladiator shield-bash ram: braced low behind bronze forearm, driving upward into the mark.
            PunchStyle::ShieldBash if !swung => {
                q.hip.u -= 2.5 * e;
                bend(start, p(tip.f - 16.0, (tip.u - 10.0).max(28.0)), tip, e)
            }
            // Flicked out from the chest in a little arc, knuckles first.
            PunchStyle::Backfist if !swung =>
                bend(start, p(tip.f - 16.0, tip.u + 9.0), tip, e),
            _ => start.to(tip, ext),
        };
        match pstyle {
            // The head slips down and off the line behind the jab.
            PunchStyle::Boxer => { q.head.u -= 5.0 * e; q.head.f -= 2.0 * e; }
            PunchStyle::Palm => q.open = e > 0.4,
            _ => {}
        }
        // The shoulder comes through with the hip.
        q.twist = e;
    }
    // What the other hand does is most of what tells one art from another.
    let (near, far) = if f.alt_punch { (false, true) } else { (true, false) };
    let guard = |q: &mut Pose, to: P, open: bool| {
        if near { q.rear_hand = q.rear_hand.to(to, e.sqrt()); } else if far { q.lead_hand = q.lead_hand.to(to, e.sqrt()); }
        if open { q.open = e > 0.4; }
    };
    match art {
        // Hikite: the other fist pulled back to the hip, knuckles down, as the punch goes out.
        Art::Karate => guard(q, p(q.hip.f + 7.0, q.hip.u + 15.0), false),
        // The other hand stays out on the centre line behind the punch, open (wu sau); the body stays square.
        Art::WingChun => {
            guard(q, p(tip.f - 24.0, tip.u - 3.0), true);
            if far { q.twist = q.twist.min(0.35); }
        }
        // A tiger claw strike, the other hand clawed back to the chest.
        Art::HungGar => guard(q, p(q.head.f + 10.0, q.head.u - 30.0), true),
        // The guard never drops: the other glove stays at the brow.
        Art::MuayThai => guard(q, p(q.head.f + 9.0, q.head.u - 12.0), false),
        // The straight lead: thrown from where the hand hangs, the rear hand kept at the chin.
        Art::JeetKuneDo => guard(q, p(q.head.f + 8.0, q.head.u - 20.0), false),
        // Boxing: opposite glove glued right against the cheek.
        Art::Boxing => guard(q, p(q.head.f + 11.0, q.head.u - 18.0), false),
        // Wrestling: opposite open hand cocked ready to clinch/grab.
        Art::Wrestling => guard(q, p(q.hip.f + 14.0, q.hip.u + 20.0), true),
        // Capoeira: opposite arm sweeps high for counterbalance.
        Art::Capoeira => guard(q, p(q.head.f + 8.0, q.head.u - 16.0), true),
        // Dictator: off-hand held coolly at the waist; Gladiator: off-fist braced tight at the ribs.
        Art::Own if f.arch().build == Build::Uniform => guard(q, p(q.hip.f + 10.0, q.hip.u + 12.0), false),
        Art::Own if f.arch().build == Build::Gladiator => guard(q, p(q.hip.f + 12.0, q.hip.u + 22.0), false),
        _ => {}
    }
    // The big swing is loaded first, right back on the rear leg; a boxer loads it low, dropping under and coming up.
    let start = f.scaled(move_data(f.mv)).startup * F;
    if f.mv == MoveId::Haymaker && f.t < start {
        let load = (std::f32::consts::PI * (f.t / start).clamp(0.0, 1.0).powf(0.6)).sin() * (1.0 - e);
        let boxer = art == Art::Boxing;
        let (back, sink) = if boxer { (2.0, 13.0) } else { (8.0, 6.0) };
        q.hip = p(q.hip.f - back * load, q.hip.u - sink * load);
        q.head = p(q.head.f - (back - 3.0) * load, q.head.u - (sink + 4.0) * load);
        let cocked = if boxer { p(q.hip.f + 2.0, q.hip.u + 12.0) } else { p(q.head.f - 27.0, q.head.u - 36.0) };
        q.lead_hand = q.lead_hand.to(cocked, load);
        // (The guard sinks with the head, or it covers the face.)
        q.rear_hand.u -= (sink + 4.0) * load;
        q.twist *= 1.0 - load;
    }
    // (Below the swing: the two fists met at the end of it.)
    if f.mv == MoveId::Haymaker { q.rear_hand = p(q.rear_hand.f - 5.0 * e, q.rear_hand.u - 9.0 * e); }
    if matches!(f.mv, MoveId::Hook | MoveId::Haymaker) || ((art == Art::Brawling || jkd_hook(f)) && !f.alt_punch) {
        // A hook comes round, not straight: the fist swings out and
        // up on its way in, and the body turns hard behind it.
        let swing = (std::f32::consts::PI * e).sin() * if f.mv == MoveId::Haymaker { 1.5 } else { 1.0 };
        q.lead_hand.u += 10.0 * swing;
        q.lead_hand.f -= 6.0 * swing;
        q.hip.f += 3.0 * e;
        q.twist = 1.0f32.min(q.twist + 0.4 * e);
    }
    // The one-inch punch: coiled low through the startup, then legs, hips and shoulder fire in one chain
    // (the knees snapping straight first) and only the fist's last inch shows.
    if inch {
        // The other hand stays home at the chest throughout, clear of the one an inch off the mark.
        q.rear_hand = p(q.head.f + 14.0, q.head.u - 30.0);
        let coil = 1.0 - e;
        let snap = e * e;
        q.hip.u -= 7.0 * coil - 2.5 * snap;
        q.head.u -= 6.0 * coil - 2.0 * snap;
        q.head.f += 7.0 * e - 3.5 * coil;
        q.hip.f += 5.0 * e;
        q.rear_heel += 0.35 * snap;
        q.twist = e;
    }
    // The back foot turns over onto its ball as the hip comes through.
    q.rear_heel += 0.5 * e;
    if !f.flies() && !inch {
        let by = PUNCH_CARRY[f.who];
        // (A haymaker has a body of its own, and those who punch out of a crouch are down there already.)
        let k = match f.mv { MoveId::Haymaker => 0.0, MoveId::LowPunch if by.1 < -6.0 => 0.0, MoveId::LowPunch => 0.7, _ => 1.0 } * e;
        carry(q, by, k);
        let guard = if f.alt_punch { &mut q.lead_hand } else { &mut q.rear_hand };
        *guard = p(guard.f + by.2.max(0.0) * k, guard.u + by.3 * k);
    }
}

/// How a body goes through a blow, added at full stretch: the hips (forward, up), the head (forward, up), and how much
/// wider the feet stand. The limb that strikes ends where the move says; all the rest is the fighter's own.
type Carry = (f32, f32, f32, f32, f32);

const PUNCH_CARRY: [Carry; FIGHTERS.len()] = [
    (0.0, -3.0, 0.0, -3.0, 4.0),    // RYUKA: down into the long front stance
    (3.0, -5.0, 11.0, -8.0, 4.0),   // BRUTUS: his whole weight falling on the arm
    (2.0, 4.0, -3.0, 5.0, -10.0),   // KESTREL: tall and narrow, off the toes
    (0.0, -8.0, 2.0, -9.0, 4.0),    // GIOTTO: from underneath
    (-3.0, -11.0, 3.0, -14.0, 6.0), // WEBBER: out of the crouch, no higher than he must
    (-9.0, -3.0, -12.0, -3.0, 8.0), // GAMMA: rooted, all of it in the arm (nearer, the fist came up over his mouth)
    (0.0, 0.0, 0.0, 0.0, 0.0),      // ZENITH (flies)
    (0.0, -7.0, 0.0, -7.0, 8.0),    // JADE: the horse stance sinks, the back stays straight
    (-2.0, 4.0, -7.0, 5.0, -12.0),  // REGENT: hardly moves: the arm does it
    (2.0, 4.0, 1.0, 4.0, -9.0),     // KITE: up on the ball of the foot, the hip turned over
    (4.0, -5.0, 3.0, -5.0, 6.0),    // AURELIA: a driving step behind the bracer
    (3.0, -8.0, 3.0, -10.0, -2.0),  // MACK: ducked under and turned in
    (2.0, -3.0, -5.0, -3.0, 5.0),   // DRAKE: long and side on, the head kept back from the answer
    (0.0, 3.0, -5.0, 3.0, -4.0),    // LANCER: upright, the point fighter's reach
    (2.0, -3.0, 1.0, -3.0, 0.0), (0.0, 2.0, -3.0, 2.0, -8.0), (-2.0, -7.0, -4.0, -8.0, 6.0), // the called turtles
];
const KICK_CARRY: [Carry; FIGHTERS.len()] = [
    (0.0, 0.0, 0.0, 0.0, 0.0),      // RYUKA
    (0.0, -2.0, 13.0, 2.0, 0.0),    // BRUTUS: a boot in the chest, the trunk upright behind it
    (0.0, 3.0, -9.0, -9.0, 0.0),    // KESTREL: laid right back from the hip
    (0.0, -4.0, -4.0, -8.0, 0.0),   // GIOTTO
    (0.0, -7.0, -1.0, -15.0, 0.0),  // WEBBER: folded low under the leg
    (0.0, 0.0, 15.0, 1.0, 0.0),     // GAMMA: a stamp, leaning into it
    (0.0, 2.0, 12.0, 5.0, 0.0),     // ZENITH: bolt upright, as if it cost nothing
    (0.0, -3.0, 6.0, 1.0, 0.0),     // JADE: the back straight, the leg swung round it
    (0.0, 3.0, 13.0, 6.0, 0.0),     // REGENT: erect
    (0.0, 4.0, -5.0, -2.0, 0.0),    // KITE: up on the toes, the whole hip in it
    (0.0, 0.0, 11.0, 2.0, 0.0),     // AURELIA: a door kicked in
    (0.0, -4.0, 8.0, -7.0, 0.0),    // MACK: a boxer's kick, hunched over it
    (0.0, 0.0, -11.0, -10.0, 0.0),  // DRAKE: one line from the heel to the shoulder
    (0.0, 2.0, -7.0, -6.0, 0.0),    // LANCER: tilted away as the leg goes high
    (0.0, 0.0, 6.0, 0.0, 0.0), (0.0, 0.0, 9.0, 3.0, 0.0), (0.0, -4.0, -8.0, -12.0, 0.0), // the called turtles
];

/// The body behind a standing guard.
const BLOCK_CARRY: [Carry; FIGHTERS.len()] = [
    (0.0, -4.0, 0.0, -4.0, 6.0),    // RYUKA: rooted
    (0.0, -7.0, 10.0, -12.0, 4.0),  // BRUTUS: the shoulder put into it
    (0.0, 3.0, -4.0, 3.0, -12.0),   // KESTREL: tall, ready to be gone
    (0.0, -8.0, 2.0, -9.0, 4.0),    // GIOTTO: down behind his arms
    (0.0, -10.0, 8.0, -16.0, 6.0),  // WEBBER: folded up small
    (2.0, -2.0, 10.0, -8.0, 0.0),   // GAMMA: hunched, taking it on the arms
    (2.0, 4.0, 6.0, 6.0, -14.0),    // ZENITH: at his full height
    (0.0, -9.0, 5.0, -8.0, 10.0),   // JADE: the horse stance
    (2.0, 4.0, 5.0, 6.0, -14.0),    // REGENT: heels together
    (0.0, 3.0, 3.0, 1.0, -10.0),    // KITE: light on the front foot
    (0.0, -7.0, 5.0, -7.0, 6.0),    // AURELIA: braced behind the bracer
    (2.0, -6.0, 12.0, -14.0, -6.0), // MACK: chin on his chest
    (0.0, -1.0, -5.0, -2.0, 2.0),   // DRAKE: leaning out of range
    (0.0, 2.0, -2.0, 3.0, -6.0),    // LANCER: upright
    (0.0, 0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0, 0.0), // the called turtles
];

/// A kick in the air: how the head leans (forward, up), and where the other foot goes, from the hips.
type AirKick = (f32, f32, Option<(f32, f32)>);
const AIR_KICK: [AirKick; FIGHTERS.len()] = [
    (0.0, 0.0, None),                   // RYUKA: the other leg tucked, SF2's own
    (2.0, 0.0, Some((26.0, -26.0))),    // BRUTUS: a dropkick, both boots
    (-3.0, 0.0, Some((-8.0, -46.0))),   // KESTREL: split wide, the other leg long
    (4.0, -4.0, None),                  // GIOTTO
    (4.0, -8.0, Some((26.0, -25.0))),   // WEBBER: both feet, swung in on a line
    (14.0, 5.0, Some((4.0, -30.0))),    // GAMMA: stamping down
    (12.0, 6.0, Some((-6.0, -46.0))),   // ZENITH: standing on the air
    (8.0, 4.0, Some((13.0, -27.0))),    // JADE: the back straight, the knee drawn up in front
    (12.0, 7.0, Some((2.0, -44.0))),    // REGENT: upright, legs together
    (6.0, 2.0, Some((-9.0, -40.0))),    // KITE: driven down through the hip
    (10.0, 4.0, Some((-8.0, -36.0))),   // AURELIA
    (14.0, -6.0, None),                 // MACK: hunched over it
    (-5.0, -3.0, None),                 // DRAKE: one line, head to heel
    (2.0, 4.0, Some((-4.0, -40.0))),    // LANCER
    (8.0, 0.0, None), (6.0, 3.0, None), (-3.0, -4.0, None), // the called turtles
];

/// `by` laid over the pose, `k` of the way in.
fn carry(q: &mut Pose, by: Carry, k: f32) {
    let k = k.clamp(0.0, 1.0);
    q.hip = p(q.hip.f + by.0 * k, q.hip.u + by.1 * k);
    q.head = p(q.head.f + by.2 * k, q.head.u + by.3 * k);
    q.lead_foot.f += by.4 * 0.5 * k;
    q.rear_foot.f -= by.4 * 0.5 * k;
}

/// A kick, from the ground or in the air (`air`), at the height `lift` sets: built on the martial arts kinetic
/// chain — Phase 1 loads the standing knee and chambers the striking knee high (`load`), Phase 2 snaps the hips
/// over, counter-leans the torso, locks the striking leg out heel/ball/shin-first, and whips the guard arm (`snap`).
fn kick_pose(q: &mut Pose, f: &Fighter, toe_tip: P, ext: f32, air: bool, lift: f32) {
    let k = KICK;
    let e = ext.max(0.0);
    // 0 for the low kick, 1 for the high one.
    let high = ((lift - 0.7) / 0.55).clamp(0.0, 1.0);
    // In the air the side-kickers (and taekwondo) throw the flying side kick; everyone else a tucked jump snap.
    let style = match (air, KICKS[f.who]) {
        (true, KickStyle::Side | KickStyle::Axe) => KickStyle::Side,
        (true, _) if f.arch().build == Build::Duelist => KickStyle::Side,
        (true, _) => KickStyle::Snap,
        _ => kick_style(f),
    };
    let kc = kick_curve(ext);
    let load = kc.clamp(0.0, 1.0);
    let snap = (kc - 1.0).clamp(0.0, 1.08);
    let coil = (-ext).max(0.0);

    // Visual target height: high kicks aim genuinely at head/jaw height for athletic arts while keeping the
    // exact horizontal reach (`toe_tip.f`) tied to the hitbox.
    let aim_lift = if air {
        0.0
    } else if high > 0.6 {
        match style {
            KickStyle::Round | KickStyle::Thai | KickStyle::Hook | KickStyle::MeiaLua => 12.0 * high,
            KickStyle::Axe | KickStyle::Crescent | KickStyle::Spin => 14.0 * high,
            KickStyle::Side => 8.0 * high,
            KickStyle::Snap => 6.0 * high,
            KickStyle::Push | KickStyle::Stomp => 2.0 * high,
        }
    } else {
        0.0
    };
    let target = p(toe_tip.f, toe_tip.u + aim_lift);

    let back = if air { k.air_lean * lift } else { 0.45 + 0.85 * high };
    let side_lean = match (formless(f.who), air) { (true, false) => 1.25, (true, true) => 0.95, _ => 1.0 };
    let back = back * match style {
        KickStyle::Snap => if air { 0.85 } else { 0.45 },
        KickStyle::Round => 0.92,
        KickStyle::Side => side_lean,
        KickStyle::Crescent => 0.75,
        KickStyle::Push => 0.35,
        KickStyle::Axe => 0.95,
        KickStyle::Thai => 1.08,
        KickStyle::Spin => 0.92,
        KickStyle::Hook => 1.05,
        KickStyle::MeiaLua => 1.25,
        KickStyle::Stomp => 0.28,
    };

    // Phase 1 loads the standing knee slightly down (`dip`), then Phase 2 thrusts the hip forward into the blow.
    let dip = if air { 0.0 } else { (3.2 + 1.4 * high) * (load * (1.0 - snap * 0.85) + coil * 0.9) };
    let drive = if air { k.hip_drive + 10.0 } else { k.hip_drive };
    let rise = if air { k.hip_rise } else { k.hip_rise * 0.65 };
    let hip_step = if air { ext } else { 0.25 * load + 0.75 * snap };
    q.hip = p(q.hip.f + drive * hip_step - 2.0 * coil, q.hip.u - dip + rise * snap);

    // Counter-lean fires decisively on the snap rather than gliding back during the chamber.
    let lean_k = if air { e } else { 0.20 * load + 0.80 * snap };
    q.head.f += drive * hip_step * 0.55 - k.lean * 1.25 * lean_k * back;
    q.head.u -= dip * 0.8 + (if air { 7.0 * e } else { (2.2 + 3.2 * high) * snap });

    if !air {
        // Weight transfers smoothly onto the planted support foot during chamber, then pivots on the snap.
        let plant_k = (0.65 * load + 0.35 * snap).clamp(0.0, 1.0);
        q.rear_foot = p(-18.0 + (q.hip.f - k.plant - -18.0) * plant_k, 0.0);
    } else {
        // Support leg tucked compactly underneath — never dangling straight like a seated pike.
        q.rear_foot = if style == KickStyle::Side {
            p(q.hip.f + 11.0, (q.hip.u - 21.0).max(26.0))
        } else {
            p(q.hip.f - 13.0, (q.hip.u - 20.0).max(24.0))
        };
        q.rear_heel = -0.35 * e;
    }

    // Grounded pivot: rotational kicks pivot aggressively up onto the ball of the supporting foot at snap;
    // linear kicks stay firmly rooted.
    if !air {
        q.rear_heel = match style {
            KickStyle::Thai => 0.14 + 0.52 * snap,
            KickStyle::Round | KickStyle::Hook | KickStyle::MeiaLua => 0.12 + 0.38 * snap,
            KickStyle::Spin => 0.15 + 0.32 * snap,
            _ => 0.06 + 0.10 * snap,
        };
    }

    // Striking foot angle: strongly dorsiflexed heel/blade/ball for linear, axe, hook & air kicks (never ballet
    // pointed toes!), and firm athletic shin/instep alignment for roundhouse/Muay Thai/crescent kicks.
    let prep_flex = -0.45 * load * (1.0 - snap);
    q.lead_heel = prep_flex + match style {
        _ if air => -1.18 * snap,
        KickStyle::Side | KickStyle::Spin => -1.28 * snap,
        KickStyle::Push | KickStyle::Stomp => -1.25 * snap,
        KickStyle::Axe | KickStyle::Hook => -1.22 * snap,
        KickStyle::Snap => -1.12 * snap,
        KickStyle::Crescent | KickStyle::MeiaLua => -0.62 * snap,
        KickStyle::Round => -0.42 * snap,
        KickStyle::Thai => -0.32 * snap,
    };

    // High, tight martial-arts chamber position anchored relative to `q.hip.u` so the knee drives high and crisp
    // across every stance depth without ever approaching the 2-bone fold limit.
    let chamber_u = if air {
        (q.hip.u - 22.0).max(20.0)
    } else {
        (q.hip.u - (21.0 - 4.0 * high)).max(22.0)
    };
    let chamber = p(q.hip.f + k.knee_lead + 1.5, chamber_u);
    let start = q.lead_foot;
    q.lead_foot = match style {
        // Karate/Kickboxing roundhouse: knee drives high and across with shin tucked tight, then snaps horizontally
        // through the target as the hip turns over.
        KickStyle::Round => {
            let cock = p(q.hip.f + 21.0, chamber_u);
            if kc < 1.0 { start.to(cock, load) }
            else { bend(cock, p(target.f - 10.0, target.u + 10.0), target, snap) }
        }
        // High whipping hook kick: chambered high and forward, whips past and arcs sharply heel-first onto the mark.
        KickStyle::Hook => {
            let cock = p(q.hip.f + 24.0, chamber_u + 1.0);
            if kc < 1.0 { start.to(cock, load) }
            else { bend(cock, p(target.f + 4.0, target.u + 14.0), target, snap) }
        }
        // Capoeira meia-lua: torso dips deep as the leg sweeps up from low outside in a wide circular whip.
        KickStyle::MeiaLua => {
            q.head.u -= 11.0 * snap;
            let sweep_in = p(q.hip.f + 22.0, (chamber_u - 4.0).max(18.0));
            if kc < 1.0 { start.to(sweep_in, load) }
            else { bend(sweep_in, p(target.f - 8.0, target.u + 16.0), target, snap) }
        }
        // Heavyweight crushing stomp / teep: knee hauled high in front of chest, then piston-driven straight through.
        KickStyle::Stomp => {
            let high_knee = p(q.hip.f + 25.0, chamber_u);
            if kc < 1.0 { start.to(high_knee, load) } else { high_knee.to(target, snap) }
        }
        // Side / spinning back kick: tight high knee chamber, then linear heel-first thrust straight along the line.
        KickStyle::Side | KickStyle::Spin => {
            let cock = p(q.hip.f + 23.0, chamber_u);
            if kc < 1.0 { start.to(cock, load) } else { cock.to(target, snap) }
        }
        // Crescent kick: chambers diagonally with an athletic knee bend (never a stiff straight-leg ballet lift),
        // then sweeps cleanly across head height.
        KickStyle::Crescent => {
            let cock = p(q.hip.f + 24.0, chamber_u);
            if kc < 1.0 { start.to(cock, load) }
            else { bend(cock, p(target.f - 6.0, target.u + 15.0), target, snap) }
        }
        // Taekwondo axe kick: lifts with a chambered knee up past head height, then chops sharply down heel-first.
        KickStyle::Axe => {
            let lift_knee = p(q.hip.f + 24.0, chamber_u + 2.0);
            let apex = p(target.f - 6.0, target.u + 16.0);
            if kc < 1.0 { start.to(lift_knee, load) }
            else { bend(lift_knee, apex, target, snap) }
        }
        // Muay Thai shin kick: swings explosively from the floor in a hip-driven diagonal whip with slight knee bend
        // mid-arc before slamming full-extension shin-first into the mark.
        KickStyle::Thai => {
            let whip = p(q.hip.f + 22.0, chamber_u - 2.0);
            if kc < 1.0 { bend(start, p(start.f + 4.0, 20.0), whip, load) }
            else { bend(whip, p(target.f - 10.0, target.u - 6.0), target, snap) }
        }
        // Front snap / push kick: crisp vertical knee chamber straight up, then piston snap straight into the mark.
        _ => if kc < 1.0 { start.to(chamber, load) } else { chamber.to(target, snap) },
    };

    // At impact the kicking leg locks straight (~56.5 px out of 59 px) like a real martial-arts strike rather than
    // buckling into a bent flamingo knee: rock the pelvis back just enough to match the true hip-socket-to-ankle length.
    if !air && snap > 0.0 {
        let switched = match f.mv {
            MoveId::HighKick => f.alt_kick,
            MoveId::Roundhouse => true,
            _ => false,
        };
        let far_kicks = f.far_leads ^ switched;
        let hip_off = if far_kicks { -1.5 } else { 4.5 };
        let leg = THIGH + SHIN - 2.2;
        let rise = (q.lead_foot.u - q.hip.u).abs().min(leg - 1.0);
        let horiz = (leg * leg - rise * rise).sqrt();
        let want_hip = q.lead_foot.f - horiz - hip_off;
        let most = if matches!(style, KickStyle::Push | KickStyle::Stomp) { 24.0 } else { 18.0 };
        let back_shift = ((q.hip.f - want_hip).max(0.0) * snap.min(1.0)).min(most);
        q.hip.f -= back_shift;
        q.head.f -= back_shift;
    }

    // A flying side kick lays the torso taut along the line of the extended leg.
    if air && style == KickStyle::Side {
        q.head.f -= 14.0 * e;
        q.head.u -= 6.0 * e;
    }

    if air {
        let (lean, up, rear) = AIR_KICK[f.who];
        q.head = p(q.head.f + lean * e, q.head.u + up * e);
        if let Some((rf, ru)) = rear { q.rear_foot = q.rear_foot.to(p(q.hip.f + rf, (q.hip.u + ru).max(3.0)), e); }
    }

    if air && f.stomp {
        // The rage jump: both fists over the head on the way down.
        q.lead_hand = q.lead_hand.to(p(20.0, 128.0), ext);
        q.rear_hand = q.rear_hand.to(p(-12.0, 124.0), ext);
    } else {
        // Counterbalance arms: stay coiled tight in guard during the chamber, then whip decisively on the snap
        // to generate rotational torque while staying clearly forward of the spine and clear of the face.
        let front = q.hip.f.max(q.head.f);
        let chin = p(front + 22.0, (q.hip.u + 34.0).min(q.head.u - 16.0));
        let guard_tuck = p(q.hip.f + 12.0, q.hip.u + 18.0);
        let (rear, lead) = match style {
            // Karate/kickboxing roundhouse: near fist snaps tightly down-back to the hip/ribs, far fist at chin.
            KickStyle::Round => (chin, p(q.hip.f + 6.0, q.hip.u + 10.0)),
            // High hook kick: near arm whips sharply low for rotational torque, far guard high at chin.
            KickStyle::Hook => (chin, p(q.hip.f + 6.0, q.hip.u + 4.0)),
            // Capoeira meia-lua: open near hand reaches low toward the floor for counterbalance, far hand guards face.
            KickStyle::MeiaLua => {
                q.open = snap > 0.25;
                (p(front + 24.0, (q.hip.u + 32.0).min(q.head.u - 14.0)), p(q.hip.f + 6.0, (q.hip.u - 18.0).max(16.0)))
            }
            // Heavyweight stomp / teep: far fist framing high, near fist braced low-forward behind the driving heel.
            KickStyle::Stomp => (p(front + 25.0, (q.hip.u + 38.0).min(q.head.u - 14.0)), p(q.hip.f + 12.0, q.hip.u + 14.0)),
            // Side / spinning back kick: tight martial-arts shell, near arm pulled down along the hip for balance.
            KickStyle::Side | KickStyle::Spin => (chin, p(q.hip.f + 11.0, q.hip.u + 5.0)),
            // Crescent kick: compact kung-fu guard framing the high arc.
            KickStyle::Crescent => (chin, p(q.hip.f + 8.0, q.hip.u + 14.0)),
            // Teep / push kick: far hand guards chin while near arm whips down along the side for forward thrust.
            KickStyle::Push => (p(front + 24.0, (q.hip.u + 36.0).min(q.head.u - 15.0)), p(q.hip.f + 9.0, q.hip.u + 12.0)),
            // Taekwondo axe kick: both fists snap sharply down to the ribs as the heel chops down.
            KickStyle::Axe => (chin, p(q.hip.f + 8.0, q.hip.u + 12.0)),
            // Muay Thai round kick: signature high long-guard far glove + violent downward near-arm slash past the hip!
            KickStyle::Thai => (p(front + 28.0, (q.hip.u + 40.0).min(q.head.u - 10.0)), p(q.hip.f + 3.0, q.hip.u - 4.0)),
            KickStyle::Snap if air => (p(front + 25.0, (q.hip.u + 30.0).min(q.head.u - 16.0)), p(q.hip.f + 8.0, q.hip.u - 2.0)),
            KickStyle::Snap => (chin, p(q.hip.f + 9.0, q.hip.u + 10.0)),
        };
        if air {
            q.rear_hand = q.rear_hand.to(rear, e);
            q.lead_hand = q.lead_hand.to(lead, e);
        } else {
            let prep_rear = q.rear_hand.to(chin, load);
            let prep_lead = q.lead_hand.to(guard_tuck, load);
            q.rear_hand = prep_rear.to(rear, snap.min(1.0));
            q.lead_hand = prep_lead.to(lead, snap.min(1.0));
        }
        // Hip and shoulder turnover snaps cleanly on Phase 2 rather than turning early during the chamber.
        q.twist = match style {
            KickStyle::Thai => (0.15 * load + 0.85 * snap).clamp(0.0, 1.0),
            KickStyle::Round | KickStyle::Hook | KickStyle::MeiaLua => (0.10 * load + 0.90 * snap).clamp(0.0, 1.0),
            KickStyle::Side | KickStyle::Spin => 0.45 * snap.min(1.0),
            _ => 0.25 * snap.min(1.0),
        };
        if matches!(style, KickStyle::Push | KickStyle::Stomp) { q.hip.f += 4.0 * snap.min(1.0); }
    }
    if !air {
        let by = KICK_CARRY[f.who];
        let k = if f.mv == MoveId::LowKick && f.arch().build == Build::Spider { 0.0 } else { snap.min(1.0) };
        carry(q, (by.0, 0.0, by.2, by.3 + by.1 * 0.5, 0.0), k);
        // (The hands go with the shoulders, not with the hips.)
        for h in [&mut q.lead_hand, &mut q.rear_hand] { *h = p(h.f + by.2 * 0.6 * k, h.u + by.3 * 0.7 * k); }
        q.hip.u += by.1 * 0.5 * k;
    }
    // The big round kick is wound up first: sunk on the back leg, the near arm swung behind, ready to be thrown the
    // other way as the leg comes round.
    let start = f.scaled(move_data(f.mv)).startup * F;
    if f.mv == MoveId::Roundkick && f.t < start * 0.65 {
        let wind = (std::f32::consts::PI * f.t / (start * 0.65)).sin();
        q.hip = p(q.hip.f - 5.0 * wind, q.hip.u - 6.0 * wind);
        q.head = p(q.head.f - 2.0 * wind, q.head.u - 9.0 * wind);
        q.lead_hand = q.lead_hand.to(p(q.head.f - 27.0, q.head.u - 38.0), wind);
        q.rear_hand.u -= 9.0 * wind;
    }
    // Signature rising lifts on TalonKick specials so each martial artist's special kick reads as its own move.
    if f.mv == MoveId::Special && !air {
        let hop = match f.arch().build {
            // LANCER's Whirlwind: crisp jumped spinning heel kick.
            Build::Duelist => 14.0 * snap.min(1.0),
            // KESTREL's Talon Kick: soaring taekwondo air-whip.
            Build::Suit => 11.0 * snap.min(1.0),
            // JADE's Lotus Kick: graceful springing crescent kick, tiger-claw arms sweeping open.
            Build::Tunic => {
                q.open = true;
                q.rear_hand = q.rear_hand.to(p(q.head.f + 24.0, q.head.u - 12.0), snap.min(1.0));
                q.lead_hand = q.lead_hand.to(p(q.hip.f + 6.0, q.hip.u + 10.0), snap.min(1.0));
                9.0 * snap.min(1.0)
            }
            // VERMEER's Rising Kick: Wing Chun upright vertical snap, open wu-sau hands.
            Build::Turtle if ARTS[f.who] == Art::WingChun => {
                q.open = true;
                q.rear_hand = q.rear_hand.to(p(q.head.f + 22.0, q.head.u - 16.0), snap.min(1.0));
                q.lead_hand = q.lead_hand.to(p(q.hip.f + 12.0, q.hip.u + 20.0), snap.min(1.0));
                7.0 * snap.min(1.0)
            }
            _ => 0.0,
        };
        if hop > 0.0 {
            for j in [&mut q.hip, &mut q.head, &mut q.lead_hand, &mut q.rear_hand, &mut q.lead_foot, &mut q.rear_foot] {
                j.u += hop;
            }
        }
    }
}

/// The pose a fighter is in this frame.
/// The pose a fighter is drawn in, including the tail of the one before it: actions change on
/// one frame, so the hand-over is eased across four frames (the hitbox still follows the move).
pub(crate) fn pose_of(now: f32, f: &Fighter, idx: usize) -> Pose {
    let q = blended_pose(now, f, idx);
    // The spinning back kick: the pose turned to its mirror and back through the chamber.
    let spin = spin_turn(f);
    let q = if spin > 0.0 {
        let mut back = q;
        for j in [&mut back.hip, &mut back.head, &mut back.lead_hand, &mut back.rear_hand, &mut back.lead_foot, &mut back.rear_foot] {
            j.f = -j.f;
        }
        q.to(back, spin)
    } else { q };
    if f.turn <= 0.0 { return q; }
    // Turning round: from the pose as it was, seen from the new side (every point mirrored), to the pose
    // now. Halfway through, the body is side on.
    let mut was = q;
    for j in [&mut was.hip, &mut was.head, &mut was.lead_hand, &mut was.rear_hand, &mut was.lead_foot, &mut was.rear_foot] {
        j.f = -j.f;
    }
    let k = 1.0 - f.turn;
    was.to(q, k * k * (3.0 - 2.0 * k))
}

/// How far round a spinning back kick has turned the fighter: 0 facing the opponent, 1 with the back to them
/// at the middle of the chamber, eased in and out of it.
pub(crate) fn spin_turn(f: &Fighter) -> f32 {
    if f.act != Act::Attack || f.airborne() { return 0.0; }
    // DRAKE's sweep is as often the spinning one, the heel coming round low.
    let spinning_sweep = f.mv == MoveId::Sweep && formless(f.who) && jkd_pick(f, 2) == 1;
    let turns = f.mv == MoveId::Roundkick
        || (matches!(f.mv, MoveId::HighKick | MoveId::Special) && kick_style(f) == KickStyle::Spin);
    if !spinning_sweep && !turns { return 0.0; }
    let m = f.scaled(move_data(f.mv));
    if spinning_sweep {
        if f.t >= m.startup * F { return 0.0; }
        return (std::f32::consts::PI * extension(f, &m).clamp(0.0, 1.0)).sin();
    }
    // Only on the way out: the leg comes back without turning again.
    if f.t >= m.startup * F { return 0.0; }
    let kc = kick_curve(extension(f, &m).max(0.0));
    if kc >= 1.0 { return 0.0; }
    (std::f32::consts::PI * kc).sin()
}

/// The pose with the tail of the action before it.
pub(crate) fn blended_pose(now: f32, f: &Fighter, idx: usize) -> Pose {
    let q = pose_now(now, f, idx);
    if f.blend <= 0.0 { return q; }
    let mut was = *f;
    was.act = f.prev_act;
    was.mv = f.prev_mv;
    was.t = f.prev_t;
    was.blend = 0.0;
    was.y = if f.prev_air { FLOOR_Y - 1.0 } else { FLOOR_Y };
    was.vy = f.prev_vy;
    let k = (1.0 - f.blend).clamp(0.0, 1.0);
    pose_now(now, &was, idx).to(q, k * k * (3.0 - 2.0 * k))
}

/// Mid-stride, is the far foot the one in front? Where a walk stops, that
/// is the stance it leaves.
pub(crate) fn far_foot_leads(f: &Fighter) -> bool {
    if GAITS[f.who] == Gait::Shuffle { return f.far_leads; }
    let ph = walk_phase(f);
    let (near, _) = foot_cycle(ph, 9.0);
    let (far, _) = foot_cycle(ph + std::f32::consts::PI, 8.0);
    far > near
}

/// How a fighter walks.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Gait {
    /// Step through, the feet passing under the body.
    Stride,
    /// The boxer's: short slides in the stance, the front foot always in front.
    Shuffle,
    /// The heavyweight's: long, slow, knees up, the arms swinging wide.
    Stomp,
    /// Low to the floor, head first, hands near the boards.
    Prowl,
    /// Hardly a step at all: the feet skim.
    Glide,
    /// Up off every step, knees high.
    Skip,
    /// On parade: the leg swung up straight, the arms with it, the back like a post.
    March,
    /// Short quick steps, the body still above them.
    Scurry,
}

impl Gait {
    /// How far one foot travels, planted, in a step: it slides back exactly as far as the body goes, so it stays
    /// put on the boards, and the cadence follows from it.
    pub(crate) fn step(self) -> f32 {
        match self {
            Self::Shuffle => 9.0,
            Self::Stomp => 22.0,
            Self::Prowl => 14.0,
            Self::Scurry => 11.0,
            Self::Stride | Self::Glide | Self::Skip | Self::March => STEP,
        }
    }
}

/// One per fighter, in roster order.
pub(crate) const GAITS: [Gait; FIGHTERS.len()] = {
    use Gait::*;
    // RYUKA BRUTUS KESTREL GIOTTO WEBBER GAMMA ZENITH JADE REGENT KITE AURELIA MACK DRAKE LANCER, then the called turtles
    // TITIAN VERMEER BOSCH
    // (VERMEER's is wing chun's shuffle, the front foot always leading.)
    [Stride, Stomp, Skip, Scurry, Prowl, Stomp, Glide, Glide, March,
     Shuffle, Stomp, Shuffle, Shuffle, Shuffle, Stride, Shuffle, Skip]
};

/// Where `f` is in its walk cycle, in radians: two feet down per turn.
pub(crate) fn walk_phase(f: &Fighter) -> f32 {
    f.x * f.facing * STRIDE / f.size() * STEP / GAITS[f.who].step()
}

/// One foot's (forward, lift) through the stride of `gait` (`foot_cycle`, its step scaled).
pub(crate) fn gait_foot(gait: Gait, ph: f32, lift: f32) -> (f32, f32) {
    let (fwd, up) = foot_cycle(ph, lift);
    (fwd * gait.step() / STEP, up)
}

/// Where both feet swing about in a walk, forward of the fighter's centre.
pub(crate) const WALK_MID: f32 = 2.0;
/// How far the hips come up out of the stance to walk.
pub(crate) const WALK_RISE: f32 = 3.5;

/// The idle bounce, -1 to 1, at the fighter's own rate. The two sides are out
/// of phase, or a mirror match reads as one animation played twice.
pub(crate) fn bounce_of(now: f32, who: usize, idx: usize) -> f32 {
    (now * STYLES[who].rate + idx as f32 * 2.3).sin()
}

/// Time into a fall if this fighter is down: knocked down, or beaten by KO
/// (who stays flat instead of kneeling; a time-up loser kneels).
pub(crate) fn down_time(f: &Fighter) -> Option<f32> {
    match f.act {
        Act::Knockdown => Some(f.t),
        Act::Defeat if f.health <= 0 => Some(f.t.min(0.84)),
        _ => None,
    }
}

/// The pose for exactly what `f` is doing now, before any blend from the
/// action before.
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
        // Folded, knees and hands out wide.
        "WEBBER" => Pose { open: true, ..to(p(9.0, 92.0), p(29.0, 54.0), p(40.0, 92.0), p(26.0, 32.0), p(-22.0, 30.0)) },
        // Both fists over his head, to bring down.
        "GAMMA" => to(p(0.0, 100.0), p(32.0, 112.0), p(38.0, 100.0), p(18.0, 20.0), p(-22.0, 16.0)),
        // The crane: a knee high, the claws spread.
        "JADE" => Pose { open: true, ..to(p(-1.0, 102.0), p(17.0, 70.0), p(38.0, 92.0), p(18.0, 38.0), p(-16.0, 8.0)) },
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
        "LANCER" => to(p(-4.0, 103.0), p(16.0, 72.0), p(39.0, 89.0), p(12.0, 10.0), p(-13.0, 5.0)),
        _ => q,
    };
    q.to(own, k)
}

pub(crate) fn pose_now(now: f32, f: &Fighter, idx: usize) -> Pose {
    let bob = bounce_of(now, f.who, idx);

    if let Some(t) = down_time(f) { return down_pose(f, t); }

    let low = f.crouching()
        || (f.act == Act::Hitstun && matches!(f.prev_act, Act::Crouch))
        || (f.act == Act::Hitstun && f.prev_act == Act::Attack
            && matches!(f.prev_mv, MoveId::Sweep))
        || (f.act == Act::Hitstun && f.prev_act == Act::Block && f.crouch_block);
    let mut q = if f.soaring() {
        flying_pose(f.soar)
    } else if f.airborne() {
        airborne_pose(f.vy)
    } else if low {
        crouched_for(bob, f.who)
    } else {
        stance_by(bob, f.who, match f.act {
            _ if f.stumble > 0.0 => 0.15,
            Act::Idle => 1.0,
            // (More of it on the move put a raised hand through the head and straightened the tall ones' knees.)
            Act::Walk => match f.arch().build { Build::Bare | Build::Spider => 0.35, Build::Turtle | Build::Caped | Build::Uniform | Build::Gladiator => 0.2, _ => 0.5 },
            Act::Attack => 0.0,
            _ => 0.2,
        })
    };

    q = match f.act {
        Act::Walk => walk_pose(q, f),
        Act::Block => block_pose(q, f, bob),
        Act::Hitstun => hitstun_pose(q, f, low, now),
        Act::Attack => {
            let m = f.scaled(move_data(f.mv));
            let ext = extension(f, &m);
            if in_turn(f) { blow_in_turn(&mut q, f, &m, ext); } else { attack_pose(&mut q, f, &m, ext); }
            // A punch on the way down keeps the legs of the jump it came out of (WEBBER's and JADE's folded too far under it).
            if f.mv == MoveId::JumpPunch && !f.flies() && !matches!(f.arch().build, Build::Spider | Build::Tunic) {
                let own = jump_pose(q, f);
                (q.lead_foot, q.rear_foot) = (own.lead_foot, own.rear_foot);
            }
            q
        }
        Act::Air if !f.soaring() => jump_pose(q, f),
        Act::Victory => victory_pose(q, f),
        Act::Bow if intro_of(f.who) != Intro::Bow && !f.bows => intro_pose(q, f),
        Act::Bow => bow_pose(f),
        Act::Defeat => defeat_pose(q, f),
        _ => q,
    };
    let q = finishing_touches(q, f, now, idx, low);
    if !low && !f.airborne() && f.stumble <= 0.0 && matches!(f.act, Act::Idle | Act::Walk | Act::Block | Act::Hitstun) {
        // (Winded or kicked in the shins, the knees give.)
        off_the_knee(q, if f.act == Act::Hitstun && (f.struck_body || f.struck_legs) { 0.93 } else { 0.78 })
    } else { q }
}

/// Knocked down: the fall (swept, thrown or lifted off the boards and laid out), the bounce off the boards, and back up
/// (the acrobats kip up), `t` seconds in.
fn down_pose(f: &Fighter, t: f32) -> Pose {
    let down = floored();
    let fall = f.fall;
    // Held upside down all the way, straight as a post; then tipping over from the head onto the back.
    if f.driven && t < fall + 0.16 {
        let post = Pose { lead_foot: p(64.0, 14.0), rear_foot: p(62.0, 8.0), lead_hand: p(-20.0, 30.0), rear_hand: p(-12.0, 26.0), ..down };
        // (Seized standing, and turned right over from there: begun from the boards, he lay flat in the grip.)
        let turned = (t / 0.14).min(1.0);
        let over = ((t - fall) / 0.16).clamp(0.0, 1.0);
        let upended = (2.0 * turned - 1.0) * (1.0 - over * over);
        let mut q = spun(post.to(down, over), -std::f32::consts::FRAC_PI_2 * upended);
        // (Turned about the middle: raised so the head, not the waist, is at the floor.)
        for j in [&mut q.hip, &mut q.head, &mut q.lead_hand, &mut q.rear_hand, &mut q.lead_foot, &mut q.rear_foot] { j.u += 44.0 * upended.abs(); }
        return q;
    }
    if t < fall {
        let k = (t / fall).clamp(0.0, 1.0);
        let mut air = stance(0.0, f.who);
        // Folded over the blow: the hips go first, arms and legs left behind reaching for where they stood.
        air.hip = p(-8.0, 50.0);
        air.head = p(-24.0, 84.0);
        air.lead_foot = p(42.0, 32.0);
        air.rear_foot = p(38.0, 18.0);
        air.lead_hand = p(20.0, 74.0);
        air.rear_hand = p(16.0, 84.0);
        // Swept: the feet go out forward and up, and the body drops straight down onto its back.
        if f.downed_by == MoveId::Sweep {
            let mut cut = stance(0.0, f.who);
            cut.hip = p(4.0, 40.0);
            cut.head = p(-16.0, 84.0);
            cut.lead_foot = p(40.0, 30.0);
            cut.rear_foot = p(30.0, 18.0);
            cut.lead_hand = p(-4.0, 76.0);
            cut.rear_hand = p(-22.0, 70.0);
            return cut.to(down, k * k);
        }
        // Thrown, the body goes right over: from the feet, once round, and down flat.
        if f.downed_by == MoveId::Throw {
            let mut q = spun(air.to(down, k * k), -std::f32::consts::TAU * (1.0 - k) * (1.0 - k));
            // (Whatever swings lowest clears the boards.)
            let lift = (6.0 - q.lead_foot.u.min(q.rear_foot.u)).max(0.0) * (1.0 - k);
            for j in [&mut q.hip, &mut q.head, &mut q.lead_hand, &mut q.rear_hand, &mut q.lead_foot, &mut q.rear_foot] { j.u += lift; }
            return q;
        }
        // Limp over the top of the arc, as SF2's are: hips highest, the head and arms hanging back, the legs
        // trailing. The arc itself is the body's own (`Fighter::launch`).
        let mut limp = air;
        limp.hip = p(0.0, 46.0);
        limp.head = p(-42.0, 44.0);
        limp.lead_hand = p(-8.0, 72.0);
        limp.rear_hand = p(-18.0, 78.0);
        limp.lead_foot = p(54.0, 56.0);
        limp.rear_foot = p(50.0, 38.0);
        match give_of(f.who).0 {
            // The big ones go over all of a piece, like a tree.
            g if g < 0.8 => {
                limp.hip = p(0.0, 44.0);
                limp.head = p(-46.0, 58.0);
                limp.lead_hand = p(4.0, 58.0);
                limp.rear_hand = p(-2.0, 68.0);
                limp.lead_foot = p(54.0, 34.0);
                limp.rear_foot = p(50.0, 22.0);
            }
            // The light ones are rags: the arms flung out past the head.
            g if g > 1.05 => {
                limp.hip = p(0.0, 50.0);
                limp.lead_hand = p(-54.0, 72.0);
                limp.rear_hand = p(-40.0, 84.0);
            }
            _ => {}
        }
        let ease = |a: f32, b: f32| { let x = ((k - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        return air.to(limp, ease(0.05, 0.5)).to(down, ease(0.55, 1.0));
    }
    if t > 0.85 && nimble(f) {
        // The acrobats kip up: knees pulled over the chest, hands by the head, then the whole body
        // springs off the boards and lands in the crouch.
        let k = ((t - 0.85) / 0.30).clamp(0.0, 1.0);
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
            twist: 0.0,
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
            twist: 0.0,
        };
        let ease = |a: f32, b: f32| { let x = ((k - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        return down.to(tuck, ease(0.0, 0.30)).to(spring, ease(0.30, 0.58)).to(crouched(0.0), ease(0.58, 0.78))
            .to(stance(0.0, f.who), ease(0.78, 1.0));
    }
    if t > 0.85 {
        let k = ((t - 0.85) / 0.30).clamp(0.0, 1.0);
        let mut up = crouched(0.0);
        up.rear_hand = p(22.0, 16.0);
        up.lead_hand = p(28.0, 34.0);
        up.rear_foot = p(-10.0, 0.0);
        return down.to(up, (k * 1.8).min(1.0)).to(stance(0.0, f.who), (k - 0.55).max(0.0) / 0.45);
    }
    // The boards give the body back: one bounce, and a smaller one.
    let mut down = down;
    let b = if (fall..fall + 0.18).contains(&t) { 9.0 * (std::f32::consts::PI * (t - fall) / 0.18).sin() }
        else if (fall + 0.18..fall + 0.28).contains(&t) { 2.5 * (std::f32::consts::PI * (t - fall - 0.18) / 0.10).sin() } else { 0.0 };
    for j in [&mut down.hip, &mut down.head, &mut down.lead_hand, &mut down.rear_hand, &mut down.lead_foot, &mut down.rear_foot] {
        j.u += b;
    }
    down
}

/// Walking: the stride in the fighter's own gait.
fn walk_pose(mut q: Pose, f: &Fighter) -> Pose {
    let gait = GAITS[f.who];
    let ph = walk_phase(f);
    let s = ph.sin();
    let (lift, from_lead, from_rear) = match gait {
        // Boxers keep the stance and slide it: front foot first, the back one after.
        Gait::Shuffle => (4.0, q.lead_foot.f, q.rear_foot.f),
        Gait::Stomp => (15.0, WALK_MID + 2.0, WALK_MID - 2.0),
        Gait::Prowl => (9.0, WALK_MID + 3.0, WALK_MID + 3.0),
        Gait::Glide => (8.0, WALK_MID + 1.0, WALK_MID - 1.0),
        Gait::Skip => (14.0, WALK_MID, WALK_MID),
        Gait::March => (17.0, WALK_MID + 1.0, WALK_MID + 1.0),
        Gait::Scurry => (6.0, WALK_MID, WALK_MID),
        Gait::Stride => (9.0, WALK_MID, WALK_MID),
    };
    let (lf, ll) = gait_foot(gait, ph, lift);
    let (rf, rl) = gait_foot(gait, ph + std::f32::consts::PI, lift * 0.9);
    // A stride is a real walk: the feet pass each other under the body, so the front leg changes with
    // every step. A shuffle never crosses them.
    q.lead_foot = p(from_lead + lf, ll);
    q.rear_foot = p(from_rear + rf, rl);
    let toes = 1.0 + 0.4 * (1.0 - (f.arch().bulk - 0.85).clamp(0.0, 0.4) / 0.4);
    q.lead_heel = heel_cycle(ph) * toes;
    q.rear_heel = heel_cycle(ph + std::f32::consts::PI) * toes;
    if gait == Gait::Shuffle { q.rear_heel = q.rear_heel.max(0.45); }
    // Up out of the stance to walk: the legs are under the body now,
    // and nearly straight as each foot passes.
    // (A fighter who sits low in the stance comes up most of that too.)
    // How much the body rides each step is the fighter's weight: the heavies sink into every one,
    // the light ones are springy on their toes.
    let tread = (f.arch().bulk - 0.85).clamp(0.0, 0.4) / 0.4;
    let ride = match gait {
        Gait::Glide => 0.2,
        Gait::Skip => 2.6,
        Gait::March | Gait::Scurry => 0.5,
        Gait::Shuffle => 0.8,
        Gait::Stomp => 2.4 + 1.2 * tread,
        _ => 0.9 + 1.6 * tread,
    };
    let rise = match gait { Gait::Shuffle => 0.0, Gait::Prowl => -6.0, _ => WALK_RISE };
    let sink = ride + ride * (2.0 * ph).cos() - rise - 0.8 * STYLES[f.who].sink;
    q.hip.u -= sink;
    q.head.u -= sink * 0.7;
    // The arms swing against the legs; a heavy swings them wide, a boxer hardly at all.
    let swing = match gait { Gait::Stomp => 2.0, Gait::March => 3.2, Gait::Skip => 1.6, Gait::Shuffle => 0.3, Gait::Glide | Gait::Scurry => 0.5, _ => 1.0 };
    q.hip.f += 1.4 * s;
    q.head.f -= 1.0 * s * swing;
    q.lead_hand.f -= 2.6 * s * swing;
    q.rear_hand.f += 2.2 * s * swing;
    q.lead_hand.u -= sink * 0.7;
    q.rear_hand.u -= sink * 0.7;
    // Into the advance, chin first. (Walking back is the guard, below.)
    match gait {
        // Low to the floor, head out and the hands down near the boards.
        Gait::Prowl => {
            q.head.f += 9.0;
            q.head.u -= 4.0;
            q.lead_hand = p(q.lead_hand.f + 2.0, q.lead_hand.u - 8.0);
            q.rear_hand = p(q.rear_hand.f + 10.0, q.rear_hand.u - 18.0);
        }
        // Chest out, upright, as if the floor were optional.
        Gait::Glide | Gait::March => q.head.f -= 1.0,
        _ => q.head.f += 4.0,
    }
    // Art-specific gait character layered subtly onto the stride.
    match ARTS[f.who] {
        // Muay Thai march: sharper lead-knee lift on the advance.
        Art::MuayThai => {
            q.lead_foot.u *= 1.35;
            q.rear_hand.u += 1.5 * s;
        }
        // Capoeira: fluid rhythmic shoulder sway while striding.
        Art::Capoeira => {
            q.head.f += 1.6 * s;
            q.lead_hand.u += 2.5 * s;
            q.rear_hand.u -= 2.5 * s;
        }
        // Wing Chun: calm upright head gliding over crisp footwork.
        Art::WingChun => {
            q.head.f -= 1.5;
        }
        // Boxing: tight guard rolling gently with each shuffle step.
        Art::Boxing => {
            q.head.u -= 1.2 * s.abs();
            q.twist = 0.12 * s.max(0.0);
        }
        _ => {}
    }
    // How each carries head and arms on the way in: a shift of the head, where the near and far hands ride,
    // and how far each swings along with the step.
    let carriage = match FIGHTERS[f.who].name {
        // A wrestler's reach, both hands out to take hold.
        "BRUTUS" => Some((p(-1.0, -1.0), p(25.0, 68.0), p(41.0, 82.0), 1.5)),
        // Loose arms, swung low.
        "KESTREL" => Some((p(-2.0, 1.0), p(4.0, 50.0), p(24.0, 62.0), 5.0)),
        // The knuckles hanging by his knees.
        "GAMMA" => Some((p(4.0, -3.0), p(12.0, 35.0), p(37.0, 45.0), 6.0)),
        // Chest out, the fists down at his sides: nothing here can hurt him.
        "ZENITH" => Some((p(-4.0, 1.0), p(2.0, 46.0), p(21.0, 55.0), 2.0)),
        // On parade, upright, the arms swinging to the step.
        "REGENT" => Some((p(-4.0, 1.0), p(8.0, 55.0), p(28.0, 66.0), 5.0)),
        // Squared up, the arms wide of her.
        "AURELIA" => Some((p(-2.0, 1.0), p(17.0, 60.0), p(37.0, 74.0), 4.0)),
        // Upright behind a long measuring hand.
        "LANCER" => Some((p(-4.0, 1.0), p(15.0, 70.0), p(42.0, 86.0), 0.8)),
        _ => None,
    };
    if let Some((head, near, far, swung)) = carriage {
        q.head.f += head.f;
        q.head.u += head.u;
        q.lead_hand = p(near.f - swung * s, near.u - sink * 0.7 + 0.25 * swung * s.abs());
        q.rear_hand = p(far.f + swung * s, far.u - sink * 0.7 + 0.25 * swung * s.abs());
    }
    q.hip.f += 1.5;
    q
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
        let ph = f.x * f.facing * STRIDE / f.size();
        let sink = 1.0 + (2.0 * ph).cos();
        let (lf, ll) = foot_cycle(ph, 7.0);
        let (rf, rl) = foot_cycle(ph + std::f32::consts::PI, 6.0);
        q.lead_foot = p(14.0 + lf, ll);
        q.rear_foot = p(-17.0 + rf, rl);
        q.lead_heel = heel_cycle(ph) * 0.6;
        q.rear_heel = heel_cycle(ph + std::f32::consts::PI) * 0.6;
        // Each art and build guards its own way.
        let build = f.arch().build;
        let (near, far, open) = match ARTS[f.who] {
            // Soto-uke: the near forearm upright across the face, the other fist back at the hip.
            Art::Karate => (p(20.0, 92.0), p(q.hip.f + 7.0, q.hip.u + 15.0), false),
            // The shell: both gloves to the face, elbows tight to the ribs.
            Art::Boxing => (p(9.0, 86.0), p(25.0, 96.0), false),
            // Forearms up like a wall either side of the head.
            Art::MuayThai => (p(11.0, 90.0), p(29.0, 101.0), false),
            // Bong sau: the far forearm out flat across the chest, elbow up; the near hand behind it.
            Art::WingChun => (p(20.0, 80.0), p(31.0, 85.0), true),
            // The bridge: the far arm thrown out to meet the blow, the near claw at the chest.
            Art::HungGar => (p(16.0, 84.0), p(35.0, 81.0), true),
            // Taekwondo: double forearm parry — far arm high, near fist angled low to sweep kicks.
            Art::Taekwondo => (p(18.0, 68.0), p(28.0, 94.0), false),
            // Wrestling (BRUTUS): heavy shoulder-shell and open collar-block bracing low and wide.
            Art::Wrestling => (p(16.0, 74.0), p(31.0, 86.0), true),
            // Brawling (TITIAN): hunched tight forearm brace, fists jammed up in front of the nose.
            Art::Brawling => {
                q.head.f += 2.0;
                (p(14.0, 82.0), p(26.0, 92.0), false)
            }
            // Capoeira (BOSCH): esquiva-guard, dipping slightly back with the far arm shielding high.
            Art::Capoeira => {
                q.hip.u -= 3.0;
                q.head.u -= 4.0;
                (p(14.0, 66.0), p(26.0, 90.0), true)
            }
            // Pak sao: the far hand out slapping the blow aside, the near one cocked at the chin to answer;
            // or (his roll) the blow slipped, leaning back out of it with both hands up.
            Art::JeetKuneDo if f.stumble_roll % 2 == 1 => {
                q.hip.f -= 4.0;
                q.head = p(q.head.f - 10.0, q.head.u - 3.0);
                (p(10.0, 86.0), p(22.0, 92.0), false)
            }
            Art::JeetKuneDo => (p(14.0, 90.0), p(34.0, 86.0), true),
            Art::Own => match build {
                // WEBBER: crouched agile spider-cross guard, open hands ready to catch and spring.
                Build::Spider => {
                    q.hip.u -= 4.0;
                    q.head.u -= 4.0;
                    (p(18.0, 72.0), p(32.0, 82.0), true)
                }
                // GAMMA: massive boulder-wall guard, thick forearms crossed high in front of the chest.
                Build::Giant => {
                    q.head.u -= 2.0;
                    (p(16.0, 80.0), p(30.0, 92.0), false)
                }
                // ZENITH: contemptuous superhero block — upright torso, one forearm raised effortlessly.
                Build::Caped => {
                    q.head.f += 3.0;
                    (p(20.0, 86.0), p(12.0, 62.0), false)
                }
                // REGENT: imperious military cross-arm brace, cape sweeping behind.
                Build::Uniform => (p(18.0, 88.0), p(30.0, 78.0), false),
                // AURELIA: gladiator bronze-arm shield wall braced diagonally across brow and ribs.
                Build::Gladiator => (p(19.0, 90.0), p(28.0, 74.0), false),
                _ => (q.lead_hand, q.rear_hand, q.open),
            },
        };
        q.lead_hand = near;
        q.rear_hand = far;
        q.open = open;
        q.hip.u -= sink;
        q.head.u -= sink * 0.7;
        q.lead_hand.u -= sink * 0.7;
        q.rear_hand.u -= sink * 0.7;
        let by = BLOCK_CARRY[f.who];
        carry(&mut q, by, 1.0);
        for h in [&mut q.lead_hand, &mut q.rear_hand] { *h = p(h.f + by.2 * 0.9, h.u + by.3 * 0.9); }
        // A Thai fighter checks a blow with the shin: the lead knee comes up to meet it.
        if ARTS[f.who] == Art::MuayThai && f.stun > 0.0 {
            let k = (f.stun / (6.0 * F)).clamp(0.0, 1.0);
            q.lead_foot = q.lead_foot.to(p(18.0, 26.0), k);
            q.lead_heel = 0.3 * k;
        }
    }
    // A blocked blow (its blockstun is running) drives the forearms back into the body, and the
    // head with them.
    let jolt = (f.stun / (10.0 * F)).clamp(0.0, 1.0);
    let jolt = jolt * jolt;
    q.lead_hand.f -= 6.0 * jolt;
    q.rear_hand.f -= 7.0 * jolt;
    q.head.f -= 4.0 * jolt;
    q.hip.f -= 2.0 * jolt;
    q
}

/// Snapped back off the blow: head first, back foot skidding out.
/// How far a blow moves a fighter's body, and how far it throws the arms (drawing only: the stun is the same for all).
fn give_of(who: usize) -> (f32, f32) {
    match FIGHTERS[who].name {
        "GAMMA" => (0.30, 0.25),
        "ZENITH" => (0.35, 0.20),
        "BRUTUS" => (0.50, 0.60),
        // (Annoyed, not hurt: the arms stay down.)
        "REGENT" => (0.65, 0.30),
        "AURELIA" => (0.70, 0.80),
        // The gloves stay up whatever happens to the head.
        "MACK" => (1.00, 0.20),
        "GIOTTO" => (1.10, 1.20),
        "KITE" | "DRAKE" => (1.15, 1.00),
        "KESTREL" | "WEBBER" => (1.30, 1.40),
        _ => (1.0, 1.0),
    }
}

fn hitstun_pose(mut q: Pose, f: &Fighter, low: bool, now: f32) -> Pose {
    // The head goes first and furthest, and comes back last.
    let k = (1.0 - f.t * 3.4).clamp(0.40, 1.0);
    let drop = if low { 0.5 } else { 1.0 };
    let (give, loose) = give_of(f.who);
    // (Doubled over or off a shin, the light ones go no further than the rest: the head met the hands.)
    let give = if f.struck_body || f.struck_legs { give.min(1.0) } else { give };
    let force = f.struck_force * give;
    let fling = ((k - 0.4) / 0.6).max(0.0) * loose;
    if f.struck_legs && !low {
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
    } else if f.struck_body && !low {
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
        q.lead_hand = p(q.lead_hand.f - 9.0 * give - 4.0 * fling * force, q.lead_hand.u - 5.0 * loose + 9.0 * fling * force);
        q.rear_hand = p(q.rear_hand.f - 7.0 * give + 6.0 * fling, q.rear_hand.u - 9.0 * loose + 12.0 * fling * force);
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

/// Won: guard drops, the arm sweeps up and forward (raised straight it hides the face), then held.
fn victory_pose(mut q: Pose, f: &Fighter) -> Pose {
    let t = f.t;
    let on = (t / 0.45).clamp(0.0, 1.0);
    let on = on * on * (3.0 - 2.0 * on);
    let own = match FIGHTERS[f.who].name {
        // Down on his haunches, one hand to the boards, the other up as if on a line.
        "WEBBER" => Some((p(-9.0, 33.0), p(12.0, 74.0), p(27.0, 16.0), p(40.0, 98.0), (20.0, -28.0), true)),
        // Head back and laughing, one hand on his hip, the world crushed in the other fist.
        "REGENT" => {
            let laugh = (t * 17.0).sin() * ((t - 0.45) / 0.3).clamp(0.0, 1.0);
            Some((p(0.0, HIP_U + 2.0), p(-5.0, HEAD_U + 2.5 + 1.3 * laugh), p(5.0, 53.0), p(33.0, 95.0 + 1.5 * laugh), (13.0, -13.0), false))
        }
        // Feet apart, head back and roaring, a fist shaken at the sky and one at whoever is left.
        // (The near one below the chin: any higher and that arm hid his face.)
        "GAMMA" => {
            let roar = (t * 21.0).sin() * ((t - 0.45) / 0.3).clamp(0.0, 1.0);
            Some((p(-2.0, 49.0), p(-3.0, 100.0 + roar), p(39.0 + 1.5 * roar, 84.0 + 2.0 * roar), p(24.0 - 1.5 * roar, 126.0 - 2.0 * roar), (25.0, -25.0), false))
        }
        // Still boxing: one glove and then the other into the air, weaving, with nobody left to hit.
        "MACK" => {
            let go = ((t - 0.4) / 0.2).clamp(0.0, 1.0);
            let beat = (t * 13.0).sin() * go;
            let (near, far) = (beat.max(0.0), (-beat).max(0.0));
            Some((p(-1.0 + 2.0 * near, 48.0 - 2.0 * far), p(7.0 + 3.0 * beat, 97.0 - 2.0 * beat.abs()),
                p(25.0 + 24.0 * near, 82.0 + 4.0 * near), p(32.0 + 21.0 * far, 87.0 + 3.0 * far), (19.0, -21.0), false))
        }
        // To attention, heels together, the far hand to the beret.
        "KITE" => Some((p(0.0, HIP_U + 4.0), p(-1.0, HEAD_U + 4.0), p(3.0, 47.0), p(21.0, 113.0), (7.0, -7.0), true)),
        // Drawn up to his full height, a fist on his hip and the other to the sky, as if about to leave.
        "ZENITH" => Some((p(0.0, HIP_U + 3.0), p(-2.0, HEAD_U + 3.5), p(4.0, 56.0), p(23.0, 134.0), (10.0, -10.0), false)),
        // The shinobi's sign: one hand over the other before the chest, low and quite still.
        "GIOTTO" => Some((p(-1.0, 44.0), p(3.0, 95.0), p(22.0, 68.0), p(26.0, 82.0), (24.0, -24.0), true)),
        _ => None,
    };
    if let Some((hip, head, near, far, feet, open)) = own {
        let to = Pose {
            hip, head, lead_hand: near, rear_hand: far, lead_foot: p(feet.0, 0.0), rear_foot: p(feet.1, 0.0),
            open, lead_heel: 0.0, rear_heel: 0.2, twist: 0.0,
        };
        return q.to(to, on);
    }
    let settle = (t / 0.30).clamp(0.0, 1.0);
    let raise = ((t - 0.26) / 0.34).clamp(0.0, 1.0);
    let sweep = raise * raise * (3.0 - 2.0 * raise);
    let bob = ((t - 0.6).max(0.0) * 2.2).sin() * 1.8;

    q.head = p(-1.5 + 2.0 * settle - 2.0 * sweep,
               HEAD_U + 1.2 * settle + 1.5 * sweep + bob * 0.3);
    q.hip = p(0.0, HIP_U + 1.0 * settle);
    q.lead_foot = p(16.0 - 3.0 * settle, 0.0);
    q.rear_foot = p(-21.0 + 4.0 * settle, 0.0);
    q.rear_heel *= 1.0 - settle;
    let ease = |from: f32, len: f32| {
        let k = ((t - from) / len).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    // DRAKE wins three ways, at random (his per-attack roll): the nunchaku and the thumb, the salute, or the
    // beckon for more.
    // Over LANCER, DRAKE always plucks the hair and blows it away, as in Way of the Dragon's Colosseum.
    let plucks = plucking(f);
    let win = if plucks { Win::Pluck }
              else if formless(f.who) { [Win::Thumb, Win::Salute, Win::Beckon, Win::Stamp][(f.stumble_roll % 4) as usize] }
              else { STYLES[f.who].win };
    if win == Win::Pluck {
        // Weight back and easy, the far fist low; the near hand comes up to the lips, pinched, at 0.3 s,
        // and the blow is at 0.8 s (the hairs drift off in `draw_body`).
        let up = ease(0.25, 0.25);
        // (Held a little out from the lips: against them it read as eating.)
        q.lead_hand = q.lead_hand.to(p(q.head.f + 18.0, q.head.u - 3.0), up);
        q.rear_hand = q.rear_hand.to(p(30.0, 84.0), ease(0.0, 0.3));
        q.head.f -= 2.0 * up;
        q.open = false;
        q.twist = 0.0;
    } else if win == Win::Rei {
        let bow = ease(0.3, 0.42) * (1.0 - ease(1.2, 0.42));
        let ready = ease(1.5, 0.25);
        let hip = p(-6.0 * bow, HIP_U + 5.5 - 1.5 * bow - 2.0 * ready);
        let spine = HEAD_U - HIP_U + 1.0;
        let lean = 0.62 * bow;
        let head = p(hip.f + spine * lean.sin() + 3.0 * bow, hip.u + spine * lean.cos() - 3.0 * bow);
        let down = |side: f32| p(side + 12.0 * bow, 45.0 - 12.0 * bow);
        q = Pose {
            hip, head,
            // (0 and 14 apart: nearer, from the side the two hands are one.)
            lead_hand: down(0.0).to(p(8.0, 48.0), ready),
            rear_hand: down(14.0).to(p(18.0, 47.0), ready),
            lead_foot: p(6.0 + 4.0 * ready, 0.0),
            rear_foot: p(-6.0 - 4.0 * ready, 0.0),
            open: ready < 0.5,
            lead_heel: 0.0, rear_heel: 0.0, twist: 0.0,
        };
    } else if win == Win::Stamp {
        // Up comes the knee, then the foot drives down at a third of a second and stays planted, the fists
        // clenched low, the body sunk over it.
        let up = ease(0.0, 0.2) * (1.0 - ease(0.3, 0.06));
        let sunk = ease(0.3, 0.08);
        q.lead_foot = p(18.0, 34.0 * up);
        q.lead_heel = 0.2 * up;
        q.hip.u -= 4.0 * sunk;
        q.head = p(q.head.f + 4.0 * sunk, q.head.u - 6.0 * sunk);
        q.lead_hand = q.lead_hand.to(p(18.0, 60.0), ease(0.0, 0.2));
        q.rear_hand = q.rear_hand.to(p(-2.0, 62.0), ease(0.0, 0.2));
        q.open = false;
        q.twist = 0.0;
    } else if win == Win::Beckon {
        // Side on, chin up, the far hand out palm up and curling: come back for more.
        let on = ease(0.0, 0.3);
        let curl = ((t - 0.4).max(0.0) * 9.0).sin().max(0.0);
        q.rear_hand = q.rear_hand.to(p(40.0 - 3.0 * curl, 84.0 + 2.0 * curl), on);
        q.lead_hand = q.lead_hand.to(p(16.0, 80.0), on);
        q.head.u += 1.5 * on;
        q.open = true;
        q.twist = 0.0;
    } else if win == Win::Thumb && (0.9..1.6).contains(&t) {
        // Then caught under the arm, as in Enter the Dragon: the near hand at the chest holding the sticks
        // tucked back under the armpit, the far hand out in guard, held a moment.
        let k = ease(0.9, 0.12);
        q.lead_hand = q.lead_hand.to(p(q.head.f + 8.0, q.head.u - 30.0), k);
        q.rear_hand = q.rear_hand.to(p(36.0, 84.0), k);
        q.open = false;
        q.twist = 0.0;
    } else if win == Win::Thumb && t < 0.9 {
        // First the nunchaku whirled at his side (drawn in `draw_sticks`), weight back, chin up.
        let a = t * 24.0;
        let sh = p(q.head.f + 2.0, q.head.u - 20.0);
        q.lead_hand = q.lead_hand.to(p(sh.f + 20.0 + 6.0 * a.cos(), sh.u - 2.0 + 5.0 * (2.0 * a).sin()), ease(0.0, 0.2));
        q.rear_hand = q.rear_hand.to(p(30.0, 70.0), ease(0.0, 0.3));
        q.open = false;
        q.twist = 0.0;
    } else if win == Win::Thumb {
        // Then the sticks put away, weight back, the far fist low; the near thumb brushes across the nose,
        // twice, head tipped up.
        let on = 1.0;
        let flick = ((t - 1.7).max(0.0) * 10.0).sin().max(0.0) * (1.0 - ease(2.6, 0.3));
        q.head = p(q.head.f - 2.0 * on, q.head.u + 1.5 * on);
        // (Just in front of the face: the thumb is at the nose, the fist clear of the head.)
        q.lead_hand = q.lead_hand.to(p(q.head.f + 16.0 + 4.0 * flick, q.head.u - 8.0), on);
        q.rear_hand = q.rear_hand.to(p(30.0, 70.0), on);
        q.open = false;
        q.twist = 0.0;
    } else if matches!(win, Win::Salute | Win::Wai) {
        // Feet together, hands brought together, then the bow, held.
        let join = ease(0.0, 0.35);
        let bow = ease(0.45, 0.35);
        q.lead_foot = p(8.0, 0.0);
        q.rear_foot = p(-8.0, 0.0);
        q.rear_heel = 0.0;
        q.hip = p(0.0, HIP_U + 3.0);
        q.head = p(1.0 + 7.0 * bow, HEAD_U + 3.0 - 5.0 * bow);
        let at = if win == Win::Salute { p(17.0 + 4.0 * bow, 84.0 - 3.0 * bow) } else { p(19.0 + 5.0 * bow, 90.0 - 4.0 * bow) };
        // Fist and palm, or two palms: side on, one hand just in front of the other.
        q.lead_hand = q.lead_hand.to(p(at.f - 4.0, at.u), join);
        q.rear_hand = q.rear_hand.to(p(at.f + 4.0, at.u + 1.0), join);
        q.open = win == Win::Wai || join < 0.5;
        q.twist = 0.0;
    } else if win == Win::Flex && f.arch().build == Build::Gladiator {
        // AURELIA: arena champion hail — raises her bronze-clad lead fist high to the crowd while pounding her chest.
        let lift = ease(0.0, 0.42);
        let beat = ((t - 0.5).max(0.0) * 6.5).sin().abs() * lift;
        q.head = p(q.head.f - 2.0 * lift, q.head.u + 2.0 * lift);
        q.lead_hand = q.lead_hand.to(p(34.0, 122.0 + 3.0 * beat), lift);
        q.rear_hand = q.rear_hand.to(p(20.0 + 4.0 * beat, 76.0), lift);
        q.lead_foot.f += 5.0 * lift;
        q.rear_foot.f -= 5.0 * lift;
        q.twist = 0.6 * lift;
        q.open = false;
    } else if win == Win::Flex {
        // The crunch (BRUTUS / GAMMA): hunched forward over both fists, knuckles together in front of the belly,
        // head pushed out roaring, and squeezed again and again.
        let lift = ease(0.0, 0.4);
        let squeeze = ((t - 0.6).max(0.0) * 6.0).sin().abs() * lift;
        let big = if f.arch().build == Build::Giant { 1.25 } else { 1.0 };
        q.hip = p(q.hip.f - 3.0 * lift, q.hip.u - 7.0 * lift - 2.0 * squeeze * big);
        q.head = p(q.head.f + 12.0 * lift, q.head.u - 12.0 * lift - 3.0 * squeeze * big);
        q.lead_hand = q.lead_hand.to(p(22.0 - 3.0 * squeeze, 48.0), lift);
        q.rear_hand = q.rear_hand.to(p(36.0 - 2.0 * squeeze, 64.0), ease(0.06, 0.4));
        q.lead_foot.f += 6.0 * lift;
        q.rear_foot.f -= 6.0 * lift;
        q.twist = 0.0;
        q.open = false;
    } else if win == Win::Pump {
        // The fist comes down to the hip, hard, three times a second, the knees dipping with it.
        let on = ease(0.0, 0.3);
        let pump = ((t - 0.3).max(0.0) * 9.0).sin().max(0.0) * on;
        q.lead_hand = q.lead_hand.to(p(30.0, 92.0 - 30.0 * pump), on);
        q.rear_hand = q.rear_hand.to(p(10.0, 50.0), on);
        q.hip.u -= 3.0 * pump;
        q.head.u -= 3.0 * pump;
        q.head.f += 3.0 * pump;
        q.twist = 0.5 * pump;
    } else if matches!(win, Win::Both | Win::Hop) {
        // Both arms up, the far one first so the near one comes up outside it.
        let open_hands = matches!(f.arch().build, Build::Spider) || ARTS[f.who] == Art::Capoeira;
        q.rear_hand = q.rear_hand.to(p(20.0, 126.0 - bob), ease(0.0, 0.35));
        let lift = ease(0.12, 0.45);
        q.lead_hand = q.lead_hand.to(p(38.0, 118.0 + bob), lift);
        q.twist = lift;
        if open_hands { q.open = true; }
        if win == Win::Hop {
            // Bouncing on the toes, the knees giving at the bottom of each.
            let ph = ((t - 0.4).max(0.0) * 7.0).sin();
            let up = ph.max(0.0);
            let give = (-ph).max(0.0) * 5.0;
            q.hip.u -= give;
            q.head.u -= give * 0.8;
            q.lead_hand.u -= give * 0.6;
            q.rear_hand.u -= give * 0.6;
            q.lead_heel = 0.7 * up;
            q.rear_heel = 0.7 * up;
        }
    } else if f.arch().build == Build::Caped {
        // ZENITH: proud hands-on-hips superhero triumph, chest out and cape streaming.
        let on = ease(0.0, 0.42);
        q.hip = q.hip.to(p(-1.0, HIP_U + 2.0), on);
        q.head = q.head.to(p(-2.5, HEAD_U + 2.5 + bob * 0.3), on);
        q.lead_hand = q.lead_hand.to(p(11.0, 50.0), on);
        q.rear_hand = q.rear_hand.to(p(22.0, 56.0), on);
        q.twist = 0.0;
        q.open = false;
    } else {
        // One fist straight up (RYUKA / GIOTTO), the shoulder coming round under it;
        // the other waits for it to pass, then comes down to the hip.
        let lift = ease(0.0, 0.5);
        q.lead_hand = q.lead_hand.to(p(36.0, 120.0 + bob), lift);
        q.rear_hand = q.rear_hand.to(p(8.0, 42.0), ease(0.14, 0.30));
        q.twist = lift;
    }
    q
}

/// Rei: heels together, open hands at thighs, bow about 30°, then blend back to Idle.
fn intro_pose(mut q: Pose, f: &Fighter) -> Pose {
    let ease = |from: f32, len: f32| {
        let k = ((f.t - from) / len).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let on = ease(0.15, 0.3) * (1.0 - ease(1.25, 0.3));
    // Standing tall to start from: feet under the hips, hands down.
    let mut tall = q;
    tall.hip = p(0.0, HIP_U + 4.0);
    tall.head = p(1.0, HEAD_U + 3.0);
    tall.lead_foot = p(10.0, 0.0);
    tall.rear_foot = p(-10.0, 0.0);
    tall.lead_hand = p(6.0, 48.0);
    tall.rear_hand = p(14.0, 46.0);
    tall.lead_heel = 0.0;
    tall.rear_heel = 0.0;
    let mut show = tall;
    // DRAKE opens either way, at random: the nunchaku and the beckon, or the salute.
    let intro = intro_now(f);
    // Those with an entrance nobody shares.
    let own = |show: &mut Pose, hip: P, head: P, near: P, far: P, feet: (f32, f32), open: bool| {
        (show.hip, show.head, show.lead_hand, show.rear_hand) = (hip, head, near, far);
        (show.lead_foot, show.rear_foot, show.open) = (p(feet.0, 0.0), p(feet.1, 0.0), open);
    };
    let named = match FIGHTERS[f.who].name {
        // Both fists brought down on the boards, twice.
        "GAMMA" => {
            let up = ((f.t - 0.45) * 8.0).sin().max(0.0);
            own(&mut show, p(-8.0, 44.0 + 4.0 * up), p(18.0 - 8.0 * up, 85.0 + 9.0 * up), p(30.0, 27.0 + 48.0 * up), p(42.0, 32.0 + 50.0 * up),
                (24.0, -24.0), false);
            true
        }
        // The arena's greeting: a fist to the heart, the other arm held out high to the crowd.
        "AURELIA" => {
            own(&mut show, p(0.0, HIP_U + 1.0), p(-1.0, HEAD_U + 2.0), p(17.0, 76.0), p(35.0, 117.0), (15.0, -14.0), true);
            true
        }
        // Dropped in from above: a hand to the boards, the head tilting as he looks them over.
        "WEBBER" => {
            let tilt = ((f.t - 0.4) * 5.0).sin();
            own(&mut show, p(-8.0, 30.0), p(14.0 + 2.0 * tilt, 68.0 + 2.0 * tilt), p(27.0, 12.0), p(2.0, 40.0), (20.0, -26.0), true);
            true
        }
        // A hand's breadth off the floor, fists at his sides, and set down again.
        "ZENITH" => {
            let float = 6.0 + (f.t * 5.0).sin();
            // (The legs drawn up under him: lifted whole, his head left the box he is hit in.)
            own(&mut show, p(0.0, HIP_U + 5.0), p(-2.0, HEAD_U + 4.0), p(5.0, 53.0), p(20.0, 56.0), (3.0, -6.0), false);
            (show.lead_foot.u, show.rear_foot.u) = (float, float + 2.0);
            (show.lead_heel, show.rear_heel) = (0.5, 0.6);
            true
        }
        // One arm flung out at the challenger: that one.
        "REGENT" => {
            own(&mut show, p(0.0, HIP_U + 3.0), p(-3.0, HEAD_U + 3.0), p(5.0, 53.0), p(48.0, 91.0), (14.0, -13.0), false);
            true
        }
        // Down into a long low lunge, one palm held out, the other hand drawn back.
        "GIOTTO" => {
            own(&mut show, p(-5.0, 36.0), p(6.0, 85.0), p(-15.0, 62.0), p(43.0, 78.0), (30.0, -30.0), true);
            true
        }
        _ => false,
    };
    match intro {
        _ if named => {}
        Intro::Pound => {
            // Two fists beaten on the chest, one after the other, the head back roaring.
            let beat = (f.t * 9.0).sin();
            show.lead_hand = p(16.0 + 9.0 * beat.max(0.0), 82.0);
            show.rear_hand = p(36.0 + 9.0 * (-beat).max(0.0), 92.0);
            show.head = p(-3.0, HEAD_U + 2.0);
            show.lead_foot = p(18.0, 0.0);
            show.rear_foot = p(-18.0, 0.0);
            show.hip.u -= 3.0;
        }
        Intro::Hips => {
            // Fists on the hips, chest out, and one slow nod. (Folded arms read, side on, as a guard.)
            let nod = (1.0 - ((f.t - 0.85) / 0.22).abs()).max(0.0);
            show.lead_hand = p(11.0, 50.0);
            show.rear_hand = p(-4.0, 54.0);
            show.head = p(-3.0 + 5.0 * nod, HEAD_U + 3.0 - 4.0 * nod);
            show.hip.f += 1.0;
        }
        Intro::Salute | Intro::Wai => {
            let nod = (1.0 - ((f.t - 0.8) / 0.25).abs()).max(0.0);
            let at = if intro == Intro::Salute { p(18.0, 84.0) } else { p(19.0, 90.0) };
            show.lead_hand = p(at.f - 4.0, at.u);
            show.rear_hand = p(at.f + 4.0, at.u + 1.0);
            show.head = p(1.0 + 6.0 * nod, HEAD_U + 3.0 - 4.0 * nod);
        }
        Intro::Beckon if f.t < 0.6 => {
            // First a flourish of the nunchaku at his side (drawn in `draw_sticks`).
            let a = f.t * 24.0;
            let sh = p(show.head.f + 2.0, show.head.u - 20.0);
            show.lead_hand = p(sh.f + 20.0 + 6.0 * a.cos(), sh.u - 2.0 + 5.0 * (2.0 * a).sin());
            show.rear_hand = p(16.0, 74.0);
            show.lead_foot = p(16.0, 0.0);
            show.rear_foot = p(-16.0, 0.0);
        }
        Intro::Beckon => {
            // Then side on, the far hand out palm up at the opponent, the fingers curling in twice.
            let curl = ((f.t - 0.7).max(0.0) * 9.0).sin().max(0.0) * (1.0 - ((f.t - 1.2) / 0.25).clamp(0.0, 1.0));
            show.rear_hand = p(40.0 - 3.0 * curl, 84.0 + 2.0 * curl);
            show.lead_hand = p(16.0, 80.0);
            show.head = p(3.0, HEAD_U);
            show.lead_foot = p(16.0, 0.0);
            show.rear_foot = p(-16.0, 0.0);
        }
        Intro::WarmUp => {
            let t = f.t;
            if t < 0.55 {
                // Palms pressed hard together before the chest, the shoulders squeezing.
                show.lead_hand = p(16.0, 86.0);
                show.rear_hand = p(23.0, 87.0);
                show.head = p(2.0, HEAD_U + 1.0);
            } else if t < 0.95 {
                // The neck rolled round, slow.
                let a = (t - 0.55) / 0.4 * std::f32::consts::TAU;
                show.lead_hand = p(10.0, 54.0);
                show.rear_hand = p(16.0, 52.0);
                show.head = p(2.0 + 3.0 * a.cos(), HEAD_U - 1.0 + 2.5 * a.sin());
            } else {
                // The knuckles cracked: one fist pressed into the other palm, and a twist.
                let crack = ((t - 0.95) * 14.0).sin().max(0.0);
                show.lead_hand = p(17.0 - 2.0 * crack, 82.0);
                show.rear_hand = p(24.0, 82.0 + 2.0 * crack);
                show.head = p(4.0, HEAD_U);
            }
        }
        Intro::Gloves => {
            // Two taps, a beat apart, then up into the guard.
            let tap = ((f.t - 0.3) * 8.0).sin().max(0.0) * (1.0 - ((f.t - 0.9) / 0.3).clamp(0.0, 1.0));
            show.lead_hand = p(20.0 - 3.0 * tap, 76.0);
            show.rear_hand = p(28.0 + 3.0 * tap - 10.0 * tap, 78.0);
            show.head = p(4.0, HEAD_U);
        }
        Intro::Limber | Intro::Bow => {
            // Shaking it out: up on the toes and down, the hands loose and flicking.
            let hop = (f.t * 11.0).sin();
            let flick = (f.t * 23.0).sin();
            show.hip.u -= 4.0 * hop.max(0.0);
            show.head.u -= 3.5 * hop.max(0.0);
            show.head.f += 2.0 * (f.t * 5.0).sin();
            show.lead_hand = p(12.0 + 6.0 * flick, 54.0 + 4.0 * flick);
            show.rear_hand = p(22.0 - 6.0 * flick, 52.0 - 4.0 * flick);
            show.lead_heel = 0.5 * (-hop).max(0.0);
            show.rear_heel = 0.5 * (-hop).max(0.0);
        }
    }
    q = tall.to(show, on);
    q.open = if named { show.open } else { matches!(intro, Intro::Wai | Intro::Beckon) || (intro == Intro::WarmUp && f.t < 0.55) };
    q
}

/// The bow before the round.
fn bow_pose(f: &Fighter) -> Pose {
    let ease = |from: f32, len: f32| {
        let k = ((f.t - from) / len).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let bow = ease(0.3, 0.42) * (1.0 - ease(1.0, 0.42));
    // standing tall: legs all but straight, the hips going back as
    // the torso tips forward
    let hip = p(-6.0 * bow, HIP_U + 5.5 - 1.5 * bow);
    let spine = HEAD_U - HIP_U + 1.0;
    let lean = 0.62 * bow; // about 35 degrees at the bottom
    let head = p(hip.f + spine * lean.sin() + 3.0 * bow, hip.u + spine * lean.cos() - 3.0 * bow);
    Pose {
        hip,
        head,
        // open hands at the sides of the thighs, sliding toward the knees
        lead_hand: p(3.0 + 12.0 * bow, 46.0 - 12.0 * bow),
        rear_hand: p(11.0 + 12.0 * bow, 44.0 - 12.0 * bow),
        lead_foot: p(6.0, 0.0),
        rear_foot: p(-6.0, 0.0),
        open: true,
        lead_heel: 0.0,
        rear_heel: 0.0,
        twist: 0.0,
    }
}

/// Lost.
fn defeat_pose(mut q: Pose, f: &Fighter) -> Pose {
    let fall = |from: f32, len: f32| {
        let k = ((f.t - from) / len).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let (hips, slump) = (fall(0.0, 0.55), fall(0.2, 0.8));
    let heave = (f.t * 2.4).sin() * slump;
    // How each goes down: hip, head, near and far hand, front and back foot (forward), hands open.
    let (hip, head, near, far, feet, open) = match FIGHTERS[f.who].name {
        // Head hanging, the hands on his thighs.
        "BRUTUS" => (p(-6.0, 30.5), p(19.0, 71.0), p(12.0, 34.0), p(26.0, 34.0), (22.0, -36.0), true),
        // An arm across the ribs, the other hand to the boards.
        "KESTREL" => (p(-4.0, 30.0), p(20.0, 75.0), p(16.0, 46.0), p(36.0, 7.0), (18.0, -34.0), true),
        // Cross-legged low, palms on his knees: beaten, and calm about it.
        "GIOTTO" => (p(-4.0, 30.5), p(5.0, 80.0), p(10.0, 38.0), p(24.0, 40.0), (20.0, -28.0), true),
        // Folded up small, holding his head.
        "WEBBER" => (p(-8.0, 29.0), p(18.0, 66.0), p(30.0, 48.0), p(37.0, 60.0), (20.0, -34.0), true),
        // Down on both knuckles.
        "GAMMA" => (p(-10.0, 34.0), p(27.0, 68.0), p(27.0, 9.0), p(42.0, 9.0), (20.0, -36.0), false),
        // One knee, one fist to the boards, the head still up.
        "ZENITH" => (p(-4.0, 31.0), p(9.0, 81.0), p(20.0, 40.0), p(34.0, 8.0), (20.0, -34.0), false),
        // Kneeling upright, the hands folded, the eyes down.
        "JADE" => (p(-4.0, 30.0), p(5.0, 80.0), p(11.0, 41.0), p(25.0, 47.0), (18.0, -32.0), true),
        // A hand still held out for what he has lost.
        "REGENT" => (p(-6.0, 30.0), p(15.0, 77.0), p(12.0, 50.0), p(50.0, 62.0), (20.0, -34.0), true),
        // Beating the boards.
        "KITE" => {
            let beat = (f.t * 6.0).sin().max(0.0) * slump;
            (p(-6.0, 30.0), p(26.0, 68.0), p(15.0, 32.0), p(38.0, 7.0 + 16.0 * beat), (18.0, -34.0), false)
        }
        // Leaning on her front knee with both hands.
        "AURELIA" => (p(-5.0, 31.0), p(20.0, 76.0), p(17.0, 38.0), p(34.0, 45.0), (24.0, -34.0), true),
        // The gloves hung between his knees, spent.
        "MACK" => (p(-6.0, 30.5), p(21.0, 69.0), p(20.0, 18.0), p(29.0, 16.0), (22.0, -34.0), false),
        // Bent over his ribs.
        "LANCER" => (p(-5.0, 31.0), p(23.0, 71.0), p(17.0, 45.0), p(25.0, 39.0), (21.0, -35.0), false),
        // DRAKE takes it on one knee, looking up, a hand on it.
        "DRAKE" => (p(-4.0, 31.0), p(7.0, 82.0), p(4.0, 34.0), p(27.0, 38.0), (22.0, -33.0), false),
        // A fist to the boards at his side, the head bowed.
        _ => (p(-4.0, 30.0), p(25.0, 72.0), p(-2.0, 18.0), p(28.0, 28.0), (22.0, -34.0), false),
    };
    q.hip = q.hip.to(hip, hips);
    q.head = q.head.to(p(head.f, head.u + heave * 0.8), slump);
    q.lead_foot = q.lead_foot.to(p(feet.0, 0.0), hips);
    q.rear_foot = q.rear_foot.to(p(feet.1, 3.0), hips);
    q.rear_heel = 0.9 * hips;
    q.lead_heel = 0.0;
    q.lead_hand = q.lead_hand.to(p(near.f, near.u + heave * 0.5), slump);
    q.rear_hand = q.rear_hand.to(far, slump);
    q.open = open && slump > 0.5;
    q
}

/// What is laid over any pose: the knees giving on landing, rage, DRAKE shaking off a blow, feinting and taunting, a
/// stumble and a stagger, the lead foot switched, and the spin of a jump.
fn finishing_touches(mut q: Pose, f: &Fighter, now: f32, idx: usize, low: bool) -> Pose {
    if f.land > 0.0 && !f.airborne()
        && matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block) {
        let k = 1.0 - (f.land / LAND_ABSORB).clamp(0.0, 1.0);
        let room = if low { 0.3 } else { 1.0 };
        // (The heavy sink deeper: BRUTUS and GAMMA half as far again as the light ones.)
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

    // Enraged (nearly out, and hitting harder for it): head down and forward, glaring over the fists,
    // which come up and in, and the shoulders heaving with each breath.
    if f.enraged() && f.health > 0 && matches!(f.act, Act::Idle | Act::Walk | Act::Block) && !f.airborne() && !low {
        let breath = (now * 3.6 + idx as f32).sin();
        // (Less of a lean on the move: walking, the crouching spider's weight went past his toes.)
        let glare = if f.act == Act::Walk { 1.0 } else { 5.0 };
        q.head = p(q.head.f + glare, q.head.u - 4.0 + 1.6 * breath);
        q.lead_hand = p(q.lead_hand.f + 3.0, q.lead_hand.u + 3.0 + 1.2 * breath);
        q.rear_hand = p(q.rear_hand.f + 2.0, q.rear_hand.u + 2.0 + 1.2 * breath);
        q.hip.u -= 2.0;
    }

    // Struck, DRAKE shakes it off: a quick shake of the head as he comes out of it (a third of a second).
    if formless(f.who) && f.act == Act::Idle && f.prev_act == Act::Hitstun && f.t < 0.35 {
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
    // The other foot forward: a high kick can switch lead legs, and the
    // roundhouse comes off the back one. (A walk is already on both; the bow
    // and the end of the round stand square.)
    let switched = match f.mv {
        MoveId::HighKick => f.alt_kick,
        MoveId::Roundhouse => true,
        _ => false,
    };
    let far_leads = f.far_leads ^ (f.act == Act::Attack && switched && !f.airborne());
    if far_leads && !f.airborne()
        && (matches!(f.act, Act::Idle | Act::Crouch | Act::Block | Act::Hitstun | Act::Attack)
            || f.act == Act::Walk && GAITS[f.who] == Gait::Shuffle) {
        std::mem::swap(&mut q.lead_foot, &mut q.rear_foot);
        std::mem::swap(&mut q.lead_heel, &mut q.rear_heel);
    }
    if f.act == Act::Air { q = spun(q, flip_of(f)); }
    q
}

/// Losing their footing (`Slip`), eased in and out over whatever they were doing.
fn slip_pose(q: &mut Pose, f: &Fighter) {
    use std::f32::consts::{PI, TAU};
    let k = (1.0 - f.stumble / f.slip.secs()).clamp(0.0, 1.0);
    let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let on = ease(k / 0.22) * ease((1.0 - k) / 0.28);
    // Both arms going round, half a turn apart, to keep the balance.
    let windmill = |q: &mut Pose, turns: f32, on: f32| {
        let a = k * TAU * turns;
        // (Out in front: over the head or behind the back an arm this short reads as a hand growing there.)
        q.lead_hand = q.lead_hand.to(p(q.head.f + 21.0 + 3.0 * a.cos(), q.head.u - 22.0 + 15.0 * a.sin()), on * on);
        q.rear_hand = q.rear_hand.to(p(q.head.f + 39.0 - 3.0 * a.cos(), q.head.u - 22.0 - 15.0 * a.sin()), on);
        q.open = on > 0.4;
    };
    match f.slip {
        Slip::Wobble => {
            let sway = (PI * k).sin();
            q.hip.f -= 7.0 * sway;
            q.hip.u -= 3.5 * sway;
            q.head.f += 5.0 * sway;
            q.head.u += 2.5 * sway;
            q.lead_hand.f -= 5.0 * sway;
            q.lead_hand.u += 6.0 * sway;
            q.rear_hand.f += 5.0 * sway;
            q.lead_foot.f -= 9.0 * sway;
            q.rear_foot.f += 6.0 * sway;
        }
        Slip::Trip => {
            // Down over the front foot by the middle, then up and a touch too far back.
            let pitch = (PI * (k / 0.7).min(1.0)).sin();
            let over = (PI * ((k - 0.7) / 0.3).clamp(0.0, 1.0)).sin();
            q.hip.f += 4.0 * pitch;
            q.hip.u -= 8.0 * pitch;
            q.head.f += 18.0 * pitch - 5.0 * over;
            q.head.u -= 16.0 * pitch;
            q.lead_foot = q.lead_foot.to(p(22.0 + 9.0 * pitch, 0.0), on);
            // The foot that caught trails, toes up.
            q.rear_foot = q.rear_foot.to(p(-18.0, 15.0 * (PI * (k / 0.45).min(1.0)).sin()), on);
            q.rear_heel += 0.5 * pitch;
            windmill(q, 1.5, on);
        }
        Slip::Topple => {
            let teeter = (k * TAU * 1.5).sin() * (1.0 - k);
            q.hip.f += 3.0 * on;
            q.head.f += 11.0 * on + 5.0 * teeter;
            q.head.u -= 4.0 * on;
            q.lead_foot = q.lead_foot.to(p(20.0, 0.0), on);
            q.rear_foot = q.rear_foot.to(p(-14.0, 9.0), on);
            q.lead_heel += 0.35 * on;
            windmill(q, 2.0, on);
        }
        Slip::Hop => {
            let hop = 7.0 * (k * PI * 3.0).sin().abs() * on;
            for j in [&mut q.hip, &mut q.head, &mut q.rear_foot] { j.u += hop; }
            q.rear_foot.f = q.rear_foot.f + (q.hip.f - 2.0 - q.rear_foot.f) * on;
            let shin = p(q.hip.f + 20.0, q.hip.u - 20.0);
            q.lead_foot = q.lead_foot.to(shin, on);
            q.lead_hand = q.lead_hand.to(p(shin.f + 1.0, shin.u + 13.0), on);
            q.rear_hand = q.rear_hand.to(p(shin.f + 7.0, shin.u + 21.0), on);
            q.head.f += 5.0 * on;
            q.head.u -= 5.0 * on;
            q.open = on > 0.4;
        }
        Slip::Skid => {
            q.lead_foot = q.lead_foot.to(p(38.0, 0.0), on);
            q.rear_foot = q.rear_foot.to(p(-35.0, 0.0), on);
            q.hip.u -= 15.0 * on;
            q.head.u -= 14.0 * on;
            q.head.f += 4.0 * (k * TAU * 2.0).sin() * on;
            let flap = 6.0 * (k * TAU * 3.0).sin();
            q.lead_hand = q.lead_hand.to(p(q.hip.f + 14.0, q.hip.u + 25.0 + flap), on);
            q.rear_hand = q.rear_hand.to(p(q.hip.f + 36.0, q.hip.u + 36.0 - flap), on);
            q.open = on > 0.4;
        }
    }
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
        Build::Turtle | Build::Ganger => {
            hands(p(head.f + 11.0, head.u - 30.0), p(head.f + 34.0 - 5.0 * beat.max(0.0), head.u - 22.0 + 5.0 * beat));
            q.open = on > 0.5;
        }
        // Beating the chest.
        Build::Giant => hands(p(head.f + 10.0 + 4.0 * beat, head.u - 38.0), p(head.f + 25.0 - 4.0 * beat, head.u - 23.0)),
        // The tiger's claws drawn round one another.
        Build::Tunic => hands(p(head.f + 17.0 + 8.0 * beat, head.u - 31.0), p(head.f + 31.0 - 6.0 * beat, head.u - 16.0)),
        // Dust flicked off the shoulder.
        Build::Uniform | Build::Caped => {
            hands(p(hip.f + 9.0, hip.u + 12.0), p(head.f + 19.0 + 4.0 * beat, head.u - 22.0));
            q.head.f -= 2.0 * on;
        }
        // Shaking out the wrists.
        Build::Duelist => hands(p(hip.f + 15.0, hip.u + 14.0 + 4.0 * beat), p(hip.f + 30.0, hip.u + 16.0 - 4.0 * beat)),
        // Right down by the boards and up.
        Build::Spider => {
            q.hip.u -= 7.0 * on;
            q.head.u -= 8.0 * on;
        }
        _ => {}
    }
}

/// How a fighter opens the round, before the guard comes up.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Intro {
    /// The martial artists bow (rei).
    Bow,
    /// The heavyweights beat their chests.
    Pound,
    /// The officer and the boss stand with their fists on their hips and nod.
    Hips,
    /// Everyone else shakes it out on their toes.
    Limber,
    /// Kung fu: fist into palm before the chest, and a nod over it.
    Salute,
    /// Muay Thai: palms together under the chin, the head bowed to them (the wai).
    Wai,
    /// A boxer taps the gloves together, twice, and brings them up.
    Gloves,
    /// The lead hand held out palm up, the fingers curling twice: come on.
    Beckon,
    /// DRAKE's warm-up from Way of the Dragon: palms pressed together, the neck rolled, the knuckles cracked.
    WarmUp,
}

pub(crate) fn intro_of(who: usize) -> Intro {
    match ARTS[who] {
        Art::HungGar | Art::WingChun => return Intro::Salute,
        Art::MuayThai => return Intro::Wai,
        Art::Boxing => return Intro::Gloves,
        Art::JeetKuneDo => return Intro::Beckon,
        // Taekwondo bows as karate does.
        Art::Taekwondo => return Intro::Bow,
        _ => {}
    }
    match FIGHTERS[who].build {
        Build::Gi | Build::Tunic => Intro::Bow,
        // (Limbering up before the duel, as both men do in the Colosseum.)
        Build::Duelist => Intro::WarmUp,
        Build::Bare | Build::Giant | Build::Gladiator => Intro::Pound,
        Build::Uniform | Build::Caped => Intro::Hips,
        _ => Intro::Limber,
    }
}

/// The acrobats: everyone but the chargers, the giant and the flier.
pub(crate) fn nimble(f: &Fighter) -> bool {
    let a = f.arch();
    !f.flies() && a.special != Special::BullRush && a.build != Build::Giant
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

#[cfg(test)]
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
    // Both legs hang from one pelvis: the far hip is just behind the near
    // one, not out at the back of the body.
    let (hip_lead, _) = socket(hip, 4.5 * z, 0.0);
    let (_, hip_rear) = socket(hip, 1.5 * z, 0.0);

    // Apply parallax to far-limb targets to preserve bone lengths; far feet rise toward the horizon.
    let hand_back = |v: V| V(v.0 - rig.fwd * 3.0 * z, v.1 + z);
    let foot_back = |v: V| V(v.0 - rig.fwd * 3.5 * z, v.1 - 1.5 * z);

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

    let (knee_lead, ankle_lead) = leg_at(hip_lead, rig.at(q.lead_foot));
    let (knee_rear, ankle_rear) = leg_at(hip_rear, foot_back(rig.at(q.rear_foot)));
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
