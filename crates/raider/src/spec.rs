//! Raider's rules (blip-spec's `games/raider`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_G, BLIP_KEY_J, BLIP_KEY_K, BLIP_KEY_S, BLIP_KEY_W};
use blip::macroquad::input::KeyCode;

const NEVER: f32 = 9999.0;
/// The sky's width, which the spec measures in.
const SKY: f32 = WIN_W as f32;

/// `came`: the shortest and the longest wait, and the fewest and the most hits, of the many that came.
struct Sky {
    g: Game,
    sfx: Sounds,
    from: f32,
    took: f32,
    hits: i32,
    came: (f64, f64, i32, i32),
    share: [f64; 2],
    largest: usize,
    /// How near two planes of a flight came to each other, a share of the sky.
    near: f64,
    /// How far from the middle of the plane the next thing that hits it is.
    aside: f32,
    ways: [bool; 3],
    beam_due: bool,
    chain: u8,
    fallen: f32,
    /// Seconds since the ace rolled.
    rested: f32,
    flak: (f32, f32),
    /// The sky's own planes, boats and crates come.
    whole: bool,
}

impl Sky {
    fn new() -> Self {
        let mut s = Self {
            g: Game::new(), sfx: Sounds { shoot: vec![Default::default(); 5], ..Sounds::default() }, from: 0.0, took: 0.0, hits: 0,
            came: (f64::MAX, 0.0, i32::MAX, 0), share: [0.0; 2], largest: 0, near: 0.0, aside: 0.0, ways: [false; 3], beam_due: false, chain: 0, fallen: 0.1, rested: NEVER,
            flak: (0.0, 0.0), whole: false,
        };
        s.g.start_game();
        s.airborne();
        s
    }

    /// In the fight at once, without the take-off.
    fn airborne(&mut self) {
        let g = &mut self.g;
        (g.state, g.player_y) = (State::Play, LAUNCH_END_Y);
        g.respawn_grace = Timer::default();
        self.from = g.player_x;
    }

    fn take_off(&mut self, keys: &[KeyCode]) {
        self.g.start_round();
        self.took = 0.0;
        while self.g.state == State::Launch {
            self.frame(keys);
            self.took += DT;
        }
    }

    fn centre(&self) -> (f32, f32) { (self.g.player_x + PLAYER_W as f32 / 2.0, self.g.player_y + PLAYER_H as f32 / 2.0) }

    /// A plane alone, flying straight down (or up) the sky, that holds its fire; which slot it is in.
    fn put(&mut self, kind: EnemyKind, (x, y): (f32, f32), up: bool) -> usize {
        // A flight with nobody left in it makes room at once.
        for i in 0..MAX_FLIGHTS { self.g.flights[i].active &= self.g.enemies.iter().any(|e| e.active && e.flight == i); }
        let heading = if up { std::f32::consts::PI } else { 0.0 };
        spawn_flight(&mut self.g, kind, Formation::Solo, x, y, heading, &[Leg::Straight(60.0)]);
        let i = self.g.enemies.iter().position(|e| e.active && e.t == 0.0).expect("the one just put there");
        self.g.enemies[i].fire_timer.start(NEVER);
        i
    }

    /// Does an ace, alone in the middle of the sky, roll out of the way of a burst?
    fn burst_at_ace(&mut self) -> bool {
        self.clear();
        let i = self.put(EnemyKind::Ace, (SKY / 2.0, 200.0), false);
        self.g.enemies[i].jink_cd = ACE_JINK_REST - self.rested;
        self.g.bullets[0] = Round { x: SKY / 2.0, y: 260.0, vx: 0.0, vy: BULLET_SPEED, r: 2.0, bounced: false, active: true };
        move_enemies(&mut self.g, 0.001, false, &self.sfx);
        self.g.bullets[0].active = false;
        self.g.enemies[i].jink != 0.0
    }

    fn shoot_down(&mut self, kind: EnemyKind) {
        let i = self.put(kind, (SKY / 2.0, 100.0), false);
        shoot_down(&mut self.g, i, &self.sfx, false);
    }

    fn clear(&mut self) {
        for e in &mut self.g.enemies { e.active = false; }
        for f in &mut self.g.flights { f.active = false; }
    }

