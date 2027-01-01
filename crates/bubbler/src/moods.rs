//! What makes the plushies seem alive beyond their patrols: the cheeky ones tease a dragon and scamper off, though
//! never far, and now and then a flock meets up and throws a party, jumping up and down until it is over or one of
//! them is caught, when the rest gasp and scatter.

use super::*;

/// How near (px) a dragon must be to be teased: in sight, and not yet on top of the plushie.
const TEASE_NEAR: f32 = 64.0;
const TEASE_FAR: f32 = 190.0;
/// A tease stands still this long (seconds): the opening a child needs to blow a bubble at it.
const TEASE_SECS: f32 = 1.1;
/// A scamper's length (px), about four and a half tiles, and its speed: 0.65 of the dragon's, so it is always caught up.
const SCAMPER: f32 = 110.0;
const SCAMPER_V: f32 = 92.0;
/// Teases in a row before it goes back to its own business.
const TEASES: u8 = 3;

/// Some doze off with every dragon this far away (px), and wake with a start when one comes within NAP_WAKE.
const NAP_ALONE: f32 = 210.0;
const NAP_WAKE: f32 = 80.0;
/// A nap begins about once in this many seconds of being free and alone.
const NAP_EVERY: f32 = 9.0;
/// A friend in a bubble is reached for from this far to either side (px).
const WORRY_REACH: f32 = 70.0;

const GUESTS: std::ops::RangeInclusive<usize> = 3..=5;
/// Guests come from this far off (px across, down or up), and the party starts without the ones still on their way.
const PARTY_REACH: (f32, f32) = (260.0, 150.0);
const MEET_SECS: f32 = 7.0;
const PARTY_SECS: f32 = 4.5;
/// Room for each dancer (px; a plushie is drawn 31 across), and the beat they jump to: 200 px/s up is a hop of 21 px,
/// under the next platform.
const ELBOW_ROOM: f32 = 33.0;
const BEAT: f32 = 0.5;
const PARTY_HOP: f32 = 200.0;

/// The round's party: none while `on` is false, with `cd` seconds to the next; else meeting up, then dancing.
#[derive(Clone, Copy)]
pub(super) struct Party {
    cd: f32,
    pub(super) on: bool,
    pub(super) dancing: bool,
    t: f32,
    guests: usize,
    /// The middle of the dance floor.
    pub(super) spot: (f32, f32),
}

impl Party {
    pub(super) fn new() -> Self { Self { cd: 3.5, on: false, dancing: false, t: 0.0, guests: 0, spot: (0.0, 0.0) } }
}

/// About two in five are born cheeky; ghosts float above such things.
fn cheeky(e: &Enemy) -> bool { e.kind != Kind::Ghost && (e.seed * 7.3) as i32 % 5 < 2 }

/// Free to start something: calm, settled on flat ground (or a ghost), and not busy with anything else.
fn idle(e: &Enemy) -> bool {
    e.active && !e.angry && e.pop_in >= 1.0 && e.social == Social::None && e.crouch <= 0.0 && e.windup <= 0.0
        && (e.kind == Kind::Ghost || (e.on_ground && e.slope == 0.0))
}

/// Would come to a party or join a gang: free, or only napping or playing about.
pub(super) fn invitable(e: &Enemy) -> bool {
    matches!(e.social, Social::Nap | Social::Play) && idle(&Enemy { social: Social::None, ..*e }) || idle(e)
}

fn floor_ahead(g: &Game, e: &Enemy, dir: f32, px: f32) -> bool {
    let x = e.x + E_W * 0.5 + dir * px;
    x > TILE + 4.0 && x < WIN_W as f32 - TILE - 4.0 && g.floor_at(x, x + 1.0, e.y + E_H)
}

/// Plays the sound `pick` names; none in the tests, which have no sound device.
pub(super) fn play(sfx: Option<&Sounds>, pick: impl Fn(&Sounds) -> &blip::BlipSound, volume: f32) {
    if let Some(s) = sfx { play_sfx_volume(pick(s), volume); }
}

/// A plushie's voice, one at a time.
fn voice(g: &mut Game, sfx: Option<&Sounds>, volume: f32) {
    if g.social_sfx_cd <= 0.0 {
        play(sfx, |s| &s.giggle, volume);
        g.social_sfx_cd = 0.5;
    }
}

fn run_away(e: &mut Enemy, from_x: f32) {
    e.social = Social::Scamper;
    e.social_t = 1.6;
    e.social_partner = (e.x, e.y);
    e.dir = if from_x > e.x + E_W * 0.5 { -1.0 } else { 1.0 };
}

