//! COAST's still pictures, made at build time: the traffic and what stands beside the road. The road, sky, scenery
//! motion, signs and lights are drawn at runtime (draw.rs), and the roadster is a 3D model (roadster.rs). Every sprite is flat colour shapes, antialiased and ringed in ink: the blip look.
use blip::image::Image;
use blip::look::INK;
use blip::Asset;

type Rgb = [u8; 3];

/// A shape in sprite pixels.
#[derive(Clone)]
enum Shape {
    Rect(f32, f32, f32, f32),
    Ellipse(f32, f32, f32, f32),
    Poly(Vec<(f32, f32)>),
}

impl Shape {
    /// Top and bottom, in sprite pixels.
    fn span(&self) -> (f32, f32) {
        match self {
            Shape::Rect(_, y, _, h) => (*y, y + h),
            Shape::Ellipse(_, cy, _, ry) => (cy - ry, cy + ry),
            Shape::Poly(p) => p.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.1), b.max(q.1))),
        }
    }

    fn inside(&self, x: f32, y: f32) -> bool {
        match self {
            Shape::Rect(x0, y0, w, h) => x >= *x0 && x < x0 + w && y >= *y0 && y < y0 + h,
            Shape::Ellipse(cx, cy, rx, ry) => ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0,
            Shape::Poly(p) => blip::math::in_polygon(p, x, y),
        }
    }
}

/// A shape's paint: flat, or shading from the first colour at its top to the second at its bottom (light from above).
#[derive(Clone, Copy)]
enum Fill { Flat(Rgb), Down(Rgb, Rgb, f32, f32) }

impl Fill {
    fn at(self, y: f32) -> Rgb {
        match self {
            Fill::Flat(c) => c,
            Fill::Down(a, b, y0, y1) => {
                let t = ((y - y0) / (y1 - y0).max(0.001)).clamp(0.0, 1.0);
                [0, 1, 2].map(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t) as u8)
            }
        }
    }
}

/// Shapes painted in order (a later one covers an earlier), then ringed in ink.
struct Paint { w: u32, h: u32, items: Vec<(Shape, Fill)> }

impl Paint {
    fn new(w: u32, h: u32) -> Self { Self { w, h, items: Vec::new() } }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) -> &mut Self { self.items.push((Shape::Rect(x, y, w, h), Fill::Flat(c))); self }
    fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) -> &mut Self { self.items.push((Shape::Ellipse(cx, cy, rx, ry), Fill::Flat(c))); self }
    fn poly(&mut self, p: &[(f32, f32)], c: Rgb) -> &mut Self { self.items.push((Shape::Poly(p.to_vec()), Fill::Flat(c))); self }
    /// Shade the last shape from `top` down to `bottom`.
    fn down(&mut self, top: Rgb, bottom: Rgb) -> &mut Self {
        if let Some((s, f)) = self.items.last_mut() { let (y0, y1) = s.span(); *f = Fill::Down(top, bottom, y0, y1); }
        self
    }
    /// A thick line from a to b.
    fn bar(&mut self, a: (f32, f32), b: (f32, f32), r: f32, c: Rgb) -> &mut Self {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(0.001);
        let (nx, ny) = (-dy / l * r, dx / l * r);
        self.poly(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], c)
    }
    fn png(&self) -> Vec<u8> {
        let mut img = Image::new(self.w, self.h);
        let items = &self.items;
        img.supersample(|x, y| {
            items.iter().rev().find(|(s, _)| s.inside(x, y)).map(|(_, f)| f.at(y)).map(|c| (c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0))
        });
        img.outline(INK);
        img.encode_png()
    }
}

fn shade(c: Rgb, k: f32) -> Rgb { c.map(|v| (v as f32 * k).min(255.0) as u8) }
fn lift(c: Rgb, k: f32) -> Rgb { c.map(|v| (v as f32 + (255.0 - v as f32) * k) as u8) }

const TYRE: Rgb = [44, 40, 52];
const GLASS: Rgb = [70, 96, 128];
const TAIL: Rgb = [232, 60, 64];
const CHROME: Rgb = [214, 218, 226];
const PLATE: Rgb = [250, 240, 212];
const WHITE: Rgb = [248, 246, 240];

// ---- traffic ----------------------------------------------------------------------------------------------------

/// The traffic's colours, four of each model.
pub const HATCH_COLOURS: [Rgb; 4] = [[240, 120, 100], [250, 206, 80], [150, 210, 140], [180, 150, 220]];
pub const VAN_COLOURS: [Rgb; 4] = [[90, 180, 170], [240, 150, 70], [220, 100, 120], [120, 150, 220]];
pub const TRUCK_COLOURS: [Rgb; 4] = [[80, 130, 200], [210, 80, 80], [100, 170, 100], [230, 170, 60]];

/// The plate: the EU band at its left, the registration in dark marks.
fn plate(p: &mut Paint, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x, y, w, h, PLATE).rect(x, y, 3.0, h, [50, 90, 180]);
    let n = ((w - 6.0) / 5.0) as i32;
    for k in 0..n { p.rect(x + 5.0 + k as f32 * 5.0, y + h * 0.25, 3.0, h * 0.5, [54, 54, 64]); }
}

