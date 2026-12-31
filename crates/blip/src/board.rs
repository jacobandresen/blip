//! The machine's high-score table, as an arcade cabinet of the 1980s keeps it: five names on the title screen between
//! demonstrations, house scores to beat on a new machine, and three initials to enter with the stick after a good game.
//! [`crate::web::report_score`] puts a score forward and `Blip::next_frame` does the rest, so a game with medals (whose
//! scores set the house's) has the table without any code of its own. Kept by the page, on this device; none in a match.

use std::sync::atomic::{AtomicI32, Ordering};

use macroquad::color::Color;

use crate::audio::{load_sound, play_sfx, BlipSound};
use crate::color::*;
use crate::font::text_width;
use crate::input::{any_held, any_key_pressed, any_pressed, Stick, BLIP_KEY_BUTTON2, BLIP_KEY_F, BLIP_KEY_G, BLIP_KEY_SPACE};
use crate::Blip;

/// Rows in the table.
const ROWS: usize = 5;
/// The letters an initial can be, in the order the stick turns through them.
const LETTERS: &[u8; 28] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ. ";
/// The house's initials, best first.
const HOUSE: [&[u8; 3]; ROWS] = [b"ZAP", b"ACE", b"JOY", b"MAX", b"BIT"];
/// Each row's place and colour, best first.
const PLACES: [(&str, Color); ROWS] = [("1ST", BLIP_GOLD), ("2ND", BLIP_HEART), ("3RD", BLIP_PLUM), ("4TH", BLIP_SEA), ("5TH", BLIP_LEAF)];
/// Seconds of title before the table comes up, and how long it stays.
const TITLE_SECS: f32 = 12.0;
const TABLE_SECS: f32 = 7.0;
/// The game-over screen is seen this long before the initials are asked for; shorter than any game's wait before a press
/// starts again (the shortest is Brawler's 1.2).
const OVER_SECS: f32 = 1.0;
/// Seconds to enter the initials before they stand as they are, for a machine left alone.
const ENTRY_SECS: f32 = 30.0;
/// A held stick turns on after the first time, then this often.
const REPEAT: (f32, f32) = (0.35, 0.08);

/// A score put forward and not looked at yet; -1 when there is none.
static REPORTED: AtomicI32 = AtomicI32::new(-1);

/// A game has ended with `score`.
pub(crate) fn report(score: i32) {
    if !crate::net::active() && !crate::bot::active() { REPORTED.store(score, Ordering::Relaxed); }
}

/// Three initials.
type Name = [u8; 3];

/// Initials as one number, for the page to keep: five bits a letter.
fn pack(name: Name) -> i32 { name.iter().fold(0, |n, &c| n << 5 | place_of(c) as i32) }
fn unpack(n: i32) -> Name { [10, 5, 0].map(|shift| LETTERS[(n >> shift & 31) as usize % LETTERS.len()]) }
fn place_of(letter: u8) -> usize { LETTERS.iter().position(|&l| l == letter).unwrap_or(LETTERS.len() - 1) }
fn words(name: &Name) -> &str { std::str::from_utf8(name).unwrap_or("   ") }

#[derive(Copy, Clone, PartialEq, Debug)]
struct Row { name: Name, score: i32 }

/// The table, best first.
#[derive(Copy, Clone, PartialEq, Debug)]
struct Table([Row; ROWS]);

impl Table {
    /// A new machine's: from the silver medal's score at the top down to a quarter of the bronze's, in round numbers.
    fn house([bronze, silver, _]: [i32; 3]) -> Self {
        let scores = [silver, (bronze + silver) / 2, bronze, bronze / 2, bronze / 4];
        let round = |n: i32| (n / 10).max(1) * 10;
        Self(std::array::from_fn(|i| Row { name: *HOUSE[i], score: round(scores[i]) }))
    }

    /// Where `score` goes in the table, if it does; below a score it only ties.
    fn place(&self, score: i32) -> Option<usize> { self.0.iter().position(|r| score > r.score) }

    /// Put `row` in at `at`; the last one drops out.
    fn insert(&mut self, at: usize, row: Row) {
        self.0[at..].rotate_right(1);
        self.0[at] = row;
    }