fn back_to_business(e: &mut Enemy, rest: f32) {
    e.social = Social::None;
    e.social_t = 0.0;
    e.social_cd = rest;
    e.teases = 0;
}

/// One plushie's moment, if it is having one (or starts to tease a dragon): true when it acted on it this step.
pub(super) fn act(g: &mut Game, e: &mut Enemy, dt: f32, target: Option<(f32, f32)>, sfx: Option<&Sounds>) -> bool {
    if e.part != gang::Part::None {
        gang::act(g, e, dt, sfx);
        if e.kind == Kind::Ghost { (e.x, e.y) = (e.x + e.vx * dt, e.y + e.vy * dt); } else { step_body(g, e, dt); }
        return true;
    }
    let (ex, ey) = (e.x + E_W * 0.5, e.y + E_H * 0.5);
    if idle(e) && cheeky(e) && e.social_cd <= 0.0 {
        if let Some((px, py)) = target {
            let (dx, dy) = (px - ex, py - ey);
            if (TEASE_NEAR..TEASE_FAR).contains(&dx.abs()) && dy.abs() < 40.0 && floor_ahead(g, e, -dx.signum(), 30.0) {
                e.social = Social::Tease;
                e.social_t = TEASE_SECS;
                e.teases = 1;
                blip::bot::add("teases", 1.0);
                voice(g, sfx, 0.5);
            }
        }
    }
    if idle(e) && e.kind != Kind::Ghost && e.social_cd <= 0.0 {
        let away = target.map_or(f32::MAX, |(px, py)| (px - ex).hypot(py - ey));
        let friend = g.bubbles.iter().find(|b| b.active && b.trapped.is_some() && b.y < ey && (b.x - ex).abs() < WORRY_REACH);
        if let Some(b) = friend.filter(|_| away > TEASE_NEAR) {
            e.social = Social::Worry;
            e.social_t = 1.4;
            e.social_partner = (b.x, b.y);
            e.dir = if b.x >= ex { 1.0 } else { -1.0 };
            blip::bot::add("worries", 1.0);
        } else if away > NAP_ALONE && !cheeky(e) && blip::rand_range_f32(0.0, 1.0) < dt / NAP_EVERY {
            e.social = Social::Nap;
            e.social_t = blip::rand_range_f32(4.0, 7.0);
            blip::bot::add("naps", 1.0);
        }
    }
    match e.social {
        Social::None | Social::Play | Social::Squabble => return false,
        Social::Tease => {
            e.social_t -= dt;
            e.vx = 0.0;
            if let Some((px, _)) = target { e.dir = if px > ex { 1.0 } else { -1.0 }; }
            let close = target.is_some_and(|(px, py)| (px - ex).abs() < TEASE_NEAR && (py - ey).abs() < 40.0);
            if e.social_t <= 0.0 || (close && e.social_t < TEASE_SECS * 0.55) { run_away(e, target.map_or(ex, |t| t.0)); }
        }
        Social::Scamper => {
            e.social_t -= dt;
            e.vx = e.dir * SCAMPER_V;
            let far = (e.x - e.social_partner.0).abs() >= SCAMPER;
            let stuck = e.on_ground && !floor_ahead(g, e, e.dir, E_W * 0.5 + 4.0);
            if far || stuck || e.social_t <= 0.0 {
                e.vx = 0.0;
                // Not too far: it turns round to see whether it is being chased, and perhaps teases again.
                if let Some((px, _)) = target.filter(|_| e.teases > 0 && e.teases < TEASES && !e.angry) {
                    e.dir = if px > ex { 1.0 } else { -1.0 };
                    e.social = Social::Tease;
                    e.social_t = TEASE_SECS;
                    e.teases += 1;
                    voice(g, sfx, 0.4);
                } else {
                    back_to_business(e, blip::rand_range_f32(5.0, 9.0));
                }
            }
        }
        Social::Gasp => {
            e.social_t -= dt;
            e.vx = 0.0;
            if e.social_t <= 0.0 { run_away(e, target.map_or(ex, |t| t.0)); }
        }
        Social::Nap => {
            e.social_t -= dt;
            e.vx = 0.0;
            if target.is_some_and(|(px, py)| (px - ex).hypot(py - ey) < NAP_WAKE) {
                e.social = Social::Gasp;
                e.social_t = 0.7;
            } else if e.social_t <= 0.0 {
                back_to_business(e, blip::rand_range_f32(6.0, 12.0));
            }
        }
        Social::Worry | Social::Cheer | Social::Sulk => {
            let was_worry = e.social == Social::Worry;
            e.social_t -= dt;
            e.vx = 0.0;
            if e.social_t <= 0.0 {
                // After worrying over a trapped friend, turn determinedly toward the dragon.
                if was_worry && blip::ai_level() != blip::AiLevel::Chill {
                    if let Some((px, _)) = target {
                        e.dir = if px > ex { 1.0 } else { -1.0 };
                        e.glint = 0.9;
                    }
                }
                back_to_business(e, blip::rand_range_f32(3.0, 6.0));
            }
        }
        Social::Meet => go_to_party(g, e, dt),
        Social::Dance => {
            e.social_t += dt;
            e.vx = 0.0;
            if e.kind == Kind::Ghost {
                e.vy = 0.0;
                e.y = e.social_partner.1 - 16.0 - ((e.social_t / BEAT) * std::f32::consts::PI).sin().abs() * 9.0;
            } else if e.on_ground && e.social_t >= BEAT {
                e.social_t -= BEAT;
                e.vy = -PARTY_HOP;
                e.on_ground = false;
            }
        }
        Social::Whisper | Social::Sneak | Social::Whistle | Social::Rush => back_to_business(e, 1.0),
    }
    if e.kind != Kind::Ghost && step_body(g, e, dt) && e.social == Social::Scamper { e.social_t = 0.0; }
    true
}

