//! The glass the finished frame is shown through: the canvas scaled into the window's letterbox, scanlines and an
//! interlace, faint noise, rare faults (a tear, a nudge, a colour fringe) and the curved-glass shader (`crt`). On a
//! device that cannot keep 60 frames a second it steps down, curve first, then scanlines and noise.

use macroquad::camera::{set_camera, Camera2D};
use macroquad::color::{Color, WHITE};
use macroquad::material::{gl_use_default_material, gl_use_material, Material};
use macroquad::math::{vec2, Rect};
use macroquad::shapes::draw_rectangle;
use macroquad::texture::{draw_texture_ex, render_target_ex, DrawTextureParams, FilterMode, RenderTarget, RenderTargetParams};
use macroquad::window::{clear_background, get_internal_gl, screen_height, screen_width};

use crate::crt;
use crate::wav::Rng;

/// Free a render target once. Dropped, macroquad 0.4 frees its texture twice:
/// the render pass deletes it at once, then the texture's handle deletes the
/// same id at frame end, after a new target may have taken it (a resized
/// canvas went black under the curved glass).
pub(crate) fn retire(rt: RenderTarget) {
    let pass = rt.render_pass.raw_miniquad_id();
    std::mem::forget(rt);
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_context.delete_render_pass(pass);
}

/// Letterboxed screen rect `(x, y, w, h)` of a `w`×`h` canvas in the current window.
pub(crate) fn viewport(lw: f32, lh: f32) -> (f32, f32, f32, f32) {
    let sw = screen_width();
    let sh = screen_height();
    let scale = (sw / lw).min(sh / lh);
    let vw = (lw * scale).round();
    let vh = (lh * scale).round();
    let vx = ((sw - vw) * 0.5).round();
    let vy = ((sh - vh) * 0.5).round();
    (vx, vy, vw, vh)
}

pub(crate) struct Glass {
    /// The canvas size, in game pixels.
    w: f32,
    h: f32,
    rng: Rng,
    crt_look: bool, // a CRT's picture, or a clean one (crate::web::crt)
    // ---- glitch: horizontal tear ----
    tear_cd:  f32, // cooldown to next tear event (seconds)
    tear_t:   f32, // remaining duration of active tear (0 = inactive)
    tear_y:   f32, // split point as fraction of virtual height (0..1)
    tear_dx:  f32, // horizontal shift in virtual pixels
    // ---- glitch: vertical roll ----
    roll_cd:  f32,
    roll_t:   f32,
    roll_dy:  f32, // current vertical offset in virtual pixels
    roll_spd: f32, // pixels per second
    // ---- glitch: chromatic aberration ----
    chroma_cd: f32,
    chroma_t:  f32,
    chroma_dx: f32, // horizontal shift in virtual pixels
    // ---- interlaced field ----
    fine: f32, // canvas texels to a game pixel (see `Blip::set_fine`)
    rt_blended: bool, // the frame is being shown shrunk, or is a fine one, so sampled linear
    interlace_field: u8, // 0 or 1, flips every frame
    // How bright the fading field's rows stay (the other field's are 0.76).
    field_dim: f32,
    // ---- curved-glass shader pass ----
    crt:         Option<Material>, // None if the shader failed to compile
    // How much of the phosphor bloom is added back: 1.0 suits lit lines on
    // black; a game with bright filled scenes turns it down or it smears.
    bloom:       f32,
    // Scanline dimming shader (crt::SCANLINE_FRAGMENT); None falls back to a
    // rectangle per row, like `crt` above.
    scanline:    Option<Material>,
    seal:        Option<Material>, // crt::SEAL_FRAGMENT: sets the frame's alpha to 1
    screen_rt:   Option<RenderTarget>, // offscreen composite target, window-sized
    screen_rt_w: i32,
    screen_rt_h: i32,
    // ---- adaptive render quality ----
    // Sustained slow frames step quality down: 0 full, 1 no CRT curve, 2 no scanlines or noise.
    fx_level:      u8,
    fx_settle:     u8,  // frames to ignore after startup / a level change
    fx_slow_accum: f32, // seconds run slow at the current level
    fx_frame_ema:  f32, // smoothed frame time, seconds
}

