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
/// How far round a spin has turned the car after `t` seconds, radians: once and a half, slowing (tunes.rs makes its sound).
pub fn spun(t: f32) -> f32 { let t = t.min(SPIN_SECS); t * 9.4 - t * t * 2.0 }
/// The tyres' lag: seconds for the car's sideways speed to settle on what the stick and the bend ask (yaw inertia and
/// tyre relaxation), and when the tyres slide. At 0.08 s a lane change shows the car turning before it moves over; at
/// 0.12 s the autopilot knocked twice as much traffic (fun close 0.75 to 0.33).
pub const GRIP_LAG: f32 = 0.08;
pub const SLIDE_LAG: f32 = 0.35;

// ---- the gearbox (an automatic five-speed, Gran Turismo's rev needle to watch) ---------------------------------
/// Each gear's top as a share of top speed: short low gears, a long fifth.
pub const GEARS: [f32; 5] = [0.2, 0.36, 0.53, 0.74, 1.0];
pub const IDLE_RPM: f32 = 900.0;
pub const RED_RPM: f32 = 7000.0;
/// A shift: seconds the drive is cut while the clutch swaps gears.
pub const SHIFT_SECS: f32 = 0.16;

// ---- nitrous ---------------------------------------------------------------------------------------------------
/// Bottles held at most, seconds a shot lasts, and what it does: the top speed doubled and the pull this many times the
/// engine's at rest, unfading. Past it the car eases back to its top at the coast-down rate plus the drag.
pub const NITRO_MAX: u8 = 3;
/// Bottles a trip starts with.
pub const NITRO_START: u8 = 1;
pub const BOOST_SECS: f32 = 6.0;
pub const BOOST: f32 = 2.0;
const BOOST_PULL: f32 = 1.6;
const OVER_DRAG: f32 = MAX_SPEED * 0.35;

// ---- damage --------------------------------------------------------------------------------------------------
/// What each knock does to the car, as a share of a wreck: a scrape along the rail, a knock from traffic (more the
/// faster the two meet), a crash into the scenery (more the faster). Four knocks at speed or two crashes wreck it.
pub const RAIL_DAMAGE: f32 = 0.04;
pub const BUMP_DAMAGE: f32 = 0.15;
pub const CRASH_DAMAGE: f32 = 0.3;
/// A damaged car's top speed falls by up to this share (a bent wheel, the bonnet up in the wind), and it pulls to one
/// side by up to this many half-widths a second (the tracking knocked out), a quarter of what the stick gives.
pub const DAMAGE_SLOW: f32 = 0.25;
pub const DAMAGE_PULL: f32 = 0.4;
/// What the mechanics at a checkpoint mend.
pub const REPAIR: f32 = 0.3;

// ---- where it points (seen only), against five reference videos of cars filmed from behind (two Gran Turismo 7
// chase-camera replays, drone shots following a 1950s roadster on a coast road and a convertible, an FPV chase): the car
// is nearly always seen square from behind, a few degrees into a bend, turning more only for a moment as it changes
// course. ----
/// The body's slip angle at the tyres' limit (radians, 3°) and how much more of it under the brake.
pub const SLIP_MAX: f32 = 0.05;
pub const BRAKE_SLIP: f32 = 0.6;
/// The yaw's natural rate (rad/s) and damping: a car turns in and settles in about a third of a second, overshooting a
/// little.
pub const YAW_RATE: f32 = 9.0;
pub const YAW_DAMP: f32 = 0.65;
/// The chase camera: seconds it takes to swing round after the car's course, and how far round it goes (the road
/// stays ahead, so a lane change still shows a little).
pub const TRAIL_SECS: f32 = 0.3;
pub const TRAIL_SHARE: f32 = 0.8;

// ---- the body on its springs (seen only: the rules never read it) ---------------------------------------------
/// Roll in radians at the tyres' limit, the pitch at full braking, and the springs' rate (rad/s) and damping.
pub const ROLL_MAX: f32 = 0.07;
pub const PITCH_MAX: f32 = 1.0;
const SPRING: f32 = 13.0;
const DAMP: f32 = 0.45;

/// What the driver asks this step: the stick (-1 left to 1 right) and the pedals.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls { pub steer: f32, pub gas: bool, pub brake: bool }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode { #[default] Drive, Bump, Spin }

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
    /// Sideways speed in road half-widths a second, as the tyres settle onto the line asked.
    pub vx: f32,
    /// Where the car points against the road (radians, positive right), swinging on its yaw inertia toward its course
    /// and its slip; the chase camera's heading, trailing the course; the front wheels' steer angle.
    pub heading: Spring,
    pub cam: f32,
    pub wheel: f32,
    /// The gear (0 first), the engine's revs, seconds left of a shift.
    pub gear: usize,
    pub rpm: f32,
    /// The throttle open at the start lights, for the engine's sound.
    pub revving: bool,
    pub shift: f32,
    /// The gear shifted from, seconds since the shift began (the driver's hand on the lever), and the brake held.
    pub from_gear: usize,
    pub since_shift: f32,
    pub braking: bool,
    /// The body on its springs: roll (radians, positive leans right), pitch (positive nose down) and the bounce from
    /// the road's crests and dips, each with its rate; and the sideways force felt (1 at the tyres' limit).
    pub roll: Spring,
    pub pitch: Spring,
    pub bounce: Spring,
    pub felt: f32,
    /// The damage, 0 sound to 1 wrecked, and the side it pulls to.
    pub damage: f32,
    pub pull: f32,
    /// Nitrous bottles held, and seconds left of a shot.
    pub nitro: u8,
    pub boost: f32,
}

