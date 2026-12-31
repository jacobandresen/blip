//! Warlock's rules (blip-spec's `games/warlock`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use macroquad::prelude::KeyCode;

const NEVER: f32 = 9999.0;

/// `crowd`: the chamber's own monsters stand where its map has them, until play begins; then nobody is home, unless it is left
/// `whole`.
struct Tower {
    g: Game,
    whole: bool,
    crowd: bool,
    from: Cell,
    monster_from: Cell,
    light: Cell,
    bolts_cast: i32,
    reveals: i32,
    fires_cast: i32,
    whelp_steps: i32,
    /// Of many slain monsters, how many left gold, haste and a life; and how many were slain.
    pockets: [i32; 4],
}

impl Tower {
    fn new() -> Self {
        let here = Cell { c: 1, r: 1 };
        let mut s = Self {
            g: Game::new(), whole: false, crowd: true, from: here, monster_from: here, light: here, bolts_cast: 0, reveals: 0, fires_cast: 0, whelp_steps: 0,
            pockets: [0; 4],
        };
        s.g.start_game();
        s.begin();
        s
    }

    fn begin(&mut self) {
        self.g.intro = 0.0;
        self.from = self.g.wizards[0].tile;
        self.crowd = true;
    }

    fn empty(&mut self) {
        if !self.whole && std::mem::take(&mut self.crowd) { self.g.enemies.clear(); }
    }

    /// One step, and no further: whatever it leads to has happened.
    fn step(&mut self, key: KeyCode) {
        self.frame(&[key]);
        while self.g.wizards[0].moving { self.frame(&[]); }
    }

    /// How far she has to walk to the nearest monster or stone, or to the way down once it is open: a share of all the squares.
    fn left_to_do(&self) -> f64 {
        let (g, me) = (&self.g, self.g.wizards[0].tile);
        let walk = blip::grid::Map::new(FIELD, &[(me.c, me.r)], |(c, r)| g.walls.floor(c, r));
        let foes = g.enemies.iter().filter(|e| !e.gone).map(|e| e.tile);
        let stones = g.runes.iter().filter(|r| !r.cleansed).map(|r| r.tile);
        let steps = foes.chain(stones).chain(g.exit_open.then_some(g.exit)).filter_map(|t| walk.steps((t.c, t.r))).min();
        steps.unwrap_or(COLS * ROWS) as f64 / (COLS * ROWS) as f64
    }

    fn stand(&mut self, c: i32, r: i32, facing: Dir) {
        self.g.place_wizard(0, Cell { c, r });
        self.g.wizards[0].facing = facing;
    }

    /// A monster at `tile`, standing still.
    fn put(&mut self, kind: EnemyKind, tile: Cell) -> &mut Enemy {
        self.empty();
        self.monster_from = tile;
        self.g.enemies.push(Enemy {
            kind, tile, from: tile, lerp: 1.0, step_t: NEVER, step: 1.0, dir: Dir::Right, visible: kind != EnemyKind::Wraith, revealed: 0.0,
            flash: WRAITH_FLASH_ON, hunting: false, target: tile, lunging: false, windup: 0.0, charge: 0.0, shot_cd: NEVER, gone: false, face_left: false,
        });
        self.g.start_monsters = self.g.enemies.len();
        self.g.enemies.last_mut().expect("the one just put there")
    }

    fn ahead(&self, tiles: f64) -> Cell {
        let t = self.g.wizards[0].tile;
        Cell { c: t.c + tiles as i32, r: t.r }
    }

    fn touch(&mut self, what: &str) -> bool {
        while self.g.wizards[0].moving { self.frame(&[]); }
        let tile = self.ahead(0.0);
        self.empty();
        match kind(what) {
            Some(kind) => { self.put(kind, tile); }
            None if what == "fireball" => self.g.fires.push(fire(tile, Dir::Right)),
            None => return false,
        }
        self.frame(&[]);
        self.g.enemies.clear();
        self.g.fires.clear();
        true
    }

