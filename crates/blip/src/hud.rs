//! The HUD across the top of every game (coin, score, best, hearts) and the shared end screens.

use macroquad::color::Color;

use crate::color::*;
use crate::ctx::Blip;

/// The HUD bar's height, and its text's top: low enough in the bar that the curved-glass shader's barrel doesn't
/// bow the top row off the top edge near the corners.
const HUD_BAR: f32 = 28.0;
const HUD_TEXT_Y: f32 = 7.0;
/// The HUD: the score's place right of its coin, and the hearts' spacing and most shown.
const HUD_SCORE_DX: f32 = 24.0;
const HUD_HEART_STEP: f32 = 18.0;
const HUD_HEARTS: i32 = 5;
const HUD_SLOTS: i32 = 3;
/// Bronze, silver and gold, and their names on the end screens.
const METALS: [(&str, Color); 3] = [("BRONZE", Color::new(0.85, 0.52, 0.28, 1.0)), ("SILVER", Color::new(0.80, 0.84, 0.92, 1.0)), ("GOLD", BLIP_GOLD)];

/// The next goal, for the end screen: a friend's dare first, else the next medal.
fn goal_line(score: i32, best: i32, medals: [i32; 3], dare: i32) -> String {
    if dare > 0 && score > dare { return format!("YOU BEAT YOUR FRIEND'S {dare}!"); }
    if dare > 0 { return format!("{} MORE BEATS YOUR FRIEND", dare - score + 1); }
    match medals.iter().position(|&m| best < m) {
        Some(i) => format!("{} AT {}", METALS[i].0, medals[i]),
        None => "ALL THREE MEDALS!".to_string(),
    }
}

/// The digits `n` takes (anything below 1 counts as one).
fn digits(n: i32) -> usize { n.max(0).checked_ilog10().map_or(1, |d| d as usize + 1) }
/// The width of the best-score line "HI <n>" at size 2.
fn hi_width(hi: i32) -> f32 { (3 + digits(hi)) as f32 * 12.0 }

impl Blip {
    /// Where the HUD's SCORE starts: the shell clips 3 screen pixels, which at half scale is 6 game pixels.
    fn hud_score_x(&self) -> f32 {
        (self.width as f32 * 0.012).max(4.0).round()
    }

    /// The right edge of the HUD's SCORE cluster: the label and one digit cell per digit.
    fn hud_score_right(&self, score: i32) -> f32 {
        self.hud_score_x() + HUD_SCORE_DX + digits(score) as f32 * 12.0
    }

    /// A score multiple (a streak's xN), just after the HUD's score, while there is one (`times` above 1). Call once a
    /// frame. A rise pops: bigger and flashing for MULTIPLE_POP seconds. A broken streak shows the lost multiple in red
    /// for MULTIPLE_LOST, so a player sees the rule that broke it as it happens.
    pub fn draw_hud_multiple(&self, score: i32, times: i32) {
        const MULTIPLE_POP: f32 = 0.6;
        const MULTIPLE_LOST: f32 = 0.5;
        let (shown, before, since) = self.multiple.get();
        let (before, since) = if times != shown { (shown, 0.0) } else { (before, since + self.delta_time) };
        self.multiple.set((times, before, since));
        let x = self.hud_score_right(score) + 12.0;
        if times > before && since < MULTIPLE_POP {
            // Size 3 sits 3 px higher to stay centred in the 28 px bar; white and yellow alternate every 0.1 s.
            let color = if (since * 10.0) as i32 % 2 == 0 { BLIP_WHITE } else { BLIP_YELLOW };
            self.draw_text(&format!("X{times}"), x, 4.0, 3.0, color);
        } else if times > 1 {
            self.draw_text(&format!("X{times}"), x, 7.0, 2.0, BLIP_YELLOW);
        } else if before > 1 && since < MULTIPLE_LOST {
            self.draw_text(&format!("X{before}"), x, 7.0, 2.0, BLIP_RED);
        }
    }

    /// The HUD's bar, `h` tall: ink with a cream rim a pixel above its foot.
    pub fn draw_hud_bar(&self, h: f32) {
        let w = self.width as f32;
        self.fill_rect(0.0, 0.0, w, h, BLIP_INK);
        self.fill_rect(0.0, h - 3.0, w, 2.0, BLIP_CREAM);
    }

