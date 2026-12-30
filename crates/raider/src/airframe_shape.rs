// The fighters' shapes, painted by gfx.rs and built as solids by airframe.rs: both include! this file.
// In design units, nose up, y from the nose; the airframe's middle is half of `size`.

/// A lifting surface either side of the centreline: leading / trailing edge at the root and at the tip, and how much of
/// the outer span is rounded off (0 = square tip, ~0.35 = the Japanese elliptical tips).
#[derive(Clone, Copy)]
pub struct Surface {
    half_span: f32,
    root: (f32, f32),
    tip: (f32, f32),
    round: f32,
}

impl Surface {
    /// Its leading and trailing edge `t` of the way out to the tip.
    fn edges(&self, t: f32) -> (f32, f32) {
        let (le, te) = (lerp(self.root.0, self.tip.0, t), lerp(self.root.1, self.tip.1, t));
        if self.round <= 0.0 || t <= 1.0 - self.round { return (le, te); }
        let u = (t - (1.0 - self.round)) / self.round;
        let (mid, half) = ((le + te) / 2.0, (te - le) / 2.0 * (1.0 - u * u).max(0.0).sqrt());
        (mid - half, mid + half)
    }
}

/// One fighter seen from above, nose up.
#[allow(dead_code)] // the paint is gfx.rs's alone, the solid's depth airframe.rs's
pub struct Fighter {
    size: (f32, f32),
    /// fuselage: half width at its widest, where that is, and the tail's
    body_half: f32,
    widest: f32,
    tail_half: f32,
    tail_y: f32,
    /// radial cowl (round, blunt) or inline nose (pointed), half width, length
    radial: bool,
    nose_half: f32,
    nose_len: f32,
    wing: Surface,
    tailplane: Surface,
    /// canopy centre y, half length, half width
    canopy: (f32, f32, f32),
    /// how high the fin stands over the middle of the body
    fin: f32,
    /// how brightly the sun glances off it: bare metal or paint
    gleam: f32,
    nose_col: (u8, u8, u8),
    spinner: (u8, u8, u8),
    /// gun ports along the leading edge, as fractions of the half span
    guns: &'static [f32],
}

impl Fighter {
    fn fuselage_half(&self, y: f32) -> f32 {
        if y < 0.0 || y > self.tail_y {
            return -1.0;
        }
        if y < self.widest {
            let s = y / self.widest;
            if self.radial {
                // a blunt round cowl that is nearly full width at once
                lerp(self.nose_half, self.body_half, s) * (1.0 - (1.0 - (s * 4.0).min(1.0)).powi(2) * 0.55)
            } else {
                lerp(0.9, self.body_half, s.sqrt())
            }
        } else {
            lerp(self.body_half, self.tail_half, (y - self.widest) / (self.tail_y - self.widest))
        }
    }
}

/// The player's P-51D Mustang: straight tapered wings with squarish tips, a long inline nose, a bubble canopy.
pub const MUSTANG: Fighter = Fighter {
    size: (36.0, 31.6), body_half: 2.5, widest: 11.0, tail_half: 0.7, tail_y: 31.5,
    radial: false, nose_half: 1.2, nose_len: 4.2,
    wing: Surface { half_span: 17.6, root: (10.0, 18.6), tip: (11.4, 15.0), round: 0.06 },
    tailplane: Surface { half_span: 6.6, root: (25.6, 30.4), tip: (26.9, 29.4), round: 0.12 },
    canopy: (13.2, 2.6, 1.45), fin: 5.6, gleam: 0.75,
    nose_col: (228, 196, 40), spinner: (200, 40, 36),
    guns: &[0.38, 0.43, 0.48], // six .50s, three a side
};

/// The enemy's fighters by kind: the Zero, the Ki-43 and the Ki-84 (the ace, unpainted metal).
pub const ENEMY_FIGHTERS: [Fighter; 3] = [
    Fighter {
        size: (26.0, 21.8), body_half: 1.9, widest: 4.5, tail_half: 0.5, tail_y: 20.5,
        radial: true, nose_half: 1.8, nose_len: 3.4,
        wing: Surface { half_span: 12.8, root: (5.6, 11.4), tip: (7.4, 10.4), round: 0.38 },
        tailplane: Surface { half_span: 5.0, root: (16.6, 20.0), tip: (17.6, 19.4), round: 0.45 },
        canopy: (8.6, 2.3, 1.1), fin: 3.9, gleam: 0.35,
        nose_col: (38, 38, 42), spinner: (150, 110, 70),
        guns: &[0.42], // a 20 mm cannon in each wing
    },
    Fighter {
        size: (26.0, 21.8), body_half: 1.6, widest: 4.2, tail_half: 0.45, tail_y: 19.8,
        radial: true, nose_half: 1.5, nose_len: 2.8,
        wing: Surface { half_span: 11.8, root: (5.4, 10.8), tip: (7.8, 9.8), round: 0.3 },
        tailplane: Surface { half_span: 4.4, root: (16.2, 19.2), tip: (17.0, 18.8), round: 0.4 },
        canopy: (8.4, 2.4, 0.95), fin: 3.6, gleam: 0.35,
        nose_col: (60, 60, 58), spinner: (150, 110, 70),
        guns: &[],
    },
    Fighter {
        size: (26.0, 21.8), body_half: 2.1, widest: 5.0, tail_half: 0.55, tail_y: 21.0,
        radial: true, nose_half: 1.6, nose_len: 3.2,
        wing: Surface { half_span: 12.0, root: (6.0, 11.6), tip: (7.6, 10.4), round: 0.32 },
        tailplane: Surface { half_span: 4.8, root: (16.8, 20.4), tip: (17.8, 19.8), round: 0.4 },
        canopy: (9.0, 2.2, 1.15), fin: 4.1, gleam: 0.7,
        nose_col: (52, 56, 44), spinner: (160, 120, 70),
        guns: &[0.36, 0.44],
    },
];