/// A door mirror on each side at height \`y\`, the body \`x0\` to \`x1\` across: a short arm and the housing.
fn mirrors(p: &mut Paint, x0: f32, x1: f32, y: f32, c: Rgb) {
    let w = p.w as f32;
    for (edge, out) in [(x0, (x0 - 6.0).max(2.5)), (x1, (x1 + 6.0).min(w - 2.5))] {
        p.bar((edge, y + 6.0), (out, y + 4.0), 1.2, [50, 50, 58]);
        p.rect(out - 2.5, y - 2.0, 5.0, 9.0, c).down(lift(c, 0.2), shade(c, 0.6));
    }
}

/// A wiper parked along the foot of the glass.
fn wiper(p: &mut Paint, a: (f32, f32), b: (f32, f32)) { p.bar(a, b, 0.9, [36, 36, 44]); }

/// A small hatchback from behind, 136 by 88: the rear window with its wiper, the spoiler's third brake light, the
/// lamps (tail and a reversing light), the plate, the bumper's reflectors and the exhaust.
fn hatch(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(136, 88);
    p.rect(12.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(102.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    mirrors(&mut p, 9.0, 127.0, 30.0, c);
    p.poly(&[(22.0, 10.0), (114.0, 10.0), (126.0, 40.0), (130.0, 74.0), (6.0, 74.0), (10.0, 40.0)], c).down(lift(c, 0.3), shade(c, 0.62));
    p.rect(26.0, 9.0, 84.0, 5.0, shade(c, 0.82)).rect(58.0, 10.0, 20.0, 2.5, TAIL);
    p.poly(&[(28.0, 16.0), (108.0, 16.0), (116.0, 38.0), (20.0, 38.0)], GLASS).down(lift(GLASS, 0.45), shade(GLASS, 0.8));
    p.poly(&[(32.0, 18.0), (60.0, 18.0), (48.0, 36.0), (24.0, 36.0)], lift(GLASS, 0.3));
    wiper(&mut p, (68.0, 37.0), (44.0, 31.0));
    p.rect(9.0, 41.0, 118.0, 3.0, lift(c, 0.45)).rect(8.0, 44.0, 120.0, 4.0, shade(c, 0.8));
    for x in [12.0, 106.0] {
        p.rect(x, 50.0, 18.0, 10.0, TAIL).down(lift(TAIL, 0.3), shade(TAIL, 0.7));
        p.rect(if x < 60.0 { x + 12.0 } else { x }, 50.0, 6.0, 10.0, [236, 232, 224]);
    }
    p.rect(48.0, 49.0, 40.0, 14.0, shade(c, 0.86));
    plate(&mut p, 54.0, 52.0, 28.0, 9.0);
    p.rect(4.0, 70.0, 128.0, 8.0, [70, 70, 80]).down([120, 120, 130], [50, 50, 60]);
    p.rect(10.0, 72.0, 8.0, 3.0, [190, 60, 60]).rect(118.0, 72.0, 8.0, 3.0, [190, 60, 60]);
    p.oval(92.0, 79.0, 4.5, 2.5, [64, 64, 70]).oval(92.0, 79.0, 2.5, 1.5, [24, 24, 30]);
    p.png()
}

/// A small hatchback from the front, 136 by 88 as from behind: the raked windscreen and its wipers, the headlamps
/// with their indicators, the grille and badge, the bumper with fog lamps and the plate.
fn hatch_front(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(136, 88);
    p.rect(12.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(102.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    mirrors(&mut p, 9.0, 127.0, 30.0, c);
    p.poly(&[(22.0, 10.0), (114.0, 10.0), (126.0, 40.0), (130.0, 74.0), (6.0, 74.0), (10.0, 40.0)], c).down(lift(c, 0.3), shade(c, 0.62));
    p.poly(&[(26.0, 15.0), (110.0, 15.0), (120.0, 40.0), (16.0, 40.0)], GLASS).down(lift(GLASS, 0.5), shade(GLASS, 0.75));
    p.poly(&[(84.0, 17.0), (106.0, 17.0), (98.0, 38.0), (70.0, 38.0)], lift(GLASS, 0.3));
    p.oval(44.0, 30.0, 5.0, 5.0, [40, 40, 48]).oval(92.0, 30.0, 5.0, 5.0, [40, 40, 48]);
    wiper(&mut p, (24.0, 39.0), (60.0, 37.0));
    wiper(&mut p, (66.0, 39.0), (102.0, 37.0));
    p.rect(9.0, 41.0, 118.0, 3.0, lift(c, 0.45));
    for x in [12.0, 100.0] {
        p.rect(x, 46.0, 24.0, 10.0, [226, 228, 226]).down(WHITE, [180, 184, 190]);
        p.oval(x + 12.0, 51.0, 5.0, 4.0, [255, 252, 236]);
        p.rect(if x < 60.0 { x - 4.0 } else { x + 24.0 }, 47.0, 4.0, 8.0, [250, 170, 60]);
    }
    p.rect(44.0, 48.0, 48.0, 13.0, [52, 52, 62]);
    for y in [51.0, 55.0] { p.rect(46.0, y, 44.0, 1.5, [96, 96, 108]); }
    p.oval(68.0, 54.0, 3.5, 3.5, CHROME);
    p.rect(4.0, 63.0, 128.0, 11.0, [70, 70, 80]).down([120, 120, 130], [50, 50, 60]);
    p.oval(16.0, 69.0, 4.0, 3.0, [236, 236, 220]).oval(120.0, 69.0, 4.0, 3.0, [236, 236, 220]);
    plate(&mut p, 52.0, 65.0, 32.0, 8.0);
    p.png()
}

/// A camper van from behind, 148 by 124: two-tone, a ladder up the back, a spare wheel, chrome bumper.
fn van(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(148, 124);
    p.rect(14.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(110.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    mirrors(&mut p, 6.0, 142.0, 34.0, [60, 60, 68]);
    p.poly(&[(14.0, 6.0), (134.0, 6.0), (142.0, 20.0), (142.0, 108.0), (6.0, 108.0), (6.0, 20.0)], WHITE).down(WHITE, [206, 204, 200]);
    p.rect(6.0, 60.0, 136.0, 48.0, c).down(c, shade(c, 0.62)).rect(6.0, 56.0, 136.0, 4.0, shade(c, 0.8));
    p.rect(20.0, 18.0, 108.0, 32.0, GLASS).down(lift(GLASS, 0.45), shade(GLASS, 0.8)).rect(24.0, 22.0, 30.0, 24.0, lift(GLASS, 0.3));
    p.rect(66.0, 64.0, 16.0, 3.0, CHROME);
    p.rect(114.0, 10.0, 4.0, 90.0, CHROME).rect(128.0, 10.0, 4.0, 90.0, CHROME);
    for k in 0..7 { p.rect(114.0, 16.0 + k as f32 * 12.0, 18.0, 3.0, CHROME); }
    p.oval(52.0, 80.0, 16.0, 16.0, TYRE).oval(52.0, 80.0, 7.0, 7.0, CHROME);
    for x in [18.0, 130.0] { p.oval(x, 92.0, 7.0, 7.0, TAIL).oval(x, 82.0, 4.0, 3.5, [250, 170, 60]); }
    plate(&mut p, 80.0, 86.0, 28.0, 9.0);
    p.rect(4.0, 103.0, 140.0, 8.0, CHROME).down(WHITE, [150, 154, 164]);
    p.png()
}

/// A camper van from the front, 148 by 124: the split windscreen, the painted V and its badge, round lamps in chrome.
fn van_front(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(148, 124);
    p.rect(14.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(110.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    mirrors(&mut p, 6.0, 142.0, 34.0, [60, 60, 68]);
    p.poly(&[(14.0, 6.0), (134.0, 6.0), (142.0, 20.0), (142.0, 108.0), (6.0, 108.0), (6.0, 20.0)], WHITE).down(WHITE, [206, 204, 200]);
    p.poly(&[(6.0, 58.0), (54.0, 58.0), (74.0, 78.0), (94.0, 58.0), (142.0, 58.0), (142.0, 108.0), (6.0, 108.0)], c).down(c, shade(c, 0.62));
    for x in [18.0, 76.0] {
        p.rect(x, 16.0, 54.0, 34.0, GLASS).down(lift(GLASS, 0.5), shade(GLASS, 0.75));
        p.poly(&[(x + 30.0, 18.0), (x + 46.0, 18.0), (x + 36.0, 48.0), (x + 20.0, 48.0)], lift(GLASS, 0.3));
    }
    wiper(&mut p, (22.0, 49.0), (60.0, 46.0));
    wiper(&mut p, (80.0, 49.0), (118.0, 46.0));
    p.oval(74.0, 70.0, 7.0, 7.0, CHROME).oval(74.0, 70.0, 4.0, 4.0, shade(c, 0.8));
    for x in [26.0, 122.0] {
        p.oval(x, 84.0, 11.0, 11.0, CHROME).oval(x, 84.0, 8.5, 8.5, [252, 250, 236]);
        p.oval(x, 68.0, 4.0, 3.0, [250, 170, 60]);
    }
    p.rect(52.0, 88.0, 44.0, 3.0, shade(c, 0.6)).rect(52.0, 93.0, 44.0, 3.0, shade(c, 0.6));
    p.rect(4.0, 103.0, 140.0, 8.0, CHROME).down(WHITE, [150, 154, 164]);
    plate(&mut p, 58.0, 104.0, 32.0, 8.0);
    p.png()
}

/// A box lorry from behind, 164 by 156: a tall cream box with a coloured band, its doors on hinges with their locking
/// bars, lights in clusters, the under-run bar and the mud flaps.
fn truck(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(164, 156);
    p.rect(12.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(112.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    p.rect(14.0, 136.0, 36.0, 18.0, [40, 38, 46]).rect(114.0, 136.0, 36.0, 18.0, [40, 38, 46]);
    p.rect(6.0, 6.0, 152.0, 128.0, [244, 236, 214]).down([252, 248, 236], [204, 196, 176]);
    p.rect(6.0, 40.0, 152.0, 26.0, c).down(lift(c, 0.15), shade(c, 0.8)).rect(6.0, 66.0, 152.0, 4.0, shade(c, 0.75));
    p.rect(81.0, 6.0, 2.0, 124.0, [200, 192, 172]);
    for x in [60.0, 101.0] { p.rect(x, 8.0, 3.0, 120.0, [170, 168, 160]); }
    for y in [14.0, 74.0, 116.0] { p.rect(6.0, y, 8.0, 5.0, [150, 146, 136]).rect(150.0, y, 8.0, 5.0, [150, 146, 136]); }
    p.rect(70.0, 80.0, 8.0, 20.0, [150, 146, 136]).rect(86.0, 80.0, 8.0, 20.0, [150, 146, 136]);
    for x in [10.0, 128.0] { p.rect(x, 116.0, 26.0, 12.0, [60, 58, 64]).rect(x + 2.0, 118.0, 8.0, 8.0, [250, 170, 60]).rect(x + 10.0, 118.0, 14.0, 8.0, TAIL); }
    plate(&mut p, 68.0, 116.0, 28.0, 9.0);
    p.rect(4.0, 128.0, 156.0, 6.0, [60, 60, 70]);
    p.rect(22.0, 136.0, 120.0, 5.0, [160, 160, 168]).down(CHROME, [110, 110, 120]);
    p.png()
}

/// A box lorry from the front, 164 by 156: the box over a cab in the band's colour, its tall windscreen under a sun
/// visor, mirrors on arms, the chrome grille, lamps and bumper.
fn truck_front(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(164, 156);
    p.rect(12.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(112.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    p.rect(6.0, 6.0, 152.0, 44.0, [244, 236, 214]).down([252, 248, 236], [214, 206, 186]).rect(6.0, 22.0, 152.0, 10.0, c);
    for (x, out) in [(10.0, 0.0), (154.0, 158.0)] {
        p.bar((x, 60.0), (out + 3.0, 56.0), 1.5, [50, 50, 58]);
        p.rect(out, 52.0, 6.0, 26.0, [52, 52, 60]).rect(out + 1.0, 54.0, 4.0, 14.0, lift(GLASS, 0.3));
    }
    p.rect(10.0, 46.0, 144.0, 88.0, c).down(lift(c, 0.12), shade(c, 0.7));
    p.rect(16.0, 48.0, 132.0, 6.0, shade(c, 0.55));
    p.poly(&[(20.0, 54.0), (144.0, 54.0), (140.0, 88.0), (24.0, 88.0)], GLASS).down(lift(GLASS, 0.5), shade(GLASS, 0.75));
    p.poly(&[(96.0, 56.0), (126.0, 56.0), (114.0, 86.0), (82.0, 86.0)], lift(GLASS, 0.3));
    wiper(&mut p, (28.0, 87.0), (76.0, 82.0));
    wiper(&mut p, (88.0, 87.0), (136.0, 82.0));
    p.rect(50.0, 94.0, 64.0, 28.0, [56, 56, 66]);
    for k in 0..5 { p.rect(52.0, 97.0 + k as f32 * 5.0, 60.0, 2.0, CHROME); }
    for x in [18.0, 120.0] {
        p.rect(x, 96.0, 26.0, 6.0, [250, 170, 60]);
        p.rect(x, 104.0, 26.0, 14.0, [226, 228, 226]).down(WHITE, [180, 184, 190]).oval(x + 13.0, 111.0, 6.0, 5.0, [255, 252, 236]);
    }
    p.rect(6.0, 122.0, 152.0, 12.0, [80, 80, 90]).down([130, 130, 140], [56, 56, 66]);
    plate(&mut p, 66.0, 124.0, 32.0, 8.0);
    p.png()
}

// ---- beside the road ----------------------------------------------------------------------------------------------

const BARK: Rgb = [120, 84, 60];
const LEAF: Rgb = [84, 160, 84];

fn pine() -> Vec<u8> {
    let mut p = Paint::new(56, 120);
    let (a, b) = ([52, 120, 76], [70, 146, 90]);
    p.rect(24.0, 96.0, 8.0, 22.0, BARK);
    for (k, (y, w)) in [(64.0, 26.0), (40.0, 21.0), (18.0, 15.0)].iter().enumerate() {
        p.poly(&[(28.0, y - 22.0 + k as f32 * 2.0), (28.0 + w, y + 36.0), (28.0 - w, y + 36.0)], a);
        p.poly(&[(28.0, y - 20.0 + k as f32 * 2.0), (28.0 - w * 0.2, y + 30.0), (28.0 - w + 4.0, y + 33.0)], b);
    }
    p.png()
}

fn birch() -> Vec<u8> {
    let mut p = Paint::new(44, 112);
    p.rect(19.0, 40.0, 6.0, 70.0, [238, 236, 226]);
    for (k, y) in [52.0, 66.0, 80.0, 94.0].iter().enumerate() { p.rect(19.0 + (k % 2) as f32 * 3.0, *y, 3.0, 2.0, [60, 56, 60]); }
    p.oval(22.0, 34.0, 18.0, 24.0, [140, 196, 96]).oval(14.0, 46.0, 9.0, 10.0, [120, 180, 84]).oval(30.0, 24.0, 9.0, 10.0, [168, 214, 120]);
    p.png()
}

fn palm() -> Vec<u8> {
    let mut p = Paint::new(72, 120);
    let trunk = [176, 130, 90];
    for k in 0..6 {
        let t = k as f32 / 6.0;
        let (x0, x1) = (34.0 + 6.0 * t * t, 34.0 + 6.0 * (t + 0.17).powi(2));
        p.bar((x0, 118.0 - 82.0 * t), (x1, 118.0 - 82.0 * (t + 0.17)), 4.0 - t, if k % 2 == 0 { trunk } else { shade(trunk, 0.85) });
    }
    let (g, l) = ([60, 150, 80], [96, 186, 96]);
    for (dx, dy, c) in [(-30.0, 14.0, g), (30.0, 14.0, g), (-22.0, -4.0, l), (24.0, -6.0, l), (-34.0, 32.0, g), (34.0, 30.0, g)] {
        p.poly(&[(38.0, 30.0), (38.0 + dx, 30.0 + dy - 6.0), (38.0 + dx * 1.05, 30.0 + dy + 4.0)], c);
    }
    p.oval(38.0, 32.0, 6.0, 5.0, [120, 90, 60]);
    p.png()
}

fn apple() -> Vec<u8> {
    let mut p = Paint::new(72, 72);
    p.rect(32.0, 44.0, 8.0, 26.0, BARK);
    p.oval(36.0, 30.0, 32.0, 26.0, [96, 170, 80]).oval(28.0, 22.0, 16.0, 12.0, [130, 196, 100]);
    for (x, y) in [(20.0, 34.0), (46.0, 22.0), (52.0, 40.0), (32.0, 44.0), (40.0, 30.0)] { p.oval(x, y, 3.5, 3.5, [226, 60, 60]); }
    p.png()
}

fn bush() -> Vec<u8> {
    let mut p = Paint::new(56, 34);
    p.oval(18.0, 22.0, 16.0, 11.0, [70, 140, 74]).oval(36.0, 20.0, 18.0, 13.0, LEAF).oval(30.0, 14.0, 10.0, 7.0, [120, 186, 104]);
    p.png()
}

fn heather() -> Vec<u8> {
    let mut p = Paint::new(60, 26);
    p.oval(16.0, 18.0, 15.0, 8.0, [150, 90, 160]).oval(40.0, 17.0, 18.0, 9.0, [176, 110, 186]).oval(30.0, 13.0, 9.0, 5.0, [206, 150, 210]);
    p.png()
}

fn dune_grass() -> Vec<u8> {
    let mut p = Paint::new(44, 30);
    for (k, dx) in [-14.0, -8.0, -2.0, 4.0, 10.0, 15.0].iter().enumerate() {
        let c = if k % 2 == 0 { [150, 170, 90] } else { [186, 196, 110] };
        p.poly(&[(20.0 + dx * 0.3, 29.0), (24.0 + dx * 0.3, 29.0), (22.0 + dx * 1.3, 2.0 + (k % 3) as f32 * 4.0)], c);
    }
    p.png()
}

/// A house seen three-quarters on from the road, as a driver passes it: the sunlit front, the gable end in shade
/// receding to the left, the roof's tiles in courses with the eaves' shadow under them, framed windows with their
/// sills, glass bright with the sky at the top, the door on its step, the plinth.
#[allow(clippy::too_many_arguments)]
fn three_quarter(w: u32, h: u32, wall: Rgb, roof: Rgb, side_x: f32, front: (f32, f32), eave: f32, ridge: f32, ground: f32,
    chimney: bool, boards: bool) -> Paint {
    let mut p = Paint::new(w, h);
    let (fx0, fx1) = front;
    let apex = (side_x + fx0) / 2.0;
    let side = shade(wall, 0.72);
    // The gable end, in shade, a little lower at its far corner.
    p.poly(&[(side_x, eave + 5.0), (fx0, eave), (fx0, ground), (side_x, ground - 3.0)], side).down(shade(side, 1.05), shade(side, 0.85));
    p.poly(&[(side_x, eave + 5.0), (apex, ridge), (fx0, eave)], side);
    // The front, lit, darker toward the ground.
    p.rect(fx0, eave, fx1 - fx0, ground - eave, wall).down(lift(wall, 0.08), shade(wall, 0.9));
    if boards {
        let mut y = eave + 6.0;
        while y < ground - 4.0 {
            p.rect(fx0, y, fx1 - fx0, 1.0, shade(wall, 0.86));
            p.poly(&[(side_x, y + 5.0 * (1.0 - (y - eave) / (ground - eave))), (fx0, y), (fx0, y + 1.0), (side_x, y + 1.0 + 5.0 * (1.0 - (y - eave) / (ground - eave)))], shade(side, 0.88));
            y += 6.0;
        }
    }
    // The eaves' shadow on the front.
    p.rect(fx0, eave, fx1 - fx0, 6.0, shade(wall, 0.72));
    // The roof: its front slope over the front, the tile courses, the barge board on the gable.
    let over = 4.0;
    let roof_pts = [(fx0 - over, eave + 2.0), (fx1 + over, eave + 2.0), (fx1 + over - (fx0 - apex), ridge), (apex, ridge)];
    p.poly(&roof_pts, roof).down(lift(roof, 0.12), shade(roof, 0.82));
    let rows = ((eave - ridge) / 6.0) as i32;
    for k in 1..rows {
        let t = k as f32 / rows as f32;
        let y = ridge + (eave + 2.0 - ridge) * t;
        let x0 = apex + (fx0 - over - apex) * t;
        let x1 = fx1 + over - (fx0 - apex) + (fx0 - apex) * t;
        p.poly(&[(x0, y), (x1, y), (x1, y + 1.2), (x0, y + 1.2)], shade(roof, 0.7));
    }
    p.bar((side_x - 2.0, eave + 6.0), (apex, ridge - 1.0), 1.6, shade(roof, 0.55));
    p.bar((apex, ridge), (fx1 + over - (fx0 - apex), ridge), 1.4, shade(roof, 0.6));
    p.rect(fx0 - over, eave + 1.0, fx1 - fx0 + 2.0 * over, 2.5, shade(roof, 0.5));
    if chimney {
        // A chimney at each gable end, rendered like the walls, with its cap and pots.
        for cx in [apex - 5.0, fx1 + over - (fx0 - apex) - 8.0] {
            p.rect(cx, ridge - 12.0, 12.0, 16.0, shade(wall, 0.94)).down(wall, shade(wall, 0.8));
            p.rect(cx - 1.5, ridge - 14.0, 15.0, 3.0, [120, 112, 108]);
            p.rect(cx + 2.0, ridge - 18.0, 3.0, 4.0, [176, 96, 70]).rect(cx + 7.0, ridge - 18.0, 3.0, 4.0, [176, 96, 70]);
        }
    }
    // The plinth.
    p.rect(fx0, ground - 5.0, fx1 - fx0, 5.0, [150, 146, 140]);
    p.poly(&[(side_x, ground - 7.0), (fx0, ground - 5.0), (fx0, ground), (side_x, ground - 3.0)], [112, 108, 104]);
    p
}

/// A window with a shutter either side, painted.
fn shuttered(p: &mut Paint, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
    for sx in [x - 2.0 - w * 0.45, x + w + 2.0] {
        p.rect(sx, y - 2.0, w * 0.45, h + 4.0, c).down(lift(c, 0.1), shade(c, 0.85));
        for k in 1..4 { p.rect(sx + 1.0, y - 2.0 + k as f32 * (h + 4.0) / 4.0, w * 0.45 - 2.0, 1.0, shade(c, 0.7)); }
    }
    window(p, x, y, w, h);
}

/// A window in its white frame: glass bright with the sky at its top, a glazing bar across, the sill's shadow under it.
fn window(p: &mut Paint, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, WHITE);
    p.rect(x, y, w, h, GLASS).down([170, 206, 230], [52, 70, 96]);
    p.rect(x + w / 2.0 - 0.75, y, 1.5, h, WHITE).rect(x, y + h * 0.45, w, 1.5, WHITE);
    p.rect(x - 3.0, y + h + 2.0, w + 6.0, 2.5, lift(WHITE, 0.0)).rect(x - 3.0, y + h + 4.5, w + 6.0, 1.5, [150, 146, 140]);
}

/// A door in its frame on a step, the panels picked out darker.
fn door(p: &mut Paint, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
    p.rect(x - 2.0, y - 2.0, w + 4.0, h + 2.0, WHITE);
    p.rect(x, y, w, h, c).down(lift(c, 0.1), shade(c, 0.8));
    p.rect(x + 2.5, y + 3.0, w - 5.0, h * 0.35, shade(c, 0.85)).rect(x + 2.5, y + h * 0.5, w - 5.0, h * 0.4, shade(c, 0.85));
    p.oval(x + w - 3.5, y + h * 0.5, 1.2, 1.2, [220, 190, 90]);
    p.rect(x - 4.0, y + h, w + 8.0, 3.0, [176, 172, 166]);
}

/// A villa: white rendered walls, a red tiled roof and its chimney.
fn house() -> Vec<u8> {
    let (side_x, fx0, fx1, eave, ridge, ground) = (6.0, 40.0, 142.0, 58.0, 18.0, 126.0);
    let mut p = three_quarter(148, 130, [246, 240, 228], [196, 82, 62], side_x, (fx0, fx1), eave, ridge, ground, true, false);
    let shutter = [70, 170, 168];
    for x in [56.0, 120.0] { shuttered(&mut p, x, 76.0, 14.0, 20.0, shutter); }
    door(&mut p, 92.0, 90.0, 14.0, 32.0, [52, 96, 150]);
    window(&mut p, 18.0, 80.0, 10.0, 16.0);
    p.png()
}

/// A fisher's cottage: painted boards, a slate roof.
fn cottage() -> Vec<u8> {
    let (side_x, fx0, fx1, eave, ridge, ground) = (4.0, 30.0, 112.0, 50.0, 14.0, 106.0);
    let mut p = three_quarter(118, 110, [120, 170, 210], [70, 74, 92], side_x, (fx0, fx1), eave, ridge, ground, false, true);
    window(&mut p, 42.0, 66.0, 14.0, 16.0);
    window(&mut p, 90.0, 66.0, 14.0, 16.0);
    door(&mut p, 66.0, 72.0, 14.0, 30.0, [246, 230, 190]);
    p.png()
}

fn hut() -> Vec<u8> {
    let mut p = Paint::new(44, 60);
    for k in 0..5 { p.rect(6.0 + k as f32 * 6.4, 22.0, 6.4, 36.0, if k % 2 == 0 { [230, 90, 90] } else { WHITE }); }
    p.poly(&[(2.0, 24.0), (22.0, 4.0), (42.0, 24.0)], [90, 150, 210]);
    p.rect(16.0, 36.0, 12.0, 22.0, [120, 90, 70]);
    p.png()
}

fn lighthouse() -> Vec<u8> {
    let mut p = Paint::new(44, 150);
    for k in 0..5 {
        let (y0, y1) = (40.0 + k as f32 * 21.6, 40.0 + (k + 1) as f32 * 21.6);
        let (w0, w1) = (8.0 + k as f32 * 2.0, 8.0 + (k + 1) as f32 * 2.0);
        p.poly(&[(22.0 - w0, y0), (22.0 + w0, y0), (22.0 + w1, y1), (22.0 - w1, y1)], if k % 2 == 0 { [226, 64, 70] } else { WHITE });
    }
    p.rect(10.0, 34.0, 24.0, 6.0, [60, 60, 70]).rect(13.0, 18.0, 18.0, 16.0, [255, 230, 140]).rect(20.0, 18.0, 4.0, 16.0, [250, 200, 80]);
    p.poly(&[(10.0, 19.0), (22.0, 4.0), (34.0, 19.0)], [60, 60, 70]);
    p.png()
}

/// A wind turbine's tower and hub, 36 by 190; the blades turn at runtime, from the hub at (18, 16).
fn turbine() -> Vec<u8> {
    let mut p = Paint::new(36, 190);
    p.poly(&[(15.0, 18.0), (21.0, 18.0), (24.0, 188.0), (12.0, 188.0)], [240, 240, 236]);
    p.poly(&[(17.0, 18.0), (19.0, 18.0), (21.0, 188.0), (17.0, 188.0)], [212, 214, 214]);
    p.rect(10.0, 10.0, 18.0, 10.0, [230, 230, 226]).oval(18.0, 16.0, 5.0, 5.0, [250, 250, 246]);
    p.png()
}

fn rock() -> Vec<u8> {
    let mut p = Paint::new(56, 34);
    p.poly(&[(4.0, 32.0), (10.0, 12.0), (26.0, 4.0), (44.0, 8.0), (52.0, 32.0)], [150, 146, 150]);
    p.poly(&[(12.0, 14.0), (26.0, 6.0), (30.0, 18.0), (16.0, 24.0)], [186, 182, 186]);
    p.png()
}

fn boulder() -> Vec<u8> {
    let mut p = Paint::new(92, 60);
    p.poly(&[(4.0, 58.0), (8.0, 30.0), (30.0, 10.0), (52.0, 16.0), (62.0, 4.0), (84.0, 18.0), (90.0, 58.0)], [160, 150, 140]);
    p.poly(&[(12.0, 32.0), (30.0, 14.0), (40.0, 30.0), (22.0, 42.0)], [194, 186, 176]);
    p.poly(&[(62.0, 8.0), (80.0, 20.0), (70.0, 32.0)], [194, 186, 176]);
    p.png()
}

fn umbrella() -> Vec<u8> {
    let mut p = Paint::new(52, 52);
    p.rect(25.0, 18.0, 3.0, 32.0, [230, 230, 230]);
    for k in 0..6 {
        let (a0, a1) = (k as f32 / 6.0, (k + 1) as f32 / 6.0);
        let x = |t: f32| 4.0 + 44.0 * t;
        let y = |t: f32| 20.0 - 4.0 * (1.0 - (2.0 * t - 1.0).powi(2));
        p.poly(&[(26.0, 4.0), (x(a0), y(a0)), (x(a1), y(a1))], if k % 2 == 0 { [240, 110, 90] } else { [252, 236, 200] });
    }
    p.png()
}

fn lamp() -> Vec<u8> {
    let mut p = Paint::new(20, 96);
    p.rect(8.0, 14.0, 4.0, 80.0, [60, 70, 80]).rect(5.0, 88.0, 10.0, 6.0, [60, 70, 80]);
    p.rect(4.0, 4.0, 12.0, 12.0, [255, 232, 160]).rect(3.0, 2.0, 14.0, 3.0, [60, 70, 80]);
    p.png()
}

/// A bend sign: a yellow board with a black chevron pointing `dir` (1 right), on a post.
fn chevron(dir: f32) -> Vec<u8> {
    let mut p = Paint::new(44, 44);
    p.rect(20.0, 26.0, 4.0, 18.0, [90, 90, 100]);
    p.rect(4.0, 4.0, 36.0, 24.0, [250, 206, 60]);
    let (a, b) = (22.0 - dir * 8.0, 22.0 + dir * 8.0);
    p.poly(&[(a, 8.0), (b, 16.0), (a, 24.0), (a + dir * 6.0, 16.0)], [40, 36, 48]);
    p.png()
}

fn sheep() -> Vec<u8> {
    let mut p = Paint::new(40, 28);
    p.rect(10.0, 18.0, 3.0, 8.0, [50, 46, 56]).rect(26.0, 18.0, 3.0, 8.0, [50, 46, 56]);
    p.oval(20.0, 14.0, 14.0, 9.0, [246, 244, 236]).oval(14.0, 10.0, 6.0, 5.0, [255, 255, 250]);
    p.oval(34.0, 12.0, 4.5, 5.0, [50, 46, 56]);
    p.png()
}

fn boat() -> Vec<u8> {
    let mut p = Paint::new(60, 70);
    p.rect(29.0, 6.0, 3.0, 50.0, [120, 100, 80]);
    p.poly(&[(32.0, 6.0), (54.0, 52.0), (32.0, 52.0)], WHITE).poly(&[(28.0, 14.0), (28.0, 52.0), (10.0, 52.0)], [250, 230, 200]);
    p.poly(&[(4.0, 56.0), (56.0, 56.0), (48.0, 68.0), (12.0, 68.0)], [200, 80, 70]);
    p.png()
}

fn post() -> Vec<u8> {
    let mut p = Paint::new(12, 26);
    p.rect(3.0, 4.0, 6.0, 21.0, WHITE).rect(2.0, 2.0, 8.0, 4.0, [214, 64, 70]);
    p.png()
}

fn buoy() -> Vec<u8> {
    let mut p = Paint::new(18, 26);
    p.poly(&[(9.0, 2.0), (15.0, 18.0), (3.0, 18.0)], [230, 70, 70]).rect(3.0, 10.0, 12.0, 4.0, WHITE);
    p.oval(9.0, 20.0, 8.0, 4.0, [200, 60, 60]);
    p.png()
}

/// A postcard to collect: a cream card with a stamp and a sun over waves, 40 by 30.
fn postcard() -> Vec<u8> {
    let mut p = Paint::new(40, 30);
    p.rect(2.0, 2.0, 36.0, 26.0, [252, 244, 222]);
    p.rect(5.0, 5.0, 20.0, 20.0, [110, 190, 230]).oval(15.0, 13.0, 5.0, 5.0, [255, 210, 80]).rect(5.0, 19.0, 20.0, 6.0, [60, 140, 200]);
    p.rect(28.0, 5.0, 7.0, 8.0, [226, 80, 90]);
    for y in [17.0, 21.0] { p.rect(28.0, y, 8.0, 1.5, [150, 140, 130]); }
    p.png()
}

/// The pictures, as `images/NAME.png`.
pub fn generate() -> Vec<Asset> {
    const HATCHES: [&str; 4] = ["images/HATCH0.png", "images/HATCH1.png", "images/HATCH2.png", "images/HATCH3.png"];
    const VANS: [&str; 4] = ["images/VAN0.png", "images/VAN1.png", "images/VAN2.png", "images/VAN3.png"];
    const TRUCKS: [&str; 4] = ["images/TRUCK0.png", "images/TRUCK1.png", "images/TRUCK2.png", "images/TRUCK3.png"];
    let mut out = vec![
        ("images/PINE.png", pine()),
        ("images/BIRCH.png", birch()),
        ("images/PALM.png", palm()),
        ("images/APPLE.png", apple()),
        ("images/BUSH.png", bush()),
        ("images/HEATHER.png", heather()),
        ("images/DUNEGRASS.png", dune_grass()),
        ("images/HOUSE.png", house()),
        ("images/COTTAGE.png", cottage()),
        ("images/HUT.png", hut()),
        ("images/LIGHTHOUSE.png", lighthouse()),
        ("images/TURBINE.png", turbine()),
        ("images/ROCK.png", rock()),
        ("images/BOULDER.png", boulder()),
        ("images/UMBRELLA.png", umbrella()),
        ("images/LAMP.png", lamp()),
        ("images/CHEVRON_L.png", chevron(-1.0)),
        ("images/CHEVRON_R.png", chevron(1.0)),
        ("images/SHEEP.png", sheep()),
        ("images/BOAT.png", boat()),
        ("images/POST.png", post()),
        ("images/BUOY.png", buoy()),
        ("images/POSTCARD.png", postcard()),
    ];
    const FRONTS: [&str; 12] = ["images/HATCHF0.png", "images/HATCHF1.png", "images/HATCHF2.png", "images/HATCHF3.png",
        "images/VANF0.png", "images/VANF1.png", "images/VANF2.png", "images/VANF3.png",
        "images/TRUCKF0.png", "images/TRUCKF1.png", "images/TRUCKF2.png", "images/TRUCKF3.png"];
    for k in 0..4 {
        out.push((HATCHES[k], hatch(HATCH_COLOURS[k])));
        out.push((VANS[k], van(VAN_COLOURS[k])));
        out.push((TRUCKS[k], truck(TRUCK_COLOURS[k])));
        out.push((FRONTS[k], hatch_front(HATCH_COLOURS[k])));
        out.push((FRONTS[4 + k], van_front(VAN_COLOURS[k])));
        out.push((FRONTS[8 + k], truck_front(TRUCK_COLOURS[k])));
    }
    out
}