    /// As the page kept it; on a machine new to the table, the house's, with this browser's best from before it.
    fn load() -> Option<Self> {
        let medals = crate::web::medals();
        if medals[0] <= 0 { return None; }
        if crate::web::board(0) > 0 {
            return Some(Self(std::array::from_fn(|i| Row { score: crate::web::board(i * 2), name: unpack(crate::web::board(i * 2 + 1)) })));
        }
        let (mut table, score) = (Self::house(medals), crate::web::high_score());
        if let Some(at) = table.place(score) { table.insert(at, Row { name: *b"YOU", score }); }
        Some(table)
    }

    fn save(&self) {
        for (i, r) in self.0.iter().enumerate() {
            crate::web::keep_board(i * 2, r.score);
            crate::web::keep_board(i * 2 + 1, pack(r.name));
        }
    }
}

/// What the player does to the initials this frame.
#[derive(Copy, Clone, Default)]
struct Press {
    /// The stick, -1 to 1: held, and pushed this frame.
    turn: i32,
    pushed: bool,
    /// The letter a finger on the picture points at.
    point: Option<usize>,
    /// The button held, and pressed this frame.
    down: bool,
    pressed: bool,
    back: bool,
}

/// Three initials being entered: the stick turns through the letters, the button sets one, the second takes one back.
struct Entry {
    name: Name,
    at: usize,
    left: f32,
    repeat: f32,
    /// The button has gone down since the entry began: one still held from play sets nothing.
    armed: bool,
}

#[derive(PartialEq, Debug)]
enum Heard { Nothing, Turned, Set, Back, Done }

impl Entry {
    fn new(name: Name) -> Self { Self { name, at: 0, left: ENTRY_SECS, repeat: 0.0, armed: false } }

    fn update(&mut self, dt: f32, p: Press) -> Heard {
        self.left -= dt;
        if self.left <= 0.0 { return Heard::Done; }
        let letter = place_of(self.name[self.at]);
        self.repeat -= dt;
        let turned = p.turn != 0 && (p.pushed || self.repeat <= 0.0);
        if turned { self.repeat = if p.pushed { REPEAT.0 } else { REPEAT.1 }; }
        let next = match p.point {
            Some(at) => at.min(LETTERS.len() - 1),
            None if turned => (letter as i32 + p.turn).rem_euclid(LETTERS.len() as i32) as usize,
            None => letter,
        };
        self.name[self.at] = LETTERS[next];
        self.armed |= p.pressed;
        // Set on letting go, so a finger can slide to its letter and lift.
        if self.armed && !p.down {
            self.armed = false;
            self.at += 1;
            return if self.at == self.name.len() { Heard::Done } else { Heard::Set };
        }
        if p.back && self.at > 0 { self.at -= 1; return Heard::Back; }
        if next != letter { Heard::Turned } else { Heard::Nothing }
    }
}

/// The table as `Blip` holds it: read from the page when first asked for, and the title's clock.
#[derive(Default)]
pub(crate) struct Keeper {
    table: std::cell::OnceCell<Option<Table>>,
    /// Seconds the title has stood untouched, and since it was last drawn.
    title: std::cell::Cell<f32>,
    unseen: std::cell::Cell<f32>,
    /// Seconds since a game ended with a score for the table.
    over: f32,
    /// Turned, set, taken back, done; made when first needed.
    sounds: Option<[BlipSound; 4]>,
}

impl Keeper {
    fn table(&self) -> Option<&Table> { self.table.get_or_init(Table::load).as_ref() }
    /// The score at the top of the table, 0 without one.
    pub(crate) fn top(&self) -> i32 {
        if crate::net::active() || crate::bot::active() { return 0; }
        self.table().map_or(0, |t| t.0[0].score)
    }
}

