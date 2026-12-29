//! The swirls: ships that fly in along a path in line, gather round the middle, then dive outwards one or a few at a
//! time. A diver glows and wobbles before it goes. Near the end of a wave the last of them slip away.

use blip::{angle_diff, lerp, smoothstep01};

use super::levels::Path;
use super::ring::{rush, size, xy};
use super::*;

pub const ENTER_SECS: f32 = 3.9;
/// Beats between two ships of a swirl (mirrored, two leave at once, half as often), and between two swirls.
const IN_LINE: f32 = 0.25;
const SWIRL_EVERY: f32 = 6.0;
const JOIN_SECS: f32 = 0.6;
/// A diver glows for two beats and leaves on the third, 0.88 s at the fastest tempo: long enough to see (0.25 s) and to
/// fly a quarter of the ring (0.5 s) at least.
pub const TELL_BEATS: f32 = 2.0;
pub const DIVE_SECS: f32 = 2.5;
pub const FOE_R: f32 = 15.0;
/// Seconds after the last swirl arrived when the ones left start to slip away.
const LEAVE_AFTER: f32 = 17.0;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Fly {
    Enter { path: Path, from: f32, way: f32 },
    Join { from: (f32, f32) },
    Form,
    Tell,
    Dive { from: (f32, f32), turn: f32 },
    /// Back into the dark, for good.
    Leave { from: (f32, f32) },
}

#[derive(Copy, Clone, Debug)]
pub struct Foe {
    pub kind: usize,
    pub swirl: usize,
    pub slot: usize,
    pub fly: Fly,
    pub t: f32,
    /// Where it is (angle, depth) and where it heads on screen, radians.
    pub a: f32,
    pub d: f32,
    pub heading: f32,
    pub fired: bool,
}

/// A swirl of this wave: how many came, are left to come down and have been shot.
#[derive(Copy, Clone, Default, Debug)]
pub struct Swirl { pub out: i32, pub shot: i32, pub settled: bool, pub paid: bool }

/// Where a ship `u` (0 to 1) of the way along `path` is. Every path stays inside depth 0.76 but the start of an
/// `Edge`, which comes in from outside, on the far side from the ships.
pub fn along(path: Path, from: f32, way: f32, u: f32) -> (f32, f32) {
    let pi = std::f32::consts::PI;
    match path {
        Path::Spiral => (from + way * u * 2.4 * pi, 0.06 + 0.66 * (pi * u).sin().max(0.0).powf(0.8) + 0.10 * u),
        Path::Loop => {
            // Straight out, a loop the loop, and back down.
            let (x, y) = if u < 0.3 { (lerp(0.05, 0.50, smoothstep01(u / 0.3)), 0.0) }
                else if u < 0.75 { let k = (u - 0.3) / 0.45 * TAU; (0.50 + 0.2 * k.sin(), way * 0.2 * (1.0 - k.cos())) }
                else { (lerp(0.50, 0.16, smoothstep01((u - 0.75) / 0.25)), 0.0) };
            (from + y.atan2(x), x.hypot(y))
        }
        Path::Eight => {
            let k = u * TAU;
            (from + way * 1.25 * k.sin(), 0.14 + 0.56 * (k * 0.5).sin().abs().powf(0.9))
        }
        Path::Edge => (from + way * u * 1.9 * pi, lerp(1.32, 0.16, smoothstep01((u * 1.15).min(1.0)).powf(0.6))),
    }
}

/// A slot in the gathering round the middle: two rings that turn together and breathe.
pub fn gathering(slot: usize, t: f32) -> (f32, f32) {
    let a = t * 0.6 + slot as f32 / PER_WAVE as f32 * TAU;
    (a, 0.15 + 0.075 * (slot % 2) as f32 + 0.035 * (t * 1.3).sin())
}

fn unit(a: f32, d: f32) -> (f32, f32) { (a.cos() * d, a.sin() * d) }
fn polar(p: (f32, f32)) -> (f32, f32) { (p.1.atan2(p.0), p.0.hypot(p.1)) }

impl Foe {
    /// Where it will be `ahead` seconds from now if it keeps to its path, with the gathering's clock at `clock`.
    pub fn at(&self, ahead: f32, clock: f32, speed: f32) -> (f32, f32) {
        let t = self.t + ahead * speed;
        match self.fly {
            Fly::Enter { path, from, way } => along(path, from, way, (t / ENTER_SECS).clamp(0.0, 1.0)),
            Fly::Join { from } => {
                let (a, d) = gathering(self.slot, clock + ahead);
                let (p, k) = (unit(a, d), smoothstep01(t / JOIN_SECS));
                polar((lerp(from.0, p.0, k), lerp(from.1, p.1, k)))
            }
            Fly::Form => gathering(self.slot, clock + ahead),
            Fly::Tell => { let (a, d) = gathering(self.slot, clock + ahead); (a, d + 0.02 * (t * 34.0).sin()) }
            Fly::Dive { from, turn } => {
                let k = t / DIVE_SECS;
                (from.0 + turn * smoothstep01(k * 1.2) + 0.28 * (k * TAU).sin() * turn.signum(), from.1 + (1.35 - from.1) * k.powf(1.6))
            }
            Fly::Leave { from } => (from.0 + t, from.1 * (1.0 - t).max(0.0)),
        }
    }

