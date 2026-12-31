//! The match: projectiles, the barrels of the bonus round, and `Game`, which holds a whole session: the ladder, the
//! round and everything on the stage.

use super::*;

/// The crowd going up: see `Game::rouse` and `Roar::of`.
#[derive(Copy, Clone, PartialEq, Debug)]
pub(crate) struct Roar {
    pub(crate) at: f32,
    pub(crate) loud: f32,
    pub(crate) n: u32,
}

impl Roar {
    /// Nothing has happened yet.
    pub(crate) const QUIET: Self = Self { at: f32::NEG_INFINITY, loud: 0.0, n: 0 };

    /// How far one of the crowd (`i`, `salt`) is into answering this roar at `now`: 0 at rest, up to 1.
    /// Each has their own delay, keeps it up for their own time, and may not bother at all for a small blow,
    /// so a crowd goes up in a ripple and comes down one by one rather than as one body.
    pub(crate) fn of(self, i: usize, salt: u32, now: f32) -> f32 {
        let roll = |k: u32| blip::scatter(i, salt ^ k ^ self.n.wrapping_mul(0x9E37_79B9));
        // About half answer a light blow, nearly all a knockdown (a shake of 0.08 to 0.3 s).
        if roll(0x11) > 0.30 + 2.2 * self.loud { return 0.0; }
        let delay = 0.03 + 0.55 * roll(0x22);
        let hold = 0.5 + 1.7 * roll(0x33);
        let e = now - self.at - delay;
        if !(0.0..hold + 0.4).contains(&e) { return 0.0; }
        (e / 0.14).min(1.0) * (1.0 - ((e - hold) / 0.4).clamp(0.0, 1.0))
    }

    /// Which of the ways to cheer this one picks this time.
    pub(crate) fn kind(self, i: usize, salt: u32, kinds: usize) -> usize {
        (blip::scatter(i, salt ^ 0x44 ^ self.n.wrapping_mul(0x85EB_CA6B)) * kinds as f32) as usize % kinds
    }
}

/// A flash where something connected. `blocked` picks the colour, which
/// is how a player tells "that cost me nothing" from "that cost me".
#[derive(Copy, Clone)]
pub(crate) struct Spark {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) ttl: f32,
    pub(crate) life: f32,
    pub(crate) blocked: bool,
}

/// A barrel in the bonus round. In the first round five stand in a row and
/// take three blows each; in the second ten come down one at a time, bounce,
/// and roll for the edge, and one blow does it.
#[derive(Copy, Clone)]
pub(crate) struct Barrel {
    /// Where its foot is.
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    /// Seconds until it appears.
    pub(crate) wait: f32,
    /// The blows it has left. Nought with `broke_t` negative is one that
    /// was never there, or rolled away.
    pub(crate) hp: i32,
    /// One that falls and rolls, rather than stands.
    pub(crate) rolls: bool,
    /// Clocks for the drawing: since it was last struck, and since it broke.
    pub(crate) hit_t: f32,
    pub(crate) broke_t: f32,
    /// How wide it is: a barrel, or a part of the car.
    pub(crate) wide: f32,
}
/// The most barrels a bonus round has.
pub(crate) const BARRELS: usize = 10;
pub(crate) const BARREL_HP: i32 = 3;
pub(crate) const BARREL_W: f32 = 40.0;
/// How fast a fallen barrel rolls for the edge.
pub(crate) const BARREL_ROLL: f32 = 90.0;
/// The bonus round: after which fights it comes, how long it lasts, and
/// how long its result stays up.
pub(crate) const BONUS_AFTER: [usize; 3] = [1, 3, 5];
/// The third bonus round's car: where it stands, its three parts from the front, and the light blows each takes. (Hammering
/// low kicks wrecks it in 12 to 17 of the 20 seconds, whoever it is.)
pub(crate) const CAR_X: f32 = 360.0;
pub(crate) const CAR_PARTS: [(f32, f32); 3] = [(-88.0, 66.0), (4.0, 118.0), (92.0, 56.0)];
pub(crate) const CAR_HP: i32 = 9;
pub(crate) const BONUS_SECS: f32 = 20.0;
pub(crate) const BONUS_TALLY: f32 = 2.4;

/// A word that pops up where something happened: COUNTER!, a fruit's points.
#[derive(Copy, Clone)]
pub(crate) struct Pop {
    pub(crate) text: &'static str,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) ttl: f32,
}
pub(crate) const POP_SECS: f32 = 0.9;