/// The keys and the finger, as the entry reads them: any stick's right and up turn on, left and down turn back.
fn read() -> Press {
    let on = [Stick::Right, Stick::Up];
    let off = [Stick::Left, Stick::Down];
    let some = |sticks: [Stick; 2], f: fn(Stick) -> bool| sticks.into_iter().any(f);
    let buttons = [BLIP_KEY_SPACE, BLIP_KEY_F];
    // Across first: a swipe on a diagonal pushes two ways at once.
    let across = Stick::Right.held() as i32 - Stick::Left.held() as i32;
    let turn = if across != 0 { across } else { some(on, Stick::held) as i32 - some(off, Stick::held) as i32 };
    let point = crate::web::touch_fraction(0).filter(|t| t.2 && crate::web::controls() == crate::web::Controls::Touch)
        .map(|(x, ..)| (((x - 0.08) / 0.84).clamp(0.0, 0.999) * LETTERS.len() as f32) as usize);
    Press {
        turn, point,
        pushed: some(on, Stick::pressed) || some(off, Stick::pressed),
        down: any_held(&buttons), pressed: any_pressed(&buttons),
        back: any_pressed(&[BLIP_KEY_BUTTON2, BLIP_KEY_G]),
    }
}

impl Blip {
    /// This frame drew the title: left alone, it gives way to the high-score table and back. `draw_start_prompt` says so
    /// for a game; one that prints its own prompt calls it.
    pub fn on_title(&self) { self.board.unseen.set(0.0); }

    /// The table's share of a frame, over the finished picture: the title's turn, and the initials after a game.
    pub(crate) async fn keep_board(&mut self) {
        if self.screenshot_mode || crate::net::active() || crate::bot::active() { return; }
        let dt = self.delta_time;
        let on_title = self.board.unseen.get() < 1.0;
        self.board.unseen.set(self.board.unseen.get() + dt);
        let score = REPORTED.load(Ordering::Relaxed);
        if score >= 0 {
            self.board.over += dt;
            if !on_title && self.board.over < OVER_SECS { return; }
            REPORTED.store(-1, Ordering::Relaxed);
            self.board.over = 0.0;
            if let Some(at) = self.board.table().and_then(|t| t.place(score)) { self.enter(at, score).await; }
            return;
        }
        if !on_title || any_key_pressed() || crate::web::touch_fraction(0).is_some_and(|t| t.2) { return self.board.title.set(0.0); }
        let t = (self.board.title.get() + dt) % (TITLE_SECS + TABLE_SECS);
        self.board.title.set(t);
        if let (true, Some(table)) = (t > TITLE_SECS, self.board.table()) {
            self.draw_table(table, None, t - TITLE_SECS);
            if crate::blink(1.6) { self.draw_centered(crate::web::controls().pick("PRESS START", "TAP TO START", "TAP TO START"), self.board_foot(), 2.0, BLIP_WHITE); }
        }
    }

    /// The initials, then the table with them in it. The game stands still behind.
    async fn enter(&mut self, at: usize, score: i32) {
        if self.board.sounds.is_none() {
            use crate::cosy::{ding, jingle, sfx, snap};
            self.board.sounds = Some([
                load_sound(&sfx(&snap(0.05, 520.0, 3))).await, load_sound(&sfx(&ding(988.0, 0.18))).await,
                load_sound(&sfx(&ding(392.0, 0.14))).await, load_sound(&jingle(&[72, 76, 79, 84, 79, 84], 0.09)).await,
            ]);
        }
        let mut entry = Entry::new(unpack(crate::web::board(crate::web::BOARD_INITIALS)));
        loop {
            let heard = entry.update(self.delta_time, read());
            let sound = match heard { Heard::Nothing => None, Heard::Turned => Some(0), Heard::Set => Some(1), Heard::Back => Some(2), Heard::Done => Some(3) };
            if let (Some(i), Some(sounds)) = (sound, &self.board.sounds) { play_sfx(&sounds[i]); }
            if heard == Heard::Done { break; }
            self.draw_entry(&entry, at, score);
            self.present().await;
        }
        crate::web::keep_board(crate::web::BOARD_INITIALS, pack(entry.name));
        if let Some(Some(table)) = self.board.table.get_mut() {
            table.insert(at, Row { name: entry.name, score });
            table.save();
        }
        let mut t = 0.0;
        while t < TABLE_SECS && !(t > 1.0 && any_key_pressed()) {
            if let Some(table) = self.board.table() { self.draw_table(table, Some(at), t); }
            self.present().await;
            t += self.delta_time;
        }
        // The picture this frame still has to show: `present` left the canvas empty.
        if let Some(table) = self.board.table() { self.draw_table(table, Some(at), t); }
        self.board.title.set(0.0);
    }

