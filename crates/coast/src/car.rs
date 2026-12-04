//! The roadster: speed, where it is across the road, and how it answers the controls. The gearbox is automatic, so
//! two pedals and the stick cover it all. Steering is gentle at low speed and sharp at speed; a bend pushes the car
//! toward its outside with the square of the speed, and when the bend wants more than the tyres can give they scrub
//! speed off (a squeal), so braking before a tight bend leaves it faster. The shoulder slows the car before the grass
//! and anything standing there can.

use crate::road::*;

/// Top speed, in world units a second (60 segments), and what the speedometer reads there.
pub const MAX_SPEED: f32 = SEG * 60.0;
pub const TOP_KMH: f32 = 290.0;
/// Metres in a world unit, for the distance travelled: the top speed's 80.6 m/s over its 12000 units.
pub const METRES: f32 = TOP_KMH / 3.6 / MAX_SPEED;

/// The pull from rest, fading with speed (an automatic gearbox's long top gear): rest to top in about 6.5 s.
const ACCEL: f32 = MAX_SPEED / 3.4;
const BRAKE: f32 = MAX_SPEED / 2.0;
const COAST: f32 = MAX_SPEED / 14.0;
/// Road half-widths a second the stick moves the car at full speed; under a third of top speed less, in proportion.
pub const STEER: f32 = 1.75;
/// How hard a bend pushes outward: road half-widths a second per unit of bend at full speed. At top speed the tyres
/// hold a bend of STEER / CENTRIFUGAL (4.0) with the stick hard over; tighter ones want the brake.
pub const CENTRIFUGAL: f32 = 0.44;
/// Past this share of the tyres' grip the tyres squeal (and smoke): the warning, heard and seen. Past all of it the car
/// slides wide (the stick does less) and scrubs speed, SCRUB per unit over: braking first is faster.
pub const SQUEAL: f32 = 0.85;
const SCRUB: f32 = MAX_SPEED * 0.25;
/// The shoulder and the grass: the speed each slows the car to, and how fast.
pub const SHOULDER_TOP: f32 = 0.6;
const SHOULDER_DRAG: f32 = MAX_SPEED * 0.45;
pub const GRASS_TOP: f32 = 0.3;
const GRASS_DRAG: f32 = MAX_SPEED * 1.0;
/// Uphill slows and downhill speeds the car a little: world units a second per unit of slope.
const GRADE: f32 = MAX_SPEED * 0.25;
/// The car's width, in road half-widths (its picture is 160 px where a half-width is 640).
pub const CAR_W: f32 = 0.25;
/// A knock from traffic: seconds without control, then seconds the car passes through traffic, blinking.
pub const BUMP_SECS: f32 = 0.55;
pub const SAFE_SECS: f32 = 1.6;
/// A crash into something standing: the spin, then the car set back on the road.
pub const SPIN_SECS: f32 = 1.5;

/// What the driver asks this step: the stick (-1 left to 1 right) and the pedals.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls { pub steer: f32, pub gas: bool, pub brake: bool }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode { Drive, Bump, Spin }

/// What happened to the car in a step, for the game to answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit { Prop(f32), Rail }

#[derive(Clone, Debug)]
pub struct Player {
    /// World z of the car (the camera is PLAYER_Z behind it).
    pub z: f32,
    /// Across, in road half-widths, in the own road's frame.
    pub x: f32,
    pub speed: f32,
    pub mode: Mode,
    /// Seconds in the current mode; seconds of protection from traffic left.
    pub t: f32,
    pub safe: f32,
    /// The stick as the car leans with it, smoothed; whether the tyres are scrubbing; how far off the road.
    pub lean: f32,
    pub scrub: f32,
    pub off: f32,
    /// Where a spin set the car back.
    pub back_x: f32,
}

impl Player {
    pub fn new(z: f32) -> Player {
        Player { z, x: 0.0, speed: 0.0, mode: Mode::Drive, t: 0.0, safe: 0.0, lean: 0.0, scrub: 0.0, off: 0.0, back_x: 0.0 }
    }

    pub fn pct(&self) -> f32 { self.speed / MAX_SPEED }
    pub fn kmh(&self) -> i32 { (self.pct() * TOP_KMH).round() as i32 }
    pub fn seg(&self) -> usize { Road::index(self.z) }
    pub fn driving(&self) -> bool { self.mode == Mode::Drive }

