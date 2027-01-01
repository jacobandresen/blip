//! The plushies' plans. Now and then a few of them put their heads together. Then either each goes to a way out of where the
//! dragon is, and when all are there they whistle and close in; or one of them teases the dragon and runs off to a spot whose
//! ways out its friends hold already, and one comes tiptoeing after. Whichever works on this player they do more often.
//! Finding ways, following ways out, sharing the posts and learning are blip-ai's.

use super::*;
use blip::ai::{self, Cell, Field, Map, Move, Place, Step};

const WHISPER_SECS: f32 = 1.2;
/// On their way to their posts at the longest. The longer it takes the less exact they are: a step more in `sloppy` seconds.
const SNEAK_SECS: f32 = 9.0;
fn sloppy() -> f32 { blip::ai_level().pick(1.6, 1.3, 1.1) }
/// The whistle: a jump and a "!" over each of them, before any of them comes.
pub(super) const WHISTLE_SECS: f32 = 0.6;
const RUSH_SECS: f32 = 4.0;
/// Posts are this many tiles from the dragon to either side: as far as it runs in one second.
const REACH: u8 = 5;
/// Nobody whispers within a bubble's flight of the dragon (steps).
const EARSHOT: usize = 5;
/// The bait comes this near (steps) and teases, and runs for the spot when the dragon is nearer than LEAD (tiles).
const BAIT: usize = 7;
const LEAD: f32 = 4.5;
/// The spot is this far from where the dragon was.
const LURED: std::ops::RangeInclusive<u8> = 4..=11;
/// The dragon has not cared for the bait for this long: then they come to it instead.
const BORED: f32 = 5.0;
/// So near the bait's spot the trap shuts.
const SHUT: f32 = 3.0;
/// Farther than this from its post, nobody is asked along; so near the dragon they hear the whistle.
const FAR: usize = 24;
const HEARD: usize = 14;
/// The one that comes after the dragon keeps this many steps behind it.
const BEHIND: usize = 5;
/// Uphill they hop, and over a gap they leap (px/s).
const HOP_V: f32 = 365.0;
const DUCK_V: f32 = 160.0;
const LEAP: f32 = 76.0;

/// How a plushie takes part: at the post whose map this is, as the bait, or behind the dragon.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Part {
    #[default]
    None,
    Post(usize),
    Bait,
    Behind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stage { Whisper, Sneak, Whistle, Rush }

/// A place, and the way there from anywhere.
type Way = (Cell, Map);

pub(super) struct Plan {
    pub(super) lure: bool,
    pub(super) stage: Stage,
    pub(super) t: f32,
    /// Which dragon it is about.
    pub(super) who: usize,
    /// Where the trap is, and the posts round it.
    pub(super) spot: Way,
    pub(super) posts: Vec<Way>,
    pub(super) size: usize,
    /// How long the dragon has not cared for the bait.
    pub(super) bored: f32,
}

pub(super) struct Gang {
    pub(super) plan: Option<Plan>,
    pub(super) rest: f32,
    /// What closing in and luring have been worth on this player.
    pub(super) worth: [u8; 2],
    /// Recency-weighted escape habits `[Left, Right, Up]` learned via `blip::ai::notice`.
    pub(super) escapes: [u8; 3],
    /// The ways to where each dragon was last on its feet.
    pub(super) to: [Option<Way>; 2],
}

impl Gang {
    pub(super) fn new() -> Self { Self { plan: None, rest: 0.0, worth: [128; 2], escapes: [0; 3], to: [None, None] } }
    /// A new room: what they know of the player stays.
    pub(super) fn move_in(&mut self) { (self.plan, self.rest, self.to) = (None, blip::ai_level().pick(9.0, 4.0, 2.5), [None, None]); }
}

/// The first row of floor `k`, whose feet stand one above it: every room has its platforms on the same five.
pub(super) fn row(k: i32) -> i32 { 7 + 4 * k }

/// Where a body with its middle at `x` and its feet at `foot` is on the plushies' map: its column and its floor. On a `slope` it is
/// over the tile that its feet are in.
fn cell(x: f32, foot: f32, slope: f32) -> Cell {
    let r = ((foot - 1.0 - HUD) / TILE) as i32 - i32::from(slope != 0.0);
    ((x / TILE) as i32, ((r - 3).max(0) / 4).min(4))
}
pub(super) fn of(e: &Enemy) -> Cell { cell(e.x + E_W * 0.5, e.y + E_H, e.slope) }
fn dragon(p: &Player) -> Cell { cell(p.cx(), p.y + P_H, p.slope) }