    /// The light cast beside every stone.
    fn clean(&mut self) {
        let home = self.g.wizards[0].tile;
        for i in 0..self.g.runes.len() {
            self.g.place_wizard(0, self.g.runes[i].tile);
            self.g.reveal(0);
        }
        self.g.place_wizard(0, home);
    }

    fn slay(&mut self) {
        self.crowd = false;
        for i in 0..self.g.enemies.len() { self.g.kill_enemy(i, 1); }
        self.g.potions.clear();
    }

    /// A bolt from beside the Warlock's circle.
    fn strike(&mut self) {
        let Some(wl) = &self.g.warlock else { return };
        let at = wl.circles[wl.circle];
        self.stand(at.c - 1, at.r, Dir::Right);
        self.g.wizards[0].protect = NEVER;
        self.tap(&[BLIP_KEY_F]);
        self.hold(&[], 0.1);
    }

    fn linger(&mut self) {
        if let Some(wl) = &mut self.g.warlock { (wl.state, wl.timer) = (WState::Pausing, 1.1); }
    }

    /// How many monsters step where another stands, in twenty minutes with a wizard they cannot hurt.
    fn in_one_another(&self) -> f64 {
        let mut met = 0;
        for _ in 0..20 {
            let mut s = Self::new();
            blip::spec::Rules::given(&mut s, "chamber", self.g.sess.level as f64);
            s.whole = true;
            let mut together = 0;
            for _ in 0..3600 {
                s.g.wizards[0].protect = NEVER;
                s.frame(&[]);
                let on = |i: usize| s.g.enemies[..i].iter().any(|o| !o.gone && !s.g.enemies[i].gone && o.tile == s.g.enemies[i].tile);
                let now = (1..s.g.enemies.len()).filter(|&i| on(i)).count();
                met += now.saturating_sub(together);
                together = now;
            }
        }
        met as f64
    }

    /// A step onto a stone of the spell circle: the next one, or another.
    fn stone(&mut self, right: bool) {
        while self.g.bonus.as_ref().is_some_and(Bonus::showing) { self.frame(&[]); }
        let Some(b) = &self.g.bonus else { return };
        let at = b.stones[b.done + usize::from(!right)];
        self.stand(at.c - 1, at.r, Dir::Right);
        self.step(BLIP_KEY_D);
    }

    /// The wisp has something of this kind for its goal.
    fn wisp_at(&self, mut kind: impl Iterator<Item = (f32, f32)>) -> f64 { yes(self.g.wisp_goal().is_some_and(|goal| kind.any(|at| at == goal))) }
}

fn kind(name: &str) -> Option<EnemyKind> {
    Some(match name {
        "imp" => EnemyKind::Imp,
        "wraith" => EnemyKind::Wraith,
        "hound" => EnemyKind::Spellhound,
        "gargoyle" => EnemyKind::Gargoyle,
        _ => return None,
    })
}

fn fire(tile: Cell, dir: Dir) -> Projectile { Projectile::new(Proj::Fireball, tile, dir) }

fn steps(a: Cell, b: Cell) -> f64 { f64::from((a.c - b.c).abs() + (a.r - b.r).abs()) }

impl Played for Tower {
    fn frame(&mut self, keys: &[KeyCode]) {
        self.empty();
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        let was = (g.wizards[0].bolt_cd, g.wizards[0].reveal_cd, g.fires.len(), g.whelp.as_ref().map(|w| w.tile), g.sess.level);
        match g.state {
            State::Title => g.update_title(DT),
            State::Play => {
                g.try_join();
                g.cast_spells();
                g.update_play(DT);
            }
            State::Dead => g.update_dead(DT),
            State::Over => g.check_over_again(DT),
            State::Bonus => g.update_bonus(DT),
        }
        self.bolts_cast += i32::from(g.wizards[0].bolt_cd > was.0);
        self.reveals += i32::from(g.wizards[0].reveal_cd > was.1);
        self.fires_cast += i32::from(g.fires.len() > was.2);
        self.whelp_steps += i32::from(g.whelp.as_ref().map(|w| w.tile) != was.3);
        if g.sess.level != was.4 { self.begin(); }
    }
}

