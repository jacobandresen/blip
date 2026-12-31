//! A stage in space: its painted cards one behind the other, the ground between them and what is alive in it, all seen from the
//! camera's one eye (`View`), so that they shift against each other as it moves.

use super::*;

/// What a stage is drawn from.
pub(super) struct Scene<'a> {
    pub(super) blip: &'a Blip,
    pub(super) show: Show,
    /// Its cards, each with how far off it stands (as in `View::rect`).
    pub(super) cards: &'a [(f32, Still)],
    pub(super) view: View,
    /// How far down all of it is moved: a shake, or a stage behind a menu.
    pub(super) down: f32,
}

impl Scene<'_> {
    /// All drawn after this stands so far off, in the places where it is painted when the eye is in the middle.
    pub(super) fn off(&self, size: f32) {
        let (x, y, w, h) = self.view.rect(size);
        self.blip.set_view_rect(x, y - self.down * h / WIN_H as f32, w, h);
    }
    /// Where on the canvas a place is: `x` across and `up` off the ground in units as long as at the fight, so far off.
    pub(super) fn at(&self, x: f32, up: f32, size: f32) -> (f32, f32) {
        let (left, top, w, h) = self.view.rect(size);
        ((W / 2.0 + (x - W / 2.0) * size - left) * W / w, (EYE + (FLOOR_Y - EYE - up) * size - top) * WIN_H as f32 / h + self.down)
    }
    pub(super) fn still(&self, n: usize) -> &Still { &self.cards[n].1 }
    /// The `n`th card, where it was painted.
    pub(super) fn card(&self, n: usize) {
        self.off(self.cards[n].0);
        self.cards[n].1.draw(self.blip, 0.0, 0.0);
    }
    /// The `n`th picture in the view as it is now, with the point `about` which it was painted at `x, y` and turned round that.
    pub(super) fn put(&self, n: usize, about: (f32, f32), (x, y): (f32, f32), turn: f32, tint: BlipColor) {
        let (still, (sin, cos)) = (self.still(n), turn.sin_cos());
        let (left, top, w, h) = still.at;
        let points = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].map(|(u, v)| {
            let (dx, dy) = (left + w * u - about.0, top + h * v - about.1);
            ((x + dx * cos - dy * sin, y + dy * cos + dx * sin), (u, v), tint)
        });
        self.blip.draw_sheet(&still.tex, 2, &points);
    }
    /// The `n`th picture as a wall that goes away from the viewer, at `x` across; it was painted by how far off (`z`, below 0 behind the fight)
    /// and how high (its y, below 0 over the ground).
    pub(super) fn wall(&self, n: usize, x: f32, tint: BlipColor) {
        let still = self.still(n);
        let (far, top, deep, h) = still.at;
        self.blip.set_offset(0.0, 0.0);
        const PARTS: usize = 24;
        let points: Vec<_> = (0..=PARTS).flat_map(|i| [0.0, 1.0].map(|v| (i as f32 / PARTS as f32, v))).map(|(u, v)| {
            (self.at(x, -(top + h * v), AWAY / (AWAY - far - deep * u)), (u, v), tint)
        }).collect();
        self.blip.draw_sheet(&still.tex, 2, &points);
    }
    /// The `n`th card again so much behind itself, `dim` as bright: what is cut out of it has a thickness.
    pub(super) fn behind(&self, n: usize, deep: f32, dim: f32) {
        let size = self.cards[n].0;
        let k = size - deep;
        self.off(k);
        let (tex, (x, y, w, h)) = (&self.still(n).tex, self.still(n).at);
        let k = k / size;
        self.blip.draw_texture_tinted(tex, W / 2.0 + (x - W / 2.0) * k, EYE + (y - EYE) * k, w * k, h * k, shade(BLIP_WHITE, dim));
    }
    /// The `n`th card as something that lies: every row of it as far off as it is painted, `up` off the ground, `col` its light at a place
    /// across.
    pub(super) fn lying(&self, n: usize, up: f32, col: impl Fn(f32) -> BlipColor) {
        const ROWS: usize = 14;
        const COLUMNS: usize = 16;
        self.blip.set_offset(0.0, 0.0);
        let (x, y, w, h) = self.still(n).at;
        let points: Vec<_> = (0..=COLUMNS).flat_map(|i| (0..=ROWS).map(move |j| (i as f32 / COLUMNS as f32, j as f32 / ROWS as f32))).map(|(u, v)| {
            // (The eye is so high over it, or under it.)
            let size = (y + h * v - EYE) / (FLOOR_Y - EYE - up);
            let across = W / 2.0 + (x + w * u - W / 2.0) / size;
            (self.at(across, up, size), (u, v), col(across))
        }).collect();
        self.blip.draw_sheet(&self.still(n).tex, ROWS + 1, &points);
    }
    pub(super) fn ground(&self, n: usize) { self.lying(n, 0.0, |_| BLIP_WHITE); }
}