/// Whether there is a floor to stand on in this cell.
pub(super) fn floor(tiles: &[[Tile; COLS]; ROWS], (c, k): Cell) -> bool {
    (0..5).contains(&k) && matches!(tiles[row(k) as usize][c as usize], Tile::Block | Tile::Trapdoor)
}

/// Which way is uphill on the slope that runs through this cell, in these rows: 0 is level with the floor.
fn uphill(tiles: &[[Tile; COLS]; ROWS], (c, k): Cell, rows: std::ops::RangeInclusive<i32>) -> Option<Step> {
    rows.filter_map(|r| tiles.get((row(k) + r) as usize)).find_map(|row| match row[c as usize] {
        Tile::SlopeDown => Some(Step::Left),
        Tile::SlopeUp => Some(Step::Right),
        _ => None,
    })
}

/// The room as the plushies know it.
pub(super) fn field(tiles: &[[Tile; COLS]; ROWS], water: &[[bool; COLS]; ROWS]) -> Field {
    Field::floors((COLS as i32, 5), |at| {
        let slope = |rows| uphill(tiles, at, rows).is_some();
        let (flat, level, rise) = (floor(tiles, at), slope(0..=0), uphill(tiles, at, -3..=0));
        Place {
            wall: at.0 == 0 || at.0 == COLS as i32 - 1,
            floor: flat || level,
            // A slope that comes down to the floor is not passed below: whoever walks on to its foot slides back.
            firm: tiles[row(at.1) as usize][at.0 as usize] == Tile::Block || level || (-3..0).any(|r| slope(r..=r) && {
                let foot = at.0 - rise.map_or(0, |way| way.delta().0) * (-1 - r);
                uphill(tiles, (foot, at.1), -1..=-1) == rise
            }),
            // Nobody jumps up a waterfall, nor from a slope but over its top.
            low: level || if flat { water[row(at.1) as usize - 1][at.0 as usize] } else { slope(-3..=0) && !slope(-3..=-3) },
            rise,
        }
    })
}

/// Where to wait at each way out of `spot` but `not`: along the floor to either side, and on the floor above.
/// Ordered by the dragon's learned escape habits (`g.gang.escapes`) so the most-used exit is always covered first.
pub(super) fn ways_out(g: &Game, spot: Cell, not: Option<Step>) -> Vec<Cell> {
    let mut dirs = [(Step::Left, g.gang.escapes[0]), (Step::Right, g.gang.escapes[1]), (Step::Up, g.gang.escapes[2])];
    // On CHILL keep the default order (so CHILL still drops the jump when truncated to 2).
    if blip::ai_level() != blip::AiLevel::Chill { dirs.sort_by_key(|b| std::cmp::Reverse(b.1)); }
    dirs.into_iter().map(|(way, _)| way).filter(|&way| Some(way) != not).filter_map(|way| {
        let reach = if way == Step::Up { 1..=3 } else { REACH..=REACH + 3 };
        reach.filter_map(|n| g.field.out(spot, way, n)).find(|&at| floor(&g.tiles, at))
    }).collect()
}

/// How many steps a plushie is from the goal of `map`; one that floats goes straight there.
fn off(e: &Enemy, (goal, map): &Way) -> Option<usize> {
    let (c, k) = of(e);
    let steps = if e.kind == Kind::Ghost { Some((c.abs_diff(goal.0) + 4 * k.abs_diff(goal.1)) as usize) } else { map.steps((c, k)) };
    steps.filter(|&n| n <= FAR)
}

pub(super) fn way(g: &Game, at: Cell) -> Way { (at, g.field.map(&[at])) }
fn about(p: &Player) -> bool { p.joined && p.alive && p.dead_t <= 0.0 }