/// A damped spring's place and speed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring { pub at: f32, pub v: f32 }

impl Spring {
    /// One step toward `target`.
    pub fn pull(&mut self, target: f32, dt: f32) { self.pull_at(target, dt, SPRING, DAMP); }

    /// The same at its own rate (rad/s) and damping.
    pub fn pull_at(&mut self, target: f32, dt: f32, rate: f32, damp: f32) {
        let a = rate * rate * (target - self.at) - 2.0 * damp * rate * self.v;
        self.v += a * dt;
        self.at += self.v * dt;
    }
}

impl Player {
    pub fn new(z: f32) -> Self {
        Self { z, x: 0.0, speed: 0.0, mode: Mode::Drive, t: 0.0, safe: 0.0, lean: 0.0, scrub: 0.0, off: 0.0, back_x: 0.0,
            vx: 0.0, heading: Spring::default(), cam: 0.0, wheel: 0.0, gear: 0, rpm: IDLE_RPM, revving: false, shift: 0.0, from_gear: 0, since_shift: 9.0, braking: false, roll: Spring::default(), pitch: Spring::default(),
            bounce: Spring::default(), felt: 0.0, damage: 0.0, pull: 1.0, nitro: NITRO_START, boost: 0.0 }
    }

    pub fn pct(&self) -> f32 { self.speed / MAX_SPEED }
    pub fn kmh(&self) -> i32 { (self.pct() * TOP_KMH).round() as i32 }
    pub fn seg(&self) -> usize { Road::index(self.z) }
    pub fn driving(&self) -> bool { self.mode == Mode::Drive }

    /// The car's heading as the chase camera sees it (radians, positive right): where it points, less where the camera
    /// has swung to. Holding a bend it shows only its slip, a few degrees into the bend; in a lane change it turns in,
    /// then the camera comes round after it; straightening, it points ahead before the camera does.
    pub fn yaw(&self) -> f32 { self.heading.at - self.cam }

    /// The course against the road's direction: the sideways speed over the forward speed.
    fn course(&self) -> f32 { (self.vx * ROAD_W).atan2(self.speed.max(MAX_SPEED * 0.08)) }

    /// The car stopped at the start lights, `t` seconds in: the driver blips the throttle at each light, higher every
    /// time (wroom, wroom, WROOM), whatever the pedal does: touch play holds the gas down all the while, which was
    /// one flat note.
    pub fn rev(&mut self, t: f32, dt: f32) {
        self.revving = t.fract() < 0.36;
        let want = if self.revving { 5000.0 + 1000.0 * t.floor().min(2.0) } else { IDLE_RPM };
        self.rpm += (want - self.rpm) * (dt * if self.revving { 8.0 } else { 4.5 }).min(1.0);
    }