    /// A round at (`x`, `y`), as if it had just flown there.
    fn round(&mut self, x: f32, y: f32) {
        for b in &mut self.g.bullets { b.active = false; }
        self.g.bullets[0] = Round { x, y, vx: 0.0, vy: BULLET_SPEED, r: 2.0, bounced: true, active: true };
        let starts = std::array::from_fn(|i| (self.g.bullets[i].x, self.g.bullets[i].y));
        hit_with_bullets(&mut self.g, &self.sfx, &starts, &mut [false; MAX_PLAYER_BULLETS]);
    }

    /// Rounds at what `at` says until it is gone, counting them.
    fn shoot(&mut self, at: impl Fn(&Game) -> Option<(f32, f32)>) {
        self.hits = 0;
        while let Some((x, y)) = at(&self.g) {
            self.round(x, y);
            self.hits += 1;
            assert!(self.hits < 1000, "it cannot be shot down");
        }
    }

    fn struck(&mut self, by: &str) -> bool {
        let (px, py) = self.centre();
        // The beam lies across the sky: it passes ahead, not beside.
        let (x, y) = if by == "beam" { (px, py - self.aside) } else { (px + self.aside, py) };
        match by {
            "round" => { pool_spawn(&mut self.g.enemy_bullets, Bullet { x, y, vx: 0.0, vy: 0.0, active: true }); }
            "burst" => { pool_spawn(&mut self.g.flak_bursts, FlakBurst { x, y, t: 0.0, active: true }); }
            "plane" => { self.put(EnemyKind::Grunt, (x, y), false); }
            "beam" => self.beam(y),
            "laser" => {
                self.g.sess.level = 6;
                self.giant();
                let l = &mut self.g.boss.lasers[0];
                (l.at, l.phase, l.t) = ((x, y), LaserPhase::Firing, LASER_FIRE);
            }
            _ => return false,
        }
        self.frame(&[]);
        for b in &mut self.g.enemy_bullets { b.active = false; }
        for b in &mut self.g.flak_bursts { b.active = false; }
        self.g.barrier.active = false;
        self.clear();
        true
    }

    /// The giant, arrived.
    fn giant(&mut self) {
        start_boss(&mut self.g, &self.sfx);
        self.g.boss_intro = Timer::default();
        (self.g.boss.entered, self.g.boss.y) = (true, (HUD_H + 40) as f32);
    }

    fn beam(&mut self, y: f32) {
        spawn_barrier(&mut self.g, &self.sfx);
        (self.g.barrier.y, self.g.barrier.warmup) = (y, Timer::default());
    }

    fn island(&mut self, size: u8) {
        spawn_island_sized(&mut self.g, size);
        self.g.islands[0].y = 60.0;
    }

    /// The waits before the next of many of a kind.
    fn many(&mut self, mut next: impl FnMut(&mut Game, &Sounds) -> f32) {
        for _ in 0..400 {
            let wait = f64::from(next(&mut self.g, &self.sfx));
            self.came.0 = self.came.0.min(wait);
            self.came.1 = self.came.1.max(wait);
        }
    }

    fn attacks(&mut self) {
        for _ in 0..1500 {
            self.g.spawn_timer.start(DT / 2.0);
            send_waves(&mut self.g, DT, &self.sfx);
            let wait = f64::from(self.g.spawn_timer.remaining());
            self.came = (self.came.0.min(wait), self.came.1.max(wait), 0, 0);
            for f in pool(&self.g.flights) {
                self.largest = self.largest.max(f.members as usize);
                self.ways[1] |= f.y == 30.0;
                self.ways[2] |= f.y > WIN_H as f32;
            }
            self.ways[0] |= self.g.bandit.1 > 0.0;
            (self.g.bandit, self.g.bandit_rest) = ((0.0, 0.0), 0.0);
            self.clear();
        }
    }

    /// How near two planes of one flight come to each other, over a hundred attacks flown to their end.
    fn fly_attacks(&mut self) {
        let mut least = f32::MAX;
        for _ in 0..100 {
            self.clear();
            send_flights(&mut self.g);
            for _ in 0..600 {
                move_enemies(&mut self.g, DT, false, &self.sfx);
                let there: Vec<_> = pool_iter(&self.g.enemies).collect();
                for (i, a) in there.iter().enumerate() {
                    for b in &there[..i] { if a.flight == b.flight { least = least.min((a.x - b.x).hypot(a.y - b.y)); } }
                }
            }
        }
        self.clear();
        self.near = f64::from(least / SKY);
    }

