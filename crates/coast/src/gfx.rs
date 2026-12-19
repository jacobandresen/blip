//! COAST's still pictures, made at build time: the traffic and what stands beside the road. The road, sky, scenery
//! motion, signs and lights are drawn at runtime (draw.rs), and the roadster is a 3D model (roadster.rs). Every sprite is flat colour shapes, antialiased and ringed in ink: the blip look.
use blip::image::Image;
use blip::look::INK;
use blip::Asset;

#[path = "portrait.rs"]
mod portrait;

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
/// The street racers' cars: paint and stripes. Raspberry and mint, both with a wing, and between them Mama Torque's
/// plum and gold one (legend.rs).
pub const STREET_COLOURS: [(Rgb, Rgb); 3] = [([226, 70, 120], [250, 240, 212]), ([176, 96, 214], [250, 200, 70]), ([130, 220, 190], [50, 70, 120])];
const MAMA: usize = 1;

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
fn hatch(c: Rgb) -> Paint {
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
    p
}

/// A street racer's car from behind, on the hatchback's body: stripes over roof and boot; a wing on posts and four
/// round lamps, or (Mama Torque's) a lamp bar the width of the boot; two fat exhausts.
fn street(k: usize) -> Paint {
    let (c, stripe) = STREET_COLOURS[k];
    let mut p = hatch(c);
    for x in [52.0, 72.0] { p.rect(x, 8.0, 12.0, 7.0, stripe).rect(x, 41.0, 12.0, 8.0, stripe); }
    p.rect(10.0, 48.0, 116.0, 14.0, shade(c, 0.6));
    if k == MAMA {
        p.rect(12.0, 50.0, 112.0, 8.0, TAIL).down(lift(TAIL, 0.3), shade(TAIL, 0.7));
    } else {
        for x in [18.0, 33.0, 103.0, 118.0] { p.oval(x, 55.0, 6.0, 6.0, TAIL).oval(x, 55.0, 2.5, 2.5, lift(TAIL, 0.5)); }
        for x in [30.0, 100.0] { p.rect(x, 32.0, 6.0, 12.0, shade(c, 0.6)); }
        p.rect(4.0, 26.0, 128.0, 7.0, c).down(lift(c, 0.4), shade(c, 0.7)).rect(4.0, 22.0, 5.0, 15.0, stripe).rect(127.0, 22.0, 5.0, 15.0, stripe);
    }
    plate(&mut p, 54.0, 62.0, 28.0, 8.0);
    for x in [34.0, 102.0] { p.oval(x, 78.0, 8.0, 4.5, CHROME).oval(x, 78.0, 5.0, 2.5, [24, 24, 30]); }
    p
}

/// The same from the front: the stripes down the bonnet, and the blower of Mama Torque's standing out of it.
fn street_front(k: usize) -> Paint {
    let (c, stripe) = STREET_COLOURS[k];
    let mut p = hatch_front(c);
    for x in [52.0, 72.0] { p.rect(x, 8.0, 12.0, 7.0, stripe).rect(x, 41.0, 12.0, 7.0, stripe); }
    if k == MAMA { p.rect(54.0, 30.0, 28.0, 14.0, CHROME).down(WHITE, shade(CHROME, 0.6)).rect(57.0, 33.0, 22.0, 5.0, [40, 40, 48]); }
    p
}

/// A small hatchback from the front, 136 by 88 as from behind: the raked windscreen and its wipers, the headlamps
/// with their indicators, the grille and badge, the bumper with fog lamps and the plate.
fn hatch_front(c: Rgb) -> Paint {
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
    p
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

/// A small fixed stream of random numbers for the pictures, so a build always paints the same.
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (self.0 >> 8) as f32 / 16_777_216.0 }
}

