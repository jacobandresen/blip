//! `Blip`, the one value a game draws through: a canvas of fixed size, the frame loop (`next_frame`, `delta_time`),
//! the camera (offset, view) and touch. The finished canvas is shown through the glass (`glass`).

use macroquad::camera::{set_camera, Camera2D};
use macroquad::color::WHITE;
use macroquad::material::{
    gl_use_default_material, gl_use_material, Material,
};
use macroquad::math::{vec2, Rect};
use macroquad::texture::{
    draw_texture_ex, render_target_ex, DrawTextureParams, FilterMode,
    RenderTarget, RenderTargetParams,
};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_height, screen_width, Conf};

use crate::crt;
use crate::glass::{retire, viewport, Glass};

/// The macroquad window configuration, for [`game!`](crate::game).
/// `width` and `height` set the *virtual* canvas size — the window is resizable and will
/// letterbox the canvas to fit.
pub fn window_conf(title: &'static str, width: i32, height: i32) -> Conf {
    // (`BLIP_WINDOW=2`: a native window twice the size, to photograph a fine canvas.)
    let k = std::env::var("BLIP_WINDOW").ok().and_then(|k| k.parse().ok()).unwrap_or(1);
    Conf {
        window_title: title.to_string(),
        window_width: width * k,
        window_height: height * k,
        window_resizable: true,
        ..Default::default()
    }
}

/// The main blip runtime. [`game!`](crate::game) hands a game its own:
/// call `blip.next_frame().await` at the end of every game loop iteration.
/// Read `blip.delta_time` each frame to get the elapsed seconds since the last tick.
pub struct Blip {
    /// The canvas's width in game pixels.
    pub width:      i32,
    /// Its height.
    pub height:     i32,
    /// Seconds since the last frame, at most 0.1.
    pub delta_time: f32,
    rt:             RenderTarget,
    /// What the finished canvas is shown through (scanlines, faults, the curved glass).
    glass:          Glass,
    // The speed blur's materials (copy, blur) and its canvas-sized target, made on first use.
    speed:       Option<(Material, Material)>,
    /// What takes the steps out of edges on a fine canvas.
    smooth:      Option<Material>,
    speed_rt:    std::cell::RefCell<Option<RenderTarget>>,
    /// What `glimpse` fills.
    glimpsed:    std::cell::RefCell<Option<RenderTarget>>,
    // ---- the HUD's score multiple: the last one drawn, and seconds since it last rose or broke ----
    pub(crate) multiple: std::cell::Cell<(i32, i32, f32)>, // (shown, before the change, seconds since)
    /// Seconds since this run's score passed the best (infinite while it has not): the HUD's HI follows it then.
    pub(crate) past_best: std::cell::Cell<f32>,
    /// The high-score table (`board`).
    pub(crate) board: crate::board::Keeper,
    /// This frame shows the levels of AI, so the stick chooses among them.
    pub(crate) choosing: std::cell::Cell<bool>,
    // ---- screenshot capture (native only) ----
    /// This run only takes a picture (`BLIP_SCREENSHOT_OUT`): the game sets up its scene and stands still.
    pub screenshot_mode:   bool,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    screenshot_frame:      u32,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    screenshot_frame_target: u32,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    screenshot_path:       Option<String>,
}

impl Blip {
    /// The engine, with a canvas this many game pixels wide and high.
    pub fn new(width: i32, height: i32) -> Self {
        crate::bot::canvas(width as f32, height as f32);
        // sample_count=0 avoids the MSAA resolve path in miniquad, which calls
        // glCheckFramebufferStatus — a WebGL function missing from the JS bundle.
        let rt = render_target_ex(width as u32, height as u32, RenderTargetParams {
            sample_count: 0,
            ..Default::default()
        });
        rt.texture.set_filter(FilterMode::Nearest);

        // Unseeded, every game deals the same food, rocks and drops each time.
        // A bot run draws the same numbers every time, so its result repeats.
        let seed = crate::net::seed().or_else(crate::bot::seed).unwrap_or((macroquad::miniquad::date::now() * 1000.0) as u64);
        macroquad::rand::srand(seed);
        let glass = Glass::new(width as f32, height as f32);

        #[cfg(not(target_arch = "wasm32"))]
        let (screenshot_mode, screenshot_path, screenshot_frame_target) = {
            let path   = std::env::var("BLIP_SCREENSHOT_OUT").ok();
            let mode   = path.is_some();
            let target = std::env::var("BLIP_SCREENSHOT_FRAME")
                .ok().and_then(|s| s.parse().ok()).unwrap_or(25u32);
            (mode, path, target)
        };
        #[cfg(target_arch = "wasm32")]
        let (screenshot_mode, screenshot_path, screenshot_frame_target): (bool, Option<String>, u32) =
            (false, None, 25);

        let b = Self {
            width, height, delta_time: 1.0 / 60.0,
            rt, glass,
            speed: crt::speed(),
            smooth: crt::smooth(),
            speed_rt: Default::default(),
            glimpsed: Default::default(),
            multiple: std::cell::Cell::new((1, 1, f32::INFINITY)),
            past_best: std::cell::Cell::new(f32::INFINITY),
            board: Default::default(),
            choosing: Default::default(),
            screenshot_mode,
            screenshot_frame: 0,
            screenshot_frame_target,
            screenshot_path,
        };
        b.apply_camera();
        crate::web::picture(width, height);
        b
    }

