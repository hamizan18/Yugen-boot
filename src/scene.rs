use crate::graphics::{Color, Graphics};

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
const LIGHT: Color = Color::new(225, 231, 220);

// ======================================
// DRAW BACKGROUND
// ======================================

pub fn render_background(gfx: &mut Graphics) {
    let w = gfx.width() as i32;
    let h = gfx.height() as i32;

    // 1. Sky gradient
    gfx.vertical_gradient(DARK, SKY_BOTTOM);

    // 2. Moon and surrounding glow
    let moon_x = w * 78 / 100;
    let moon_y = h * 27 / 100;
    let radius = w.min(h) * 17 / 100;

    gfx.draw_circle(moon_x, moon_y, radius * 125 / 100, MOON_OUTER);

    gfx.draw_circle(moon_x, moon_y, radius, MOON_INNER);

    // 3. Static particles
    render_particles(gfx);

    // 4. Distant mountain layer
    gfx.draw_triangle(
        (-w / 10, h),
        (w * 18 / 100, h * 40 / 100),
        (w * 48 / 100, h),
        MOUNTAIN_FAR,
    );

    gfx.draw_triangle(
        (w * 15 / 100, h),
        (w * 55 / 100, h * 29 / 100),
        (w * 90 / 100, h),
        MOUNTAIN_FAR,
    );

    gfx.draw_triangle(
        (w * 65 / 100, h),
        (w, h * 44 / 100),
        (w * 135 / 100, h),
        MOUNTAIN_FAR,
    );

    // 5. Middle mountain layer
    gfx.draw_triangle(
        (-w / 5, h),
        (w * 22 / 100, h * 63 / 100),
        (w * 65 / 100, h),
        MOUNTAIN_MID,
    );

    gfx.draw_triangle(
        (w * 30 / 100, h),
        (w * 70 / 100, h * 57 / 100),
        (w * 120 / 100, h),
        MOUNTAIN_MID,
    );

    // 6. Foreground mountain layer
    gfx.draw_triangle(
        (-w / 10, h),
        (w * 25 / 100, h * 80 / 100),
        (w * 60 / 100, h),
        MOUNTAIN_NEAR,
    );

    gfx.draw_triangle(
        (w * 45 / 100, h),
        (w * 80 / 100, h * 76 / 100),
        (w * 120 / 100, h),
        MOUNTAIN_NEAR,
    );

    // 7. Minimalist decorative elements
    render_decorations(gfx);
}

// ======================================
// STATIC PARTICLES
// ======================================

fn render_particles(gfx: &mut Graphics) {
    let w = gfx.width();
    let h = gfx.height();

    for i in 0usize..60 {
        let x = ((i * 137 + 59) % w) as i32;
        let y = ((i * 79 + 43) % h) as i32;

        let brightness = 0.15 + (i % 4) as f32 * 0.1;

        let color = DARK.lerp(SAGE, brightness);

        let radius = if i % 7 == 0 { 2 } else { 1 };

        gfx.draw_circle(x, y, radius, color);
    }
}

// ======================================
// DECORATIVE COMPONENTS
// ======================================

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