/// The fight camera. Close in, a fighter stands 156 px of the 400 (SF2's sprites fill about 45% of its screen;
/// at the whole stage ours fill 30%); it pulls back to the whole stage as the two part or leap. Scenery only:
/// walls, reach and boxes are the same at any zoom.
#[derive(Copy, Clone)]
pub(crate) struct View {
    pub(crate) x: f32,
    pub(crate) zoom: f32,
    /// How far the eye has moved aside with the fight, and how far down: what is behind the fight shifts against it by that, more the
    /// farther off it is, and the fight itself stays where it is on the screen.
    pub(crate) eye: (f32, f32),
}
/// How high the eye is on the picture when it stands still: where the ground would end.
pub(crate) const EYE: f32 = 244.0;
/// How far the eye goes aside for each pixel that the middle of the fight is off the middle of the stage: 80 px at most, which at the
/// horizon is an eighth of the picture.
const EYE_ASIDE: f32 = 0.34;
/// The tightest the camera closes in.
pub(crate) const ZOOM_MAX: f32 = 1.3;

impl View {
    pub(crate) const WIDE: Self = Self { x: WIN_W as f32 / 2.0, zoom: 1.0, eye: (0.0, 0.0) };

    /// Where the camera wants to be: both fighters in, with room ahead of each for a kick, and the top of a leap
    /// clear of the health bars.
    pub(crate) fn aim(p: &[Fighter; 2]) -> Self {
        let (w, h) = (WIN_W as f32, WIN_H as f32);
        let room = 90.0 * (p[0].size() + p[1].size());
        let span = (p[0].x - p[1].x).abs() + room;
        let top = p.iter().map(|f| f.y - STAND_H * f.size()).fold(FLOOR_Y, f32::min);
        // The bars end 80 px down; the view's bottom edge stays on the canvas's.
        let tall = (h - 80.0) / (h - top).max(1.0);
        let zoom = (w / span).min(tall).clamp(1.0, ZOOM_MAX);
        // BLIP_BOT_NEAR draws hit boxes in canvas pixels, so its frames keep the whole stage.
        let zoom = if blip::bot::var("BLIP_BOT_NEAR").is_some() { 1.0 } else { zoom };
        let (half, mid) = (w / 2.0 / zoom, (p[0].x + p[1].x) / 2.0);
        // (Close in it looks up at them a little.)
        Self { x: mid.clamp(half, w - half), zoom, eye: ((mid - w / 2.0) * EYE_ASIDE, (zoom - 1.0) * 50.0) }
    }

    /// Ease toward the aim: about a fifth of a second to settle, so a jump swells the view instead of jolting it.
    pub(crate) fn follow(&mut self, p: &[Fighter; 2], dt: f32) {
        let aim = Self::aim(p);
        let k = 1.0 - (-dt * 7.0).exp();
        self.zoom += (aim.zoom - self.zoom) * k;
        // (Aside it drifts, at half that speed.)
        let slow = 1.0 - (-dt * 3.5).exp();
        self.eye.0 += (aim.eye.0 - self.eye.0) * slow;
        self.eye.1 += (aim.eye.1 - self.eye.1) * slow;
        // (However fast they part, and however close a blow has drawn it in, both are in the picture, one lying down as well.)
        let ends = p.map(|f| {
            let (back, front) = if matches!(f.act, Act::Knockdown | Act::Defeat) { (110.0, 40.0) } else { (50.0, 50.0) };
            let (a, b) = (f.x - f.facing * back * f.size(), f.x + f.facing * front * f.size());
            (a.min(b).max(0.0), a.max(b).min(WIN_W as f32))
        });
        let (lo, hi) = (ends[0].0.min(ends[1].0), ends[0].1.max(ends[1].1));
        self.zoom = self.zoom.min(WIN_W as f32 / (hi - lo)).max(1.0);
        let half = WIN_W as f32 / 2.0 / self.zoom;
        self.x = (self.x + (aim.x - self.x) * k).max(hi - half).min(lo + half).clamp(half, WIN_W as f32 - half);
    }

    /// The part of the picture shown of what stands so far off that it is `size` times as big as at the fight: 1 there, 0 at the horizon,
    /// more in front of it. The camera closes in by going nearer, so what is far off hardly grows, and all of it is seen from one eye.
    pub(crate) fn rect(self, size: f32) -> (f32, f32, f32, f32) {
        let (w, h) = (WIN_W as f32, WIN_H as f32);
        let floor = h - (h - FLOOR_Y) * self.zoom;
        let z = self.zoom / (self.zoom - (self.zoom - 1.0) * size);
        let (mid, (aside, low)) = (w / 2.0, self.eye);
        let x = mid + size * aside - (mid + self.zoom * (aside - self.x + mid)) / z;
        let y = EYE + size * low - (floor - self.zoom * (FLOOR_Y - EYE - low)) / z;
        (x, y, w / z, h / z)
    }