    /// The gearbox: revs from the speed in the gear held (a slipping clutch from rest), shifting up near the red line
    /// with the gas down and early without it, and down as the car slows.
    fn gearbox(&mut self, gas: bool, dt: f32) {
        let pct = self.pct();
        self.shift = (self.shift - dt).max(0.0);
        self.since_shift += dt;
        if self.shift <= 0.0 {
            let up = if gas { 0.94 } else { 0.55 };
            let was = self.gear;
            if self.gear + 1 < GEARS.len() && pct > GEARS[self.gear] * up { self.gear += 1; }
            else if self.gear > 0 && pct < GEARS[self.gear - 1] * if gas { 0.8 } else { 0.45 } { self.gear -= 1; }
            if self.gear != was { self.shift = SHIFT_SECS; self.from_gear = was; self.since_shift = 0.0; }
        }
        let road = (pct / GEARS[self.gear]).min(1.04) * RED_RPM;
        let clutch = if self.gear == 0 && gas { 3200.0 } else { IDLE_RPM };
        let want = road.max(clutch);
        // The revs swing to the new gear's quickly, follow the wheels closely otherwise.
        self.rpm += (want - self.rpm) * (dt * if self.shift > 0.0 { 18.0 } else { 30.0 }).min(1.0);
    }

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
                self.vx = 0.0;
                self.heading = Spring::default();
                self.cam = 0.0;
                self.wheel = 0.0;
                self.gearbox(false, dt);
                self.roll.pull(0.0, dt);
                self.pitch.pull(0.0, dt);
                return None;
            }
        }
        // Pedals: the brake wins when both are down. The drive pulls a little harder in the middle of the revs and is cut
        // during a shift (four shifts to top cost about 0.4 s of the 6.5 s run up).
        let was_speed = self.speed;
        self.braking = c.brake;
        self.gearbox(c.gas && !c.brake, dt);
        let r = self.rpm / RED_RPM;
        let torque = if self.shift > 0.0 { 0.3 } else { 1.0 + 0.12 * ((std::f32::consts::PI * r).sin() - 0.7) };
        self.boost = (self.boost - dt).max(0.0);
        if c.brake { self.speed -= BRAKE * dt; self.boost = 0.0; }
        else if self.boost > 0.0 { self.speed += ACCEL * dt * BOOST_PULL; }
        else if c.gas { self.speed += ACCEL * dt * (1.0 - 0.8 * pct).max(0.0) * torque; }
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
        // The sideways speed settles on what is asked, slower when the tyres slide.
        let want = steer * rate - push + self.pull * self.damage * DAMAGE_PULL * (pct * 3.0).min(1.0);
        let lag = if slide > 0.0 { SLIDE_LAG } else { GRIP_LAG };
        let was_vx = self.vx;
        self.vx += (want - self.vx) * (1.0 - (-dt / lag).exp());
        self.x += self.vx * dt;
        self.speed -= slide * SCRUB * dt;
        self.speed -= GRADE * (s.y1 - s.y0) / SEG * dt;
        // Off the road: the shoulder, then the grass.
        let edge = s.width;
        self.off = (self.x.abs() - edge).max(0.0);
        let top = if self.x.abs() > edge + VERGE - 1.0 { Some((GRASS_TOP, GRASS_DRAG)) } else if self.off > 0.0 { Some((SHOULDER_TOP, SHOULDER_DRAG)) } else { None };
        if let Some((top, drag)) = top {
            if self.speed > top * MAX_SPEED { self.speed = (self.speed - drag * dt).max(top * MAX_SPEED); }
        }
        let top = MAX_SPEED * (1.0 - DAMAGE_SLOW * self.damage) * if self.boost > 0.0 { BOOST } else { 1.0 };
        if self.speed > top { self.speed = (self.speed - OVER_DRAG * dt).max(top); }
        self.speed = self.speed.max(0.0);
        self.lean += (steer - self.lean) * (dt * 8.0).min(1.0);
        self.z += self.speed * dt;
        self.body(road, push, (self.vx - was_vx) / dt, (self.speed - was_speed) / dt, dt);
        self.point(dt);
        self.collide(road)
    }

    /// The body on its springs: it rolls away from the turn (the bend's push and the car's own swerve), dives under the
    /// brake and squats on the gas, and rises and sinks over crests and dips.
    fn body(&mut self, road: &Road, push: f32, side_acc: f32, acc: f32, dt: f32) {
        self.felt = (-(push + 0.5 * GRIP_LAG * side_acc) / STEER).clamp(-1.5, 1.5);
        self.roll.pull(self.felt * ROLL_MAX, dt);
        self.pitch.pull((-acc / BRAKE).clamp(-1.0, 1.0) * PITCH_MAX, dt);
        let grade = |z: f32| road.height(z + SEG * 0.5) - road.height(z - SEG * 0.5);
        let bend = (grade(self.z + SEG) - grade(self.z - SEG)) / (2.0 * SEG);
        self.bounce.pull((bend * self.pct() * self.pct() * 0.35).clamp(-3.0, 3.0), dt);
    }

    /// Where the car points (seen only): its heading swings on its yaw inertia toward its course plus the body's slip
    /// angle, which grows with the sideways force and more under the brake (the weight off the rear tyres); the chase
    /// camera trails the course; the front wheels steer less the faster the car goes, as a driver's hands do.
    fn point(&mut self, dt: f32) {
        let course = self.course();
        let brake = if self.braking { 1.0 + BRAKE_SLIP } else { 1.0 };
        let slip = -self.felt.clamp(-1.2, 1.2) * SLIP_MAX * brake;
        self.heading.pull_at(course + slip, dt, YAW_RATE, YAW_DAMP);
        self.cam += (TRAIL_SHARE * course - self.cam) * (1.0 - (-dt / TRAIL_SECS).exp());
        let pct = self.pct();
        self.wheel = self.lean * (0.32 - 0.26 * pct) + 0.3 * slip;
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
        self.vx = away * 0.6;
        self.roll.v += away * 1.2;
    }

    /// The fork taken: the car's frame moves from the trunk to the branch.
    /// A knock of `amount` from the side `from` (-1 left, 1 right): the tracking pulls toward where it was hit.
    pub fn harm(&mut self, amount: f32, from: f32) {
        if self.damage == 0.0 && from != 0.0 { self.pull = from.signum(); }
        self.damage = (self.damage + amount).min(1.0);
    }

    pub fn wrecked(&self) -> bool { self.damage >= 1.0 }

    /// Fire a bottle of nitrous, if one is held and none is burning.
    pub fn fire_nitro(&mut self) -> bool {
        if self.nitro == 0 || self.boost > 0.0 || self.mode != Mode::Drive { return false; }
        self.nitro -= 1;
        self.boost = BOOST_SECS;
        true
    }

    pub fn rebase(&mut self, side: i8) { self.x -= side as f32; self.back_x -= side as f32; }
}
