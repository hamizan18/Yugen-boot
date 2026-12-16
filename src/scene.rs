use crate::animation::smoothstep;
use crate::graphics::{Color, Graphics};

#[cfg(feature = "graphics-test")]
pub fn render_test_pattern(gfx: &mut Graphics) {
    let w = gfx.width() as i32;
    let h = gfx.height() as i32;

    let background = Color::new(16, 19, 16);
    let sage = Color::new(154, 175, 146);
    let white = Color::new(225, 231, 220);

    gfx.clear(background);

    // Test RGB colors
    gfx.draw_rect(w / 10, h / 10, w / 5, h / 8, Color::new(255, 0, 0));

    gfx.draw_rect(w * 4 / 10, h / 10, w / 5, h / 8, Color::new(0, 255, 0));

    gfx.draw_rect(w * 7 / 10, h / 10, w / 5, h / 8, Color::new(0, 0, 255));

    // Rectangle test
    gfx.draw_rect(w / 10, h * 4 / 10, w / 5, h / 5, sage);

    // Circle test
    gfx.draw_circle(w / 2, h / 2, w.min(h) / 10, sage);

    // Triangle test
    gfx.draw_triangle(
        (w * 8 / 10, h * 4 / 10),
        (w * 7 / 10, h * 6 / 10),
        (w * 9 / 10, h * 6 / 10),
        sage,
    );

    // Line test
    gfx.draw_line((w / 10, h * 8 / 10), (w * 9 / 10, h * 7 / 10), white);

    // Pixel test
    for i in 0..20 {
        gfx.draw_pixel(w / 2 + i * 4, h * 9 / 10, white);
    }
    render_decorations(gfx);
}

// ======================================
// YUGEN BOOT COLOR PALETTE
// ======================================

const DARK: Color = Color::new(16, 19, 16);
const SKY_BOTTOM: Color = Color::new(40, 56, 43);

const MOUNTAIN_FAR: Color = Color::new(36, 51, 38);
const MOUNTAIN_MID: Color = Color::new(27, 40, 30);
const MOUNTAIN_NEAR: Color = Color::new(18, 28, 21);

const MOON_OUTER: Color = Color::new(36, 48, 37);
const MOON_INNER: Color = Color::new(49, 65, 49);

const SAGE: Color = Color::new(154, 175, 146);
#[cfg(feature = "graphics-test")]
const LIGHT: Color = Color::new(225, 231, 220);

// The sky is independent of animation and is built once at the GOP resolution.
pub struct Scene {
    background: Graphics,
}

impl Scene {
    pub fn new(gfx: &Graphics) -> Self {
        let mut background = Graphics::new(gfx.width(), gfx.height());
        background.vertical_gradient(DARK, SKY_BOTTOM);
        Self { background }
    }

    pub fn render(&mut self, gfx: &mut Graphics, elapsed_seconds: f32, ambient_reveal: f32) {
        gfx.copy_from(&self.background);
        let time = elapsed_seconds.max(0.0);
        let w = gfx.width() as i32;
        let h = gfx.height() as i32;
        let reveal = ambient_reveal.clamp(0.0, 1.0);

        // A triangular wave avoids relying on floating-point transcendental
        // functions in no_std while keeping the glow continuously animated.
        let phase = (time % 6.0) / 3.0;
        let pulse = smoothstep(if phase <= 1.0 { phase } else { 2.0 - phase });
        let moon_x = w * 78 / 100;
        let moon_y = h * 27 / 100;
        let base_radius = (w.min(h) * 17 / 100).max(1);
        let radius = ((base_radius as f32) * (0.96 + 0.04 * pulse)).max(1.0) as i32;
        gfx.blend_circle(
            moon_x,
            moon_y,
            radius * 150 / 100,
            MOON_OUTER,
            ((12.0 + pulse * 8.0) * reveal) as u8,
        );
        gfx.blend_circle(
            moon_x,
            moon_y,
            radius * 135 / 100,
            MOON_OUTER,
            ((20.0 + pulse * 10.0) * reveal) as u8,
        );
        gfx.blend_circle(
            moon_x,
            moon_y,
            radius * 120 / 100,
            MOON_INNER,
            ((24.0 + pulse * 10.0) * reveal) as u8,
        );
        gfx.blend_circle(
            moon_x,
            moon_y,
            radius,
            MOON_INNER,
            ((190.0 + pulse * 30.0) * reveal) as u8,
        );

        render_particles(gfx, time, reveal);

        // Each closed profile tiles horizontally, so shifting it never exposes
        // a gap at either edge of the screen.
        render_mountains(gfx, time, 2.0, &[64, 40, 68, 29, 65, 44, 64], MOUNTAIN_FAR);
        render_mountains(gfx, time, 5.0, &[72, 63, 76, 57, 74, 65, 72], MOUNTAIN_MID);
        render_mountains(gfx, time, 9.0, &[88, 80, 91, 76, 89, 81, 88], MOUNTAIN_NEAR);
    }
}