    /// A point on the floor plane as a point on screen.
    pub(crate) fn screen(self, x: f32, y: f32) -> (f32, f32) {
        let (vx, vy, vw, _) = self.rect(1.0);
        let z = WIN_W as f32 / vw;
        ((x - vx) * z, (y - vy) * z)
    }
}

/// A body thrown against what stands at the end of the stage: where it hit, and when (`now`). For the picture.
/// `hits`: how often it has been at either end.
#[derive(Copy, Clone)]
pub(crate) struct Crash { pub(crate) x: f32, pub(crate) y: f32, pub(crate) at: f32, pub(crate) hits: [u32; 2] }
impl Crash { pub(crate) const NONE: Self = Self { x: 0.0, y: 0.0, at: f32::NEG_INFINITY, hits: [0; 2] }; }

/// The bonus fruit on the boards: where, how long it has left, and which of
/// the eight it is.
#[derive(Copy, Clone)]
pub(crate) struct Fruit {
    pub(crate) x: f32,
    pub(crate) ttl: f32,
    pub(crate) kind: usize,
}

/// A projectile in flight.
#[derive(Copy, Clone)]
pub(crate) struct Bolt {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) owner: usize,
    pub(crate) active: bool,
    pub(crate) damage: i32,
    /// Thrown by a super: it breaks an ordinary bolt it meets and flies on.
    pub(crate) superb: bool,
}

/// A called lowrider keeps its own clock and launch mark if its caller is hit.
#[derive(Copy, Clone, Default)]
pub(crate) struct DriveBy {
    pub(crate) active: bool,
    pub(crate) t: f32,
    pub(crate) start_x: f32,
    pub(crate) facing: f32,
    pub(crate) damage: i32,
}

impl DriveBy {
    /// Which round is leaving the gun, if one is: a flash is over well before the next.
    pub(crate) fn round(&self) -> Option<usize> {
        let since = (self.t - DRIVEBY_SHOT_TIMES[0]) / DRIVEBY_BEAT;
        (self.active && since >= 0.0 && since < DRIVEBY_ROUNDS as f32 && since.fract() < 0.6).then_some(since as usize)
    }
    /// Letting go, or the last of it ringing in the street.
    pub(crate) fn firing(&self) -> bool {
        self.active && (0.0..DRIVEBY_ROUNDS as f32 * DRIVEBY_BEAT + 0.3).contains(&(self.t - DRIVEBY_SHOT_TIMES[0]))
    }
}

/// Which screen the game is on.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Title,
    Select,
    Vs,
    RoundIntro,
    Fight,
    Training,
    RoundEnd,
    MatchEnd,
    Bonus,
    Continue,
    Challenger,
    Over,
    Won,
}

/// Who took a round.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum RoundResult {
    P1,
    P2,
    Draw,
}

/// One player against the ladder (score, difficulty curve) or two in a single
/// match with a winner; they share only the round.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Solo,
    Versus,
}