/// Thinks of a plan, and calls those it needs; whether there was one to be had.
fn think(g: &mut Game) -> bool {
    let who = macroquad::rand::rand() as usize % 2;
    let Some(who) = [who, 1 - who].into_iter().find(|&i| about(&g.p[i]) && g.p[i].on_ground) else { return false };
    let Some(to_dragon) = g.gang.to[who].clone() else { return false };
    let free = asked(g, &to_dragon, EARSHOT..=FAR);
    let first = ai::pick(&g.gang.worth, 50, macroquad::rand::rand() as u16);
    let plan = [first == 1, first == 0].into_iter().find_map(|lure| if lure { lure_to(g, &to_dragon, &free) } else { close_in(g, &to_dragon, &free) });
    let Some((lure, spot, parts, posts)) = plan else { return false };
    blip::bot::add(if lure { "lures" } else { "gangs" }, 1.0);
    g.gang.plan = Some(Plan { lure, stage: Stage::Whisper, t: 0.0, who, spot: way(g, spot), posts, size: parts.len(), bored: 0.0 });
    call(g, parts);
    true
}

/// Those who have nothing better to do, so many steps from the dragon.
fn asked(g: &Game, to_dragon: &Way, away: std::ops::RangeInclusive<usize>) -> Vec<usize> {
    (0..g.enemies.len()).filter(|&i| moods::invitable(&g.enemies[i]) && off(&g.enemies[i], to_dragon).is_some_and(|n| away.contains(&n))).collect()
}

/// Gives each its part; who is new to it leaves what it was doing.
fn call(g: &mut Game, parts: impl IntoIterator<Item = (usize, Part)>) {
    for (i, part) in parts {
        let e = &mut g.enemies[i];
        if e.part == Part::None { (e.social, e.teases, e.jump_cd) = (Social::Whisper, 0, 0.0); }
        e.part = part;
    }
}

/// A plan: whether it is a lure, where, who does what, and the posts.
type Idea = (bool, Cell, Vec<(usize, Part)>, Vec<Way>);

/// Who goes to which post, so that the last of them is there soon.
fn share(g: &Game, posts: &[Way], free: &[usize]) -> Vec<(usize, Part)> {
    let mut flat = Vec::with_capacity(posts.len() * free.len());
    for post in posts {
        for &i in free { flat.push(off(&g.enemies[i], post)); }
    }
    ai::share_flat(&flat, posts.len(), free.len()).into_iter().enumerate()
        .filter_map(|(post, who)| Some((free[who?], Part::Post(post)))).collect()
}

fn posts(g: &Game, cells: Vec<Cell>) -> Vec<Way> { cells.into_iter().map(|at| way(g, at)).collect() }

/// One to every way out of where the dragon is. CHILL ones leave it the jump.
fn close_in(g: &Game, to_dragon: &Way, free: &[usize]) -> Option<Idea> {
    let at = to_dragon.0;
    let mut ways = ways_out(g, at, None);
    ways.truncate(blip::ai_level().pick(2, 3, 3));
    let posts = posts(g, ways);
    let mut parts = share(g, &posts, free);
    // In a corner there is one way out: then a second comes along with the first.
    parts.extend(behind(g, to_dragon, free, &parts));
    (parts.len() >= 2 && !posts.is_empty()).then_some((false, at, parts, posts))
}

/// The nearest of those who have no part yet, to come after the dragon.
fn behind(g: &Game, to_dragon: &Way, free: &[usize], parts: &[(usize, Part)]) -> Option<(usize, Part)> {
    let last = free.iter().filter(|&&i| parts.iter().all(|&(j, _)| j != i)).filter_map(|&i| Some((off(&g.enemies[i], to_dragon)?, i))).min();
    last.map(|(_, i)| (i, Part::Behind))
}

/// The nearest with room to run on its side is the bait: it comes and teases, and runs on along the dragon's floor to a spot whose other ways out its friends hold;
/// one more comes after the dragon and shuts the way back.
fn lure_to(g: &Game, to_dragon: &Way, free: &[usize]) -> Option<Idea> {
    let at = to_dragon.0;
    let mut near: Vec<_> = free.iter().filter(|&&i| g.enemies[i].kind != Kind::Ghost).filter_map(|&i| Some((off(&g.enemies[i], to_dragon)?, i))).collect();
    near.sort_unstable();
    let (bait, spot, back) = near.into_iter().find_map(|(_, bait)| {
        let (on, back) = if of(&g.enemies[bait]).0 > at.0 { (Step::Right, Step::Left) } else { (Step::Left, Step::Right) };
        let spot = LURED.rev().filter_map(|n| g.field.out(at, on, n)).find(|&spot| spot.1 == at.1 && floor(&g.tiles, spot))?;
        Some((bait, spot, back))
    })?;
    let others: Vec<usize> = free.iter().copied().filter(|&i| i != bait).collect();
    let posts = posts(g, ways_out(g, spot, Some(back)));
    let mut parts = share(g, &posts, &others);
    // A dead end needs nobody but the one who shuts the way back.
    if blip::ai_level().pick(parts.is_empty(), true, true) { parts.extend(behind(g, to_dragon, &others, &parts)); }
    if parts.is_empty() { return None; }
    parts.push((bait, Part::Bait));
    Some((true, spot, parts, posts))
}