impl Glass {
    /// The glass for a `w`×`h` canvas. A shader that fails to compile (old WebGL, driver quirks) is None, and the
    /// frame is composited straight to the screen without it.
    pub(crate) fn new(w: f32, h: f32) -> Self {
        let (crt, seal, scanline) = (crt::glass(), crt::seal(), crt::scanlines());
        let mut rng = Rng(0xdead_beef);
        // Stagger initial cooldowns so effects don't all fire at once.
        let tear_cd   = 90.0 + rng.next_f32() * 90.0;
        let roll_cd   = 240.0 + rng.next_f32() * 240.0;
        let chroma_cd = 60.0 + rng.next_f32() * 60.0;
        Self {
            w, h, rng, crt_look: crate::web::crt(),
            tear_cd,  tear_t: 0.0, tear_y: 0.5, tear_dx: 0.0,
            roll_cd,  roll_t: 0.0, roll_dy: 0.0, roll_spd: 0.0,
            chroma_cd, chroma_t: 0.0, chroma_dx: 0.0,
            fine: 1.0,
            rt_blended: false,
            interlace_field: 0,
            field_dim: 0.25,
            crt,
            bloom: 1.0,
            scanline,
            seal,
            screen_rt: None,
            screen_rt_w: 0,
            screen_rt_h: 0,
            fx_level: 0,
            fx_settle: 45, // ~0.75s of warmup (asset decode, shader compile, JIT)
            fx_slow_accum: 0.0,
            fx_frame_ema: 1.0 / 60.0,
        }
    }

    /// The canvas has `k` texels to a game pixel from now on.
    pub(crate) fn fine(&self) -> bool { self.fine > 1.0 }
    pub(crate) fn set_fine(&mut self, k: u32) { (self.fine, self.rt_blended) = (k as f32, false); }

    /// Set the canvas's alpha to 1 everywhere, so the page behind never shows through.
    pub(crate) fn seal(&self) {
        if let Some(seal) = &self.seal {
            gl_use_material(seal);
            draw_rectangle(0.0, 0.0, self.w, self.h, WHITE);
            gl_use_default_material();
        }
    }

    /// After a frame: the frame time read, the faults moved on by `dt`, the interlace's field flipped.
    pub(crate) fn tick(&mut self, raw_ft: f32, dt: f32) {
        self.update_fx_level(raw_ft);
        self.update_glitch(dt);
        self.interlace_field ^= 1;
    }

    /// Does the picture bow like the curved glass (so a touch must bow the same way)?
    pub(crate) fn curved(&self) -> bool { self.crt.is_some() && self.fx() == 0 }

    /// Watch the frame time and drop a level of CRT effects if the device
    /// clearly can't keep up. Latches down — never steps back up — so it
    /// can't oscillate between quality levels mid-game.
    fn update_fx_level(&mut self, raw_ft: f32) {
        // Dev / testing override: BLIP_FX=0|1|2 pins the level (native only).
        #[cfg(not(target_arch = "wasm32"))]
        {
            static PINNED: std::sync::OnceLock<Option<u8>> = std::sync::OnceLock::new();
            if let Some(v) = *PINNED.get_or_init(|| {
                std::env::var_os("BLIP_FX").and_then(|s| s.to_string_lossy().trim().parse::<u8>().ok())
            }) {
                self.fx_level = v.min(2);
                return;
            }
        }

        if self.fx_level >= 2 { return; }
        if self.fx_settle > 0 { self.fx_settle -= 1; return; }
        // Ignore a zero reading or a one-off hitch (tab switch, GC pause).
        let ft = raw_ft;
        if !(ft > 0.0005 && ft < 0.1) { return; }

        // Smoothed frame time, ~0.4s time constant at 60fps.
        self.fx_frame_ema += (ft - self.fx_frame_ema) * 0.08;

        // 16.7ms = 60fps. Trip once we're sustained below ~50fps; the worse
        // it's running, the less jank we sit through before acting.
        if self.fx_frame_ema > 0.020 {
            self.fx_slow_accum += ft;
            let trip = if self.fx_frame_ema > 0.030 { 0.8 } else { 1.8 };
            if self.fx_slow_accum > trip {
                self.fx_level += 1;
                self.fx_slow_accum = 0.0;
                self.fx_frame_ema = 1.0 / 60.0;
                self.fx_settle = 30;
                // Free the offscreen composite target — the shader pass that
                // needed it is off now.
                if let Some(old) = self.screen_rt.take() { retire(old); }
                self.screen_rt_w = 0;
                self.screen_rt_h = 0;
            }
        } else {
            self.fx_slow_accum = (self.fx_slow_accum - ft).max(0.0);
        }
    }