/// The whole session: who is playing whom, how far up the ladder, and
/// everything on the stage.
pub(crate) struct Game {
    pub(crate) state: State,
    pub(crate) sess: Session,
    pub(crate) p: [Fighter; 2],
    pub(crate) bolts: [Bolt; 4],
    pub(crate) drivebys: [DriveBy; 2],
    /// The attract mode: two CPU fighters playing a round behind the title's
    /// invitation. `idle` is how long the title has been left alone, and
    /// `demo_cpu` the first fighter's plan and its delay.
    pub(crate) demo: bool,
    pub(crate) idle: f32,
    pub(crate) demo_cpu: (CpuPlan, f32),
    pub(crate) demo_style: Plan,
    /// Sounds asked for this frame, for the main loop to play.
    pub(crate) sounds: Vec<(Sfx, f32)>,
    pub(crate) barrels: [Barrel; BARRELS],
    /// How many barrels this bonus round has.
    pub(crate) bonus_total: usize,
    /// Counting down once the bonus round is decided, while its tally shows.
    pub(crate) bonus_done: f32,
    /// Screenshot scene 15: draw the kiosk card's poster instead of the game.
    pub(crate) poster: bool,
    pub(crate) mode: Mode,
    pub(crate) pick: usize,
    /// Player two's fighter, and whether each player has committed to
    /// their choice. Nobody fights until both have.
    pub(crate) pick2: usize,
    pub(crate) locked: [bool; 2],
    /// Each player's colours: false the fighter's own, true the alternate (picked with the kick).
    pub(crate) costume: [bool; 2],
    /// What each fighter feels, for the ear.
    pub(crate) nerves: [Nerves; 2],
    /// Which line of the title menu is highlighted.
    pub(crate) menu: usize,
    /// Which of the other two fighters this match is against, 0 then 1.
    pub(crate) opponent_index: usize,
    pub(crate) stage: usize,
    pub(crate) round: i32,
    pub(crate) clock: f32,
    pub(crate) phase: Timer,
    /// The continue offered after a lost fight, and the best score of the run before any continue.
    pub(crate) cont: blip::Continue,
    pub(crate) banner: &'static str,
    /// How many times this run has been continued, for the ending.
    pub(crate) continues: u32,
    /// How much easier the CPU has been made by continues: a player who
    /// keeps losing the same fight meets a slightly slower opponent each time.
    pub(crate) mercy: f32,
    /// Seconds of fade-in left: each new screen comes up out of black.
    pub(crate) fade: f32,
    /// Nobody has landed a blow yet this round.
    pub(crate) untouched: bool,
    /// What player one has lost this fight to each kind of `Harm`.
    pub(crate) taken: [i32; 5],
    /// The time, vitality and style bonus of the round just won, for the tally.
    pub(crate) bonus: [i32; 3],
    pub(crate) result: RoundResult,
    pub(crate) hitspark: [Spark; 4],
    pub(crate) shake: f32,
    /// The crowd's last roar: when (`now`), how loud (the shake that set it off), and a count so each one
    /// is answered differently.
    pub(crate) roar: Roar,
    pub(crate) crash: Crash,
    /// The fight camera: the middle of what it shows and how far it is zoomed in.
    pub(crate) view: View,
    /// Frames where everything stops on contact: it gives a hit weight, and
    /// it is when both players need to see who got hit with what.
    pub(crate) hitstop: f32,
    /// This round's opening bow has begun.
    pub(crate) bowed: bool,
    /// The last combo worth shouting about, and how long to shout it —
    /// a reward the player cannot see is not a reward.
    pub(crate) combo_shown: i32,
    pub(crate) combo_t: f32,
    /// Who landed it, so the number appears over the right shoulder.
    pub(crate) combo_side: usize,
    /// Rising as the ladder goes on: reaction time shortens and the
    /// reads get better. See cpu_think().
    pub(crate) difficulty: f32,
    pub(crate) cpu_delay: f32,
    pub(crate) cpu_plan: CpuPlan,
    /// How the CPU means to fight this round (plan.rs), picked at the bell.
    pub(crate) cpu_style: Plan,
    /// Held so a punch and a kick pressed together read as one input
    /// rather than two — see keys.rs human_input. One per player: shared,
    /// each player's punch armed the other player's special.
    pub(crate) punch_at: [f32; 2],
    pub(crate) kick_at: [f32; 2],
    /// The last pushes of each stick, for the tricks.
    pub(crate) motion: [Motion; 2],
    /// Punch and kick pressed while a blow held the frame.
    pub(crate) frozen: [(bool, bool); 2],
    /// Training, chosen at the title: how far it has got.
    pub(crate) lesson: Option<Lesson>,
    /// Survival, chosen at the title: how many have been beaten. One round each, on one bar.
    pub(crate) survival: Option<u32>,
    /// The hidden last fight, against one's own shadow: whether it has been won, once it has come.
    pub(crate) shadow: Option<bool>,
    pub(crate) now: f32,
    /// Menu edge detection, per player and per direction. A menu step
    /// and a punch are not the same event, and sharing the slots made
    /// each one eat the other's.
    pub(crate) sel_held: [[bool; 2]; 2],
    pub(crate) sel_fire: [bool; 2],
    pub(crate) pops: [Pop; 4],
    pub(crate) fruit: Fruit,
    /// This round's fruit has not appeared yet.
    pub(crate) fruit_due: bool,
    /// Each health bar as it was a moment ago: the bar drains to the new
    /// value, so a player sees what a blow cost.
    pub(crate) ghost: [f32; 2],
    /// Where the floor was last shaken, and for how much longer
    /// the dust of it hangs.
    pub(crate) quake_x: f32,
    pub(crate) quake_t: f32,
    /// Real seconds of slow motion left on the finishing blow.
    pub(crate) slow: f32,
    /// Real seconds left of the stillness a super sets off with, and whose it is.
    pub(crate) flash: f32,
    pub(crate) flash_by: usize,
    /// The announcer's verdict on how the round was won: PERFECT, GREAT.
    pub(crate) call: &'static str,
}