/// The plan of the moment, or the wait for the next.
pub(super) fn update(g: &mut Game, dt: f32, sfx: Option<&Sounds>) {
    for who in 0..2 {
        let (p, at) = (&g.p[who], dragon(&g.p[who]));
        if about(p) && p.on_ground {
            match &mut g.gang.to[who] {
                Some((cell, map)) if *cell != at => { *cell = at; map.refill(&[at]); }
                None => g.gang.to[who] = Some(way(g, at)),
                _ => {}
            }
        }
    }
    let Some(mut plan) = g.gang.plan.take() else {
        g.gang.rest -= dt;
        if g.gang.rest <= 0.0 && !g.hurry && !g.party.on && !think(g) { g.gang.rest = 0.5; }
        return;
    };
    let here: Vec<usize> = (0..g.enemies.len()).filter(|&i| g.enemies[i].active && g.enemies[i].part != Part::None).collect();
    let p = &g.p[plan.who];
    let (px, at, feet) = (p.cx(), dragon(p), p.on_ground);
    let Some(to_dragon) = g.gang.to[plan.who].clone().filter(|_| !g.hurry && about(p)) else { return over(g, plan, None, sfx) };
    if here.len() < plan.size {
        // One of them caught! CHILL ones scatter; the others find somebody to take its place.
        let ready = matches!(plan.stage, Stage::Whistle | Stage::Rush);
        if here.is_empty() || !ready && (blip::ai_level().pick(true, false, false) || !surround(g, &mut plan, &to_dragon, &here)) {
            return over(g, plan, Some(Social::Gasp), sfx);
        }
        if ready { plan.size = here.len(); }
    }
    if plan.stage == Stage::Whisper && plan.t == 0.0 { moods::play(sfx, |s| &s.whisper, 0.5); }
    plan.t += dt;
    let spot = plan.spot.0;
    let next = |plan: &mut Plan, stage| (plan.stage, plan.t) = (stage, 0.0);
    match plan.stage {
        Stage::Whisper => if plan.t >= WHISPER_SECS { next(&mut plan, Stage::Sneak); },
        Stage::Sneak if plan.lure => {
            let near = |x: f32, tiles: f32| (px - x).abs() < tiles * TILE;
            let followed = g.enemies.iter().any(|e| e.part == Part::Bait && of(e).1 == at.1 && near(e.x, LEAD + 1.0));
            plan.bored = if followed { 0.0 } else { plan.bored + dt };
            if feet && at.1 == spot.1 && near((spot.0 as f32 + 0.5) * TILE, SHUT) { next(&mut plan, Stage::Whistle); }
            else if plan.bored > BORED {
                if !surround(g, &mut plan, &to_dragon, &here) { return over(g, plan, Some(Social::Sulk), sfx); }
                plan.t = 0.0;
            }
        }
        Stage::Sneak => {
            // The dragon has gone on: so do they.
            if feet && (at.1 != spot.1 || (at.0 - spot.0).abs() > 2) { surround(g, &mut plan, &to_dragon, &here); }
            let steps: Vec<usize> = g.enemies.iter().filter_map(|e| if let Part::Post(k) = e.part { off(e, plan.posts.get(k)?) } else { None }).collect();
            if !steps.is_empty() && steps.iter().all(|&n| n as f32 <= 1.0 + plan.t / sloppy()) { next(&mut plan, Stage::Whistle); }
            else if plan.t > SNEAK_SECS { return over(g, plan, Some(Social::Sulk), sfx); }
        }
        Stage::Whistle => if plan.t >= WHISTLE_SECS {
            blip::bot::add("traps_shut", 1.0);
            next(&mut plan, Stage::Rush);
        },
        Stage::Rush => if plan.t >= RUSH_SECS { return over(g, plan, Some(Social::Sulk), sfx); },
    }
    if plan.stage == Stage::Whistle && plan.t == 0.0 {
        moods::play(sfx, |s| &s.whistle, 0.6);
        // Whoever hears it comes along.
        let all = asked(g, &to_dragon, 0..=blip::ai_level().pick(0, HEARD, HEARD));
        plan.size += all.len();
        call(g, all.into_iter().map(|i| (i, Part::Behind)));
    }
    g.gang.plan = Some(plan);
}

