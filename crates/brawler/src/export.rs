//! Draw the poses on the rooftop's film poster (gfx.rs), with the bodies the game draws.

use super::*;
use blip::macroquad::prelude::{
    clear_background, render_target_ex, set_camera, set_default_camera, Camera2D, Rect, RenderTargetParams,
};
use std::path::Path;

/// A picture in the game's points, and where the fighter's feet are in it.
const W: f32 = 320.0;
const H: f32 = 256.0;
const FEET: f32 = 244.0;
/// Points of the picture to one of the game's.
const FINE: f32 = 2.0;

/// Who is on the poster, each at the height of a blow, and which way they face.
const POSTER: [(&str, MoveId, f32); 5] = [
    ("AURELIA", MoveId::HighKick, 1.0), ("JADE", MoveId::HighKick, 1.0), ("REGENT", MoveId::HighPunch, -1.0),
    ("MACK", MoveId::Special, -1.0), ("RYUKA", MoveId::Uppercut, 1.0),
];

pub(crate) fn pose_art(blip: &Blip, folder: &Path) {
    for (name, mv, facing) in POSTER {
        let who = FIGHTERS.iter().position(|f| f.name == name).expect("a fighter");
        let mut f = Fighter::new(who, W / 2.0, facing);
        let m = f.scaled(move_data(mv));
        (f.y, f.act, f.shown.act, f.mv, f.shown.mv) = (FLOOR_Y, Act::Attack, Act::Attack, mv, mv);
        f.t = (m.startup + m.active * 0.5) * F;
        let target = render_target_ex((W * FINE) as u32, (H * FINE) as u32, RenderTargetParams { sample_count: 0, depth: true });
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, W, H));
        camera.render_target = Some(target.clone());
        set_camera(&camera);
        clear_background(BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.0 });
        draw::draw_body(blip, &f, f.t, FEET - f.y, 0.0, 0, false);
        set_default_camera();
        let raw = target.texture.get_texture_data();
        let row = raw.width as usize * 4;
        let mut picture = blip::image::Image::new(raw.width.into(), raw.height.into());
        // A render target is read bottom row first.
        for (to, from) in picture.px.chunks_exact_mut(row).zip(raw.bytes.chunks_exact(row).rev()) { to.copy_from_slice(from); }
        std::fs::write(folder.join(format!("{}.png", name.to_ascii_lowercase())), picture.encode_png()).expect("poster fighter");
    }
}
