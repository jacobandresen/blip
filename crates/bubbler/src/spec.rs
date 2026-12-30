//! Bubbler's rules (blip-spec's `bubbler.spec`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};

const NEVER: f32 = 9999.0;
const TRIES: usize = 400;

/// `walk` or `hop`.
type Moves = fn(&Game, &mut Enemy, f32, f32, Option<(f32, f32)>) -> bool;
const FLOOR: f32 = HUD + 23.0 * TILE;

/// `crowd`: the round's own monsters stand where its map has them, until play begins; then the room is empty but for
/// one that takes no part, so it does not end; unless it is left `whole`.
const ROOM: f32 = (COLS + ROWS) as f32 * TILE;
struct Room { g: Game, sfx: Sounds, whole: bool, crowd: bool, from: (f32, f32), bubble: (f32, f32), jumped: f32, fastest: f32 }

impl Room {
    fn new() -> Self {
        let mut s = Self { g: Game::new(), sfx: Sounds::default(), whole: false, crowd: true, from: (0.0, 0.0), bubble: (0.0, 0.0), jumped: 0.0, fastest: 0.0 };
        s.g.start_game(false);
        s.begin();
        s
    }

    fn begin(&mut self) {
        self.g.state = State::Play;
        self.g.p[0].safe = 0.0;
        self.from = (self.g.p[0].x, self.g.p[0].y);
        self.crowd = true;
    }

    fn empty(&mut self) {
        if self.whole || !std::mem::take(&mut self.crowd) { return; }
        self.g.enemies = vec![Enemy::spawn(Kind::Ghost, 23.0 * TILE, HUD + TILE, false, 0.0)];
    }

    /// A monster on the floor, `tiles` ahead of the dragon.
    fn put(&mut self, kind: Kind, tiles: f64) -> &mut Enemy {
        self.empty();
        let mut e = Enemy::spawn(kind, self.g.p[0].x + tiles as f32 * TILE, FLOOR - E_H, false, 1.0);
        (e.on_ground, e.dodge_cd, e.shot_cd) = (kind != Kind::Ghost, 0.0, NEVER);
        self.fastest = 0.0;
        self.g.enemies.push(e);
        self.g.enemies.last_mut().expect("the one just put there")
    }

    /// How often a monster that goes away from the dragon turns to it when it makes up its mind, in a hundred.
    fn toward(kind: Kind, moves: Moves) -> f64 {
        let mut s = Self::new();
        s.put(kind, 8.0);
        let turned = (0..TRIES).filter(|_| {
            let mut e = *s.g.enemies.last().expect("the one just put there");
            (e.jump_cd, e.dir) = (0.0, 1.0);
            moves(&s.g, &mut e, DT, 1.0, Some((s.g.p[0].x, s.g.p[0].y)));
            e.dir < 0.0
        }).count();
        100.0 * turned as f64 / TRIES as f64
    }

    /// How far off the nearest is, loose or in a bubble; 1 is a room's width and height.
    fn nearest_monster(&self) -> f64 {
        let (g, p) = (&self.g, &self.g.p[0]);
        let caught = g.bubbles.iter().filter(|b| b.trapped.is_some()).map(|b| (b.x, b.y));
        let away = |(x, y): (f32, f32)| (x - p.x).abs() + (y - p.y).abs();
        g.enemies.iter().map(|e| (e.x, e.y)).chain(caught).map(away).fold(ROOM, f32::min) as f64 / ROOM as f64
    }

    fn playing(&self) -> usize { others(&self.g).filter(|e| matches!(e.social, Social::Play | Social::Squabble)).count() }

    fn float(&mut self, x: f32, y: f32, trapped: Option<(Kind, bool)>) {
        self.bubble = (x, y);
        self.g.bubbles.push(Bubble { x, y, vx: 0.0, age: 0.0, phase: Phase::Float, owner: 0, trapped, active: true, wob: 0.0, squish: 0.0 });
    }

    /// The dragon touches the first of `n` bubbles that touch each other.
    fn pop(&mut self, n: i32, trapped: Option<(Kind, bool)>) {
        let (x, y) = (self.g.p[0].cx(), self.g.p[0].cy());
        for i in 0..n { self.float(x + i as f32 * 24.0, y, trapped); }
        // Not just blown: a dragon does not pop its own in the first moment.
        for b in &mut self.g.bubbles { b.age = 1.0; }
        self.frame(&[]);
    }