    fn fall(&mut self, kind: EnemyKind) {
        const N: i32 = 20_000;
        let (mut guns, mut repairs) = (0, 0);
        for _ in 0..N {
            self.shoot_down(kind);
            for p in &mut self.g.powerups { guns += i32::from(std::mem::take(&mut p.active)); }
            for p in &mut self.g.health_pickups { repairs += i32::from(std::mem::take(&mut p.active)); }
            self.g.fx = Fx::new();
        }
        self.share = [guns, repairs].map(|n| f64::from(n) * 100.0 / f64::from(N));
    }
}

fn pool(flights: &[Flight]) -> impl Iterator<Item = &Flight> { flights.iter().filter(|f| f.active) }

fn middle(x: f32, y: f32, (w, h): (i32, i32)) -> (f32, f32) { (x + w as f32 / 2.0, y + h as f32 / 2.0) }

impl Played for Sky {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        if g.state == State::Play && !self.whole {
            for t in [&mut g.spawn_timer, &mut g.boat_timer, &mut g.island_timer, &mut g.crate_timer, &mut g.raft_timer, &mut g.boss.escort_timer] {
                t.start(NEVER);
            }
            if !self.beam_due { g.barrier_timer.start(NEVER); }
            if g.splutter_next > 1.0 { g.splutter_next = NEVER; }
        }
        match g.state {
            State::Title => update_title(g),
            State::Launch => { let k = if lead_fire(g) { LAUNCH_HURRY } else { 1.0 }; update_launch(g, DT * k, &self.sfx); }
            State::Play => update_play(g, DT, &self.sfx),
            State::Dead => update_dead(g, DT),
            State::Win => update_win(g, DT),
            State::Won => update_won(g, DT),
            State::Over => update_over(g, DT),
        }
    }
}