    /// The HUD's bar on a title screen, the best score in its middle, as an arcade's attract mode shows it.
    pub fn draw_attract_bar(&self) { self.draw_attract_bar_with(self.hi()); }

    /// The machine's best: the top of its table, or this browser's best where that is higher or there is no table.
    fn hi(&self) -> i32 { crate::web::high_score().max(self.board.top()) }

    fn draw_attract_bar_with(&self, hi: i32) {
        self.draw_hud_bar(HUD_BAR);
        let dare = crate::web::dare();
        if dare > 0 { return self.draw_dare(((self.width as f32 - hi_width(dare)) / 2.0).round(), HUD_TEXT_Y, dare); }
        if hi <= 0 { return; }
        self.draw_hi(((self.width as f32 - hi_width(hi)) / 2.0).round(), HUD_TEXT_Y, hi);
    }

    /// The best score in the HUD's bar: HI in gold, the number in cream.
    fn draw_hi(&self, x: f32, y: f32, hi: i32) {
        self.draw_text("HI", x, y, 2.0, BLIP_GOLD);
        self.draw_text(&hi.to_string(), x + 36.0, y, 2.0, BLIP_CREAM);
    }

    /// A friend's score to beat, in the best's place.
    fn draw_dare(&self, x: f32, y: f32, dare: i32) {
        self.draw_text("VS", x, y, 2.0, BLIP_HEART);
        self.draw_text(&dare.to_string(), x + 36.0, y, 2.0, BLIP_CREAM);
    }

    /// The best while this run holds it, as an arcade shows it: the HI climbs with the score, in gold, its label
    /// flashing for the first moments after the old best fell.
    fn draw_hi_held(&self, x: f32, y: f32, hi: i32, since: f32) {
        const FLASH: f32 = 2.5;
        let label = if since < FLASH && (since * 8.0) as i32 % 2 == 0 { BLIP_WHITE } else { BLIP_GOLD };
        self.draw_text("HI", x, y, 2.0, label);
        self.draw_text(&hi.to_string(), x + 36.0, y, 2.0, BLIP_GOLD);
    }

    /// The shared HUD, the same in every game: an ink bar with a cream rim, the coin and score left, the best in the
    /// middle and a heart a life right (empty hearts for lives lost below three, a count past five).
    pub fn draw_hud(&self, score: i32, lives: i32) { self.draw_hud_run(score, score, lives); }

    /// The HUD for a game with continues: `run_best` is the run's best over its continues (`Session::run_best`), so
    /// a best passed before a continue stays passed after the score starts afresh.
    pub fn draw_hud_run(&self, score: i32, run_best: i32, lives: i32) {
        let w = self.width as f32;
        let ty = HUD_TEXT_Y;
        self.draw_hud_bar(HUD_BAR);

        // ---- the coin and the score, left ----
        let x0 = self.hud_score_x();
        self.draw_coin(x0, 4.0, 2.0);
        self.draw_number(score, x0 + HUD_SCORE_DX, ty, 2.0, BLIP_CREAM);
        let score_right = self.hud_score_right(score);

        // ---- hearts, right ----
        // Inset from the right edge to clear the curved glass's black rim on every canvas width.
        let right = w - (w * 0.085).round();
        // Three heart slots at least, so a life lost leaves an empty heart, as in the adventure games.
        let shown = lives.clamp(HUD_SLOTS, HUD_HEARTS);
        let count = if lives > HUD_HEARTS { format!("X{lives}") } else { String::new() };
        let count_w = crate::font::text_width(&count, 2.0);
        let hearts_left = right - count_w - shown as f32 * HUD_HEART_STEP;
        for i in 0..shown {
            self.draw_heart(hearts_left + i as f32 * HUD_HEART_STEP, 3.0, 2.0, i < lives);
        }
        self.draw_text(&count, right - count_w, ty, 2.0, BLIP_CREAM);

        // ---- HI <score>, centred in the gap ----
        let best = self.hi();
        // Past the best, the HI is this run's score (classic cabinets show the new best as it is made).
        let since = match (best > 0 && run_best > best, self.past_best.get()) {
            (false, _) => f32::INFINITY,
            (true, s) if s.is_finite() => s + self.delta_time,
            (true, _) => 0.0,
        };
        self.past_best.set(since);
        // A friend's dare stands in the best's place until it is beaten.
        let dare = crate::web::dare();
        let dared = dare > 0 && run_best <= dare;
        let hi = if dared { dare } else { best.max(run_best) };
        if best <= 0 && !dared {
            return;
        }
        let lo = score_right + 16.0;
        let avail = hearts_left - 16.0 - lo;
        let head_w = hi_width(hi);
        // No clear room (a tiny canvas or a very long live score): no line.
        if head_w > avail {
            return;
        }
        if dared { self.draw_dare(lo + (avail - head_w) / 2.0, ty, dare); }
        else if since.is_finite() { self.draw_hi_held(lo + (avail - head_w) / 2.0, ty, hi, since); }
        else { self.draw_hi(lo + (avail - head_w) / 2.0, ty, hi); }
    }