/// How many fights a solo run is: everybody else, once.
pub(crate) const RUNGS: usize = ROSTER - 1;
/// The difficulty dial for the first and the last opponent on the ladder.
pub(crate) const FIRST_RUNG: f32 = -0.45;
pub(crate) const LAST_RUNG: f32 = 0.8;
/// The level of AI changes the climb, not the first fight: that one stays easy.
fn last_rung() -> f32 { blip::ai_level().pick(0.45, LAST_RUNG, 1.1) }

/// What the CPU has decided to do until it next thinks.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum CpuPlan {
    Wait,
    Approach,
    Retreat,
    Attack(MoveId),
    Jump,
    Block,
}

impl Game {
    /// A fresh game at the title screen.
    pub(crate) fn new() -> Self {
        Self {
            state: State::Title,
            sess: Session::new(1),
            p: [Fighter::new(0, 200.0, 1.0), Fighter::new(1, 440.0, -1.0)],
            bolts: [Bolt { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, owner: 0, active: false, damage: 0, superb: false }; 4],
            drivebys: [DriveBy::default(); 2],
            demo: false,
            idle: 0.0,
            demo_cpu: (CpuPlan::Wait, 0.0),
            demo_style: Plan::Pressure,
            sounds: Vec::new(),
            barrels: [Barrel {
                x: 0.0,
                y: FLOOR_Y,
                vx: 0.0,
                vy: 0.0,
                wait: 0.0,
                hp: 0,
                rolls: false,
                hit_t: 9.0,
                broke_t: -1.0,
                wide: BARREL_W,
            }; BARRELS],
            bonus_total: 0,
            bonus_done: 0.0,
            poster: false,
            mode: Mode::Solo,
            pick: 0,
            pick2: 1,
            locked: [false; 2],
            costume: [false; 2],
            nerves: [Nerves::default(); 2],
            menu: 0,
            opponent_index: 0,
            stage: 0,
            round: 1,
            clock: ROUND_SECS,
            phase: Timer::default(),
            cont: blip::Continue::default(),
            banner: "",
            bonus: [0; 3],
            taken: [0; 5],
            untouched: true,
            fade: 0.0,
            mercy: 0.0,
            continues: 0,
            result: RoundResult::Draw,
            hitspark: [Spark { x: 0.0, y: 0.0, ttl: 0.0, life: 1.0, blocked: false }; 4],
            shake: 0.0,
            roar: Roar::QUIET,
            crash: Crash::NONE,
            view: View::WIDE,
            hitstop: 0.0,
            bowed: false,
            combo_shown: 0,
            combo_t: 0.0,
            combo_side: 0,
            difficulty: 0.0,
            cpu_delay: 0.0,
            cpu_plan: CpuPlan::Wait,
            cpu_style: Plan::Pressure,
            punch_at: [-1.0; 2],
            kick_at: [-1.0; 2],
            motion: [Motion::default(); 2],
            frozen: [(false, false); 2],
            lesson: None,
            survival: None,
            shadow: None,
            now: 0.0,
            sel_held: [[false; 2]; 2],
            sel_fire: [false; 2],
            pops: [Pop { text: "", x: 0.0, y: 0.0, ttl: 0.0 }; 4],
            fruit: Fruit { x: 0.0, ttl: 0.0, kind: 0 },
            fruit_due: false,
            ghost: [0.0; 2],
            quake_x: 0.0,
            quake_t: 0.0,
            slow: 0.0,
            flash: 0.0,
            flash_by: 0,
            call: "",
        }
    }

    /// The fighter player `side` has the cursor on.
    pub(crate) fn picked(&self, who: usize) -> usize {
        if who == 0 {
            self.pick
        } else {
            self.pick2
        }
    }
    /// Move player `who`'s cursor to fighter `v`.
    pub(crate) fn set_pick(&mut self, who: usize, v: usize) {
        if who == 0 {
            self.pick = v;
        } else {
            self.pick2 = v;
        }
    }
    /// Has the *other* player already locked this fighter? Two players
    /// cannot bring the same fighter to the same fight.
    pub(crate) fn taken_by_other(&self, who: usize, at: usize) -> bool {
        self.mode == Mode::Versus && self.locked[1 - who] && self.picked(1 - who) == at
    }

    /// The ladder: every other fighter, once. Round the roster from the pick, reordered so no two fights running are at
    /// the same home stage, with the two masters, LANCER and then DRAKE, kept for the end.
    pub(crate) fn build_ladder(&self) -> [usize; RUNGS] {
        let homes: [usize; ROSTER] = std::array::from_fn(home_of);
        ordered_ladder(self.pick, &homes, &[LANCER, DRAKE]).try_into().expect("the ladder contains every opponent")
    }