    /// On its way in but not yet on screen.
    pub fn waiting(&self) -> bool { matches!(self.fly, Fly::Enter { .. }) && self.t < 0.0 }

    pub fn settled(&self) -> bool { matches!(self.fly, Fly::Form | Fly::Tell | Fly::Dive { .. } | Fly::Leave { .. }) }

    pub fn radius(&self) -> f32 { FOE_R * size(self.d) }

    fn begin(&mut self, fly: Fly) { self.fly = fly; self.t = 0.0; self.fired = false; }
}

/// An angle far from every ship: where a swirl comes in from the edge.
fn far_side(g: &Game) -> f32 {
    let ships: Vec<f32> = g.ships.iter().filter(|s| s.joined).map(|s| s.a).collect();
    let mean = if ships.len() == 2 { ships[0] + angle_diff(ships[0], ships[1]) / 2.0 } else { ships.first().copied().unwrap_or(0.0) };
    mean + std::f32::consts::PI
}

/// Send swirl `n` of the wave.
fn send(g: &mut Game, n: usize, speed: f32) {
    let stop = &STOPS[g.stop()];
    let path = stop.paths[(n + g.wave_in_stop()) % 4];
    let way = if blip::rand_int(0, 1) == 0 { 1.0 } else { -1.0 };
    // Out of the middle on the ships' side, where the player is looking.
    let from = if path == Path::Edge { far_side(g) } else { far_side(g) + std::f32::consts::PI + rand_range_f32(-1.2, 1.2) };
    for i in 0..PER_SWIRL {
        // Mirrored: every other ship flies the same path the other way round.
        let (way, place) = if stop.mirror { (if i % 2 == 0 { way } else { -way }, i / 2) } else { (way, i) };
        let foe = Foe { kind: (n + g.stop()) % KINDS, swirl: n, slot: n * PER_SWIRL + i, fly: Fly::Enter { path, from, way },
            t: -(place as f32) * IN_LINE * if stop.mirror { 2.0 } else { 1.0 } / g.bps() * speed, a: from, d: 0.0, heading: 0.0, fired: false };
        g.foes.push(foe);
    }
    g.swirls[n] = Swirl { out: PER_SWIRL as i32, ..Swirl::default() };
    blip::bot::add("swirls_sent", 1.0);
}

/// Sends the swirls in on the beat, flies everyone, and lets them dive and shoot.
pub fn update(g: &mut Game, dt: f32, sfx: &Sounds) {
    let p = press(g.wave);
    let speed = p.speed * g.calm();
    // ---- the swirls come, one after another, or in pairs ----
    g.next_swirl -= dt * g.calm();
    while g.sent < SWIRLS && g.due(g.next_swirl) {
        let pairs = STOPS[g.stop()].pairs;
        send(g, g.sent, speed);
        g.sent += 1;
        g.next_swirl += if pairs { if g.sent % 2 == 1 { 1.0 } else { SWIRL_EVERY * 2.0 - 1.0 } } else { SWIRL_EVERY } / g.bps();
    }
    let all_in = g.sent == SWIRLS && g.foes.iter().all(Foe::settled);
    if all_in { g.settled_t += dt; }

    // ---- everyone flies ----
    let clock = g.wave_t;
    for f in &mut g.foes {
        f.t += dt * speed;
        let (a, d) = f.at(0.0, clock, speed);
        let ((x0, y0), (x1, y1)) = (xy(f.a, f.d), xy(a, d));
        if (x1 - x0).hypot(y1 - y0) > 0.3 { f.heading += angle_diff(f.heading, (y1 - y0).atan2(x1 - x0)) * (dt * 14.0).min(1.0); }
        (f.a, f.d) = (blip::wrap(a, 0.0, TAU), d);
        match f.fly {
            Fly::Enter { .. } if f.t >= ENTER_SECS => { let from = unit(f.a, f.d); f.begin(Fly::Join { from }); }
            Fly::Join { .. } if f.t >= JOIN_SECS => f.begin(Fly::Form),
            // Past the ring and away: round again from the dark.
            Fly::Dive { .. } if f.d >= 1.32 => f.begin(Fly::Join { from: (0.0, 0.0) }),
            _ => {}
        }
    }
    for n in 0..g.sent {
        if !g.swirls[n].settled && !g.foes.iter().any(|f| f.swirl == n && !f.settled()) {
            g.swirls[n].settled = true;
            // One got through to the middle: the run of whole swirls ends.
            if !g.swirls[n].paid { g.streak.miss(); }
        }
    }
    g.foes.retain(|f| !(matches!(f.fly, Fly::Leave { .. }) && f.t >= 1.0));

    dives(g, dt, all_in, &p, sfx);
    fire(g, &p);
}