/// Foliage: \`n\` leaf clusters inside the ellipse (cx, cy, rx, ry) over a shaded mass, each cluster lit by where it sits
/// (the sun up and to the left, shade low and to the right), the shaded ones painted first so the lit ones heap on them.
#[allow(clippy::too_many_arguments)]
fn crown(p: &mut Paint, cx: f32, cy: f32, rx: f32, ry: f32, base: Rgb, n: usize, size: f32, seed: u32, mass: bool) {
    let mut d = Dice(seed);
    if mass { p.oval(cx, cy, rx * 0.92, ry * 0.92, shade(base, 0.55)); }
    let mut leaves: Vec<(f32, f32, f32, f32)> = (0..n).map(|_| {
        let a = d.next() * std::f32::consts::TAU;
        let r = d.next().sqrt();
        let (x, y) = (cx + a.cos() * r * rx, cy + a.sin() * r * ry);
        let light = (-(x - cx) / rx * 0.45 - (y - cy) / ry * 0.7 + 0.3 * (d.next() - 0.5)).clamp(-1.0, 1.0);
        (light, x, y, size * (0.7 + 0.6 * d.next()))
    }).collect();
    leaves.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (light, x, y, s) in leaves {
        let c = if light > 0.0 { lift(base, light * 0.32) } else { shade(base, 1.0 + light * 0.42) };
        p.oval(x, y, s, s * 0.82, c);
    }
}

/// A trunk from (x, y0) up to y1, \`w\` wide, lit on its left.
fn trunk(p: &mut Paint, x: f32, y0: f32, y1: f32, w: f32, c: Rgb) {
    p.rect(x - w / 2.0, y1, w, y0 - y1, shade(c, 0.8)).rect(x - w / 2.0, y1, w * 0.45, y0 - y1, lift(c, 0.12));
}

/// A spruce, 112 by 240: tiers of drooping boughs narrowing to the tip, each lit on the sun's side and dark on the
/// other, the needles' darker undersides showing between.
fn pine() -> Vec<u8> {
    let mut p = Paint::new(112, 240);
    trunk(&mut p, 56.0, 238.0, 180.0, 10.0, BARK);
    let (dark, lit) = ([38, 86, 58], [76, 134, 82]);
    let tiers = 10;
    let mut d = Dice(7);
    for k in 0..tiers {
        let t = k as f32 / (tiers - 1) as f32;
        let y = 214.0 - t * 186.0;
        let w = 52.0 * (1.0 - t * 0.85);
        let h = 44.0 - t * 18.0;
        let droop = 6.0 + 4.0 * d.next();
        let sway = (d.next() - 0.5) * 6.0;
        // The bough's underside, then its two faces.
        p.poly(&[(56.0, y - h), (56.0 + w + sway, y + droop), (56.0, y - 4.0), (56.0 - w + sway, y + droop)], shade(dark, 0.7));
        p.poly(&[(56.0, y - h), (56.0 - w + sway, y + droop - 2.0), (56.0 - w * 0.5, y - 2.0), (56.0, y - 6.0)], lit);
        p.poly(&[(56.0, y - h), (56.0, y - 6.0), (56.0 + w * 0.5, y - 1.0), (56.0 + w + sway, y + droop - 2.0)], dark);
        // A few needle tufts catching the light along the lit edge.
        for j in 0..3 {
            let u = (j as f32 + 0.5) / 3.0;
            p.bar((56.0 - w * u + sway * u, y + droop * u - h * (1.0 - u) * 0.6), (56.0 - w * u * 0.8, y - h * 0.4 * (1.0 - u)), 1.2, lift(lit, 0.2));
        }
    }
    p.png()
}

/// A birch, 88 by 224: a slim white trunk marked with black, thin branches and a light, airy crown of small leaves.
fn birch() -> Vec<u8> {
    let mut p = Paint::new(88, 224);
    let bark = [238, 236, 226];
    p.rect(41.0, 70.0, 7.0, 152.0, shade(bark, 0.86)).rect(41.0, 70.0, 3.5, 152.0, bark);
    let mut d = Dice(11);
    for k in 0..14 {
        let y = 84.0 + k as f32 * 10.0 + d.next() * 5.0;
        p.rect(41.0 + d.next() * 3.0, y, 2.0 + d.next() * 3.0, 1.5, [44, 40, 46]);
    }
    for (a, b) in [((44.0, 110.0), (20.0, 70.0)), ((44.0, 96.0), (70.0, 58.0)), ((44.0, 80.0), (36.0, 40.0))] { p.bar(a, b, 1.2, [90, 84, 80]); }
    crown(&mut p, 44.0, 62.0, 36.0, 52.0, [124, 180, 84], 70, 7.0, 21, false);
    crown(&mut p, 30.0, 86.0, 18.0, 22.0, [116, 172, 80], 24, 6.0, 22, false);
    p.png()
}