    /// The picture's faults: a line tear, a nudge and a colour fringe, each rare (minutes apart) and slight, a hint of
    /// an old set rather than something to watch for.
    fn update_glitch(&mut self, dt: f32) {
        if !self.crt_look || !crate::web::glitches() { return; }
        let lh = self.h;

        // Tear
        if self.tear_t > 0.0 {
            self.tear_t -= dt;
        } else {
            self.tear_cd -= dt;
            if self.tear_cd <= 0.0 {
                self.tear_t  = 0.025 + self.rng.next_f32() * 0.035;
                self.tear_y  = 0.15 + self.rng.next_f32() * 0.70;
                self.tear_dx = (self.rng.next_f32() - 0.5) * 3.0;
                self.tear_cd = 150.0 + self.rng.next_f32() * 150.0;
            }
        }

        // A brief vertical nudge, rather than rolling the whole picture out of view.
        if self.roll_t > 0.0 {
            self.roll_t  -= dt;
            self.roll_dy  = (self.roll_dy + self.roll_spd * dt) % lh;
        } else {
            self.roll_cd -= dt;
            if self.roll_cd <= 0.0 {
                self.roll_t   = 0.08 + self.rng.next_f32() * 0.06;
                self.roll_spd = 2.0 + self.rng.next_f32() * 4.0;
                self.roll_dy  = 0.0;
                self.roll_cd  = 360.0 + self.rng.next_f32() * 360.0;
            }
        }

        // Chromatic aberration
        if self.chroma_t > 0.0 {
            self.chroma_t -= dt;
        } else {
            self.chroma_cd -= dt;
            if self.chroma_cd <= 0.0 {
                self.chroma_t  = 0.025 + self.rng.next_f32() * 0.05;
                self.chroma_dx = 0.4 + self.rng.next_f32() * 0.8;
                self.chroma_cd = 120.0 + self.rng.next_f32() * 120.0;
            }
        }
    }


