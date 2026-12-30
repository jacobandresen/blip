//! Brawler's rules (blip-spec's `brawler.spec`) played on the game.

use super::*;
use blip::spec::yes;

/// What the other does while nothing else is asked of them.
#[derive(Copy, Clone, PartialEq)]
enum Foe { Idle, GuardHigh, GuardLow, Crouch }

/// Ryuka against Brutus in the middle of a round: the clock stands still until a rule sets it. What the last act did is
/// in `damage` (and `landed` blows), `blow` and `from` (where it began).
struct Bout {
    g: Game, foe: Foe, also: Option<Input>, distance: Option<f32>, alone: bool, wall: bool, clock: bool,
    thinks: bool, damage: i32, landed: i32, blow: MoveData, from: f32, second: bool, tap: f32, trick: u8, air: f32, reels: f32, was_hit: bool, brothers: usize,
}

const NAMES: [(&str, Special); 15] = [
    ("bolt", Special::ChiBolt), ("charge", Special::BullRush), ("leaping kick", Special::TalonKick), ("laser", Special::LaserVision),
    ("drive-by", Special::DriveBy), ("nunchaku", Special::Nunchaku), ("one-inch punch", Special::OneInch),
    ("call for help", Special::Call), ("rise", Special::Rise), ("counter", Special::Counter), ("grab", Special::Grab),
    ("quake", Special::Quake), ("flurry", Special::Flurry), ("slide", Special::Slide), ("step", Special::Step),
];
const HOMES: [&str; STAGES] = ["the docks", "the moonlit temple", "the air base", "the bath house", "the river village",
    "the crystal fortress", "the rooftop", "the street", "the pagoda", "the island", "the colosseum"];
const STAGE: f32 = WIN_W as f32;
const WALL: f32 = STAGE - WALL_MARGIN;

fn fighter(name: &str) -> Option<usize> { (0..ROSTER).find(|&w| FIGHTERS[w].name.eq_ignore_ascii_case(name)) }

fn press(id: MoveId) -> Input {
    let mut i = Input::default();
    match id {
        MoveId::LowPunch | MoveId::Throw | MoveId::JumpPunch => i.punch_low = true,
        MoveId::HighPunch => (i.punch_high, i.right) = (true, true),
        MoveId::LowKick | MoveId::JumpKick => i.kick_low = true,
        MoveId::HighKick => (i.kick_high, i.right) = (true, true),
        MoveId::Sweep => (i.kick_low, i.down) = (true, true),
        MoveId::Uppercut => (i.punch_low, i.down) = (true, true),
        MoveId::FlyingKick => (i.kick_high, i.up) = (true, true),
        MoveId::Trick(n) => i.trick = Some(n),
        _ => i.special = true,
    }
    i
}

fn frames(secs: f64) -> usize { (secs * 60.0).round() as usize }

impl Bout {
    fn new() -> Self {
        let mut g = Game::new();
        g.sess.reset(1);
        g.start_match(0);
        g.p[1] = Fighter::new(1, 440.0, -1.0);
        (g.state, g.untouched, g.fruit_due) = (State::Fight, false, false);
        Self { g, foe: Foe::Idle, also: None, distance: None, alone: false, wall: false, clock: false, thinks: false, damage: 0, landed: 0,
            blow: move_data(MoveId::LowPunch), from: 200.0, second: false, tap: 0.0, trick: 0, air: 0.0, reels: 0.0, was_hit: false, brothers: 0 }
    }

    /// One frame of whatever screen the game is on, the player pressing `me`.
    fn frame(&mut self, me: Input) {
        let g = &mut self.g;
        let (mine, health, called, frozen) = (g.p[0].health, g.p[1].health, g.helpers.iter().flatten().count(), g.hitstop > 0.0);
        let mut foe = self.also.take().unwrap_or_default();
        let away = g.p[1].facing > 0.0;
        if matches!(self.foe, Foe::GuardHigh | Foe::GuardLow) { (foe.left, foe.right) = (away, !away); }
        foe.down |= matches!(self.foe, Foe::GuardLow | Foe::Crouch);
        if self.thinks && g.state == State::Fight { foe = cpu_turn(g, 1, F); }
        match g.state {
            State::Vs => update_vs(g, F, false),
            State::RoundIntro => update_round_intro(g, F),
            State::Fight => {
                if !self.clock { g.clock = ROUND_SECS; }
                step_fight(g, F, me, foe);
            }
            State::Training => update_training(g, F, me, false),
            State::RoundEnd => update_round_end(g, F),
            State::MatchEnd => update_match_end(g, F),
            State::Continue => update_continue(g, F, false),
            State::Bonus => { update_bonus(g, F, me); }
            State::Challenger => update_challenger(g, F),
            State::Won if g.shadow_due() => await_shadow(g, F),
            State::Title | State::Select | State::Over | State::Won => {}
        }
        g.sounds.clear();
        if !frozen && g.p[0].airborne() { self.air += F; }
        if !frozen && g.p[1].act == Act::Hitstun { self.reels += F; }
        self.was_hit |= g.p[0].health < mine;
        let lost = health - g.p[1].health;
        if lost > 0 { (self.damage, self.landed) = (self.damage + lost, self.landed + 1); }
        self.brothers += g.helpers.iter().flatten().count().saturating_sub(called);
    }