    /// How to play, in a few short lines in a box whose top is at `y`: the goal, then what the player holds does. Every
    /// title has one.
    pub fn draw_how_to(&self, lines: &[&str], y: f32) {
        let widest = lines.iter().map(|l| crate::text_width(l, 2.0)).fold(0.0, f32::max);
        let w = widest + 32.0;
        self.draw_panel((self.width as f32 - w) / 2.0, y, w, 20.0 * lines.len() as f32 + 18.0, 1.0);
        for (i, line) in lines.iter().enumerate() { self.draw_centered(line, y + 12.0 + 20.0 * i as f32, 2.0, BLIP_CREAM); }
    }

    /// The title screen's start prompt, the same in every game, white at size 3, outlined so it reads over artwork too.
    /// Under it, the level of AI.
    pub fn draw_start_prompt(&self, y: f32) {
        self.on_title();
        // A dark plate: the words read over a bright meadow or a sunny sky too.
        self.fill_rect(self.width as f32 / 2.0 - 190.0, y - 8.0, 380.0, 64.0, with_alpha(BLIP_INK, 0.55));
        self.draw_ai_choice(y + 34.0);
        // It blinks, as a cabinet waiting for a coin does: lit two thirds of each 1.2 s, so it is read at a glance.
        if crate::now() % 1.2 > 0.8 { return; }
        let prompt = crate::web::controls().pick("PRESS SPACE TO START", "TAP TO START", "TAP TO START");
        self.draw_centered_outlined(prompt, self.width as f32 / 2.0, y, 3.0, BLIP_WHITE, BLIP_BLACK);
    }

    /// The level-clear screen over the game's backdrop: fireworks, a headline logo and `LEVEL <level>` in a box.
    pub fn draw_level_clear(
        &self,
        title: &str,
        title_color: Color,
        level: i32,
        t: f32,
        fireworks_area: (f32, f32, f32, f32),
        colours: &[Color],
    ) {
        let (w, h) = (self.width as f32, self.height as f32);
        crate::draw_fireworks(self, t, fireworks_area, colours);
        self.draw_logo(title, w / 2.0, h / 3.0, 5.0, title_color);
        self.draw_message(&format!("LEVEL {level}"), w / 2.0, h / 2.0 + 10.0, 3.0, BLIP_GOLD, 1.0);
    }

    /// Draw the shared game-over screen over the game's chosen backdrop.
    /// `ready` shows the prompt to play again, after [`crate::GAME_OVER_MIN_WAIT`].
    pub fn draw_game_over(&self, score: i32, hi: i32, headline: Color, best: Color, prompt: Color, ready: bool) {
        self.draw_end_screen("GAME OVER", score, hi, headline, best, prompt, ready);
    }

    /// The screen a game ends on, won or lost: `title` (GAME OVER, YOU WON),
    /// the score, the best, and the prompt to play again once `ready`.
    pub fn draw_end_screen(&self, title: &str, score: i32, hi: i32, headline: Color, best: Color, prompt: Color, ready: bool) {
        let h = self.height as f32;
        self.draw_attract_bar();
        self.draw_end_panel();
        self.draw_logo(title, self.width as f32 / 2.0, h / 4.0, 5.0, headline);
        self.draw_medals(score, h / 2.0 - 58.0);
        self.draw_centered(&format!("SCORE {score}"), h / 2.0, 3.0, BLIP_WHITE);
        self.draw_best(score, hi, h / 2.0 + 28.0, best);
        if ready {
            let again = crate::web::controls().pick("PRESS SPACE", "TAP TO PLAY", "TAP TO PLAY");
            self.draw_centered(again, Self::game_over_prompt_y(h), 3.0, prompt);
            self.draw_ai_choice(Self::game_over_prompt_y(h) + 57.0); // under the panel
        }
    }