/// On the way to its place on the dance floor: along the platform, off a ledge down to it, or hopping up to it.
fn go_to_party(g: &Game, e: &mut Enemy, dt: f32) {
    let (dx, dy) = (e.social_partner.0 - e.x, e.social_partner.1 - e.y);
    if e.kind == Kind::Ghost {
        let (dy, k) = (dy - 16.0, (3.0 * dt).min(1.0));
        e.x += dx.clamp(-40.0, 40.0) * k;
        e.y += dy.clamp(-40.0, 40.0) * k;
        e.vx = 0.0;
        e.vy = 0.0;
        if dx.abs() > 4.0 { e.dir = dx.signum(); }
        return;
    }
    if !e.on_ground { return; }
    e.jump_cd -= dt;
    if spring(e, dt) {
    } else if dy < -8.0 && dx.abs() < 60.0 && e.jump_cd <= 0.0 {
        e.crouch = JUMP_TELL;
        e.jump_cd = 1.2;
        e.leap = (dx.clamp(-60.0, 60.0), -JUMP_V);
    } else if dy > 8.0 {
        // Above it: off the nearer end of this platform, not to a stop right over its place.
        let edge = |dir: f32| (1..=14).find(|k| !floor_ahead(g, e, dir, *k as f32 * 12.0)).filter(|k| {
            let x = e.x + E_W * 0.5 + dir * *k as f32 * 12.0;
            (TILE + 4.0..WIN_W as f32 - TILE - 4.0).contains(&x)
        }).unwrap_or(99);
        let (left, right) = (edge(-1.0), edge(1.0));
        e.dir = if left == right { dx.signum() } else if left < right { -1.0 } else { 1.0 };
        e.vx = e.dir * 74.0;
    } else if dx.abs() > 3.0 {
        e.dir = dx.signum();
        e.vx = e.dir * 74.0;
    } else {
        e.vx = 0.0;
    }
}

fn arrived(e: &Enemy) -> bool {
    let (dx, dy) = (e.social_partner.0 - e.x, e.social_partner.1 - e.y);
    dx.abs() < 8.0 && if e.kind == Kind::Ghost { (dy - 16.0).abs() < 12.0 } else { e.on_ground && dy.abs() < 4.0 }
}