    fn idle(&mut self, n: usize) { for _ in 0..n { self.frame(Input::default()); } }

    /// Stand the two so that a blow reaching `reach` lands.
    fn place(&mut self, reach: f32) {
        for f in &mut self.g.p { f.push = 0.0; }
        (self.damage, self.landed, self.air, self.reels) = (0, 0, 0.0, 0.0);
        let gap = if self.alone { STAGE } else { self.distance.map_or(reach * 0.9, |d| d * STAGE) };
        let p = &mut self.g.p;
        if self.wall { p[1].x = WALL; p[0].x = WALL - gap; }
        else { p[0].x = p[0].x.min(WALL - gap).max(WALL_MARGIN); p[1].x = (p[0].x + gap).min(WALL); }
        self.from = p[0].x;
    }

    fn done(&self) -> bool {
        let g = &self.g;
        g.hitstop <= 0.0 && g.p[0].act != Act::Attack && !g.p[0].airborne() && !g.bolts.iter().any(|b| b.active)
            && !g.drivebys.iter().any(|d| d.active)
    }

    /// Press `inp` and see the blow out (a counter: until it is ready).
    fn press(&mut self, inp: Input) {
        self.frame(inp);
        for _ in 0..30 { if self.g.p[0].act != Act::Attack { self.idle(1); } }
        self.blow = self.g.p[0].scaled(move_data(self.g.p[0].mv));
        if self.g.p[0].throwing(Special::Counter) { return self.idle(6); }
        self.see_out();
    }

    /// Until everybody is done. Whoever guards stands still until the blow arrives.
    fn see_out(&mut self) {
        let x = self.g.p[1].x;
        for _ in 0..400 {
            if self.done() { break; }
            if self.foe != Foe::Idle && self.g.p[0].act == Act::Attack && !self.g.p[0].hit_done { self.g.p[1].x = x; }
            self.idle(1);
        }
    }

    fn blow(&mut self, id: MoveId) {
        let range = |id| attack_range(&self.g.p[0], id);
        let reach = match id {
            MoveId::Throw => throw_range(&self.g.p[0]),
            MoveId::Special => 220.0,
            MoveId::Trick(n) => match self.g.p[0].arch().trick(n as usize).0 {
                Special::ChiBolt | Special::LaserVision | Special::DriveBy | Special::Step | Special::Counter | Special::Call => 220.0,
                Special::BullRush | Special::TalonKick | Special::Slide | Special::Quake => 105.0,
                Special::Nunchaku | Special::Flurry => 80.0,
                Special::Rise | Special::Grab | Special::OneInch => 60.0,
            },
            id => range(id),
        };
        self.place(reach);
        if matches!(id, MoveId::JumpPunch | MoveId::JumpKick) {
            self.frame(Input { up: true, ..Input::default() });
            self.idle(26);
        }
        self.press(press(id));
    }

    /// The buttons one after the other (true a kick), each as soon as the one before lets it.
    fn run(&mut self, keys: &[bool]) {
        self.place(attack_range(&self.g.p[0], MoveId::LowPunch));
        for &kick in keys {
            for _ in 0..90 {
                if self.g.hitstop <= 0.0 && (self.g.p[0].free() || self.g.p[0].can_cancel()) { break; }
                self.idle(1);
            }
            self.frame(press(if kick { MoveId::LowKick } else { MoveId::LowPunch }));
            self.blow = self.g.p[0].scaled(move_data(self.g.p[0].mv));
        }
        self.see_out();
    }