    /// The medals won so far, this run's bouncing, over the next goal: 46 px tall from `y`. Nothing in a game without
    /// medals. Every end screen has them, so a lost game always shows something near enough to try again for.
    pub fn draw_medals(&self, score: i32, y: f32) {
        const STEP: f32 = 30.0;
        let (medals, best) = (crate::web::medals(), score.max(crate::web::high_score()));
        if medals[0] <= 0 { return; }
        let x = self.width as f32 / 2.0 - STEP * 1.5 + 6.0;
        for (i, &at) in medals.iter().enumerate() {
            let hop = if score >= at { ((crate::now() * 5.0 - i as f32 * 0.7).sin().max(0.0) * 4.0).round() } else { 0.0 };
            self.draw_medal(x + i as f32 * STEP, y - hop, 2.0, (best >= at).then_some(METALS[i].1));
        }
        self.draw_centered(&goal_line(score, best, medals, crate::web::dare()), y + 30.0, 2.0, BLIP_CREAM);
    }

    /// A game's own line on its game-over screen (the round reached, the
    /// length grown): between the best score and the prompt to play again.
    pub fn draw_game_over_note(&self, text: &str, color: Color) {
        let h = self.height as f32;
        let best_end = h / 2.0 + 28.0 + 16.0;
        self.draw_centered(text, (best_end + Self::game_over_prompt_y(h)) / 2.0 - 8.0, 2.0, color);
    }

    /// A line in place of the game-over screen's prompt (a continue's count, say), drawn with `ready` false.
    fn draw_game_over_prompt(&self, text: &str, color: Color) {
        let h = self.height as f32;
        self.draw_centered(text, Self::game_over_prompt_y(h), 3.0, color);
    }

    /// The continue offer's count, while it shows.
    pub fn draw_continue(&self, cont: &crate::Continue, color: Color) {
        if cont.showing() { self.draw_game_over_prompt(&format!("CONTINUE? {}", cont.seconds()), color); }
    }

    /// The end screen's message box, behind the title, the score and the prompt.
    fn draw_end_panel(&self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let top = h / 4.0 - 26.0;
        let bottom = Self::game_over_prompt_y(h) + 21.0 + 22.0;
        let margin = (w * 0.08).round().max(12.0);
        self.draw_panel(margin, top, w - margin * 2.0, bottom - top, 1.0);
    }

    /// Two thirds down, or lower on a short screen, to leave the note its line.
    fn game_over_prompt_y(h: f32) -> f32 {
        (h * 2.0 / 3.0).max(h / 2.0 + 80.0)
    }

    /// Centred end-of-game line: `NEW BEST!` in `new_color` when this run beat
    /// (or tied) the best, otherwise `BEST 12345` in grey; nothing while no
    /// best is known.
    fn draw_best(&self, score: i32, hi: i32, y: f32, new_color: Color) {
        if hi > 0 && score >= hi {
            // It flashes (its colour and white, four times a second): the moment a player most wants to see.
            let lit = crate::blink(4.0);
            self.draw_centered("NEW BEST!", y, 2.0, if lit { new_color } else { BLIP_WHITE });
        } else if hi > 0 {
            self.draw_centered(&format!("BEST {hi}"), y, 2.0, blend(BLIP_CREAM, BLIP_INK, 0.35));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::goal_line;

    #[test]
    fn the_next_goal_is_a_friends_dare_then_the_next_medal() {
        let medals = [100, 500, 2000];
        assert_eq!(goal_line(40, 40, medals, 0), "BRONZE AT 100");
        assert_eq!(goal_line(40, 500, medals, 0), "GOLD AT 2000", "medals won before still count");
        assert_eq!(goal_line(2000, 2000, medals, 0), "ALL THREE MEDALS!");
        assert_eq!(goal_line(300, 900, medals, 300), "1 MORE BEATS YOUR FRIEND", "a tie does not beat it");
        assert_eq!(goal_line(301, 900, medals, 300), "YOU BEAT YOUR FRIEND'S 300!");
    }
}