    fn board_foot(&self) -> f32 { (self.height as f32 * 0.84).round() }

    /// The dark the table and the initials are drawn on, a frame of cream round it.
    fn draw_board_back(&self) {
        let (w, h) = (self.width as f32, self.height as f32);
        self.fill_rect(0.0, 0.0, w, h, BLIP_INK);
        self.draw_panel((w * 0.05).round(), (h * 0.06).round(), (w * 0.9).round(), (h * 0.86).round(), 1.0);
    }

    /// HIGH SCORES and the five rows, each sliding in from the right in its turn. `mine` flashes.
    fn draw_table(&self, table: &Table, mine: Option<usize>, t: f32) {
        let (w, h) = (self.width as f32, self.height as f32);
        self.draw_board_back();
        self.draw_logo("HIGH SCORES", w / 2.0, h * 0.13, 4.0, BLIP_HEART);
        let digits = table.0[0].score.to_string().len().max(6) as f32;
        // Place, name and score, six pixels a letter at size 3, the columns two letters apart.
        let wide = (3.0 + 2.0 + 3.0 + 2.0 + digits) * 18.0;
        let left = ((w - wide) / 2.0).round();
        for (i, row) in table.0.iter().enumerate() {
            let slide = (1.0 - ((t - 0.15 * i as f32) / 0.3).clamp(0.0, 1.0)).powi(2) * w;
            let y = (h * (0.29 + 0.105 * i as f32)).round();
            let (place, color) = PLACES[i];
            let lit = if mine == Some(i) && crate::blink(4.0) { BLIP_WHITE } else { color };
            let x = (left + slide).round();
            let score = row.score.to_string();
            self.draw_text(place, x, y, 3.0, lit);
            self.draw_text(words(&row.name), x + 5.0 * 18.0, y, 3.0, if mine == Some(i) { lit } else { BLIP_CREAM });
            self.draw_text(&score, x + wide - text_width(&score, 3.0), y, 3.0, lit);
        }
    }