/// A palm, 144 by 240: a leaning, ringed trunk and a head of arching fronds, each a spine with its leaflets, lit above
/// and shaded beneath, and coconuts where they meet.
fn palm() -> Vec<u8> {
    let mut p = Paint::new(144, 240);
    let trunk_c = [170, 128, 88];
    let top = (80.0, 62.0);
    for k in 0..16 {
        let t = k as f32 / 16.0;
        let t1 = (k + 1) as f32 / 16.0;
        let at = |t: f32| (68.0 + 12.0 * t * t, 236.0 - (236.0 - top.1) * t);
        let (a, b) = (at(t), at(t1));
        p.bar(a, b, 7.0 - 2.5 * t, if k % 2 == 0 { trunk_c } else { shade(trunk_c, 0.84) });
        p.bar((a.0 - 3.0, a.1), (b.0 - 3.0, b.1), 1.6, lift(trunk_c, 0.2));
    }
    let (dark, lit) = ([44, 120, 70], [92, 170, 88]);
    let fronds: [(f32, f32); 8] = [(-2.9, 1.0), (-2.4, 0.9), (-1.9, 0.75), (-1.2, 0.6), (-0.3, 0.55), (0.35, 0.95), (0.8, 1.0), (1.35, 0.85)];
    for (k, (ang, len)) in fronds.iter().enumerate() {
        let l = 64.0 * len;
        let mut prev = top;
        for s in 1..=8 {
            let u = s as f32 / 8.0;
            // Out along the angle, sagging under its weight toward the tip.
            let x = top.0 + ang.cos() * l * u;
            let y = top.1 + ang.sin() * l * u + 26.0 * u * u * len;
            let c = if ang.sin() < -0.2 { lit } else { dark };
            p.bar(prev, (x, y), 1.4, shade(c, 0.8));
            let side = 13.0 * (1.0 - u * 0.6);
            for sgn in [-1.0f32, 1.0] {
                p.poly(&[prev, (x, y), (x + sgn * 3.0 - ang.sin() * 2.0, y + side)], if (sgn > 0.0) == (k % 2 == 0) { c } else { shade(c, 0.78) });
            }
            prev = (x, y);
        }
    }
    for (dx, dy) in [(-5.0, 6.0), (4.0, 7.0), (0.0, 11.0)] { p.oval(top.0 + dx, top.1 + dy, 5.0, 5.0, [120, 88, 56]); }
    p.png()
}

/// An apple tree, 144 by 144: a short trunk forking into a broad round crown of leaf clusters, red apples among them.
fn apple() -> Vec<u8> {
    let mut p = Paint::new(144, 144);
    trunk(&mut p, 72.0, 142.0, 84.0, 12.0, BARK);
    p.bar((72.0, 96.0), (54.0, 70.0), 3.0, BARK).bar((72.0, 92.0), (92.0, 66.0), 3.0, BARK);
    crown(&mut p, 72.0, 58.0, 62.0, 46.0, [92, 160, 74], 110, 10.0, 31, true);
    let mut d = Dice(37);
    for _ in 0..14 {
        let (a, r) = (d.next() * std::f32::consts::TAU, d.next().sqrt());
        let (x, y) = (72.0 + a.cos() * r * 54.0, 60.0 + a.sin() * r * 38.0);
        p.oval(x, y, 3.6, 3.6, [214, 50, 48]).oval(x - 1.0, y - 1.2, 1.2, 1.2, [250, 160, 150]);
    }
    p.png()
}

/// A bush, 112 by 68: a low mound of leaf clusters.
fn bush() -> Vec<u8> {
    let mut p = Paint::new(112, 68);
    crown(&mut p, 56.0, 40.0, 50.0, 26.0, [78, 146, 72], 60, 9.0, 41, true);
    p.png()
}

/// Heather, 120 by 52: a low cushion of dusky green shoots, purple with flowers at the tops.
fn heather() -> Vec<u8> {
    let mut p = Paint::new(120, 52);
    crown(&mut p, 60.0, 34.0, 56.0, 17.0, [96, 102, 72], 50, 7.0, 51, true);
    let mut d = Dice(53);
    for _ in 0..60 {
        let (x, y) = (8.0 + d.next() * 104.0, 16.0 + d.next() * 18.0);
        let c = if d.next() < 0.5 { [156, 96, 150] } else { [184, 126, 176] };
        p.oval(x, y, 2.4, 1.8, c);
    }
    p.png()
}