/// Divers are chosen on a beat; they glow (`TELL_BEATS`), then go for where a ship was when they left.
fn dives(g: &mut Game, dt: f32, all_in: bool, p: &levels::Press, sfx: &Sounds) {
    let ships: Vec<f32> = g.ships.iter().filter(|s| s.alive).map(|s| s.a).collect();
    let leaving = g.settled_t > LEAVE_AFTER;
    let (beat, tell) = (g.on(1.0), (TELL_BEATS - 0.5) / g.bps() * p.speed * g.calm());
    for f in &mut g.foes {
        if f.fly != Fly::Tell || !beat || f.t < tell { continue; }
        let aim = ships.get(f.slot % ships.len().max(1)).map_or(1.0, |&s| angle_diff(f.a, s));
        // Never straight at the ship from the far side in one sweep: the curve is one the eye can follow.
        let turn = if aim.abs() < 0.2 { 0.2f32.copysign(aim) } else { aim.clamp(-2.0, 2.0) };
        let from = (f.a, f.d);
        f.begin(Fly::Dive { from, turn });
        play_sfx_volume(&sfx.dive, 0.45);
    }
    g.next_dive -= dt * g.calm();
    if !g.due(g.next_dive) || ships.is_empty() { return; }
    let forming: Vec<usize> = (0..g.foes.len()).filter(|&i| g.foes[i].fly == Fly::Form).collect();
    if forming.is_empty() { g.next_dive = 0.3; return; }
    let few = g.foes.len() <= 5;
    for _ in 0..p.divers.min(forming.len()) {
        let Some(i) = blip::rand_item(&forming) else { break };
        if g.foes[i].fly != Fly::Form { continue; }
        if leaving { let from = (g.foes[i].a, g.foes[i].d); g.foes[i].begin(Fly::Leave { from }); } else { g.foes[i].begin(Fly::Tell); }
    }
    g.next_dive = if leaving { 0.35 } else if few { p.dive_every * 0.5 } else if all_in { p.dive_every } else { p.dive_every * 1.5 };
}

/// A shot leaves a foe on its way in (from the second wave) or diving, while it is still deep enough to dodge.
fn fire(g: &mut Game, p: &levels::Press) {
    // On the half beat, like the hats.
    if !g.on(0.5) { return; }
    for i in 0..g.foes.len() {
        let f = g.foes[i];
        if f.fired || g.bolts.len() >= p.shots || !g.ships.iter().any(|s| s.alive) { continue; }
        let go = match f.fly {
            // One ship of a swirl fires, half way along.
            Fly::Enter { path, .. } => p.entry_fire && path != Path::Edge && f.slot % PER_SWIRL == 2 && f.t > ENTER_SECS * 0.45,
            Fly::Dive { .. } => f.d > 0.34,
            _ => false,
        };
        // From nearer than this a shot arrives in under 0.75 s.
        if !go || f.d > 0.62 { continue; }
        g.foes[i].fired = true;
        g.bolts.push(Bolt { a: f.a, d: f.d });
    }
}

/// An enemy shot, straight out from where it was fired.
#[derive(Copy, Clone, Debug)]
pub struct Bolt { pub a: f32, pub d: f32 }
pub const BOLT_V: f32 = 0.62;

/// How fast a WICKED bolt bends toward the nearest ship, rad/s; the ship flies at 3.2. A bot of 150 ms reaction gets to
/// wave 12 of 24 against it, and one of 250 ms to the fifth (24 and 20 on SHARP); quicker dives alone changed little.
const BEND: f32 = 1.0;

pub fn update_bolts(g: &mut Game, dt: f32) {
    let v = BOLT_V * press(g.wave).speed.min(1.15) * g.calm();
    let bend = blip::ai_level().pick(0.0, 0.0, BEND) * dt;
    for b in &mut g.bolts {
        b.d += rush(v, b.d) * dt;
        let off = g.ships.iter().filter(|s| s.alive).map(|s| angle_diff(b.a, s.a)).min_by(|a, b| a.abs().total_cmp(&b.abs()));
        b.a += off.unwrap_or(0.0).clamp(-bend, bend);
    }
    g.bolts.retain(|b| b.d < 1.4);
}