    /// Draw the canvas `k` times as fine, in the same game pixels: for a game of shaded figures (`draw_solid`) rather than pixel art.
    /// A device too slow for it goes back to the plain one (see `low_power`).
    pub fn set_fine(&mut self, k: u32) {
        let rt = render_target_ex(self.width as u32 * k, self.height as u32 * k, RenderTargetParams { sample_count: 0, depth: true });
        rt.texture.set_filter(FilterMode::Linear);
        retire(std::mem::replace(&mut self.rt, rt));
        self.glass.set_fine(k);
        if let Some(rt) = self.speed_rt.borrow_mut().take() { retire(rt); }
        self.apply_camera();
    }

    /// Point the camera at the render target so subsequent game draws land there.
    fn use_camera(&self, mut cam: Camera2D) {
        cam.render_target = Some(self.rt.clone());
        if crate::unseen() { cam.viewport = Some((0, 0, 1, 1)); }
        set_camera(&cam);
    }

    /// Smear what is drawn so far outward from the canvas point (`cx`, `cy`), as seen at great speed: `k` from 0 (none)
    /// to 1, the middle kept sharp, the colour drained and the light dimmed toward the edges. Call between the scene
    /// and what must stay sharp over it (the HUD), outside `shaken`. Without the shader it does nothing.
    pub fn speed_blur(&self, k: f32, cx: f32, cy: f32) {
        if k <= 0.0 || crate::unseen() { return; }
        let Some((copy, blur)) = &self.speed else { return };
        let (w, h) = (self.width as f32, self.height as f32);
        blur.set_uniform("Centre", vec2(cx / w, 1.0 - cy / h));
        blur.set_uniform("Amount", k.min(1.0));
        blur.set_uniform("Aspect", w / h);
        self.through(blur, copy);
    }

    /// Take the steps out of the edges of what is drawn so far on a fine canvas (`set_fine`). Call it after the shaded scene and
    /// before what is to stay sharp over it, outside `shaken`.
    pub fn smooth_edges(&self) {
        if !self.glass.fine() || crate::unseen() { return; }
        let (Some(smooth), Some((copy, _))) = (&self.smooth, &self.speed) else { return };
        smooth.set_uniform("Texel", vec2(1.0 / self.rt.texture.width(), 1.0 / self.rt.texture.height()));
        self.through(smooth, copy);
    }

    /// What is drawn so far, half as fine, to be seen again in water or glass: its top row at 0, its bottom one at 1. Nothing without the
    /// shaders. Set the view again after it.
    pub fn glimpse(&self) -> Option<macroquad::texture::Texture2D> {
        let (copy, _) = self.speed.as_ref()?;
        if crate::unseen() { return None; }
        let (w, h) = (self.width as f32, self.height as f32);
        let mut kept = self.glimpsed.borrow_mut();
        let target = kept.get_or_insert_with(|| {
            let rt = render_target_ex(self.width as u32, self.height as u32, RenderTargetParams { sample_count: 0, ..Default::default() });
            rt.texture.set_filter(FilterMode::Linear);
            rt
        });
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
        cam.render_target = Some(target.clone());
        set_camera(&cam);
        gl_use_material(copy);
        draw_texture_ex(&self.rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        gl_use_default_material();
        self.apply_camera();
        Some(target.texture.clone())
    }

    /// The canvas as it looks through `material`.
    fn through(&self, material: &Material, copy: &Material) {
        let (w, h) = (self.width as f32, self.height as f32);
        let (across, down) = (self.rt.texture.width() as u32, self.rt.texture.height() as u32);
        let target = self.speed_rt.borrow_mut().get_or_insert_with(|| {
            let rt = render_target_ex(across, down, RenderTargetParams { sample_count: 0, ..Default::default() });
            rt.texture.set_filter(FilterMode::Linear);
            rt
        }).clone();
        let whole = || DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() };
        // Into the target through the material, then copied back. Each draw between targets flips the picture upside down,
        // so places are given flipped and two draws leave it the right way up.
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
        cam.render_target = Some(target.clone());
        set_camera(&cam);
        gl_use_material(material);
        draw_texture_ex(&self.rt.texture, 0.0, 0.0, WHITE, whole());
        self.apply_camera();
        gl_use_material(copy);
        draw_texture_ex(&target.texture, 0.0, 0.0, WHITE, whole());
        gl_use_default_material();
    }