    /// Two players, one match, no ladder and no difficulty dial.
    pub(crate) fn start_versus(&mut self) {
        self.mode = Mode::Versus;
        self.opponent_index = 0;
        // Player two is the challenger here, so the fight is at their home.
        self.stage = home_of(self.pick2);
        self.difficulty = 0.0;
        self.p[0] = Fighter::new(self.pick, 200.0, 1.0);
        self.p[1] = Fighter::new(self.pick2, 440.0, -1.0);
        self.round = 1;
        self.start_round();
    }

    /// The bonus round is the car, not barrels.
    pub(crate) fn wrecking(&self) -> bool { self.opponent_index == BONUS_AFTER[2] }

    /// The bonus round: the player alone at home with a row of barrels and
    /// a clock.
    pub(crate) fn start_bonus(&mut self) {
        self.stage = home_of(self.pick);
        self.p[0] = Fighter::new(self.pick, 90.0, 1.0);
        // Nobody to fight: the second fighter is only where the first one
        // looks, and is never drawn.
        self.p[1] = Fighter::new(self.pick, 0.0, -1.0);
        // The first bonus round is the row, the second the fall, the third the car.
        let (falling, car) = (self.opponent_index == BONUS_AFTER[1], self.opponent_index == BONUS_AFTER[2]);
        self.bonus_total = if car { CAR_PARTS.len() } else if falling { BARRELS } else { 5 };
        let none =
            Barrel { x: 0.0, y: FLOOR_Y, vx: 0.0, vy: 0.0, wait: 0.0, hp: 0, rolls: false, hit_t: 9.0, broke_t: -1.0, wide: BARREL_W };
        for (i, b) in self.barrels.iter_mut().enumerate() {
            *b = if i >= self.bonus_total {
                none
            } else if car {
                Barrel { x: CAR_X + CAR_PARTS[i].0, wide: CAR_PARTS[i].1, hp: CAR_HP, ..none }
            } else if falling {
                Barrel {
                    x: 90.0 + blip::scatter(i, 0xb0) * 460.0,
                    y: -30.0,
                    wait: 0.8 + i as f32 * 1.7,
                    hp: 1,
                    rolls: true,
                    ..none
                }
            } else {
                Barrel { x: 200.0 + i as f32 * 85.0, hp: BARREL_HP, ..none }
            };
        }
        for b in &mut self.bolts {
            b.active = false;
        }
        self.drivebys = [DriveBy::default(); 2];
        for s in &mut self.hitspark {
            s.ttl = 0.0;
        }
        self.fruit.ttl = 0.0;
        self.hitstop = 0.0;
        self.slow = 0.0;
        self.clock = BONUS_SECS;
        self.bonus_done = 0.0;
        self.bonus = [0; 3];
        self.state = State::Bonus;
        self.fade = FADE;
    }

    /// The attract mode: a round between two fighters drawn by lot, on the
    /// second one's stage. Nothing is scored and nothing is spent.
    pub(crate) fn start_demo(&mut self) {
        let a = rand_int(0, ROSTER as i32 - 1) as usize;
        let b = (a + rand_int(1, ROSTER as i32 - 1) as usize) % ROSTER;
        self.mode = Mode::Solo;
        self.demo = true;
        self.pick = a;
        self.stage = home_of(b);
        self.difficulty = 0.4;
        self.p = [Fighter::new(a, 200.0, 1.0), Fighter::new(b, 440.0, -1.0)];
        self.round = 1;
        self.start_round();
        self.fade = FADE;
    }

    /// Put the match just set up behind its billing: who, where, and how
    /// far up the ladder.
    pub(crate) fn announce(&mut self) {
        self.state = State::Vs;
        self.phase.start(VS_SECS);
        self.fade = FADE;
    }

    /// Set up fight `opponent_index` of the ladder: the opponent, their
    /// stage, the difficulty, round one.
    pub(crate) fn start_match(&mut self, opponent_index: usize) {
        self.opponent_index = opponent_index;
        self.taken = [0; 5];
        blip::bot::levels(RUNGS);
        blip::bot::reached_level(opponent_index as i32 + 1);
        // (Survival goes round the ladder again and again.)
        let foe = if self.shadow.is_some() { self.pick } else { self.build_ladder()[opponent_index % RUNGS] };
        self.stage = home_of(foe);
        // Below zero the CPU also hesitates (see cpu_think): the first fights
        // are ones a newcomer can win. The dial climbs evenly to the last,
        // less a little for each continue.
        self.difficulty =
            FIRST_RUNG + (last_rung() - FIRST_RUNG) * opponent_index.min(RUNGS - 1) as f32 / (RUNGS - 1) as f32 - self.mercy;
        // The player's spirit goes with them up the ladder.
        self.p[0] = Fighter { spirit: self.p[0].spirit, ..Fighter::new(self.pick, 200.0, 1.0) };
        self.p[1] = Fighter::new(foe, 440.0, -1.0);
        self.round = 1;
        self.crash = Crash::NONE;
        self.start_round();
    }