    /// For a moment there is a `what`, `tiles` to the right of the dragon.
    fn touch(&mut self, what: &str, tiles: f64) -> bool {
        self.empty();
        let (x, y) = (self.g.p[0].cx() + tiles as f32 * TILE, self.g.p[0].cy());
        match what {
            "walker" => { self.put(Kind::Walker, tiles).y = y - E_H / 2.0; }
            "rock" | "spark" => self.g.shots.push(Shot { x, y, vx: 0.0, vy: 0.0, t: 0.0, spark: what == "spark", active: true }),
            "skull" => self.g.skull = Skull { active: true, x, y, speed: 0.0 },
            "pins" => self.g.pin_traps.push(PinTrap { c: (x / TILE) as usize, r: ((y - HUD) / TILE) as usize, t: PIN_WARN }),
            _ => return false,
        }
        self.frame(&[]);
        self.g.enemies.truncate(1);
        self.g.shots.clear();
        self.g.skull.active = false;
        true
    }
}

/// The one that only keeps the room from ending.
fn idles(e: &Enemy) -> bool { e.pop_in < 0.5 }
fn others(g: &Game) -> impl Iterator<Item = &Enemy> { g.enemies.iter().filter(|e| !idles(e)) }

impl Played for Room {
    fn frame(&mut self, keys: &[KeyCode]) {
        self.empty();
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        for e in g.enemies.iter_mut().filter(|_| !self.whole) {
            if idles(e) { (e.x, e.y, e.pop_in) = (23.0 * TILE, HUD + TILE, 0.0); }
            else if e.social == Social::None && e.social_cd > 0.0 { e.social_cd = NEVER; }
        }
        g.state_t += DT;
        let inp = [read(if g.two_up { &P1_KEYS } else { &SOLO }), read(&P2_KEYS)];
        let second = blip::two_players_allowed() && key_pressed(BLIP_KEY_J);
        update_screen(g, DT, inp, second, &self.sfx, true);
        self.jumped = self.jumped.max(self.from.1 - g.p[0].y);
        self.fastest = others(g).fold(self.fastest, |v, e| v.max(e.vx.abs()));
    }
}