    /// Point the camera at the full virtual canvas.
    fn apply_camera(&self) { self.set_offset(0.0, 0.0); }

    /// Draw with `draw` shaken by `shake`, then the view restored.
    pub fn shaken(&self, shake: &crate::Shake, draw: impl FnOnce()) {
        let (dx, dy) = shake.offset();
        self.set_offset(dx, dy);
        draw();
        self.set_offset(0.0, 0.0);
    }

    /// Shift everything drawn after this by `(dx, dy)` canvas pixels, for a
    /// screen shake; `set_offset(0.0, 0.0)` restores the normal view.
    pub fn set_offset(&self, dx: f32, dy: f32) {
        // No zoom.y flip: macroquad's Camera2D handles RT vs screen inversion internally.
        self.use_camera(Camera2D::from_display_rect(Rect::new(-dx, -dy, self.width as f32, self.height as f32)));
    }

    /// Draw the canvas region (`x`, `y`, `w`, `h`) over the whole canvas: a camera that pans and zooms.
    /// `set_offset(0.0, 0.0)` restores the normal view.
    pub fn set_view_rect(&self, x: f32, y: f32, w: f32, h: f32) {
        self.use_camera(Camera2D::from_display_rect(Rect::new(x, y, w, h)));
    }

    /// Draw with `draw`, and keep only what falls inside the rectangle, in canvas pixels.
    pub fn clipped(&self, x: f32, y: f32, w: f32, h: f32, draw: impl FnOnce()) {
        let k = self.rt.texture.width() / self.width as f32;
        let area = [x, y, w, h].map(|v| (v * k).round() as i32);
        let clip = |to| unsafe { macroquad::window::get_internal_gl() }.quad_gl.scissor(to);
        clip(Some(area.into()));
        draw();
        clip(None);
    }

    /// Where the finger in touch `slot` points, in game pixels: through the
    /// letterbox and, while the curved glass is drawn, through the same bow the
    /// shader gives the picture, so a paddle lands under the fingertip.
    pub fn touch(&self, slot: usize) -> Option<macroquad::math::Vec2> {
        let (fx, fy, _) = crate::web::touch_fraction(slot)?;
        // A match carries fingers already in the game's own fractions.
        if crate::net::active() { return Some(vec2(fx * self.width as f32, fy * self.height as f32)); }
        self.to_canvas(fx, fy)
    }

    /// A point given as fractions of the window, in game pixels.
    fn to_canvas(&self, fx: f32, fy: f32) -> Option<macroquad::math::Vec2> {
        let (vx, vy, vw, vh) = viewport(self.width as f32, self.height as f32);
        if vw <= 0.0 || vh <= 0.0 { return None; }
        let mut u = vec2((fx * screen_width() - vx) / vw, (fy * screen_height() - vy) / vh);
        if self.glass.curved() && !self.screenshot_mode {
            u = crt::curve(u);
        }
        Some(vec2(u.x * self.width as f32, u.y * self.height as f32))
    }

    /// Is touch `slot` pressed: a finger down, or a PC's mouse button held
    /// over the trackpad (a pointer merely hovering there is [`Self::touch`]
    /// without being pressed).
    pub fn touch_pressed(&self, slot: usize) -> bool {
        matches!(crate::web::touch_fraction(slot), Some((_, _, true)))
    }

    /// End the current frame: blit the virtual canvas to the screen (with CRT effects),
    /// then yield to macroquad and wait for the next frame.
    /// Call this exactly once at the bottom of your game loop.
    pub async fn next_frame(&mut self) {
        if self.choosing.take() { crate::ai_level::turn(); }
        self.keep_board().await;
        self.present().await;
    }