    /// Both fighters back to their marks at full health, the stage cleared,
    /// the bow to come.
    pub(crate) fn start_round(&mut self) {
        let (a, b) = (self.p[0].who, self.p[1].who);
        let (r0, r1) = (self.p[0].rounds, self.p[1].rounds);
        let spirit = [self.p[0].spirit, self.p[1].spirit];
        let ways = [self.p[0].ways, self.p[1].ways];
        self.p[0] = Fighter::new(a, 200.0, 1.0);
        self.p[1] = Fighter::new(b, 440.0, -1.0);
        self.nerves = [Nerves::default(); 2];
        self.p[0].rounds = r0;
        self.p[1].rounds = r1;
        (self.p[0].spirit, self.p[1].spirit) = (spirit[0], spirit[1]);
        (self.p[0].ways, self.p[1].ways) = (ways[0], ways[1]);
        for b in &mut self.bolts {
            b.active = false;
        }
        for s in &mut self.hitspark {
            s.ttl = 0.0;
        }
        for w in &mut self.pops {
            w.ttl = 0.0;
        }
        self.fruit.ttl = 0.0;
        self.fruit_due = true;
        self.untouched = true;
        self.ghost = [self.p[0].health as f32, self.p[1].health as f32];
        self.slow = 0.0;
        self.flash = 0.0;
        self.quake_t = 0.0;
        self.call = "";
        self.hitstop = 0.0;
        self.clock = ROUND_SECS;
        self.view = View::aim(&self.p);
        self.banner = "ROUND";
        self.state = State::RoundIntro;
        self.phase.start(if self.bows() { ROUND_INTRO } else { NEXT_INTRO });
        self.bowed = false;
        self.cpu_plan = CpuPlan::Wait;
        self.cpu_delay = 0.4;
        let salt = (self.now * 977.0) as u32 ^ (self.round as u32) << 20 ^ (self.opponent_index as u32) << 24;
        self.cpu_style = Plan::pick_by(&self.p[1], salt);
        self.demo_style = Plan::pick_by(&self.p[0], salt ^ 0x5A5A);
    }

    /// Whether this round opens with a bow: the first of a fight, and the first of a survival run.
    pub(crate) fn bows(&self) -> bool { self.round == 1 && self.survival.is_none_or(|beaten| beaten == 0) }

    /// The ladder climbed without a continue: the shadow is still to come.
    pub(crate) fn shadow_due(&self) -> bool { self.state == State::Won && self.continues == 0 && self.shadow.is_none() }

    pub(crate) fn rounds_to_win(&self) -> i32 { if self.survival.is_some() { 1 } else { ROUNDS_TO_WIN } }

    /// Survival: the next foe steps up at once, and the last round's letter gives some of the bar back.
    pub(crate) fn next_survivor(&mut self) {
        let beaten = self.survival.unwrap_or(0) + 1;
        self.survival = Some(beaten);
        blip::bot::add("survived", 1.0);
        self.sess.add_score(SURVIVED * beaten as i32);
        let full = self.p[0].arch().health;
        let health = (self.p[0].health + full * healed(grade(self.bonus)) / 100).min(full);
        self.start_match(self.opponent_index + 1);
        self.p[0].health = health;
        self.ghost[0] = health as f32;
        self.fade = FADE;
    }


    /// Launch `owner`'s projectile from where their special puts it.
    pub(crate) fn spawn_bolt(&mut self, owner: usize, damage: i32) {
        let f = self.p[owner];
        let x = f.x + f.facing * (f.width() / 2.0 + 10.0);
        // A bolt leaves the hands at chest height.
        if let Some(b) = self.bolts.iter_mut().find(|b| !b.active) {
            *b = Bolt { x, y: f.y - 54.0 * f.size(), vx: f.facing * 300.0, vy: 0.0, owner, active: true, damage, superb: f.superb };
        }
    }