fn render_mountains(gfx: &mut Graphics, time: f32, speed: f32, heights: &[i32; 7], color: Color) {
    let w = gfx.width() as i32;
    let h = gfx.height() as i32;
    let offset = ((time * speed) % w as f32) as i32;
    for x in 0..w {
        let position = (i64::from(x) + i64::from(offset)) % i64::from(w);
        let scaled = position * 6;
        let segment = (scaled / i64::from(w)) as usize;
        let fraction = scaled % i64::from(w);
        let height = i64::from(heights[segment]) * (i64::from(w) - fraction)
            + i64::from(heights[segment + 1]) * fraction;
        let y = (height * i64::from(h) / (i64::from(w) * 100)) as i32;
        gfx.draw_rect(x, y, 1, h - y, color);
    }
}

fn render_particles(gfx: &mut Graphics, time: f32, reveal: f32) {
    let w = gfx.width() as i32;
    let h = gfx.height() as i32;
    for i in 0..60i32 {
        let drift_x = (time * (2 + i % 5) as f32 % w as f32) as i32;
        let drift_y = (time * (3 + i % 7) as f32 % h as f32) as i32;
        let x = ((i * 137 + 59) % w + drift_x) % w;
        let y = ((i * 79 + 43) % h + drift_y) % h;
        // Fade gently at the wrap boundary rather than popping into view.
        let edge = (y.min(h - 1 - y) as f32 / (h as f32 * 0.08).max(1.0)).clamp(0.0, 1.0);
        let alpha = ((35 + (i % 5) * 17) as f32 * smoothstep(edge) * reveal) as u8;
        if i % 7 == 0 {
            gfx.blend_circle(x, y, 2, SAGE, alpha / 4);
            gfx.blend_circle(x, y, 1, SAGE, alpha);
        } else {
            gfx.blend_pixel(x, y, SAGE, alpha);
        }
    }
}

// ======================================
// DECORATIVE COMPONENTS
// ======================================

#[cfg(feature = "graphics-test")]
fn render_decorations(gfx: &mut Graphics) {
    let w = gfx.width() as i32;
    let h = gfx.height() as i32;

    let margin = w * 4 / 100;
    let size = (w.min(h) / 20).max(1);

    // Left decorative accent
    gfx.draw_rect(margin, h * 6 / 100, 3, size * 2, SAGE);

    // Color palette preview
    let palette = [DARK, MOUNTAIN_FAR, MOON_INNER, SAGE, LIGHT];

    for (i, color) in palette.iter().enumerate() {
        gfx.draw_rect(
            margin + 15 + i as i32 * (size + 5),
            h * 6 / 100,
            size,
            size,
            *color,
        );
    }

    // Decorative bottom line
    gfx.draw_rect(w * 35 / 100, h * 90 / 100, w * 30 / 100, 3, SAGE);
}