impl blip::spec::Rules for Tower {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        if let Some(kind) = fact.strip_suffix(" ahead").and_then(kind) {
            let tile = self.ahead(v);
            self.put(kind, tile);
            return true;
        }
        if let Some(kind) = fact.strip_prefix("roaming ").and_then(kind) {
            let e = self.put(kind, Cell { c: 4, r: 1 });
            let step = enemy_step(e);
            e.step_t = step;
            return true;
        }
        let g = &mut self.g;
        match fact {
            "chamber" => { g.sess.level = v as i32; g.load_room(); self.begin(); }
            "just entered" => g.intro = INTRO_SECS,
            "its monsters are home" => self.whole = true,
            "lives" => g.lives[0] = v as i32,
            "second lives" => { g.lives[1] = v as i32; g.active[1] = v > 0.0; }
            "score" => g.sess.score = v as i32,
            "fell here" => g.died_this_room = v > 0.0,
            "wizard at column" => { let r = self.ahead(0.0).r; self.g.place_wizard(0, Cell { c: v as i32, r }); }
            "wizard at row" => { let c = self.ahead(0.0).c; self.g.place_wizard(0, Cell { c, r: v as i32 }); }
            "facing a wall" => g.wizards[0].facing = Dir::Up,
            "second wizard ahead" => { let tile = self.ahead(v); self.g.place_wizard(1, tile); }
            "imps in line" => for i in 0..v as i32 { self.put(EnemyKind::Imp, Cell { c: 4 + i, r: 1 }); },
            "imp at the start" => { self.put(EnemyKind::Imp, Cell { c: 1, r: 1 }); }
            "monsters at first" => g.start_monsters = v as usize,
            "wraith closing in" => { let tile = self.ahead(v); self.put(EnemyKind::Wraith, tile).step_t = 0.0; }
            "waking gargoyle" => self.put(EnemyKind::Gargoyle, Cell { c: 7, r: 9 }).shot_cd = 0.0,
            "waking gargoyle under a wall" => self.put(EnemyKind::Gargoyle, Cell { c: 3, r: 3 }).shot_cd = 0.0,
            "waking gargoyle between walls" => self.put(EnemyKind::Gargoyle, Cell { c: 7, r: 11 }).shot_cd = 0.0,
            "fireball at the far end" => g.fires.push(fire(Cell { c: 13, r: 1 }, Dir::Left)),
            "potion ahead" => { let tile = self.ahead(v); self.g.drop_potion(tile, PotionKind::Gold); }
            "tiles from the stone" => { let t = g.runes[0].tile; self.stand(t.c + v as i32, t.r, Dir::Right); }
            "stone is clean" => g.runes[0].cleansed = v > 0.0,
            "wraith tiles from the stone" => { let t = g.runes[0].tile; self.put(EnemyKind::Wraith, Cell { c: t.c + v as i32, r: t.r }); }
            "monster at the far gate" => if v > 0.0 { let tile = g.gates[0].b; self.put(EnemyKind::Imp, tile); },
            "he lingers" => if v > 0.0 { self.linger(); },
            "the spell circle" => { g.sess.level = 6; g.state = State::Bonus; g.start_bonus(); self.crowd = false; }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if let Some(what) = act.strip_prefix("touch ").filter(|w| !w.ends_with("stone") && !w.ends_with("stones")) { return self.touch(what); }
        match act {
            "right" => self.hold(&[BLIP_KEY_D], v),
            "down" => self.hold(&[BLIP_KEY_S], v),
            "wait a moment" => {}
            "bolt" => for _ in 0..v as i32 { self.tap(&[BLIP_KEY_F]); },
            "hold bolt" => self.hold(&[BLIP_KEY_F], v),
            "reveal" => { self.light = self.g.wizards[0].tile; self.tap(&[BLIP_KEY_G]); }
            "slay many" => {
                for _ in 0..40_000 {
                    self.put(EnemyKind::Imp, Cell { c: 7, r: 3 });
                    self.g.kill_enemy(0, 1);
                    self.g.enemies.clear();
                    (self.g.fx, self.g.magic) = (Fx::new(), Magic::default());
                    self.pockets[3] += 1;
                    if let Some(p) = self.g.potions.pop() {
                        self.pockets[match p.kind { PotionKind::Gold => 0, PotionKind::Haste => 1, PotionKind::Life => 2 }] += 1;
                    }
                }
            }
            "drink gold" | "drink haste" | "drink life" => {
                let tile = self.ahead(0.0);
                self.g.drop_potion(tile, match act { "drink gold" => PotionKind::Gold, "drink haste" => PotionKind::Haste, _ => PotionKind::Life });
                self.frame(&[]);
            }
            "clean the stones" => self.clean(),
            "slay the monsters" => self.slay(),
            "do both" => { self.clean(); self.slay(); }
            "go down" => {
                let to = self.g.exit;
                self.stand(to.c - 1, to.r, Dir::Right);
                self.step(BLIP_KEY_D);
            }
            "strike the whelp" => {
                let Some(w) = &mut self.g.whelp else { return true };
                w.step_t = NEVER;
                let dir = DIRS.into_iter().find(|d| self.g.walls.floor(w.tile.c - d.delta().0, w.tile.r - d.delta().1)).expect("a way to it");
                let (c, r) = (w.tile.c - dir.delta().0, w.tile.r - dir.delta().1);
                self.stand(c, r, dir);
                self.tap(&[BLIP_KEY_F]);
                self.hold(&[], 0.1);
            }
            "step on the gate" => {
                let to = self.g.gates[0].a;
                self.stand(to.c + 1, to.r, Dir::Left);
                self.step(BLIP_KEY_A);
            }
            "bolt at him" => self.strike(),
            "break wards" => for _ in 0..v as i32 { self.linger(); self.strike(); },
            "touch right stones" => for _ in 0..v as i32 { self.stone(true); },
            "touch wrong stone" => self.stone(false),
            "second wizard joins" => self.tap(&[BLIP_KEY_J]),
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let here = g.wizards[0].tile;
        let share = |of: i32, all: i32, per: f64| f64::from(of) / f64::from(all.max(1)) * per;
        let potions = self.pockets[0] + self.pockets[1] + self.pockets[2];
        Some(match fact {
            "chamber" => g.sess.level as f64,
            "seconds you last standing still" | "seconds until the first is found, of many" => {
                let lasted: Vec<usize> = (0..100).map(|_| {
                    let mut s = Self::new();
                    s.given("chamber", f64::from(g.sess.level));
                    s.whole = true;
                    let from = s.g.lives[0];
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.lives[0] == from }).count()
                }).collect();
                (if fact.ends_with("still") { lasted.iter().sum::<usize>() / 100 } else { lasted.into_iter().min()? }) as f64 / 60.0
            }
            "monsters that step where another stands" => self.in_one_another(),
            "lives" => g.lives[0] as f64,
            "second lives" => g.lives[1] as f64,
            "wizards" => g.active.iter().filter(|a| **a).count() as f64,
            "score" => g.sess.score as f64,
            "what is left to do, share away" => self.left_to_do(),
            "went" => steps(here, self.from),
            "wizard is down" => yes(g.state == State::Dead),
            "bolts" => g.bolts.len() as f64,
            "bolts cast" => self.bolts_cast as f64,
            "reveals" => self.reveals as f64,
            "monsters" => g.enemies.iter().filter(|e| !e.gone).count() as f64,
            "monsters at the start" => g.enemies.iter().filter(|e| !e.gone && e.tile == g.player_spawn).count() as f64,
            "monster went" => steps(g.enemies.last()?.tile, self.monster_from),
            "monster speed" => 1.0 / g.enemies.last()?.step as f64,
            "wraith shows" => yes(g.enemies.iter().find(|e| e.kind == EnemyKind::Wraith)?.visible),
            "hound is where the light was" => yes(g.enemies.iter().find(|e| e.kind == EnemyKind::Spellhound)?.tile == self.light),
            "wings are up" => yes(g.enemies.iter().any(|e| e.windup > 0.0)),
            "fireballs" => g.fires.len() as f64,
            "fireballs cast" => self.fires_cast as f64,
            "fireball goes" => match g.fires.first()?.dir { Dir::Up => 1.0, Dir::Right => 2.0, Dir::Down => 3.0, Dir::Left => 4.0 },
            "potions" => g.potions.len() as f64,
            "potions in a hundred" => share(potions, self.pockets[3], 100.0),
            "gold in ten" => share(self.pockets[0], potions, 10.0),
            "haste in ten" => share(self.pockets[1], potions, 10.0),
            "lives in ten" => share(self.pockets[2], potions, 10.0),
            "stones left" => g.runes.iter().filter(|r| !r.cleansed).count() as f64,
            "way down is open" => yes(g.exit_open),
            "the way down says" => g.left_to_do() as f64,
            "what to press shows" => yes(g.stone_beside(0).is_some()),
            "wisp" => yes(g.wisp_goal().is_some()),
            "wisp at a stone" => self.wisp_at(g.runes.iter().map(|r| center(r.tile))),
            "wisp at a monster" => self.wisp_at(g.enemies.iter().map(enemy_px)),
            "wisp at the way down" => self.wisp_at(std::iter::once(center(g.exit))),
            "whelp" => yes(g.whelp.is_some()),
            "whelp steps" => self.whelp_steps as f64,
            "next chamber pays double" => yes(g.double_next),
            "chamber pays double" => yes(g.double),
            "at the far gate" => yes(here == g.gates[0].b),
            "gate is open" => yes(g.gates[0].cooldown <= 0.0),
            "he lingers" => yes(g.warlock.as_ref()?.state == WState::Pausing),
            "wards" => g.warlock.as_ref()?.wards as f64,
            "circle" => g.warlock.as_ref()?.circle as f64 + 1.0,
            "circles sealed" => g.warlock.as_ref()?.sealed.iter().filter(|s| **s).count() as f64,
            "in the spell circle" => yes(g.state == State::Bonus),
            "stones are showing" => yes(g.bonus.as_ref()?.showing()),
            "mirrored" => yes(g.player_spawn.c > COLS as i32 / 2),
            "extra imps" => {
                let room = room_for(g.sess.level);
                (g.enemies.len() - room.imps.len() - room.wraiths.len() - room.hounds.len() - room.gargoyles.len()) as f64
            }
            "game over" => yes(g.state == State::Over),
            _ => return None,
        })
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let g = &self.g;
        let at = Cell { c: column - 1, r: row - 1 };
        Some(if g.walls.get(at.c, at.r) { "wall" }
            else if at == g.player_spawn { "wizard" }
            else if at == g.exit && Walls::in_bounds(at.c, at.r) { "way down" }
            else if g.runes.iter().any(|r| r.tile == at) { "cursed stone" }
            else if g.gates.iter().any(|p| p.a == at || p.b == at) { "gate" }
            else if let Some(e) = g.enemies.iter().find(|e| e.tile == at) {
                match e.kind { EnemyKind::Imp => "imp", EnemyKind::Wraith => "wraith", EnemyKind::Spellhound => "hound", EnemyKind::Gargoyle => "gargoyle" }
            }
            else if g.warlock.as_ref().is_some_and(|w| w.circles.contains(&at)) { "circle" }
            else { "nothing" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("warlock", Tower::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        Tower { whole: true, ..Tower::new() }
    };
    blip::play::serve((WIN_W, WIN_H), whole, |t| t.g.wizard_px(0));
}