impl blip::spec::Rules for Sky {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "level" => {
                g.sess.level = v as i32;
                g.weapon_level = 1;
                g.start_round();
                self.airborne();
            }
            "lives" => g.sess.lives = v as i32,
            "health" => g.health = v as i32,
            "guns" => g.weapon_level = v as i32,
            "ammunition" => g.ammo = v as i32,
            "score" => g.sess.score = v as i32,
            "kills in a row" => g.streak.count = v as i32,
            "plane cannot be hurt" => g.respawn_grace.start(NEVER),
            "the enemy is on its way" => {
                self.whole = true;
                for t in [&mut g.boat_timer, &mut g.island_timer, &mut g.barrier_timer] { *t = Timer::default(); }
                g.start_round();
                self.airborne();
            }
            "engine about to cough" => g.splutter_next = 0.01,
            "planes in the chain" => self.chain = v as u8 - 1,
            "aside" => self.aside = v as f32 * SKY,
            "share of the fall gone" => self.fallen = v as f32,
            "fighter coming" | "fighter leaving" => { let (x, y) = self.centre(); self.put(EnemyKind::Grunt, (x, y - v as f32 * SKY), fact.ends_with("leaving")); }
            "flak gun away" => { let (x, y) = self.centre(); self.flak = (x, y - v as f32 * SKY); }
            "beam is due" => { g.barrier_timer.start(0.01); self.beam_due = true; }
            "enough planes are down" => g.wave_kills = g.wave_target,
            "laser is charging" | "laser is charging at the plane" => {
                self.giant();
                let at = self.centre();
                let l = &mut self.g.boss.lasers[0];
                (l.at, l.phase, l.t) = (at, LaserPhase::Charging, LASER_CHARGE);
                if !fact.ends_with("plane") { self.g.respawn_grace.start(NEVER); }
            }
            "strength left" => g.boss.hp = (f64::from(g.boss.max_hp) * v) as i32,
            "wingman in place" => if v == 0.0 { g.wing.x = 0.0; },
            "seconds since the ace rolled" => self.rested = v as f32,
            "seconds in place" => g.wing.slot_t = v as f32,
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if let Some(by) = act.strip_prefix("a ").and_then(|a| a.strip_suffix(" hits")) { return self.struck(by); }
        match act {
            "take off" => self.take_off(&[]),
            "take off holding fire" => self.take_off(&[BLIP_KEY_SPACE]),
            "right" => self.hold(&[BLIP_KEY_D], v),
            "left" => self.hold(&[BLIP_KEY_A], v),
            "forward" => self.hold(&[BLIP_KEY_W], v),
            "back" => self.hold(&[BLIP_KEY_S], v),
            "stay" => self.hold(&[], v),
            "fire" => self.hold(&[BLIP_KEY_SPACE], v),
            "one volley" => self.frame(&[BLIP_KEY_SPACE]),
            "break" => self.tap(&[BLIP_KEY_G]),
            "wingman slips out" => { self.g.wing.x = 0.0; self.hold(&[], v); place_in_slot(&mut self.g); }
            "wingman breaks" => self.tap(&[BLIP_KEY_K]),
            "both break" => self.tap(&[BLIP_KEY_G, BLIP_KEY_K]),
            "catch crate" | "catch gun" | "catch repair" | "fly over raft" => {
                let (x, y) = self.centre();
                let x = x + self.aside;
                // A raft's place is its middle, the others' their top left.
                let (x, y) = if act == "fly over raft" { (x, y) } else { (x - HEALTH_W / 2.0, y - HEALTH_H / 2.0) };
                let here = Powerup { x, y, active: true };
                match act {
                    "catch crate" => self.g.crates[0] = here,
                    "catch gun" => self.g.powerups[0] = here,
                    "fly over raft" => self.g.rafts[0] = here,
                    _ => self.g.health_pickups[0] = HealthPickup { x, y, active: true },
                }
                self.frame(&[]);
            }
            "catch medal" => { let (x, y) = self.centre(); self.g.medal = Some((x + self.aside, y)); self.frame(&[]); }
            "shoot down fighter" => self.shoot_down(EnemyKind::Grunt),
            "shoot down raider" => self.shoot_down(EnemyKind::Weaver),
            "shoot down ace" => self.shoot_down(EnemyKind::Ace),
            "shoot down formation" => {
                let form = match v as i32 { 2 => Formation::Pair, 3 => Formation::Vic, 4 => Formation::Diamond, _ => Formation::BigVic };
                spawn_flight(&mut self.g, EnemyKind::Grunt, form, SKY / 2.0, 100.0, 0.0, &[Leg::Straight(6.0)]);
                for i in 0..MAX_ENEMIES { if self.g.enemies[i].active { shoot_down(&mut self.g, i, &self.sfx, false); } }
            }
            "shoot it down" => {
                let i = self.g.enemies.iter().position(|e| e.active).expect("a plane");
                shoot_down(&mut self.g, i, &self.sfx, false);
            }
            "a burning plane meets a fighter" => {
                let i = self.put(EnemyKind::Grunt, (SKY / 2.0, 100.0), false);
                let w = new_wreck(&self.g.enemies[i]);
                self.g.wrecks[0] = Wreck { t: w.dur * self.fallen, chain: self.chain, ..w };
                update_wrecks(&mut self.g, 0.001, &self.sfx);
            }
            "many rounds hit" => {
                const N: i32 = 20_000;
                let mut glances = 0;
                for _ in 0..N {
                    self.put(EnemyKind::Grunt, (SKY / 2.0, 100.0), false);
                    self.g.bullets[0] = Round { x: SKY / 2.0, y: 100.0, vx: 0.0, vy: BULLET_SPEED, r: 2.0, bounced: false, active: true };
                    glances += i32::from(matches!(hit_planes(&mut self.g, &self.sfx, 0, (SKY / 2.0, 100.0)), Some(Strike::Glanced)));
                    self.clear();
                    self.g.fx = Fx::new();
                }
                self.share[0] = f64::from(glances) * 100.0 / f64::from(N);
            }
            "many aces fall" => self.fall(EnemyKind::Ace),
            "many fighters fall" => self.fall(EnemyKind::Grunt),
            "it is ready to fire" => for e in &mut self.g.enemies { e.fire_timer.start(0.001); },
            "many bursts at an ace" => {
                const N: usize = 4000;
                self.share[0] = (0..N).filter(|_| self.burst_at_ace()).count() as f64 * 10.0 / N as f64;
            }
            "ace rolls" => while !self.burst_at_ace() {},
            "ace from behind is called" => warn_bandit(&mut self.g),
            "many attacks come" => self.attacks(),
            "many attacks fly past" => self.fly_attacks(),
            "many crates come" => self.many(|g, sfx| {
                g.crate_timer.start(0.001);
                update_crates(g, DT, sfx);
                for c in &mut g.crates { c.active = false; }
                g.crate_timer.remaining()
            }),
            "many rafts come" => self.many(|g, sfx| {
                g.raft_timer.start(0.001);
                update_rafts(g, DT, sfx);
                for r in &mut g.rafts { r.active = false; }
                g.raft_timer.remaining()
            }),
            "many boats come" => self.many(|g, _| {
                g.boat_timer.start(0.001);
                update_background(g, DT);
                for b in &mut g.boats { b.active = false; }
                g.boat_timer.remaining()
            }),
            "many islands come" => self.many(|g, _| {
                g.island_timer.start(0.001);
                update_background(g, DT);
                g.islands[0].active = false;
                g.island_timer.remaining()
            }),
            "many coughs come" => self.many(|g, sfx| {
                (g.splutter_next, g.splutter_t) = (0.001, -1.0);
                update_splutter(g, DT, sfx);
                g.splutter_next
            }),
            "many beams come" => {
                let mut hits = (i32::MAX, 0);
                self.many(|g, sfx| {
                    spawn_barrier(g, sfx);
                    hits = (hits.0.min(g.barrier.hp), hits.1.max(g.barrier.hp));
                    g.barrier.active = false;
                    g.barrier_timer.remaining()
                });
                (self.came.2, self.came.3) = hits;
            }
            "shoot boat" => {
                spawn_boat(&mut self.g);
                self.g.boats[0].y = 100.0;
                self.shoot(|g| g.boats[0].active.then(|| middle(g.boats[0].x, g.boats[0].y, (BOAT_W, BOAT_H))));
            }
            "shoot small island" | "shoot middle island" | "shoot large island" => {
                self.island(match act { "shoot small island" => 0, "shoot middle island" => 1, _ => 2 });
                self.shoot(|g| g.islands[0].active.then(|| middle(g.islands[0].x, g.islands[0].y, ISLAND_SIZES[g.islands[0].size as usize])));
            }
            "it fires" => fire_flak(&mut self.g, self.flak.0, self.flak.1, &self.sfx),
            "beam comes" => spawn_barrier(&mut self.g, &self.sfx),
            "shoot motor down" => {
                self.beam(BARRIER_START_Y);
                self.shoot(|g| g.barrier.active.then_some((g.barrier.motor_x, g.barrier.y)));
            }
            "shoot the ace down" => self.shoot(|g| g.enemies.iter().find(|e| e.active).map(|e| middle(e.x, e.y, (ENEMY_W, ENEMY_H)))),
            "let it fly" => {}
            "giant comes" => start_boss(&mut self.g, &self.sfx),
            "shoot gun off" => self.shoot(|g| (g.boss.turrets[0].hp > 0).then(|| { let (x, y) = turret_pos(g, 0); (x, y - BULLET_H / 2.0) })),
            "shoot laser off" => self.shoot(|g| (g.boss.lasers[0].hp > 0).then(|| {
                let l = &g.boss.lasers[0];
                // just beside its middle, clear of the guns
                let (x, y) = mount_pos(g, l.fx, l.fy);
                (x + 6.0, y - BULLET_H / 2.0)
            })),
            "last hit on the giant" => {
                self.g.boss.hp = 1;
                let (x, y) = (self.g.boss.x + 2.0, self.g.boss.y + 2.0);
                hit_boss(&mut self.g, x, y, &self.sfx);
            }
            "shoot gun on land" => {
                self.g.land_dist = land::COAST_DIST + 200.0;
                let (x, d) = (self.g.batteries[0].x, self.g.batteries[0].d);
                self.shoot(|g| (g.batteries[0].hp > 0).then_some((x, 200.0 - d)));
            }
            "wingman joins" => self.tap(&[BLIP_KEY_J]),
            "wingman is shot down" => { self.g.wing.health = 1; hurt_wingman(&mut self.g, &self.sfx); }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let spec = &BOSS_SPECS[g.boss.tier];
        let gunners = |p: BossPattern| yes(spec.patterns.contains(&p));
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "health" => g.health as f64,
            "guns" => g.weapon_level as f64,
            "ammunition" => g.ammo as f64,
            "seconds you last standing still" => {
                let frames: usize = (0..100).map(|_| {
                    let mut s = Self::new();
                    s.given("level", g.sess.level as f64);
                    s.given("the enemy is on its way", 1.0);
                    let from = s.g.sess.lives;
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.sess.lives == from }).count()
                }).sum();
                frames as f64 / 60.0 / 100.0
            }
            "score" => g.sess.score as f64,
            "level" => g.sess.level as f64,
            "kills in a row" => g.streak.count as f64,
            "medal" => yes(g.medal.is_some()),
            "take-off took" => self.took as f64,
            "taking off" => yes(g.state == State::Launch),
            "flying" => yes(g.state == State::Play),
            "game over" => yes(g.state == State::Over),
            "won" => yes(g.state == State::Won),
            "went" => ((g.player_x - self.from) / SKY) as f64,
            "airspeed" => g.airspeed as f64,
            "stalls" => yes(g.stall_fall > 0.0),
            "first cough after" => SPLUTTER_FIRST as f64,
            "shortest wait" => self.came.0,
            "longest wait" => self.came.1,
            "fewest hits" => self.came.2 as f64,
            "most hits" => self.came.3 as f64,
            "rounds" => pool_iter(&g.bullets).count() as f64,
            "enemy rounds" => pool_iter(&g.enemy_bullets).count() as f64,
            "planes" => active_enemies(g) as f64,
            "glances in a hundred" | "guns left in a hundred" | "dodges in ten" => self.share[0],
            "it slid" => f64::from((pool(&g.flights).next()?.x / SKY - 0.5).abs()),
            "repairs left in a hundred" => self.share[1],
            "planes of a flight come within" => self.near,
            "largest formation" => self.largest as f64,
            "aces from behind come" => yes(self.ways[0]),
            "pincers come" => yes(self.ways[1]),
            "pairs from behind come" => yes(self.ways[2]),
            "flak guns" => FLAK_GUNS[g.islands[0].size as usize].len() as f64,
            "hits it took" => self.hits as f64,
            "shells" => pool_iter(&g.flak).count() as f64,
            "beam" => yes(g.barrier.active),
            "beam came down" => ((g.barrier.y - BARRIER_START_Y) / SKY) as f64,
            "duel" => yes(g.duel == Duel::On),
            "giant" => yes(g.boss.active),
            "planes to shoot down" => g.wave_target as f64,
            "hits the giant takes" => g.boss.max_hp as f64,
            "fighters come with it" => yes(g.boss.escort_timer.active()),
            "rounds in a burst" => boss_burst_len(g.boss.tier) as f64,
            "a fighter's guns rest" => gun_rest(EnemyKind::Grunt, g.sess.level as f32 - 1.0) as f64,
            "bursts before it reloads" => g.boss.turrets[0].ammo as f64 / boss_burst_len(g.boss.tier) as f64,
            "reloading takes" => RELOAD_SECS as f64,
            "fans" => gunners(BossPattern::Fan),
            "aims" => gunners(BossPattern::Aimed),
            "sweeps" => gunners(BossPattern::Sweep),
            "curtains" => gunners(BossPattern::Curtain),
            "laser burns" => yes(g.boss.lasers[0].phase == LaserPhase::Firing),
            "seconds between bursts" => boss_burst_gap(g) as f64,
            "over land" => yes(land::coast_y(g).is_some_and(|y| y > 0.0)),
            "guns along the coast" => g.batteries.iter().filter(|b| b.d < 750.0).count() as f64,
            "wingman flies" => yes(g.wing.flying()),
            "wingman lives" => g.wing.lives as f64,
            "wingman health" => g.wing.health as f64,
            "wingman guns" => g.wing.weapon as f64,
            _ => return None,
        })
    }

    /// The giant from above, tail first: twenty-one places across its span, ten along it.
    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let b = &self.g.boss;
        let here = |fx: f32, fy: f32| (11 + (fx * 10.0).round() as i32, 10 - (fy * 9.0).round() as i32) == (column, row);
        Some(if b.lasers[..b.n_lasers].iter().any(|l| here(l.fx, l.fy)) { "laser" }
            else if b.turrets[..b.n_turrets].iter().any(|t| here(t.fx, t.fy)) { "gun" }
            else { "nothing" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("raider", Sky::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut s = Sky { whole: true, ..Sky::new() };
        s.g.start_game();
        s
    };
    blip::play::serve((WIN_W, WIN_H), whole, Sky::centre);
}