    /// The other strikes: until the blow has arrived, or has missed.
    fn others(&mut self, id: MoveId, reach: f32) {
        for _ in 0..60 { if !self.g.p[1].free() { self.idle(1); } }
        self.place(reach);
        let ready = self.g.p[1].scaled(move_data(id)).startup;
        let tap = ready - self.tap * 60.0;
        let mut inp = press(id);
        (inp.left, inp.right) = (inp.right, false);
        self.also = Some(inp);
        for k in 0..240 {
            let toward = self.tap > 0.0 && k == tap.round() as usize;
            self.frame(Input { right: toward, ..Input::default() });
            let g = &self.g;
            if k > 2 && g.hitstop <= 0.0 && !g.bolts.iter().any(|b| b.active) && (g.p[1].hit_done || g.p[1].act != Act::Attack) { break; }
        }
        self.tap = 0.0;
    }

    /// The fight decided for `side`, up to the screen after its result.
    fn decide(&mut self, side: usize) {
        self.g.state = State::Fight;
        self.g.p[side].rounds = 1;
        self.g.p[1 - side].health = 0;
        for _ in 0..900 {
            self.idle(1);
            if !matches!(self.g.state, State::Fight | State::RoundEnd | State::MatchEnd) { break; }
        }
        self.g.sess.score = 0;
    }

    /// The nearest barrel struck `times` times, with a rest between, so that no two make a run.
    fn barrel(&mut self, id: MoveId, times: usize) {
        for _ in 0..times {
            let Some(b) = self.g.barrels.iter().find(|b| b.hp > 0 && b.wait <= 0.0) else { return };
            self.g.p[0].x = b.x - 45.0;
            self.frame(press(id));
            self.idle(60);
        }
    }

    /// How long fight `n`'s opponent takes between two thoughts, at the least and the most, and how many heavy blows
    /// in a hundred they mean to guard.
    fn mind(&self) -> (f64, f64, f64) {
        const TIMES: i32 = 20_000;
        let mut g = Game::new();
        g.start_match(self.g.opponent_index);
        g.state = State::Fight;
        (g.p[0].act, g.p[0].mv) = (Act::Attack, MoveId::HighKick);
        g.p[1].x = g.p[0].x + attack_range(&g.p[0], MoveId::HighKick);
        let (mut least, mut most, mut guards) = (f64::MAX, 0.0f64, 0);
        for _ in 0..TIMES {
            g.cpu_delay = 0.0;
            cpu_turn(&mut g, 1, F);
            (least, most) = (least.min(f64::from(g.cpu_delay)), most.max(f64::from(g.cpu_delay)));
            guards += i32::from(cpu_think(&mut g) == CpuPlan::Block);
        }
        (least, most, f64::from(guards) * 100.0 / f64::from(TIMES))
    }
}

/// The game by its keys, against whoever the ladder sends.
impl blip::testing::Played for Bout {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, F);
        match self.g.state {
            State::Fight => update_fight(&mut self.g, F),
            State::Bonus => update_bonus_stage(&mut self.g, F),
            State::Continue => continue_screen(&mut self.g, F),
            _ => self.frame(Input::default()),
        }
        self.g.sounds.clear();
    }
}