    /// The initials: the score and its place, the three letters, and the alphabet with the letter it stands on.
    fn draw_entry(&self, entry: &Entry, at: usize, score: i32) {
        let (w, h) = (self.width as f32, self.height as f32);
        self.draw_board_back();
        let (place, color) = PLACES[at];
        self.draw_logo(if at == 0 { "TOP SCORE!" } else { "GREAT SCORE!" }, w / 2.0, h * 0.13, 4.0, color);
        self.draw_centered(&format!("{place}  {score}"), h * 0.26, 3.0, BLIP_WHITE);
        // (The seconds left up here: the page's own button lies over the foot of the picture.)
        self.draw_centered(&format!("ENTER YOUR INITIALS  {}", entry.left.ceil() as i32), h * 0.35, 2.0, if entry.left < 10.0 { BLIP_HEART } else { BLIP_CREAM });
        // Three letters, ten times the font's size, over their lines.
        let (size, step) = (8.0, 76.0);
        for (i, &c) in entry.name.iter().enumerate() {
            let x = (w / 2.0 + (i as f32 - 1.0) * step - 2.5 * size).round();
            let y = (h * 0.44).round();
            let on = i == entry.at;
            let ink = if on { if crate::blink(3.0) { BLIP_WHITE } else { BLIP_GOLD } } else if i < entry.at { BLIP_GOLD } else { with_alpha(BLIP_CREAM, 0.35) };
            self.draw_text(&char::from(c).to_string(), x, y, size, ink);
            self.fill_rect(x - 4.0, y + 7.0 * size + 8.0, 5.0 * size + 8.0, 4.0, if on { BLIP_HEART } else { with_alpha(BLIP_CREAM, 0.35) });
        }
        // The alphabet in a line a finger can slide along: 8% in from each side, as `read` takes it.
        let (x0, cell) = (w * 0.08, w * 0.84 / LETTERS.len() as f32);
        let picked = place_of(entry.name[entry.at]);
        for (i, &c) in LETTERS.iter().enumerate() {
            let (cx, y, on) = (x0 + (i as f32 + 0.5) * cell, (h * 0.69).round(), i == picked);
            if on { self.fill_rect((cx - 8.0).round(), y - 5.0, 16.0, 24.0, BLIP_HEART); }
            self.draw_text(&char::from(if c == b' ' { b'-' } else { c }).to_string(), (cx - 5.0).round(), y, 2.0, if on { BLIP_WHITE } else { BLIP_SEA });
        }
        let how = crate::web::controls().pick("STICK TO CHOOSE   START TO SET", "STICK TO CHOOSE   BUTTON TO SET", "SLIDE TO CHOOSE   TAP TO SET");
        self.draw_centered(how, h * 0.77, if w < 400.0 { 1.0 } else { 2.0 }, with_alpha(BLIP_CREAM, 0.7));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEDALS: [i32; 3] = [500, 2000, 8000];

    #[test]
    fn initials_pack_into_a_number_and_back() {
        for name in [*b"AAA", *b"ZAP", *b"J.A", *b"X  "] { assert_eq!(unpack(pack(name)), name); }
        assert_eq!(unpack(0), *b"AAA", "a page with none kept starts at AAA");
    }

    #[test]
    fn a_new_machine_has_house_scores_from_a_quarter_of_bronze_up_to_silver() {
        let t = Table::house(MEDALS);
        assert_eq!(t.0.map(|r| r.score), [2000, 1250, 500, 250, 120]);
        assert!(Table::house([200, 600, 1500]).0.windows(2).all(|w| w[0].score > w[1].score));
    }

    #[test]
    fn a_score_takes_its_place_and_the_last_drops_out() {
        let mut t = Table::house(MEDALS);
        assert_eq!((t.place(120), t.place(121), t.place(500), t.place(9000)), (None, Some(4), Some(3), Some(0)), "a tie stays below");
        t.insert(1, Row { name: *b"YOU", score: 1500 });
        assert_eq!(t.0.map(|r| r.score), [2000, 1500, 1250, 500, 250]);
        assert_eq!(t.0[1].name, *b"YOU");
    }

    const DT: f32 = 1.0 / 60.0;
    fn tap(e: &mut Entry) -> Heard {
        assert_eq!(e.update(DT, Press { down: true, pressed: true, ..Press::default() }), Heard::Nothing);
        e.update(DT, Press::default())
    }

    #[test]
    fn the_stick_turns_the_letter_and_the_button_sets_three() {
        let mut e = Entry::new(*b"AAA");
        assert_eq!(e.update(DT, Press { down: true, ..Press::default() }), Heard::Nothing);
        assert_eq!(e.update(DT, Press::default()), Heard::Nothing, "a button still held from play sets nothing");
        assert_eq!(e.update(DT, Press { turn: 1, pushed: true, ..Press::default() }), Heard::Turned);
        assert_eq!(e.update(DT, Press { turn: 1, ..Press::default() }), Heard::Nothing, "a held stick waits before it repeats");
        assert_eq!(tap(&mut e), Heard::Set);
        assert_eq!(e.update(DT, Press { turn: -1, pushed: true, ..Press::default() }), Heard::Turned);
        assert_eq!(tap(&mut e), Heard::Set);
        assert_eq!(e.update(DT, Press { back: true, ..Press::default() }), Heard::Back);
        assert_eq!(tap(&mut e), Heard::Set);
        assert_eq!(tap(&mut e), Heard::Done);
        assert_eq!(e.name, *b"B A");
    }

    #[test]
    fn a_finger_points_at_its_letter_and_sets_it_on_lifting() {
        let mut e = Entry::new(*b"AAA");
        assert_eq!(e.update(DT, Press { point: Some(5), down: true, pressed: true, ..Press::default() }), Heard::Turned);
        assert_eq!(e.update(DT, Press { point: Some(9), down: true, ..Press::default() }), Heard::Turned);
        assert_eq!(e.update(DT, Press::default()), Heard::Set);
        assert_eq!(e.name, *b"JAA");
    }

    #[test]
    fn a_machine_left_alone_keeps_the_initials_as_they_are() {
        let mut e = Entry::new(*b"KIT");
        let mut frames = 0;
        while e.update(0.1, Press::default()) != Heard::Done { frames += 1; }
        assert!((290..=310).contains(&frames));
        assert_eq!(e.name, *b"KIT");
    }
}