    /// One step of `dt` seconds on `road`. Returns what the car ran into.
    pub fn step(&mut self, road: &Road, c: Controls, dt: f32) -> Option<Hit> {
        self.t += dt;
        self.safe = (self.safe - dt).max(0.0);
        let i = self.seg();
        let s = road.seg(i);
        let curve = road.curve(i);
        let pct = self.pct();
        let mut c = c;
        match self.mode {
            Mode::Drive => {}
            Mode::Bump => {
                c = Controls::default();
                if self.t >= BUMP_SECS { self.mode = Mode::Drive; self.t = 0.0; }
            }
            Mode::Spin => {
                self.speed = (self.speed - MAX_SPEED * 1.2 * dt).max(0.0);
                self.x += (self.back_x - self.x) * (dt * 3.0).min(1.0);
                self.z += self.speed * dt;
                if self.t >= SPIN_SECS { self.mode = Mode::Drive; self.t = 0.0; self.safe = SAFE_SECS; }
                return None;
            }
        }
        // Pedals: the brake wins when both are down.
        if c.brake { self.speed -= BRAKE * dt; }
        else if c.gas { self.speed += ACCEL * dt * (1.0 - 0.8 * pct); }
        else { self.speed -= COAST * dt; }
        // Steering, weaker at walking pace; the bend's push grows with the square of the speed.
        let steer = c.steer.clamp(-1.0, 1.0);
        let push = pct * pct * curve * CENTRIFUGAL;
        // Asking the tyres for more than their grip into a bend: they slide (the stick does less, the car runs wide)
        // and scrub speed off, more than the brake would have taken before the bend.
        let demand = push.abs() / STEER;
        let into = steer * curve > 0.0;
        self.scrub = if into && demand > SQUEAL { demand - SQUEAL } else { 0.0 };
        let slide = (demand - 1.0).max(0.0);
        let rate = STEER * (pct * 3.0).min(1.0) / (1.0 + slide);
        self.x += steer * rate * dt;
        self.x -= push * dt;
        self.speed -= slide * SCRUB * dt;
        self.speed -= GRADE * (s.y1 - s.y0) / SEG * dt;
        // Off the road: the shoulder, then the grass.
        let edge = s.width;
        self.off = (self.x.abs() - edge).max(0.0);
        let top = if self.x.abs() > edge + VERGE - 1.0 { Some((GRASS_TOP, GRASS_DRAG)) } else if self.off > 0.0 { Some((SHOULDER_TOP, SHOULDER_DRAG)) } else { None };
        if let Some((top, drag)) = top {
            if self.speed > top * MAX_SPEED { self.speed = (self.speed - drag * dt).max(top * MAX_SPEED); }
        }
        self.speed = self.speed.clamp(0.0, MAX_SPEED);
        self.lean += (steer - self.lean) * (dt * 8.0).min(1.0);
        self.z += self.speed * dt;
        self.collide(road)
    }

    /// The rail on a water side, then anything solid beside the road.
    fn collide(&mut self, road: &Road) -> Option<Hit> {
        let i = self.seg();
        let s = road.seg(i);
        let look = &road.stage(s.leg).look;
        let rail = s.width + RAIL - 1.0;
        let water_side = |side: f32| look.water == 2 || look.water as f32 == side;
        if self.x.abs() > rail - CAR_W / 2.0 && water_side(self.x.signum()) && s.fork.is_none() {
            self.x = self.x.signum() * (rail - CAR_W / 2.0 - 0.05);
            self.speed *= 0.82;
            return Some(Hit::Rail);
        }
        if self.x.abs() < KERB || self.mode != Mode::Drive { return None; }
        for j in [i, i + 1] {
            for p in road.props_at(j) {
                let info = p.kind.info();
                if !info.solid { continue; }
                let px = road.frame_x(j, 0, p.x);
                if (self.x - px).abs() < (CAR_W + info.w * 0.6) / 2.0 {
                    let was = self.pct();
                    self.crash(road);
                    return Some(Hit::Prop(was));
                }
            }
        }
        None
    }

    /// Into something standing: a spin, then back on the road's edge.
    pub fn crash(&mut self, road: &Road) {
        let w = road.seg(self.seg()).width;
        self.mode = Mode::Spin;
        self.t = 0.0;
        self.back_x = self.x.signum() * (w - 0.35);
        self.speed *= 0.5;
    }

    /// A knock from a car: slowed to its pace and nudged aside.
    pub fn bump(&mut self, other_speed: f32, away: f32) {
        self.mode = Mode::Bump;
        self.t = 0.0;
        self.safe = SAFE_SECS + BUMP_SECS;
        self.speed = (other_speed * 0.75).min(self.speed);
        self.x += away * 0.12;
    }

    /// The fork taken: the car's frame moves from the trunk to the branch.
    pub fn rebase(&mut self, side: i8) { self.x -= side as f32; self.back_x -= side as f32; }
}