/// The flock's plans: pick a time and a place, wait for the guests, dance, and go home.
pub(super) fn party(g: &mut Game, dt: f32, sfx: Option<&Sounds>) {
    if g.hurry {
        g.party = Party::new();
        return;
    }
    if !g.party.on {
        if g.gang.plan.is_some() { return; }
        g.party.cd -= dt;
        if g.party.cd <= 0.0 && !invite(g) { g.party.cd = 1.0; }
        return;
    }
    g.party.t += dt;
    let mood = if g.party.dancing { Social::Dance } else { Social::Meet };
    let here = g.enemies.iter().filter(|e| e.active && e.social == mood).count();
    if !g.party.dancing {
        let ready = g.enemies.iter().filter(|e| e.active && e.social == Social::Meet && arrived(e)).count();
        if ready < here.max(1) && g.party.t < MEET_SECS { return; }
        if ready < *GUESTS.start() { return party_over(g, 3.0); }
        for e in g.enemies.iter_mut().filter(|e| e.social == Social::Meet) {
            if arrived(e) {
                e.social = Social::Dance;
                e.crouch = 0.0;
                // The hop runs along the line like a wave.
                e.social_t = -((e.social_partner.0 - g.party.spot.0) / ELBOW_ROOM + 2.0) * 0.09;
            } else {
                back_to_business(e, 2.0);
            }
        }
        g.party = Party { dancing: true, t: 0.0, guests: ready, ..g.party };
        blip::bot::add("parties", 1.0);
        play(sfx, |s| &s.cuddle, 0.6);
        return;
    }
    if here < g.party.guests {
        // One of them was caught in the middle of a song!
        for e in g.enemies.iter_mut().filter(|e| e.social == Social::Dance) {
            e.social = Social::Gasp;
            e.social_t = 0.6 + (e.seed * 0.37).fract() * 0.3;
            e.teases = 0;
        }
        play(sfx, |s| &s.moan, 0.5);
        blip::bot::add("parties_caught", 1.0);
        return party_over(g, 14.0);
    }
    let beat = |t: f32| (t / (BEAT * 2.0)).floor();
    if beat(g.party.t) != beat(g.party.t - dt) {
        let k = beat(g.party.t) as usize;
        let (x, y) = (g.party.spot.0 + E_W * 0.5 + [-30.0, 26.0, 0.0][k % 3], g.party.spot.1 - 26.0);
        let c = [(255, 150, 200), (255, 226, 120), (150, 220, 255), (170, 240, 170)][k % 4];
        g.burst(x, y, 7, col(c, 0.95), 70.0, true);
        play(sfx, |s| if k.is_multiple_of(2) { &s.hop } else { &s.giggle }, 0.3);
    }
    if g.party.t >= PARTY_SECS { party_over(g, 12.0); }
}

/// Everyone goes home; the next party is `rest` seconds off at the least.
fn party_over(g: &mut Game, rest: f32) {
    for e in g.enemies.iter_mut().filter(|e| matches!(e.social, Social::Meet | Social::Dance)) {
        back_to_business(e, blip::rand_range_f32(3.0, 6.0));
        if e.kind == Kind::Ghost { (e.vx, e.vy) = (e.dir * 62.0, -62.0); }
    }
    g.party = Party { cd: rest + blip::rand_range_f32(0.0, 8.0), ..Party::new() };
}

/// The guests by index, and the two points `invite` picks with them.
type Flock = (Vec<usize>, (f32, f32), (f32, f32));

/// Call a party where the most plushies are near one on a wide enough floor; whether one was called.
fn invite(g: &mut Game) -> bool {
    let mut best: Option<Flock> = None;
    for host in g.enemies.iter().filter(|e| invitable(e) && e.kind != Kind::Ghost) {
        let mut near: Vec<usize> = (0..g.enemies.len()).filter(|&j| {
            let e = &g.enemies[j];
            invitable(e) && (e.x - host.x).abs() < PARTY_REACH.0 && (e.y - host.y).abs() < PARTY_REACH.1
        }).collect();
        // A climb or a drop costs a guest more time than the same way along the floor.
        let off = |&j: &usize| (g.enemies[j].x - host.x).hypot((g.enemies[j].y - host.y) * 2.0);
        near.sort_by(|a, b| off(a).total_cmp(&off(b)));
        near.truncate(*GUESTS.end());
        // The floor either side of the host, as far as the party could need.
        let reach = |dir: f32| (1..=10).take_while(|k| floor_ahead(g, host, dir, *k as f32 * 12.0)).count() as f32 * 12.0;
        let (left, right) = (reach(-1.0), reach(1.0));
        near.truncate(((left + right) / ELBOW_ROOM) as usize + 1);
        if near.len() >= *GUESTS.start() && best.as_ref().is_none_or(|(b, ..)| near.len() > b.len()) {
            best = Some((near, (host.x, host.y), (left, right)));
        }
    }
    let Some((mut guests, (x, y), (left, right))) = best else { return false };
    let half = (guests.len() - 1) as f32 * ELBOW_ROOM * 0.5;
    let mid = if left + right <= half * 2.0 { x + (right - left) * 0.5 } else { x.clamp(x - left + half, x + right - half) };
    // Places from left to right as they stand, so nobody crosses over.
    guests.sort_by(|a, b| g.enemies[*a].x.total_cmp(&g.enemies[*b].x));
    for (k, &j) in guests.iter().enumerate() {
        let e = &mut g.enemies[j];
        e.social = Social::Meet;
        e.teases = 0;
        e.social_partner = (mid - half + k as f32 * ELBOW_ROOM, y);
    }
    g.party = Party { on: true, dancing: false, t: 0.0, guests: guests.len(), cd: 0.0, spot: (mid, y) };
    true
}