impl blip::spec::Rules for Bout {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        if let Some(who) = fighter(fact) { g.pick = who; g.p[0] = Fighter::new(who, 200.0, 1.0); return true; }
        if let Some(who) = fact.strip_prefix("against ").and_then(fighter) { g.p[1] = Fighter::new(who, 440.0, -1.0); return true; }
        match fact {
            "a new round" => { g.start_round(); self.clock = true; }
            "health" => g.p[0].health = v as i32,
            "other health" => g.p[1].health = v as i32,
            "seconds left" => { g.clock = v as f32; g.fruit_due = true; self.clock = true; }
            "distance" => self.distance = Some(v as f32),
            "close" | "a step apart" => {
                let gap = if fact == "close" { nearest(&g.p) } else { 0.6 * STAND_H };
                (g.p[1].x, self.distance) = (g.p[0].x + gap, Some(gap / STAGE));
            }
            "nobody near" => self.alone = true,
            "other thinks" => (self.thinks, self.clock) = (true, true),
            "other far away" => (g.p[0].x, g.p[1].x) = (WALL_MARGIN, WALL),
            "other against the wall" => self.wall = true,
            "spirit" => g.p[0].spirit = v as f32,
            "last blow was a low punch" => g.p[0].last_kind = kind_of(&Fighter { mv: MoveId::LowPunch, ..g.p[0] }),
            "last blow was a low kick" => g.p[0].last_kind = kind_of(&Fighter { mv: MoveId::LowKick, ..g.p[0] }),
            "survival" => g.survival = Some(0),
            "other does nothing" | "other does not guard" => {}
            "other guards standing" => self.foe = Foe::GuardHigh,
            "other guards crouching" => self.foe = Foe::GuardLow,
            "other crouches" => self.foe = Foe::Crouch,
            "other is in the air" => { (g.p[1].y, g.p[1].vy, g.p[1].act) = (FLOOR_Y - 60.0, -200.0, Act::Air); }
            "other is in the middle of a blow" => g.p[1].start_attack(MoveId::HighKick),
            "other throws a bolt too" => { g.p[1] = Fighter::new(0, 440.0, -1.0); self.also = Some(press(MoveId::Trick(0))); }
            "other has taken blows in a row" => g.p[1].combo = v as i32,
            "other has lately lost" => g.p[1].daze = v as f32,
            "other has been dizzy" => g.p[1].dazed = v > 0.0,
            "round has had its first blow" => g.untouched = v == 0.0,
            "points" => g.sess.score = v as i32,
            "rounds won" => g.p[0].rounds = v as i32,
            "rounds lost" => g.p[1].rounds = v as i32,
            "fight" => { g.start_match(v as usize - 1); g.state = State::Fight; }
            "training" => g.start_training(),
            "two players" => (g.mode, g.state, g.pick, g.pick2) = (Mode::Versus, State::Select, 3, 3),
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        let toward = Input { right: true, ..Input::default() };
        match act {
            "low punch" => self.blow(MoveId::LowPunch),
            "high punch" => self.blow(MoveId::HighPunch),
            "low kick" => self.blow(MoveId::LowKick),
            "high kick" => self.blow(MoveId::HighKick),
            "sweep" => self.blow(MoveId::Sweep),
            "uppercut" => self.blow(MoveId::Uppercut),
            "throw" => self.blow(MoveId::Throw),
            "jump punch" => self.blow(MoveId::JumpPunch),
            "jump kick" => self.blow(MoveId::JumpKick),
            "flying kick" => self.blow(MoveId::FlyingKick),
            "strong trick 1" => self.blow(MoveId::Trick(0)),
            "strong trick 2" => self.blow(MoveId::Trick(1)),
            "strong trick 3" => self.blow(MoveId::Trick(2)),
            "weak trick" => self.blow(MoveId::Special),
            "do nothing" => self.idle(20),
            "low punch at once" => for _ in 0..10 { self.frame(press(MoveId::LowPunch)); },
            "jump and hold toward" => {
                self.frame(Input { up: true, ..Input::default() });
                while self.g.p[0].airborne() { self.frame(toward); }
            }
            "high kick with a low punch this long before its end" => {
                self.place(0.0);
                self.frame(press(MoveId::HighKick));
                let m = self.g.p[0].scaled(move_data(MoveId::HighKick));
                let whole = f64::from((m.startup + m.active + m.recovery) * F);
                self.idle(frames(whole - v) - 1);
                self.frame(press(MoveId::LowPunch));
                for _ in 0..30 { self.idle(1); self.second |= self.g.p[0].mv == MoveId::LowPunch; }
            }
            "low punch and at once a high kick" => {
                self.place(attack_range(&self.g.p[0], MoveId::LowPunch));
                self.frame(press(MoveId::LowPunch));
                while !self.g.p[0].hit_done || self.g.hitstop > 0.0 { self.idle(1); }
                for _ in 0..3 { self.frame(press(MoveId::HighKick)); }
                self.second = self.g.p[0].mv == MoveId::HighKick;
            }
            "punch punch" => self.run(&[false; 2]),
            "punch punch punch" => self.run(&[false; 3]),
            "kick kick" => self.run(&[true; 2]),
            "kick kick kick" => self.run(&[true; 3]),
            "own combo" => {
                let keys: Vec<bool> = self.g.p[0].arch().combo.0.bytes().map(|b| b == b'K').collect();
                self.run(&keys);
            }
            "tap toward this long before the blow" => self.tap = v as f32,
            "other's high kick lands" => self.others(MoveId::HighKick, attack_range(&self.g.p[1], MoveId::HighKick)),
            "other's first trick lands" => self.others(MoveId::Trick(0), 220.0),
            "jump toward" => {
                self.frame(Input { up: true, ..toward });
                while self.g.p[0].airborne() { self.idle(1); }
                self.idle(10);
            }
            "guard standing" | "guard crouching" => for _ in 0..frames(v) {
                let away = self.g.p[0].facing < 0.0;
                self.frame(Input { left: !away, right: away, down: act == "guard crouching", ..Input::default() });
            },
            "walk away" => for _ in 0..frames(v) { self.frame(Input { left: true, ..Input::default() }); },
            "walk toward" => for _ in 0..frames(v) { self.frame(toward); },
            "stick down toward punch" | "stick down back kick" | "stick back down toward kick" => {
                let mut stick = Motion::default();
                let mut now = 1.0;
                for word in act.split(' ') {
                    let inp = match word {
                        "down" => Input { down: true, ..Input::default() },
                        "toward" => toward,
                        "back" => Input { left: true, ..Input::default() },
                        _ => continue,
                    };
                    now += 0.1;
                    stick.watch(inp, 1.0, now);
                }
                self.trick = stick.trick(act.ends_with("kick"), now + 0.1).map_or(0, |n| n + 1);
            }
            "uppercut and a low kick on the way down" => {
                self.place(attack_range(&self.g.p[0], MoveId::Uppercut) - 6.0);
                self.frame(press(MoveId::Uppercut));
                for _ in 0..90 {
                    let kick = meets_falling(&self.g.p[0], &self.g.p[1]);
                    self.frame(if kick { press(MoveId::LowKick) } else { Input::default() });
                }
                self.see_out();
            }
            "eat the fruit" => { self.g.p[0].x = self.g.fruit.x; self.idle(1); }
            "win the fight" => self.decide(0),
            "lose the fight" => self.decide(1),
            "go on" => { self.idle(60); update_continue(&mut self.g, F, true); }
            "hit a barrel lightly" => self.barrel(MoveId::LowKick, v as usize),
            "hit a barrel hard" => self.barrel(MoveId::HighKick, v as usize),
            "break a barrel" => { self.g.barrels[0].hp = 1; self.barrel(MoveId::LowKick, 1); }
            "break the last barrel with ten seconds left" => {
                for b in &mut self.g.barrels[..4] { (b.hp, b.broke_t) = (0, 0.0); }
                self.g.barrels[4].hp = 1;
                self.g.clock = 10.6;
                self.barrel(MoveId::LowKick, 1);
            }
            "do three tricks" => for n in 0..3u8 {
                while self.g.lesson.is_some_and(|l| !l.done[n as usize]) { self.press(press(MoveId::Trick(n))); self.idle(60); }
            },
            "another player joins" => challenge(&mut self.g),
            "both choose the same" => for _ in 0..2 {
                let fire = MenuIn { fire: true, ..MenuIn::default() };
                update_menus(&mut self.g, [fire; 2]);
            },
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.idle(frames(secs)); }

    fn range(&self, fact: &str) -> Option<(f64, f64)> {
        (fact == "other thinks again after").then(|| { let (least, most, _) = self.mind(); (least, most) })
    }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let (me, foe) = (&g.p[0], &g.p[1]);
        let a = me.arch();
        let ladders = || (0..ROSTER).map(|pick| Game { pick, ..Game::new() }.build_ladder());
        for (n, nth) in ["first", "second", "third"].iter().enumerate() {
            if let Some(kind) = fact.strip_prefix(nth).and_then(|f| f.strip_prefix(" trick is a ")) {
                return NAMES.iter().find(|k| k.0 == kind).map(|k| yes(a.trick(n).0 == k.1));
            }
        }
        if let Some(name) = fact.strip_prefix("opponent is ").and_then(fighter) { return Some(yes(foe.who == name)); }
        if let Some(home) = fact.strip_prefix("at home at ") { return HOMES.iter().position(|h| *h == home).map(|h| yes(home_of(me.who) == h)); }
        if let Some(own) = fact.strip_prefix("own combo is ") {
            let is: Vec<&str> = a.combo.0.bytes().map(|b| if b == b'K' { "kick" } else { "punch" }).collect();
            return Some(yes(if is.is_empty() { own == "none" } else { is.join(" ") == own }));
        }
        Some(match fact {
            "fighting" => yes(g.state == State::Fight),
            "seconds left" => f64::from(g.clock),
            "health" => f64::from(me.health),
            "other health" => f64::from(foe.health),
            "was hit" => yes(self.was_hit),
            "damage" => f64::from(self.damage),
            "other is hurt" => yes(self.damage > 0),
            "blows landed" => f64::from(self.landed),
            "points" => f64::from(g.sess.score),
            "hits after" => f64::from(self.blow.startup * F),
            "open after a miss" => f64::from(self.blow.recovery * F),
            "strength of the blow" => f64::from(self.blow.damage),
            "other on the floor" => yes(foe.act == Act::Knockdown),
            "other cannot be hit" => yes(invulnerable(foe)),
            "other is open" => yes(foe.act == Act::Hitstun),
            "other reels for" => f64::from(self.reels),
            "other staggers" => yes(foe.stagger > 0.0),
            "other is dizzy" => yes(foe.dizzy > 0.0),
            "other is webbed" => yes(foe.webbed > 0.0),
            "other is against the wall" => yes(foe.x >= WALL - 0.5),
            "was pushed back" => yes(me.x < self.from - 1.0),
            "apart" => f64::from((me.x - foe.x).abs() / STAND_H),
            "is behind the other" => yes(me.x > foe.x),
            "was in the air" => f64::from(self.air),
            "crossed the stage by" => f64::from((me.x - self.from).abs() / STAGE),
            "another blow comes" | "second blow is under way" => yes(self.second),
            "trick" => f64::from(self.trick),
            "brothers came" => self.brothers as f64,
            "rounds won" => f64::from(me.rounds),
            "rounds lost" => f64::from(foe.rounds),
            "fruit lies there" => yes(g.fruit.ttl > 0.0),
            "fights" => RUNGS as f64,
            "seconds you last standing still" => {
                let lasted: usize = (0..50).map(|_| {
                    let mut s = Self::new();
                    s.given("fight", g.opponent_index as f64 + 1.0);
                    (s.thinks, s.clock) = (true, true);
                    (0..frames(45.0)).take_while(|_| { s.frame(Input::default()); s.g.p[0].health > 0 && s.g.state == State::Fight }).count()
                }).sum();
                lasted as f64 / 60.0 / 50.0
            }
            "fight" => g.opponent_index as f64 + 1.0,
            "each is met once" => yes(ladders().enumerate().all(|(pick, l)| (0..ROSTER).all(|w| l.iter().filter(|&&o| o == w).count() == usize::from(w != pick)))),
            "same place twice running" => yes(ladders().any(|l| l.windows(2).any(|w| home_of(w[0]) == home_of(w[1])))),
            "heavy blows guarded in a hundred" => self.mind().2,
            "opponent is easier" => {
                let mut fresh = Game::new();
                fresh.start_match(g.opponent_index);
                yes(g.difficulty < fresh.difficulty)
            }
            "asks to go on" => yes(g.state == State::Continue),
            "game is over" => yes(g.state == State::Over),
            "is champion" => yes(g.state == State::Won),
            "spirit" => f64::from(me.spirit),
            "fighting own shadow" => yes(g.shadow == Some(false) && g.p[1].who == g.p[0].who && g.state != State::Won),
            "has beaten" => f64::from(g.survival?),
            "fighting next" => yes(matches!(g.state, State::RoundIntro | State::Fight)),
            "parts of the car" => if g.state == State::Bonus && g.wrecking() { g.bonus_total as f64 } else { 0.0 },
            "barrels" => if g.state == State::Bonus { g.bonus_total as f64 } else { 0.0 },
            "barrels left" => g.barrels.iter().filter(|b| b.hp > 0).count() as f64,
            "barrels broken" => g.barrels.iter().filter(|b| b.broke_t >= 0.0).count() as f64,
            "lessons left" => g.lesson?.done.iter().filter(|d| !**d).count() as f64,
            "training is over" => yes(g.lesson.is_none()),
            "players" => if g.mode == Mode::Versus { 2.0 } else { 1.0 },
            "both choose" => yes(g.state == State::Select && g.locked == [false; 2]),
            "same fighter twice" => yes(g.pick == g.pick2 || g.locked != [true; 2]),
            "crosses the stage in" => f64::from((STAGE - 2.0 * WALL_MARGIN) / a.walk),
            "jumps higher than Ryuka by" => f64::from(a.jump_scale * a.jump_scale),
            "strength" => f64::from(a.power),
            "reach" => f64::from(a.reach * a.size),
            "size" => f64::from(a.size),
            _ => return None,
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("brawler", Bout::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut b = Bout::new();
        b.g = Game::new();
        b.g.sess.reset(1);
        b.g.start_match(0);
        b
    };
    blip::play::serve((WIN_W, WIN_H), whole, |b| (b.g.p[0].x, b.g.p[0].y - 40.0));
}