/// Those `here`, with any others who are free, go to the ways out of where the dragon is now; whether that can be done.
fn surround(g: &mut Game, plan: &mut Plan, to_dragon: &Way, here: &[usize]) -> bool {
    let mut all = asked(g, to_dragon, EARSHOT..=FAR);
    all.extend(here);
    let Some((lure, _, parts, posts)) = close_in(g, to_dragon, &all) else { return false };
    call(g, here.iter().map(|&i| (i, Part::Behind)));
    call(g, parts);
    (plan.lure, plan.spot, plan.posts) = (lure, to_dragon.clone(), posts);
    plan.size = g.enemies.iter().filter(|e| e.part != Part::None).count();
    true
}

/// The plan has ended. `mood` is how those in it take it, and what it was worth: they cheer when the dragon was hurt.
fn over(g: &mut Game, plan: Plan, mood: Option<Social>, sfx: Option<&Sounds>) {
    let worked = mood == Some(Social::Cheer);
    // Notice which way the dragon escaped a rush so future plans guard that exit first.
    if !worked && plan.stage == Stage::Rush && about(&g.p[plan.who]) {
        let at = dragon(&g.p[plan.who]);
        let esc = if at.1 < plan.spot.0.1 { 2 } else if at.0 > plan.spot.0.0 { 1 } else { 0 };
        ai::notice(&mut g.gang.escapes, esc);
    }
    // To have shut the trap is something, even when the dragon got out.
    ai::learn(&mut g.gang.worth[usize::from(plan.lure)], if worked { 255 } else if plan.stage == Stage::Rush { 90 } else { 0 });
    if worked { blip::bot::add("traps_that_worked", 1.0); }
    let mood = mood.unwrap_or(Social::None);
    for e in g.enemies.iter_mut().filter(|e| e.part != Part::None) {
        (e.part, e.social, e.crouch) = (Part::None, mood, 0.0);
        e.social_t = if mood == Social::Gasp { 0.6 + (e.seed * 0.37).fract() * 0.3 } else { 1.2 };
        e.social_cd = blip::rand_range_f32(1.0, 3.0);
    }
    match mood {
        Social::Gasp => moods::play(sfx, |s| &s.moan, 0.5),
        Social::Cheer => moods::play(sfx, |s| &s.giggle, 0.6),
        Social::Sulk => moods::play(sfx, |s| &s.huff, 0.4),
        _ => {}
    }
    g.gang.rest = blip::ai_level().pick(9.0, 3.0, 1.5) + blip::rand_range_f32(0.0, 2.0);
}

/// Dragon `who` was touched: whatever they were up to has worked.
pub(super) fn hurt(g: &mut Game, who: usize, sfx: &Sounds) {
    if let Some(plan) = g.gang.plan.take_if(|plan| plan.who == who) { over(g, plan, Some(Social::Cheer), Some(sfx)); }
}