    pub(crate) async fn present(&mut self) {
        // A match behind the clock (a display slower than 60 Hz) plays its next tick at once and this picture is never
        // shown; `net::step` caps the debt at three ticks.
        if crate::net::due() {
            let touch = self.local_finger();
            if let crate::net::Step::Played = crate::net::step(0.0, touch) {
                self.apply_camera();
                clear_background(macroquad::color::BLACK);
                self.delta_time = 1.0 / 60.0;
                return;
            }
        }
        // A playtest's unseen frame skips the display: that trip, even with an empty picture, was most of a run's time.
        // Clearing drops what the frame drew.
        if crate::bot::unseen() && !crate::net::active() && !self.screenshot_mode {
            clear_background(macroquad::color::BLACK);
            crate::bot::before_present();
            self.apply_camera();
            self.delta_time = crate::bot::after_present().unwrap_or(1.0 / 60.0);
            self.glass.tick(self.delta_time, self.delta_time);
            return;
        }
        // A playtest's hit boxes go on the canvas, under the glass like the game.
        self.apply_camera();
        crate::bot::overlay();
        self.glass.seal();
        self.show();

        // Screenshot capture: save after `screenshot_frame_target` frames (25 by default) and exit.
        #[cfg(not(target_arch = "wasm32"))]
        if self.screenshot_mode {
            self.screenshot_frame += 1;
            if self.screenshot_frame >= self.screenshot_frame_target {
                if let Some(ref path) = self.screenshot_path {
                    let img = macroquad::texture::get_screen_data();
                    img.export_png(path);
                }
                std::process::exit(0);
            }
        }

        crate::bot::before_present();

        next_frame().await;
        if crate::net::active() { self.lockstep().await; }

        // Prepare render target for the next game frame.
        self.apply_camera();
        clear_background(macroquad::color::BLACK);

        // Never back: a clock set back (a phone waking) gave a step below zero, which crossed a clamp's bounds in Raider.
        let raw = get_frame_time().max(0.0);
        self.delta_time = raw.min(0.1);
        if let Some(fixed) = crate::bot::after_present() { self.delta_time = fixed; }
        if crate::net::active() { self.delta_time = 1.0 / 60.0; }
        self.glass.tick(raw, self.delta_time);
        if self.glass.low_power() && self.glass.fine() { self.set_fine(1); }
    }

    /// The game's canvas on the screen, through the glass.
    fn show(&mut self) {
        // A screen-space camera, not set_default_camera(): that leaves
        // camera_matrix on the RT projection, which clips blits when the
        // window is larger than the canvas.
        {
            let cam = Camera2D::from_display_rect(
                Rect::new(0.0, 0.0, screen_width(), screen_height()),
            );
            set_camera(&cam);
        }
        clear_background(macroquad::color::BLACK);
        if crate::bot::unseen() { return; }
        // A screenshot is a clean 1:1 blit unless BLIP_SCREENSHOT_FX keeps the glass (to see the shader headless).
        let clean = self.screenshot_mode && std::env::var_os("BLIP_SCREENSHOT_FX").is_none();
        self.glass.draw(&self.rt, clean);
    }

    /// In a match: the next tick starts once the other device's inputs for it are here; until then the same picture
    /// stays up.
    async fn lockstep(&mut self) {
        loop {
            crate::net::note_taps();
            let touch = self.local_finger();
            if let crate::net::Step::Played = crate::net::step(get_frame_time(), touch) { return; }
            self.show();
            next_frame().await;
        }
    }

    /// This device's finger in slot 0 for a match, as fractions of the game's canvas. A mouse counts only while its
    /// button is down, so a pointer resting on the picture steers nothing.
    fn local_finger(&self) -> Option<(f32, f32, bool)> {
        // A trackpad split for two (Rally's) reads this device's one finger on either half.
        let (fx, fy, down) = crate::web::local_touch(0).or_else(|| crate::web::local_touch(1))?;
        if !down && crate::web::controls() != crate::web::Controls::Touch { return None; }
        let p = self.to_canvas(fx, fy)?;
        Some((p.x / self.width as f32, p.y / self.height as f32, down))
    }

    /// The share of their light the interlace's fading rows keep, 0.5 (the default: lines on black) to 1.0 (no
    /// interlace); the rows between get the rest. The two swap every frame, which twitters on a game of bright filled
    /// scenes.
    pub fn set_interlace(&mut self, share: f32) { self.glass.set_interlace(share); }

    /// The device could not hold the frame rate and the post-process has
    /// stepped down: a game can spend less on its own effects too.
    pub fn low_power(&self) -> bool { self.glass.low_power() }

    /// Set the strength of the screen's phosphor bloom, 0.0 (none) to 1.0
    /// (the default, tuned for bright lines on a black field).
    pub fn set_bloom(&mut self, k: f32) { self.glass.set_bloom(k); }
}