    /// Draws the finished canvas to the screen through the curved glass; plainly when `clean` or on a slow device.
    pub(crate) fn draw(&mut self, canvas: &RenderTarget, clean: bool) {
        let (vx, vy, vw, vh) = viewport(self.w, self.h);
        if vw <= 0.0 || vh <= 0.0 { return; }

        // Screenshot mode: clean 1:1 blit, all CRT effects suppressed — unless
        // BLIP_SCREENSHOT_FX is set, which keeps the full pipeline (handy for
        // eyeballing the curved-glass shader from a headless capture).
        if clean {
            let tex = canvas.texture.clone();
            draw_texture_ex(&tex, vx, vy, WHITE, DrawTextureParams {
                dest_size: Some(vec2(vw, vh)),
                ..Default::default()
            });
            return;
        }

        // No curved-glass material (old WebGL / driver quirk), or the
        // adaptive quality has switched it off on a slow device: composite
        // straight to the screen.
        let Some(crt) = self.crt.clone().filter(|_| self.fx() == 0) else {
            self.composite(canvas, vx, vy, vw, vh, false);
            return;
        };

        // 1. Composite the frame + glitch + scanlines flat into an offscreen
        //    target sized to the letterboxed viewport.
        let iw = (vw as i32).max(1);
        let ih = (vh as i32).max(1);
        if self.screen_rt.is_none() || self.screen_rt_w != iw || self.screen_rt_h != ih {
            let srt = render_target_ex(iw as u32, ih as u32, RenderTargetParams {
                sample_count: 0,
                ..Default::default()
            });
            srt.texture.set_filter(FilterMode::Linear);
            if let Some(old) = self.screen_rt.replace(srt) { retire(old); }
            self.screen_rt_w = iw;
            self.screen_rt_h = ih;
        }
        let srt = self.screen_rt.clone().unwrap();
        {
            let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, vw, vh));
            cam.render_target = Some(srt.clone());
            set_camera(&cam);
        }
        clear_background(macroquad::color::BLACK);
        self.composite(canvas, 0.0, 0.0, vw, vh, true);

        // 2. Blit the offscreen target back to the screen through the shader,
        //    which bows the image into a curved tube, blooms the bright
        //    phosphor, darkens the corners and lays a soft glare on the glass.
        {
            let cam = Camera2D::from_display_rect(
                Rect::new(0.0, 0.0, screen_width(), screen_height()));
            set_camera(&cam);
        }
        clear_background(macroquad::color::BLACK);
        crt.set_uniform("ScreenSize", vec2(vw, vh));
        crt.set_uniform("Bloom", self.bloom);
        gl_use_material(&crt);
        // The composite was drawn under a render-target camera whose vertical
        // axis is inverted vs. the screen; the shader flips it back (`fuv`).
        draw_texture_ex(&srt.texture, vx, vy, WHITE, DrawTextureParams {
            dest_size: Some(vec2(vw, vh)),
            ..Default::default()
        });
        gl_use_default_material();
    }

    /// Composite glitch effects and scanlines into `(vx, vy, vw, vh)`.
    /// `offscreen_target` corrects scanline parity, which flips for FBOs.
    fn composite(&mut self, canvas: &RenderTarget, vx: f32, vy: f32, vw: f32, vh: f32, offscreen_target: bool) {
        let scale = vw / self.w;
        // Shrunk (a phone shows Meteors at half size), nearest sampling
        // drops every other pixel and one-pixel lines break up: blend then.
        // Enlarged, pixels stay crisp.
        let tex = canvas.texture.clone();
        let blended = scale < 1.0 || self.fine > 1.0;
        if blended != self.rt_blended {
            self.rt_blended = blended;
            let filter = if self.rt_blended { FilterMode::Linear } else { FilterMode::Nearest };
            canvas.texture.set_filter(filter);
        }

        // Chromatic aberration: coloured ghost layers under the picture.
        if self.chroma_t > 0.0 {
            let dx = self.chroma_dx * scale;
            let params = || DrawTextureParams { dest_size: Some(vec2(vw, vh)), ..Default::default() };
            draw_texture_ex(&tex, vx - dx, vy, Color::new(1.0, 0.0, 0.0, 0.12), params());
            draw_texture_ex(&tex, vx + dx, vy, Color::new(0.0, 0.4, 1.0, 0.12), params());
        }

        // The top-origin screen camera and `gl_FragCoord` keep scanlines aligned across roll/tear strips.
        let scanline_shader_active = self.fx() < 2 && self.scanline.is_some();
        if scanline_shader_active {
            let scanline = self.scanline.as_ref().unwrap();
            let field = if offscreen_target { self.interlace_field } else { 1 - self.interlace_field };
            scanline.set_uniform("InterlaceField", field as f32);
            scanline.set_uniform("FieldDim", self.field_dim);
            gl_use_material(scanline);
        }
        let roll_on = self.roll_t > 0.0;
        if roll_on {
            self.draw_rolled(&tex, vx, vy, vw, vh);
        } else if self.tear_t > 0.0 { // a tear never combines with a roll
            self.draw_torn(&tex, vx, vy, vw, vh);
        } else {
            draw_texture_ex(&tex, vx, vy, WHITE, DrawTextureParams { dest_size: Some(vec2(vw, vh)), ..Default::default() });
        }
        if scanline_shader_active { gl_use_default_material(); }

        // If shader compilation failed, draw scanlines as row rectangles. Quality level 2 skips them.
        if self.fx() < 2 && self.scanline.is_none() { self.draw_scanline_rows(vx, vy, vw, vh); }
        if self.fx() < 2 { self.draw_noise(vx, vy, vw, vh, scale); }
    }

    /// A part of the canvas given in game pixels, as texels.
    fn texels(&self, x: f32, y: f32, w: f32, h: f32) -> Rect { Rect::new(x * self.fine, y * self.fine, w * self.fine, h * self.fine) }

    /// The vertical roll: the picture slid up by `roll_dy` game rows, the rows off the top wrapping round below.
    fn draw_rolled(&self, tex: &macroquad::texture::Texture2D, vx: f32, vy: f32, vw: f32, vh: f32) {
        let (lw, lh) = (self.w, self.h);
        // Upper screen strip: game rows [roll_dy, lh)
        let top_src_h = lh - self.roll_dy;
        let top_dst_h = vh * top_src_h / lh;
        draw_texture_ex(tex, vx, vy, WHITE, DrawTextureParams {
            dest_size: Some(vec2(vw, top_dst_h)),
            source:    Some(self.texels(0.0, self.roll_dy, lw, top_src_h)),
            ..Default::default()
        });
        // Lower screen strip: game rows [0, roll_dy) (wrapped)
        if self.roll_dy >= 1.0 {
            draw_texture_ex(tex, vx, vy + top_dst_h, WHITE, DrawTextureParams {
                dest_size: Some(vec2(vw, vh - top_dst_h)),
                source:    Some(self.texels(0.0, 0.0, lw, self.roll_dy)),
                ..Default::default()
            });
        }
    }

    /// The tear: the picture below `tear_y` shifted sideways, with a bright glitch line along the split.
    fn draw_torn(&mut self, tex: &macroquad::texture::Texture2D, vx: f32, vy: f32, vw: f32, vh: f32) {
        let (lw, lh) = (self.w, self.h);
        let scale = vw / lw;
        let split_lh = self.tear_y * lh;
        let split_vh = self.tear_y * vh;
        let tdx      = self.tear_dx * scale;
        // Top strip: game rows [0, split_lh)
        draw_texture_ex(tex, vx, vy, WHITE, DrawTextureParams {
            dest_size: Some(vec2(vw, split_vh)),
            source:    Some(self.texels(0.0, 0.0, lw, split_lh)),
            ..Default::default()
        });
        // Bottom strip: game rows [split_lh, lh), shifted horizontally
        draw_texture_ex(tex, vx + tdx, vy + split_vh, WHITE, DrawTextureParams {
            dest_size: Some(vec2(vw, vh - split_vh)),
            source:    Some(self.texels(0.0, split_lh, lw, lh - split_lh)),
            ..Default::default()
        });
        // The glitch line is plain colour, not the scanline-shaded texture, so reset first (its own alpha needs
        // to blend normally; crt::SCANLINE_FRAGMENT doesn't handle that).
        if self.fx() < 2 && self.scanline.is_some() { gl_use_default_material(); }
        let gw = vw * (0.2 + self.rng.next_f32() * 0.3);
        let gh = 1.0;
        let ga = 0.1 + self.rng.next_f32() * 0.1;
        draw_rectangle(vx, vy + split_vh - gh * 0.5, gw, gh, Color::new(1.0, 1.0, 1.0, ga));
    }

    /// Scanlines as row rectangles, for when the scanline shader did not compile.
    fn draw_scanline_rows(&self, vx: f32, vy: f32, vw: f32, vh: f32) {
        let active   = Color { r: 0.0, g: 0.0, b: 0.0, a: 60.0 / 255.0 };
        let inactive = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 - self.field_dim };
        let bottom   = vy + vh;
        let f0 = self.interlace_field as f32;
        let f1 = 1.0 - f0;
        let mut sy = vy + f0;
        while sy < bottom { draw_rectangle(vx, sy, vw, 1.0, active);   sy += 2.0; }
        let mut sy = vy + f1;
        while sy < bottom { draw_rectangle(vx, sy, vw, 1.0, inactive); sy += 2.0; }
    }

    /// Background noise: a few dozen faint specks, a game pixel each.
    fn draw_noise(&mut self, vx: f32, vy: f32, vw: f32, vh: f32, scale: f32) {
        let pixel = scale.max(1.0);
        for _ in 0..48 {
            let nx = vx + self.rng.next_f32() * vw;
            let ny = vy + self.rng.next_f32() * vh;
            let a  = 0.02 + self.rng.next_f32() * 0.10;
            let v  = self.rng.next_f32();
            draw_rectangle(nx, ny, pixel, pixel, Color::new(v, v, v, a));
        }
    }


    /// How bright the interlace's fading rows stay, 0.25 to 0.76 (see `Blip::set_interlace`).
    pub(crate) fn set_interlace(&mut self, dim: f32) { self.field_dim = dim.clamp(0.25, 0.76); }

    /// The post-process level drawn: the adaptive one, or 2 (none of the
    /// CRT) for a clean picture.
    fn fx(&self) -> u8 { if self.crt_look { self.fx_level } else { 2 } }

    /// Has the device stepped the glass down?
    pub(crate) fn low_power(&self) -> bool { self.fx_level > 0 }

    /// The phosphor bloom, 0.0 to 1.0 (see `Blip::set_bloom`).
    pub(crate) fn set_bloom(&mut self, k: f32) { self.bloom = k.clamp(0.0, 1.0); }
}