/// One plushie's part in the plan, this step.
pub(super) fn act(g: &Game, e: &mut Enemy, dt: f32, sfx: Option<&Sounds>) {
    let Some(plan) = &g.gang.plan else { return };
    let Some(to_dragon) = &g.gang.to[plan.who] else { return };
    let (px, py) = (g.p[plan.who].cx(), g.p[plan.who].cy());
    let ex = e.x + E_W * 0.5;
    e.social = match plan.stage {
        Stage::Whisper => Social::Whisper,
        Stage::Sneak => Social::Sneak,
        Stage::Whistle => Social::Whistle,
        Stage::Rush => Social::Rush,
    };
    // On the way, not when they come: then three of them can be had in one pop.
    if plan.stage != Stage::Rush && dodge(g, e, blip::ai_level().pick(f32::INFINITY, 1.8, 0.9)) && e.part == Part::Bait {
        // The bait giggles playfully when it hops over a bubble.
        moods::play(sfx, |s| &s.giggle, 0.45);
    }
    if spring(e, dt) { return; }
    let pace = 58.0 * monster_pace(g.round);
    let toward = if px > ex { 1.0 } else { -1.0 };
    let tiptoe = pace * blip::ai_level().pick(1.2, 1.45, 1.6);
    let still = |e: &mut Enemy, dir: f32| (e.vx, e.vy, e.dir) = (0.0, if e.kind == Kind::Ghost { 0.0 } else { e.vy }, dir);
    match (plan.stage, e.part) {
        (Stage::Whisper, _) => {
            let middle = (plan.spot.0.0 as f32 + 0.5) * TILE;
            still(e, if (e.t * 1.7) as i32 % 2 == 0 { toward } else { (middle - ex).signum() });
        }
        (Stage::Whistle, _) => still(e, toward),
        (Stage::Rush, part) => {
            // Slower than the dragon, always: it can outrun them, if it has somewhere to run.
            let rush = RUN * blip::ai_level().pick(0.66, 0.8, 0.9);
            let above = matches!(part, Part::Post(_)) && of(e).1 + 1 == to_dragon.0.1;
            if above && e.kind != Kind::Ghost {
                // It keeps over the dragon: there is no jumping out of this.
                let (ahead, dx) = (e.x + E_W * 0.5 + toward * E_W, px - ex);
                if dx.abs() > 6.0 && g.floor_at(ahead, ahead + 1.0, e.y + E_H) { (e.dir, e.vx) = (toward, toward * rush); } else { still(e, toward); }
            } else { go(g, e, to_dragon, (px, py), rush, dt); }
        }
        (Stage::Sneak, Part::Post(k)) => {
            let Some(post) = plan.posts.get(k) else { return still(e, toward) };
            let (c, f) = post.0;
            let there = ((c as f32 + 0.5) * TILE, HUD + row(f) as f32 * TILE - E_H * 0.5);
            if go(g, e, post, there, tiptoe, dt) { still(e, toward); }
        }
        (Stage::Sneak, Part::Bait) => {
            let near = (px - ex).abs() < LEAD * TILE && (py - e.y).abs() < 2.0 * TILE;
            // It runs, but not off without the dragon.
            if near && of(e) != plan.spot.0 {
                e.social = Social::Scamper;
                go(g, e, &plan.spot, (ex, 0.0), RUN * blip::ai_level().pick(0.66, 0.76, 0.84), dt);
            } else if near || of(e).1 == to_dragon.0.1 && off(e, to_dragon).is_none_or(|n| n <= BAIT) {
                e.social = Social::Tease;
                still(e, toward);
            } else { go(g, e, to_dragon, (px, py), pace * 1.4, dt); }
        }
        (Stage::Sneak, _) => {
            // Grandmother's footsteps: it stands stock still while the dragon looks its way.
            let gaze = blip::ai_level().pick(9.0, 6.5, 5.5) * TILE;
            let seen = g.p.iter().any(|p| about(p) && (ex - p.cx()) * p.face > 0.0 && (e.y - p.y).abs() < 2.0 * TILE && (ex - p.cx()).abs() < gaze);
            let close = off(e, to_dragon).is_some_and(|n| n <= BEHIND);
            if seen || close { still(e, toward); } else { go(g, e, to_dragon, (px, py), tiptoe, dt); }
        }
    }
}

/// It goes to the dragon that is the fewest steps off, at speed `v`; whether there is a way.
pub(super) fn chase(g: &Game, e: &mut Enemy, v: f32, dt: f32) -> bool {
    let steps = |who: usize| g.gang.to[who].as_ref().filter(|_| about(&g.p[who])).and_then(|way| Some((way.1.steps(of(e))?, who, way)));
    let Some((_, who, way)) = [steps(0), steps(1)].into_iter().flatten().min_by_key(|&(steps, who, _)| (steps, who)) else { return false };
    go(g, e, way, (g.p[who].cx(), g.p[who].cy()), v, dt);
    true
}

