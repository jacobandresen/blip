//! COAST's still pictures, made at build time: the roadster from behind (straight and leaning into a turn), the
//! traffic, and what stands beside the road. The road, sky, scenery motion, signs and lights are drawn at runtime
//! (draw.rs). Every sprite is flat colour shapes, antialiased and ringed in ink: the blip look.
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

// ---- the roadster ------------------------------------------------------------------------------------------------

/// The roadster from behind, 160 by 84: a low open two-seater in sea blue with a cream stripe, lit from above. Beyond
/// the cockpit its windscreen and sunlit bonnet; in it the driver (left, dark hair, white shirt) and a passenger
/// (right, long copper hair and a yellow headscarf blowing out to the side). `lean` -1 turns left, 1 right: the body
/// rolls toward the outside of the turn, the heads lean with it and the front wheels show their sides.
fn roadster(lean: f32) -> Vec<u8> {
    let mut p = Paint::new(160, 84);
    let body: Rgb = [64, 164, 206];
    let roll = -lean * 3.0;
    // A point on the body, rolled about the car's centre line.
    let r = |x: f32, y: f32| (x, y + roll * (x - 80.0) / 72.0);
    // Tyres, the front pair peeking out on the side the car turns to.
    for x in [14.0, 122.0] { p.rect(x, 60.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)); }
    if lean != 0.0 {
        let fx = if lean > 0.0 { 132.0 } else { 6.0 };
        p.rect(fx, 50.0, 22.0, 14.0, TYRE).down(lift(TYRE, 0.3), TYRE);
    }
    // The bonnet and front wings beyond the cockpit, catching the sun, and the windscreen in its chrome frame.
    p.poly(&[r(22.0, 40.0), r(36.0, 24.0), r(124.0, 24.0), r(138.0, 40.0)], body).down(lift(body, 0.45), lift(body, 0.15));
    p.poly(&[r(30.0, 36.0), r(40.0, 10.0), r(120.0, 10.0), r(130.0, 36.0)], CHROME);
    p.poly(&[r(34.0, 36.0), r(43.0, 13.0), r(117.0, 13.0), r(126.0, 36.0)], GLASS).down(lift(GLASS, 0.5), shade(GLASS, 0.8));
    p.poly(&[r(96.0, 13.0), r(104.0, 13.0), r(90.0, 36.0), r(82.0, 36.0)], lift(GLASS, 0.6));
    p.rect(72.0, 11.0 + roll * 0.1, 16.0, 5.0, [52, 52, 62]);
    // Door mirrors on their stalks.
    let (ml, mr) = (r(16.0, 34.0), r(144.0, 34.0));
    p.oval(ml.0, ml.1, 7.0, 5.0, body).down(lift(body, 0.3), shade(body, 0.7)).oval(ml.0, ml.1, 4.5, 3.0, lift(GLASS, 0.3));
    p.oval(mr.0, mr.1, 7.0, 5.0, body).down(lift(body, 0.3), shade(body, 0.7)).oval(mr.0, mr.1, 4.5, 3.0, lift(GLASS, 0.3));
    // The driver: shoulders in a white shirt, neck and ears, short dark hair.
    let skin: Rgb = [222, 168, 130];
    let hx = 54.0 + roll * 1.6;
    p.oval(hx, 37.0, 17.0, 9.0, [242, 240, 232]).down(WHITE, [186, 188, 196]);
    p.rect(hx - 4.0, 22.0, 8.0, 10.0, shade(skin, 0.8));
    p.oval(hx - 10.0, 18.0, 2.5, 4.0, skin).oval(hx + 10.0, 18.0, 2.5, 4.0, skin);
    p.oval(hx, 15.0, 10.0, 11.0, [70, 46, 38]).down([100, 70, 54], [46, 30, 26]);
    p.rect(hx - 11.0, 15.0, 3.0, 2.0, [34, 30, 40]).rect(hx + 8.0, 15.0, 3.0, 2.0, [34, 30, 40]);
    // The passenger: a coral top, long copper hair down her back and blowing out to the side, a yellow headscarf.
    let px = 106.0 + roll * 1.6;
    let hair: Rgb = [176, 92, 44];
    p.oval(px, 37.0, 16.0, 9.0, [240, 124, 104]).down([250, 156, 136], [196, 92, 82]);
    p.poly(&[(px - 10.0, 14.0), (px + 9.0, 12.0), (px + 22.0, 18.0 - roll), (px + 34.0, 22.0 - roll * 1.5), (px + 26.0, 27.0 - roll),
        (px + 14.0, 28.0), (px + 8.0, 34.0), (px - 8.0, 34.0)], hair).down(lift(hair, 0.3), shade(hair, 0.62));
    p.oval(px, 15.0, 10.0, 11.0, hair).down(lift(hair, 0.2), hair);
    p.poly(&[(px - 10.0, 9.0), (px + 10.0, 7.0), (px + 10.0, 10.0), (px - 10.0, 12.0)], [252, 214, 70]);
    p.poly(&[(px + 9.0, 7.0), (px + 22.0, 2.0 - roll), (px + 28.0, 6.0 - roll), (px + 19.0, 8.0 - roll), (px + 9.0, 10.0)], [240, 190, 50]);
    // The body: the deck behind the seats lit from above, a bright crease where it turns down, the tail in shade.
    p.poly(&[r(8.0, 47.0), r(20.0, 38.0), r(140.0, 38.0), r(152.0, 47.0)], body).down(lift(body, 0.35), lift(body, 0.1));
    p.poly(&[r(8.0, 46.0), r(152.0, 46.0), (154.0, 70.0), (6.0, 70.0)], body).down(body, shade(body, 0.58));
    p.poly(&[r(8.0, 46.0), r(152.0, 46.0), r(152.0, 48.0), r(8.0, 48.0)], lift(body, 0.55));
    let (s0, s1) = (r(74.0, 38.0), r(86.0, 38.0));
    p.poly(&[s0, s1, (86.0, 70.0), (74.0, 70.0)], [250, 238, 206]).down(WHITE, [210, 196, 166]);
    // Tail lights with a glint, the plate, the dark underside, chrome bumper and twin exhausts.
    for x in [26.0, 134.0] {
        let (lx, ly) = r(x, 56.0);
        p.oval(lx, ly, 9.0, 6.0, TAIL).down(lift(TAIL, 0.3), shade(TAIL, 0.7)).oval(lx - 2.0, ly - 2.0, 3.0, 2.0, [255, 200, 190]);
    }
    p.rect(64.0, 54.0, 32.0, 10.0, [40, 70, 130]).rect(66.0, 55.0, 28.0, 8.0, PLATE);
    for k in 0..4 { p.rect(69.0 + k as f32 * 6.0, 57.0, 4.0, 4.0, [40, 52, 80]); }
    p.rect(14.0, 72.0, 132.0, 8.0, [46, 44, 54]);
    p.rect(4.0, 67.0, 152.0, 8.0, CHROME).down(WHITE, shade(CHROME, 0.62));
    for x in [40.0, 48.0] { p.oval(x, 77.0, 3.5, 2.5, CHROME).oval(x, 77.0, 2.0, 1.4, [30, 28, 36]); }
    p.png()
}