impl blip::spec::Rules for Room {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        if let Some(kind) = fact.strip_suffix(" ahead") {
            match kind {
                "walker" => { self.put(Kind::Walker, v); }
                "hopper" => { self.put(Kind::Hopper, v); }
                "ghost" => self.put(Kind::Ghost, v).angry = self.g.round >= 3,
                "calm ghost" => { self.put(Kind::Ghost, v); }
                "clever" => { self.put(Kind::Clever, v); }
                "cheeky walker" => { let e = self.put(Kind::Walker, v); (e.seed, e.social_cd) = (0.0, 0.0); }
                "sleeper" => { let e = self.put(Kind::Walker, v); (e.social, e.social_t) = (Social::Nap, 6.0); }
                "sweet" => {
                    let x = self.g.p[0].x + v as f32 * TILE;
                    self.g.fruits.push(Fruit { x, y: FLOOR - 16.0, vx: 0.0, vy: 0.0, kind: 0, t: 0.0, on_ground: true, active: true });
                }
                _ => return false,
            }
            return true;
        }
        let g = &mut self.g;
        match fact {
            "round" => { g.load_round(v as usize - 1); self.begin(); }
            "its toys are home" => self.whole = true,
            "letters" => for k in 0..v as usize { g.letters.have[k] = true; },
            "hearts" => g.p[0].lives = v as i32,
            "score" => g.p[0].score = v as i32,
            "hat" => g.p[0].hat = v > 0.0,
            "tile" => { g.p[0].x = v as f32 * TILE + 2.0; self.from.0 = g.p[0].x; }
            "seconds gone" => g.round_t = v as f32,
            "dragon cannot be hurt" => g.p[0].safe = NEVER,
            "on a slope down to the right" => {
                let (r, c) = (0..ROWS).flat_map(|r| (0..COLS).map(move |c| (r, c))).find(|&(r, c)| g.tiles[r][c] == Tile::SlopeDown).expect("a slope");
                (g.p[0].x, g.p[0].y) = (c as f32 * TILE, HUD + r as f32 * TILE - P_H);
            }
            "on a trapdoor" => {
                let d = g.trapdoors[0];
                (g.p[0].x, g.p[0].y) = (d.c as f32 * TILE + 2.0, HUD + d.r as f32 * TILE - P_H);
            }
            "pins just down" => g.pin_traps[0].t = 0.0,
            "floating bubble" => self.float(8.0 * TILE, HUD + 15.0 * TILE, None),
            "bubble near the ceiling" => self.float(8.0 * TILE, HUD + 3.0 * TILE, None),
            "floating catch" => self.float(8.0 * TILE, HUD + 15.0 * TILE, Some((Kind::Walker, false))),
            "bubble below" => {
                // Over the hole, so the bubble is all there is to land on.
                (g.p[0].x, g.p[0].y) = (12.0 * TILE, HUD + 10.0 * TILE);
                self.float(12.5 * TILE, HUD + 13.5 * TILE, None);
            }
            "rock coming" => {
                let (x, y) = (g.p[0].cx() + v as f32 * TILE, g.p[0].cy());
                g.shots.push(Shot { x, y, vx: -ROCK_V, vy: 0.0, t: 0.0, spark: false, active: true });
            }
            "clever on the ledge above" => { let e = self.put(Kind::Clever, 1.0); (e.y, e.on_ground) = (HUD + 15.0 * TILE - E_H, true); }
            "two about to meet" => for tiles in [4.0, 5.5] { let e = self.put(Kind::Walker, tiles); (e.social_cd, e.seed) = (0.0, 0.3); },
            "flock" => {
                (self.g.p[0].x, self.g.p[0].safe) = (22.0 * TILE, NEVER);
                for x in [40.0, 90.0, 150.0, 210.0] { self.put(Kind::Walker, 0.0).x = x; }
            }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if let Some(what) = act.strip_prefix("touch ") { return self.touch(what, 0.0); }
        if let Some(what) = act.strip_suffix(" this far off") { return self.touch(what, v); }
        match act {
            "right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "jump" => {
                while !self.g.p[0].on_ground { self.frame(&[]); }
                self.tap(&[BLIP_KEY_UP]);
            }
            "blow" => {
                let p = &self.g.p[0];
                self.bubble = (p.cx() + p.face * 14.0, p.cy());
                self.tap(&[BLIP_KEY_SPACE]);
            }
            "press" => self.tap(&[BLIP_KEY_SPACE]),
            "fall" => self.hold(&[], v),
            "fall holding jump" => self.hold(&[BLIP_KEY_UP], v),
            "pop caught" => self.pop(v as i32, Some((Kind::Walker, false))),
            "pop empty" => self.pop(v as i32, None),
            "eat sweet" => {
                let (x, y) = (self.g.p[0].cx() - 8.0, self.g.p[0].cy() - 8.0);
                self.g.fruits.push(Fruit { x, y, vx: 0.0, vy: 0.0, kind: v as usize - 1, t: 1.0, on_ground: true, active: true });
                self.frame(&[]);
            }
            "catch letter" => {
                let (x, y) = (self.g.p[0].cx(), self.g.p[0].cy());
                let which = self.g.letters.have.iter().position(|h| !h).expect("a letter to catch");
                self.g.letters.afloat.push(letters::Letter { which, x, y, t: 1.0, rest: 1.0 });
                self.frame(&[]);
            }
            "it wants to leap" => { self.g.enemies.last_mut().expect("a monster").jump_cd = 0.0; self.frame(&[]); }
            "it wants to throw" => { self.g.enemies.last_mut().expect("a monster").shot_cd = 0.0; self.frame(&[]); }
            "come near" => { self.g.p[0].x = self.g.enemies.last().expect("a monster").x - 2.5 * TILE; }
            "they play" => while self.playing() < 2 {
                self.g.enemies.truncate(1);
                self.given("two about to meet", 1.0);
                self.frame(&[]);
            },
            "dance begins" => assert!((0..1800).any(|_| { self.frame(&[]); self.g.party.dancing }), "no dance in half a minute"),
            "catch a dancer" => {
                let i = self.g.enemies.iter().position(|e| e.social == Social::Dance).expect("a dancer");
                let e = self.g.enemies.remove(i);
                self.float(e.x, e.y, Some((e.kind, false)));
            }
            "clear the room" => { self.crowd = false; self.g.enemies.clear(); self.frame(&[]); }
            "second dragon joins" => self.tap(&[BLIP_KEY_J]),
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let p = &g.p[0];
        let tiles = |v: f32| (v / TILE) as f64;
        let mood = |m: Social| yes(others(g).any(|e| e.social == m));
        Some(match fact {
            "hearts" => p.lives as f64,
            "second hearts" => g.p[1].lives as f64,
            "dragons" => g.p.iter().filter(|p| p.joined).count() as f64,
            "hat" => yes(p.hat),
            "score" => p.score as f64,
            "nearest monster, share away" => self.nearest_monster(),
            "seconds until you are touched standing still" => {
                let frames: usize = (0..100).map(|_| {
                    let mut s = Self::new();
                    s.given("round", g.round as f64 + 1.0);
                    s.whole = true;
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.p[0].hat && s.g.p[0].lives == 5 }).count()
                }).sum();
                frames as f64 / 60.0 / 100.0
            }
            "round" => g.round as f64 + 1.0,
            "tile" => tiles(p.x - 2.0),
            "went" => tiles(p.x - self.from.0),
            "jumped" => tiles(self.jumped),
            "up" => tiles(FLOOR - P_H - p.y),
            "goes up" => yes(p.vy < 0.0),
            "falls" => yes(p.dead_t > 0.0),
            "slides" => if p.vx > 20.0 { 2.0 } else if p.vx < -20.0 { 4.0 } else { 0.0 },
            "trapdoor open" => yes(g.trapdoors[0].state == DoorState::Open),
            "pins show" => yes(g.pin_traps[0].warning()),
            "pins up" => yes(g.pin_traps[0].sprung()),
            "bubbles" => g.bubbles.len() as f64,
            "bubble went" => tiles((g.bubbles.first()?.x - self.bubble.0).abs()),
            "bubble rose" => tiles(self.bubble.1 - g.bubbles.first()?.y),
            "bubble tile" => tiles(g.bubbles.first()?.x),
            "bubble floats" => yes(g.bubbles.first()?.phase == Phase::Float),
            "caught" => g.bubbles.iter().filter(|b| b.trapped.is_some()).count() as f64,
            "letters afloat" => g.letters.afloat.len() as f64,
            "letters" => g.letters.have.iter().filter(|h| **h).count() as f64,
            "sweets" => g.fruits.len() as f64,
            "best sweet" => g.fruits.iter().map(|f| f.kind + 1).max()? as f64,
            "angry monsters" => others(g).filter(|e| e.angry).count() as f64,
            "fastest" => tiles(self.fastest),
            "leaps" => yes(others(g).any(|e| !e.on_ground)),
            "jumps the bubble" => yes(others(g).any(|e| e.crouch > 0.0 || e.vy < 0.0)),
            "shots" => g.shots.len() as f64,
            "teases" => mood(Social::Tease),
            "runs off" => mood(Social::Scamper),
            "sleeps" => mood(Social::Nap),
            "gasps" => mood(Social::Gasp),
            "playing" => self.playing() as f64,
            "meetings that end in play, in a hundred" => {
                let played = (0..TRIES).filter(|_| {
                    let mut s = Self::new();
                    s.given("two about to meet", 1.0);
                    s.frame(&[]);
                    s.playing() == 2
                }).count();
                100.0 * played as f64 / TRIES as f64
            }
            "clever is level with the dragon" => yes((g.enemies.last()?.y - p.y).abs() < TILE),
            "dancers" => others(g).filter(|e| e.social == Social::Dance).count() as f64,
            "angry after" => hurry_at(g.round) as f64,
            "skull after" => skull_at(g.round) as f64,
            "skull speed" => tiles(g.skull.speed),
            "skull is at the dragon" => yes(g.skull.active && (g.skull.x - p.cx()).hypot(g.skull.y - p.cy()) < TILE),
            "pace" => monster_pace(g.round) as f64,
            "leaps toward the dragon in a hundred" => Self::toward(Kind::Hopper, hop),
            "walks turned toward the dragon in a hundred" => Self::toward(Kind::Walker, walk),
            "a catch lasts" => trap_life(g.round) as f64,
            "game over" => yes(g.state == State::Over),
            "won" => yes(g.state == State::Won),
            _ => return None,
        })
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let (Ok(r), Ok(c)) = (usize::try_from(row - 1), usize::try_from(column - 1)) else { return Some("nothing") };
        if r >= ROWS || c >= COLS { return Some("nothing"); }
        let g = &self.g;
        let here = |x: f32, y: f32, h: f32| ((x - 2.0) / TILE).round() as usize == c && ((y + h - HUD) / TILE).round() as usize == r + 1;
        Some(match g.tiles[r][c] {
            Tile::Block => "platform",
            Tile::SlopeUp => "slope down to the left",
            Tile::SlopeDown => "slope down to the right",
            Tile::Trapdoor => "trapdoor",
            Tile::Empty if g.pin_traps.iter().any(|t| (t.c, t.r) == (c, r)) => "pins",
            Tile::Empty if g.water_heads.contains(&(c, r)) => "waterfall's top",
            Tile::Empty if g.water[r][c] => "waterfall",
            Tile::Empty if here(g.p[0].spawn.0, g.p[0].spawn.1, P_H) => "first dragon",
            Tile::Empty if here(g.p[1].spawn.0, g.p[1].spawn.1, P_H) => "second dragon",
            Tile::Empty => g.enemies.iter().find(|e| here(e.x, e.y, E_H)).map_or("nothing", |e| match e.kind {
                Kind::Walker => "walker",
                Kind::Hopper => "hopper",
                Kind::Ghost => "ghost",
                Kind::Clever => "clever",
            }),
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("bubbler", Room::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        Room { whole: true, ..Room::new() }
    };
    blip::play::serve((WIN_W, WIN_H), whole, |r| (r.g.p[0].cx(), r.g.p[0].cy()));
}