/// A step on the way `map` leads, at speed `v`; whether it is there (within a few pixels of `there`). A jump is told by a crouch, as always.
pub(super) fn go(g: &Game, e: &mut Enemy, (goal, map): &Way, there: (f32, f32), v: f32, dt: f32) -> bool {
    let (dx, at) = (there.0 - (e.x + E_W * 0.5), of(e));
    if e.kind == Kind::Ghost {
        let dy = there.1 - (e.y + E_H * 0.5);
        let d = dx.hypot(dy).max(1.0);
        if d < 6.0 { return true; }
        (e.vx, e.vy, e.dir) = (dx / d * v, dy / d * v, dx.signum());
        return false;
    }
    if spring(e, dt) { return false; }
    let off_middle = (at.0 as f32 + 0.5) * TILE - (e.x + E_W * 0.5);
    let side = |way: Step| way.delta().0 as f32;
    let step = map.step(at);
    if !e.on_ground {
        // A leap goes on until there is a floor below; else, falling, it steers: on to the ledge beside it, or straight down.
        // Not back on to the slope whose end it is just passing.
        let over = floor(&g.tiles, at);
        let r = |up: f32| ((e.y + E_H - up - HUD) / TILE) as i32 - row(at.1);
        if e.vy > 0.0 && (over || e.leap.0 == 0.0) {
            match step {
                Some(Move::Walk(way) | Move::Leap(way)) if way != Step::Down && !over && uphill(&g.tiles, (at.0 + way.delta().0, at.1), r(9.0)..=r(1.0)).is_none() => e.vx = side(way) * 62.0,
                None if !over => {}
                _ => e.vx = (off_middle * 8.0).clamp(-v, v),
            }
        }
        return false;
    }
    e.leap.0 = 0.0;
    e.jump_cd -= dt;
    let jump = |e: &mut Enemy, vx: f32, up: f32| {
        e.vx = 0.0;
        if e.jump_cd <= 0.0 { (e.crouch, e.leap, e.jump_cd) = (JUMP_TELL, (vx, -up), 0.5); }
    };
    if e.slope != 0.0 && step.is_some() {
        // Uphill it hops, where the way is up the slope or over its top; else it slides down.
        let (up, r) = (-e.slope.signum(), ((e.y + E_H - 1.0 - HUD) / TILE) as i32 - row(at.1));
        let climbs = match step {
            Some(Move::Jump(_)) => r == -3,
            Some(Move::Walk(way) | Move::Leap(way) | Move::Climb(way)) => side(way) == up && (r == 0 || matches!(step, Some(Move::Climb(_)))),
            None => false,
        };
        e.dir = if climbs { up } else { -up };
        if climbs { jump(e, up * LEAP, HOP_V); } else { e.vx = -up * v; }
        return false;
    }
    match step {
        Some(Move::Jump(to)) => {
            // Up through the floor above, or beside its end and then over onto it; a trapdoor has to be shut.
            let over = (to.0 - at.0) as f32;
            if g.trapdoor_at[row(to.1) as usize][to.0 as usize].is_some_and(|i| g.trapdoors[i].state != DoorState::Closed) { e.vx = 0.0; }
            else if off_middle.abs() > 5.0 { (e.dir, e.vx) = (off_middle.signum(), off_middle.signum() * v.min(60.0)); }
            else { jump(e, over.clamp(-1.0, 1.0) * 42.0 + over * 20.0, JUMP_V); }
        }
        // On a trapdoor, until it opens.
        Some(Move::Walk(Step::Down)) => e.vx = (off_middle * 8.0).clamp(-v, v),
        Some(how @ (Move::Walk(way) | Move::Leap(way) | Move::Climb(way))) => {
            e.dir = side(way);
            let ahead = e.x + E_W * 0.5 + e.dir * E_W * 0.5;
            let beside = uphill(&g.tiles, (at.0 + way.delta().0, at.1), -3..=0).is_some();
            match how {
                Move::Climb(_) => jump(e, e.dir * LEAP, JUMP_V),
                // Under a slope it leaps low.
                Move::Leap(_) if !g.floor_at(ahead, ahead + 1.0, e.y + E_H) => jump(e, e.dir * LEAP, if beside { DUCK_V } else { JUMP_V }),
                _ => e.vx = e.dir * v,
            }
        }
        None => {
            if at != *goal || dx.abs() < 4.0 { e.vx = 0.0; return at == *goal; }
            (e.dir, e.vx) = (dx.signum(), dx.signum() * v);
        }
    }
    false
}
