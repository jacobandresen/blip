//! How a fighter's temper shows on a body that stands or walks: out of breath the shoulders heave and the fists sink, hurting they hold
//! what hurts, fired up they lean in behind their fists, afraid they shrink away behind them.

use super::*;

/// What each does with what hurts: a hand pressed to the ribs, or the weight taken off the front leg.
fn holds_ribs(who: usize) -> bool { matches!(FIGHTERS[who].name, "BRUTUS" | "JADE" | "AURELIA" | "MACK" | "LANCER") }

/// The breath of somebody winded, -1 out to 1 in, about one a second.
fn pant(now: f32, idx: usize) -> f32 { (now * 6.0 + idx as f32 * 2.0).sin() }

pub(super) fn bear(q: &mut Pose, f: &Fighter, now: f32, idx: usize) {
    // (A walk carries less of it: leaning, a croucher's weight went past the toes.)
    let much = match f.act { Act::Idle => 1.0, Act::Block => 0.6, Act::Walk => 0.15, _ => return };
    // The proud show less of what is wrong with them, the loose ones more.
    let shown = much * supple(f.who).slack.clamp(0.55, 1.1);
    let [winded, hurting, fired, scared] = f.bearing;
    // Nearly out they hit harder (`RAGE`), and whoever is not afraid shows it.
    let fired = much * if f.enraged() { fired.max(1.0 - scared) } else { fired };

    let (k, breath) = (winded * shown, pant(now, idx));
    q.hip.u -= 3.0 * k;
    q.head = p(q.head.f + 9.0 * k, q.head.u - (8.0 - 3.5 * breath) * k);
    q.lead_hand.u -= (15.0 - 4.0 * breath) * k;
    q.rear_hand = p(q.rear_hand.f - 8.0 * k, q.rear_hand.u - (21.0 - 4.0 * breath) * k);

    let k = hurting * shown;
    if holds_ribs(f.who) {
        q.head = p(q.head.f + 8.0 * k, q.head.u - 7.0 * k);
        q.lead_hand = q.lead_hand.to(p(q.hip.f + 8.0, q.hip.u + 16.0), k.min(1.0));
    } else {
        q.hip = p(q.hip.f - 8.0 * k, q.hip.u - 2.0 * k);
        q.head = p(q.head.f - 1.0 * k, q.head.u - 6.0 * k);
        q.lead_foot.f -= 9.0 * k;
        q.lead_hand = p(q.lead_hand.f - 2.0 * k, q.lead_hand.u - 12.0 * k);
        q.rear_hand = p(q.rear_hand.f - 6.0 * k, q.rear_hand.u - 9.0 * k);
    }

    // Head down and forward, glaring over the fists, which come up and in.
    let heave = (now * 3.6 + idx as f32).sin();
    q.hip = p(q.hip.f + 2.0 * fired, q.hip.u - 3.0 * fired);
    q.head = p(q.head.f + 9.0 * fired, q.head.u - (5.0 - 1.6 * heave) * fired);
    q.lead_hand = p(q.lead_hand.f + 5.0 * fired, q.lead_hand.u + (6.0 + 1.5 * heave) * fired);
    q.rear_hand = p(q.rear_hand.f + 3.0 * fired, q.rear_hand.u + (5.0 + 1.5 * heave) * fired);

    // Back on the rear leg, chin in, both fists up before the face, and not quite still.
    let (k, shake) = (scared * shown, (now * 47.0).sin() * 0.7);
    q.hip = p(q.hip.f - 7.0 * k, q.hip.u - 4.0 * k);
    q.head = p(q.head.f - 13.0 * k + shake * k, q.head.u - 7.0 * k);
    // (Four fifths of the way: the rest is how each of them holds their hands.)
    q.lead_hand = q.lead_hand.to(p(q.head.f + 15.0 + shake, q.head.u - 23.0), 0.8 * k);
    q.rear_hand = q.rear_hand.to(p(q.head.f + 23.0 - shake, q.head.u - 15.0), 0.8 * k);
}

/// How far the head hangs with it, radians.
pub(super) fn nod(f: &Fighter, now: f32, idx: usize) -> f32 {
    let [winded, hurting, fired, scared] = f.bearing;
    let shown = supple(f.who).slack.clamp(0.55, 1.1);
    shown * (winded * (0.30 - 0.10 * pant(now, idx)) + 0.28 * hurting + 0.10 * scared).min(0.5) + 0.16 * fired
}

/// The face that goes with it, and how much of it: the mouth open for air or in fear, the teeth gritted in pain or anger.
pub(super) fn face(f: &Fighter, now: f32, idx: usize) -> (Mood, f32) {
    let [winded, hurting, fired, scared] = f.bearing;
    let gasp = winded * (0.25 + 0.2 * pant(now, idx));
    let grit = (0.5 * hurting).max(0.4 * fired);
    let gape = gasp.max(0.35 * scared);
    if gape > grit { (Mood::Shout, gape) } else if grit > 0.0 { (Mood::Hurt, grit) } else { (Mood::Calm, 0.0) }
}