/// Marram grass on the dunes, 88 by 60: a tuft of long blades, green and straw, arching out from the sand.
fn dune_grass() -> Vec<u8> {
    let mut p = Paint::new(88, 60);
    p.oval(44.0, 57.0, 22.0, 3.0, [214, 194, 140]);
    let mut d = Dice(61);
    for k in 0..26 {
        let a = -std::f32::consts::FRAC_PI_2 + (d.next() - 0.5) * 1.9;
        let l = 30.0 + d.next() * 26.0;
        let (x0, y0) = (36.0 + d.next() * 16.0, 58.0);
        let bend = (d.next() - 0.5) * 10.0 + a.cos() * 8.0;
        let mid = (x0 + a.cos() * l * 0.5, y0 + a.sin() * l * 0.5);
        let tip = (x0 + a.cos() * l + bend, y0 + a.sin() * l + l * 0.12);
        let c = match k % 4 { 0 => [124, 150, 82], 1 => [160, 172, 100], 2 => [196, 186, 120], _ => [140, 160, 90] };
        p.bar((x0, y0), mid, 1.3, shade(c, 0.85)).bar(mid, tip, 0.9, c);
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

/// A beach hut, 88 by 120: striped boards lit on the left, a pitched roof with its overhang's shadow, a panelled door
/// on a step.
fn hut() -> Vec<u8> {
    let mut p = Paint::new(88, 120);
    for k in 0..10 {
        let c = if k % 2 == 0 { [226, 88, 86] } else { WHITE };
        let x = 10.0 + k as f32 * 6.8;
        p.rect(x, 44.0, 6.8, 68.0, c).down(lift(c, 0.06), shade(c, 0.82)).rect(x + 6.0, 44.0, 0.8, 68.0, shade(c, 0.7));
    }
    p.rect(10.0, 44.0, 68.0, 6.0, [140, 120, 110]);
    p.poly(&[(2.0, 48.0), (44.0, 8.0), (86.0, 48.0), (80.0, 50.0), (44.0, 16.0), (8.0, 50.0)], [70, 120, 180]);
    p.poly(&[(8.0, 48.0), (44.0, 14.0), (80.0, 48.0)], [96, 150, 210]).down([120, 172, 226], [76, 126, 182]);
    p.rect(32.0, 66.0, 24.0, 46.0, [134, 100, 76]).down([150, 114, 88], [110, 82, 62]);
    p.rect(35.0, 70.0, 18.0, 16.0, [116, 86, 66]).rect(35.0, 90.0, 18.0, 18.0, [116, 86, 66]).oval(51.0, 90.0, 1.6, 1.6, CHROME);
    p.rect(24.0, 112.0, 40.0, 6.0, [176, 150, 120]);
    p.png()
}

/// A lighthouse, 88 by 300: a tapering tower in red and white bands, rounded by its light (lit left, shaded right), a
/// door and small windows, the gallery with its railing, the glazed lantern and its dome; on a rocky footing.
fn lighthouse() -> Vec<u8> {
    let mut p = Paint::new(88, 300);
    // The footing.
    p.poly(&[(8.0, 298.0), (14.0, 272.0), (40.0, 262.0), (70.0, 268.0), (82.0, 298.0)], [140, 132, 126]).down([170, 162, 154], [110, 104, 100]);
    let bands = 6;
    for k in 0..bands {
        let (y0, y1) = (84.0 + k as f32 * 30.0, 84.0 + (k + 1) as f32 * 30.0);
        let (w0, w1) = (16.0 + k as f32 * 4.0, 16.0 + (k + 1) as f32 * 4.0);
        let c = if k % 2 == 0 { [220, 60, 66] } else { [246, 244, 238] };
        p.poly(&[(44.0 - w0, y0), (44.0 + w0, y0), (44.0 + w1, y1), (44.0 - w1, y1)], c);
        // The round of the tower: a lit strip on the left, shade on the right.
        p.poly(&[(44.0 - w0, y0), (44.0 - w0 * 0.4, y0), (44.0 - w1 * 0.4, y1), (44.0 - w1, y1)], lift(c, 0.25));
        p.poly(&[(44.0 + w0 * 0.35, y0), (44.0 + w0, y0), (44.0 + w1, y1), (44.0 + w1 * 0.35, y1)], shade(c, 0.74));
    }
    for (y, w) in [(126.0, 4.0), (186.0, 4.0)] { p.rect(42.0 - w / 2.0, y, w + 2.0, 8.0, [50, 56, 70]); }
    p.rect(37.0, 244.0, 14.0, 20.0, [80, 66, 60]);
    // The gallery, its railing, the lantern and its dome.
    p.rect(14.0, 78.0, 60.0, 7.0, [52, 52, 62]);
    for k in 0..9 { p.rect(16.0 + k as f32 * 7.0, 66.0, 1.5, 12.0, [60, 60, 70]); }
    p.rect(14.0, 64.0, 60.0, 2.5, [60, 60, 70]);
    p.rect(26.0, 36.0, 36.0, 30.0, [255, 236, 160]).down([255, 248, 210], [250, 208, 110]);
    for x in [26.0, 38.0, 50.0, 60.0] { p.rect(x, 36.0, 2.0, 30.0, [60, 60, 70]); }
    p.poly(&[(22.0, 38.0), (44.0, 12.0), (66.0, 38.0)], [56, 64, 76]).down([86, 96, 110], [46, 50, 60]);
    p.rect(42.5, 4.0, 3.0, 9.0, [56, 64, 76]);
    p.png()
}

/// A wind turbine's tower and hub, 72 by 380: a tapering white tower rounded by the light, the nacelle and the hub's
/// nose; the blades turn at runtime, from the hub at (36, 32).
fn turbine() -> Vec<u8> {
    let mut p = Paint::new(72, 380);
    p.poly(&[(30.0, 36.0), (42.0, 36.0), (48.0, 376.0), (24.0, 376.0)], [236, 238, 236]);
    p.poly(&[(30.0, 36.0), (33.0, 36.0), (30.0, 376.0), (24.0, 376.0)], WHITE);
    p.poly(&[(38.0, 36.0), (42.0, 36.0), (48.0, 376.0), (40.0, 376.0)], [200, 204, 206]);
    p.rect(22.0, 22.0, 38.0, 18.0, [226, 228, 226]).down(WHITE, [196, 200, 202]);
    p.oval(36.0, 32.0, 9.0, 9.0, [246, 246, 242]).oval(34.0, 30.0, 4.0, 4.0, WHITE);
    p.png()
}

/// A rock, 112 by 68: faceted, its top lit, the face toward the road in half light, the far side in shade, a crack
/// and lichen on it.
fn rock() -> Vec<u8> {
    let mut p = Paint::new(112, 68);
    let c = [148, 144, 146];
    p.poly(&[(6.0, 64.0), (16.0, 26.0), (48.0, 8.0), (86.0, 14.0), (106.0, 64.0)], shade(c, 0.78));
    p.poly(&[(16.0, 26.0), (48.0, 8.0), (86.0, 14.0), (70.0, 30.0), (34.0, 36.0)], lift(c, 0.28));
    p.poly(&[(16.0, 26.0), (34.0, 36.0), (70.0, 30.0), (60.0, 64.0), (6.0, 64.0)], c);
    p.bar((50.0, 34.0), (46.0, 50.0), 0.9, shade(c, 0.6)).bar((46.0, 50.0), (52.0, 60.0), 0.8, shade(c, 0.6));
    for (x, y, r) in [(30.0, 46.0, 4.0), (40.0, 52.0, 3.0), (72.0, 22.0, 3.5)] { p.oval(x, y, r, r * 0.7, [170, 176, 120]); }
    p.png()
}

/// A boulder, 184 by 120: two great faceted blocks, lit on top, shaded behind, a dark seam between, lichen and a fringe
/// of grass at the foot.
fn boulder() -> Vec<u8> {
    let mut p = Paint::new(184, 120);
    let c = [164, 154, 142];
    p.poly(&[(8.0, 116.0), (16.0, 60.0), (60.0, 20.0), (104.0, 32.0), (124.0, 8.0), (168.0, 36.0), (180.0, 116.0)], shade(c, 0.72));
    p.poly(&[(16.0, 60.0), (60.0, 20.0), (104.0, 32.0), (84.0, 58.0), (36.0, 70.0)], lift(c, 0.3));
    p.poly(&[(16.0, 60.0), (36.0, 70.0), (84.0, 58.0), (96.0, 116.0), (8.0, 116.0)], c);
    p.poly(&[(104.0, 32.0), (124.0, 8.0), (168.0, 36.0), (138.0, 50.0)], lift(c, 0.22));
    p.poly(&[(104.0, 32.0), (138.0, 50.0), (150.0, 116.0), (96.0, 116.0), (84.0, 58.0)], shade(c, 0.9));
    p.bar((92.0, 52.0), (98.0, 116.0), 1.4, shade(c, 0.5));
    for (x, y, r) in [(40.0, 86.0, 6.0), (56.0, 96.0, 4.0), (120.0, 70.0, 5.0), (70.0, 40.0, 4.0)] { p.oval(x, y, r, r * 0.7, [168, 176, 116]); }
    let mut d = Dice(71);
    for _ in 0..30 {
        let x = 10.0 + d.next() * 166.0;
        p.bar((x, 118.0), (x + (d.next() - 0.5) * 8.0, 104.0 - d.next() * 8.0), 1.0, if d.next() < 0.5 { [96, 140, 70] } else { [130, 160, 84] });
    }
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

/// A harbour lamp, 40 by 192: a black iron post on its plinth, fluted, carrying a glazed lantern with its cap.
fn lamp() -> Vec<u8> {
    let mut p = Paint::new(40, 192);
    let iron = [44, 50, 60];
    p.rect(10.0, 174.0, 20.0, 16.0, iron).rect(13.0, 164.0, 14.0, 12.0, lift(iron, 0.1));
    p.rect(16.5, 40.0, 7.0, 126.0, iron).rect(17.5, 40.0, 2.0, 126.0, lift(iron, 0.25));
    p.rect(12.0, 36.0, 16.0, 5.0, iron);
    p.poly(&[(8.0, 12.0), (32.0, 12.0), (28.0, 36.0), (12.0, 36.0)], [255, 234, 166]).down([255, 246, 206], [250, 212, 120]);
    p.rect(19.0, 12.0, 2.0, 24.0, iron);
    p.poly(&[(5.0, 13.0), (20.0, 3.0), (35.0, 13.0)], iron).rect(18.5, 0.0, 3.0, 4.0, iron);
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

/// A sheep grazing, 80 by 56: a woolly body of curls lit from above, black legs and a black face bent to the grass.
fn sheep() -> Vec<u8> {
    let mut p = Paint::new(80, 56);
    let legs = [40, 36, 44];
    for x in [20.0, 28.0, 50.0, 58.0] { p.rect(x, 34.0, 4.5, 18.0, legs); }
    crown(&mut p, 38.0, 28.0, 27.0, 15.0, [238, 234, 222], 40, 6.0, 81, true);
    p.oval(68.0, 38.0, 7.0, 9.0, legs).oval(66.0, 30.0, 5.0, 3.0, [60, 54, 60]);
    p.oval(70.0, 45.0, 3.0, 2.0, [70, 64, 70]);
    p.png()
}

/// A sailing boat, 120 by 140: a white hull with its boot stripe and the waterline, a mast and boom, the mainsail
/// filled by the wind (lit, its seams and battens showing) and the jib before it in shade.
fn boat() -> Vec<u8> {
    let mut p = Paint::new(120, 140);
    p.rect(58.0, 8.0, 4.0, 104.0, [150, 140, 128]);
    // The mainsail bellied out, the jib forward of the mast.
    p.poly(&[(62.0, 10.0), (72.0, 40.0), (92.0, 76.0), (104.0, 104.0), (62.0, 104.0)], [250, 248, 240]).down(WHITE, [222, 220, 210]);
    for k in 1..5 { let y = 10.0 + k as f32 * 19.0; p.bar((62.0, y), (62.0 + (y - 10.0) * 0.42, y + 2.0), 0.7, [206, 204, 196]); }
    p.poly(&[(56.0, 22.0), (56.0, 104.0), (20.0, 104.0), (36.0, 70.0)], [232, 226, 210]).down([238, 232, 216], [196, 190, 176]);
    p.bar((62.0, 104.0), (106.0, 104.0), 1.4, [120, 110, 100]);
    // The hull: white topsides, a navy stripe, red antifouling at the waterline.
    p.poly(&[(6.0, 108.0), (114.0, 108.0), (104.0, 126.0), (18.0, 126.0)], WHITE).down(WHITE, [210, 214, 220]);
    p.rect(10.0, 114.0, 100.0, 3.0, [40, 70, 130]);
    p.poly(&[(16.0, 123.0), (106.0, 123.0), (102.0, 130.0), (20.0, 130.0)], [196, 70, 60]);
    // The water round it, ruffled white at the bow.
    p.oval(60.0, 131.0, 54.0, 5.0, [70, 150, 200]).oval(106.0, 129.0, 9.0, 3.0, [236, 246, 250]);
    p.png()
}

/// A telegraph pole, 20 by 200: a weathered wooden pole rounded by the light, its cross-arm with two glass insulators.
fn pole() -> Vec<u8> {
    let mut p = Paint::new(20, 200);
    let wood = [118, 96, 76];
    p.rect(8.0, 6.0, 4.0, 192.0, wood).rect(8.0, 6.0, 1.4, 192.0, lift(wood, 0.25)).rect(10.8, 6.0, 1.2, 192.0, shade(wood, 0.75));
    p.rect(1.0, 10.0, 18.0, 3.0, shade(wood, 0.9));
    for x in [3.0, 17.0] { p.oval(x, 8.5, 1.6, 2.0, [150, 190, 170]); }
    p.png()
}

fn post() -> Vec<u8> {
    let mut p = Paint::new(12, 26);
    p.rect(3.0, 4.0, 6.0, 21.0, WHITE).rect(2.0, 2.0, 8.0, 4.0, [214, 64, 70]);
    p.png()
}

/// A roadside marker post: white, its black band carrying a reflector, amber on the right of the road and white on
/// the left (so each side reads at night).
fn marker(right: bool) -> Vec<u8> {
    let mut p = Paint::new(14, 46);
    p.rect(4.0, 3.0, 6.0, 41.0, WHITE).down(WHITE, [196, 196, 190]);
    p.rect(4.0, 7.0, 6.0, 9.0, [34, 34, 40]);
    p.rect(5.0, 9.0, 4.0, 5.0, if right { [250, 170, 60] } else { [240, 240, 236] });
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
        ("images/MARKER.png", marker(true)),
        ("images/POLE.png", pole()),
        ("images/POSTCARD.png", postcard()),
    ];
    const FRONTS: [&str; 12] = ["images/HATCHF0.png", "images/HATCHF1.png", "images/HATCHF2.png", "images/HATCHF3.png",
        "images/VANF0.png", "images/VANF1.png", "images/VANF2.png", "images/VANF3.png",
        "images/TRUCKF0.png", "images/TRUCKF1.png", "images/TRUCKF2.png", "images/TRUCKF3.png"];
    for k in 0..4 {
        out.push((HATCHES[k], hatch(HATCH_COLOURS[k]).png()));
        out.push((VANS[k], van(VAN_COLOURS[k])));
        out.push((TRUCKS[k], truck(TRUCK_COLOURS[k])));
        out.push((FRONTS[k], hatch_front(HATCH_COLOURS[k]).png()));
        out.push((FRONTS[4 + k], van_front(VAN_COLOURS[k])));
        out.push((FRONTS[8 + k], truck_front(TRUCK_COLOURS[k])));
    }
    const STREETS: [(&str, &str); 3] = [("images/STREET0.png", "images/STREETF0.png"), ("images/STREET1.png", "images/STREETF1.png"),
        ("images/STREET2.png", "images/STREETF2.png")];
    for (k, (back, front)) in STREETS.into_iter().enumerate() {
        out.push((back, street(k).png()));
        out.push((front, street_front(k).png()));
    }
    const MAMAS: [(&str, f32, bool); 4] = [("images/MAMA0.png", 0.030, false), ("images/MAMA1.png", 0.070, false),
        ("images/MAMA2.png", 0.110, false), ("images/MAMA3.png", 0.045, true)];
    out.extend(MAMAS.map(|(name, open, wink)| (name, portrait::portrait(open, wink))));
    out
}