    /// One Uzi round from the stopped lowrider; each uses normal hit rules.
    #[cfg(test)]
    pub(crate) fn spawn_driveby_round(&mut self, owner: usize, damage: i32, shot: usize, t: f32) {
        let f = self.p[owner];
        self.spawn_driveby_round_from(owner, f.x, f.facing, damage, shot, t);
    }

    pub(crate) fn spawn_driveby_round_from(&mut self, owner: usize, start_x: f32, facing: f32,
        damage: i32, shot: usize, t: f32) {
        let dy = [-5.0f32, 0.0, 5.0][shot.min(2)];
        let car_x = driveby_car_x_at(start_x, facing, t);
        let x = car_x + facing * 39.0;
        let y = FLOOR_Y - 57.0 + driveby_bounce(t) + dy;
        if let Some(b) = self.bolts.iter_mut().find(|b| !b.active) {
            *b = Bolt { x, y, vx: facing * 520.0, vy: 0.0, owner, active: true,
                damage: (damage / 3).max(2), superb: false };
        }
    }

    /// How far the picture is thrown down this frame by the last heavy blow:
    /// a few pixels, dying away as it rings.
    /// Shake the picture for `secs`, and set the crowd off.
    pub(crate) fn rouse(&mut self, secs: f32) {
        self.shake = secs;
        self.roar = Roar { at: self.now, loud: secs, n: self.roar.n.wrapping_add(1) };
    }

    pub(crate) fn shake_px(&self) -> f32 {
        if self.shake > 0.0 {
            (self.shake * 60.0).sin() * self.shake * 30.0
        } else {
            0.0
        }
    }

    /// Ask for a sound.
    pub(crate) fn snd(&mut self, s: Sfx) {
        self.sounds.push((s, 1.0));
    }
    /// Ask for a sound at a volume.
    pub(crate) fn snd_at(&mut self, s: Sfx, volume: f32) {
        self.sounds.push((s, volume));
    }

    /// A word over (`x`, `y`) for a moment, or over the words that are there already.
    pub(crate) fn pop(&mut self, text: &'static str, x: f32, mut y: f32) {
        // (18 px is a word's height with its ink; it has risen 22 px a second since it came up.)
        while self.pops.iter().any(|w| w.ttl > 0.0 && w.text != text && (w.x - x).abs() < 130.0 && (w.y - (POP_SECS - w.ttl) * 22.0 - y).abs() < 18.0) { y -= 18.0; }
        let fresh = Pop { text, x, y, ttl: POP_SECS };
        let slot = self.pops.iter().position(|w| w.ttl <= 0.0 || w.text == text).unwrap_or(0);
        self.pops[slot] = fresh;
    }

    /// A hit splash at (`x`, `y`): `big` for a knockdown, `blocked` for a
    /// guard.
    pub(crate) fn spark(&mut self, x: f32, y: f32, big: bool, blocked: bool) {
        let life = if big { 0.26 } else { 0.17 };
        let fresh = Spark { x, y, ttl: life, life, blocked };
        for s in &mut self.hitspark {
            if s.ttl <= 0.0 {
                *s = fresh;
                return;
            }
        }
        self.hitspark[0] = fresh;
    }
}

/// Order each roster entry once, separating adjacent home groups and keeping
/// the requested finalists at the end. Fall back to the roster ring if needed.
pub(crate) fn ordered_ladder(pick: usize, homes: &[usize], finalists: &[usize]) -> Vec<usize> {
    /// Fills the ladder one opponent at a time, going back when stuck: the finals in their order at the end, and
    /// never two from one home in a row.
    fn place(ring: &[usize], homes: &[usize], finals: &[usize], out: &mut Vec<usize>) -> bool {
        if out.len() == ring.len() {
            return true;
        }
        let early = ring.len() - finals.len();
        for &who in ring {
            let fits = if out.len() < early { !finals.contains(&who) } else { finals[out.len() - early] == who };
            if !fits || out.contains(&who) {
                continue;
            }
            if out.last().is_some_and(|&prev| homes[prev] == homes[who]) {
                continue;
            }
            out.push(who);
            if place(ring, homes, finals, out) {
                return true;
            }
            out.pop();
        }
        false
    }

    if homes.is_empty() {
        return Vec::new();
    }
    let pick = pick % homes.len();
    let ring = (1..homes.len()).map(|step| (pick + step) % homes.len()).collect::<Vec<_>>();
    let finals = finalists.iter().copied().filter(|who| ring.contains(who)).collect::<Vec<_>>();
    let mut ladder = Vec::with_capacity(ring.len());
    if place(&ring, homes, &finals, &mut ladder) {
        ladder
    } else {
        ring
    }
}