// ---- traffic ----------------------------------------------------------------------------------------------------

/// The traffic's colours, four of each model.
pub const HATCH_COLOURS: [Rgb; 4] = [[240, 120, 100], [250, 206, 80], [150, 210, 140], [180, 150, 220]];
pub const VAN_COLOURS: [Rgb; 4] = [[90, 180, 170], [240, 150, 70], [220, 100, 120], [120, 150, 220]];
pub const TRUCK_COLOURS: [Rgb; 4] = [[80, 130, 200], [210, 80, 80], [100, 170, 100], [230, 170, 60]];

/// A small hatchback from behind, 136 by 88.
fn hatch(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(136, 88);
    p.rect(12.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(102.0, 66.0, 22.0, 20.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    p.poly(&[(22.0, 10.0), (114.0, 10.0), (126.0, 40.0), (130.0, 74.0), (6.0, 74.0), (10.0, 40.0)], c).down(lift(c, 0.3), shade(c, 0.62));
    p.poly(&[(28.0, 16.0), (108.0, 16.0), (116.0, 38.0), (20.0, 38.0)], GLASS).down(lift(GLASS, 0.45), shade(GLASS, 0.8));
    p.poly(&[(32.0, 18.0), (60.0, 18.0), (48.0, 36.0), (24.0, 36.0)], lift(GLASS, 0.3));
    p.rect(9.0, 41.0, 118.0, 3.0, lift(c, 0.45)).rect(8.0, 44.0, 120.0, 4.0, shade(c, 0.8));
    p.rect(12.0, 50.0, 18.0, 10.0, TAIL).down(lift(TAIL, 0.3), shade(TAIL, 0.7)).rect(106.0, 50.0, 18.0, 10.0, TAIL).down(lift(TAIL, 0.3), shade(TAIL, 0.7));
    p.rect(54.0, 52.0, 28.0, 9.0, PLATE);
    p.rect(4.0, 70.0, 128.0, 8.0, [70, 70, 80]).down([120, 120, 130], [50, 50, 60]);
    p.png()
}

/// A camper van from behind, 148 by 124: two-tone, a ladder up the back and a spare wheel.
fn van(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(148, 124);
    p.rect(14.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(110.0, 100.0, 24.0, 22.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    p.poly(&[(14.0, 6.0), (134.0, 6.0), (142.0, 20.0), (142.0, 108.0), (6.0, 108.0), (6.0, 20.0)], WHITE).down(WHITE, [206, 204, 200]);
    p.rect(6.0, 60.0, 136.0, 48.0, c).down(c, shade(c, 0.62)).rect(6.0, 56.0, 136.0, 4.0, shade(c, 0.8));
    p.rect(20.0, 18.0, 108.0, 32.0, GLASS).down(lift(GLASS, 0.45), shade(GLASS, 0.8)).rect(24.0, 22.0, 30.0, 24.0, lift(GLASS, 0.3));
    p.rect(114.0, 10.0, 4.0, 90.0, CHROME).rect(128.0, 10.0, 4.0, 90.0, CHROME);
    for k in 0..7 { p.rect(114.0, 16.0 + k as f32 * 12.0, 18.0, 3.0, CHROME); }
    p.oval(52.0, 80.0, 16.0, 16.0, TYRE).oval(52.0, 80.0, 7.0, 7.0, CHROME);
    p.oval(18.0, 92.0, 7.0, 7.0, TAIL).oval(130.0, 92.0, 7.0, 7.0, TAIL);
    p.rect(80.0, 86.0, 28.0, 9.0, PLATE);
    p.rect(4.0, 104.0, 140.0, 8.0, [70, 70, 80]);
    p.png()
}

/// A box lorry from behind, 164 by 156: a tall cream box with a coloured band, its doors and lights.
fn truck(c: Rgb) -> Vec<u8> {
    let mut p = Paint::new(164, 156);
    p.rect(12.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6)).rect(112.0, 130.0, 40.0, 24.0, TYRE).down(lift(TYRE, 0.3), shade(TYRE, 0.6));
    p.rect(6.0, 6.0, 152.0, 128.0, [244, 236, 214]).down([252, 248, 236], [204, 196, 176]);
    p.rect(6.0, 40.0, 152.0, 26.0, c).down(lift(c, 0.15), shade(c, 0.8)).rect(6.0, 66.0, 152.0, 4.0, shade(c, 0.75));
    p.rect(81.0, 6.0, 2.0, 124.0, [200, 192, 172]);
    p.rect(70.0, 76.0, 8.0, 24.0, [170, 164, 150]).rect(86.0, 76.0, 8.0, 24.0, [170, 164, 150]);
    p.rect(10.0, 118.0, 16.0, 10.0, TAIL).rect(138.0, 118.0, 16.0, 10.0, TAIL);
    p.rect(68.0, 116.0, 28.0, 9.0, PLATE);
    p.rect(4.0, 128.0, 156.0, 8.0, [60, 60, 70]);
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

fn house() -> Vec<u8> {
    let mut p = Paint::new(104, 92);
    let roof = [200, 80, 64];
    p.rect(8.0, 40.0, 88.0, 50.0, [246, 240, 228]);
    p.poly(&[(2.0, 42.0), (26.0, 8.0), (78.0, 8.0), (102.0, 42.0)], roof).rect(2.0, 40.0, 100.0, 4.0, shade(roof, 0.75));
    p.rect(70.0, 4.0, 10.0, 16.0, [170, 90, 80]);
    for x in [18.0, 72.0] { p.rect(x, 52.0, 16.0, 16.0, GLASS).rect(x + 7.0, 52.0, 2.0, 16.0, WHITE); }
    p.rect(44.0, 60.0, 16.0, 30.0, [90, 130, 170]);
    p.png()
}

fn cottage() -> Vec<u8> {
    let mut p = Paint::new(88, 84);
    let wall = [120, 170, 210];
    p.rect(8.0, 36.0, 72.0, 46.0, wall);
    for k in 0..6 { p.rect(8.0, 40.0 + k as f32 * 7.0, 72.0, 1.0, shade(wall, 0.85)); }
    p.poly(&[(2.0, 38.0), (44.0, 4.0), (86.0, 38.0)], [70, 74, 92]);
    p.rect(16.0, 48.0, 14.0, 14.0, WHITE).rect(18.0, 50.0, 10.0, 10.0, GLASS);
    p.rect(52.0, 54.0, 16.0, 28.0, [246, 230, 190]);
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
        ("images/CAR.png", roadster(0.0)),
        ("images/CAR_L.png", roadster(-1.0)),
        ("images/CAR_R.png", roadster(1.0)),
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
    for k in 0..4 {
        out.push((HATCHES[k], hatch(HATCH_COLOURS[k])));
        out.push((VANS[k], van(VAN_COLOURS[k])));
        out.push((TRUCKS[k], truck(TRUCK_COLOURS[k])));
    }
    out
}
