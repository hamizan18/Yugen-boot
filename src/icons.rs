use crate::graphics::{Color, Graphics};

#[derive(Clone, Copy)]
pub enum Icon {
    Windows,
    Linux,
    Firmware,
}

// Main icon dispatcher.
pub fn draw(
    gfx: &mut Graphics,
    icon: Icon,
    x: i32,
    y: i32,
    size: i32,
    color: Color,
    background: Color,
) {
    match icon {
        Icon::Windows => {
            draw_windows(gfx, x, y, size, color);
        }

        Icon::Linux => {
            draw_linux(gfx, x, y, size, color);
        }

        Icon::Firmware => {
            draw_firmware(gfx, x, y, size, color, background);
        }
    }
}

// Windows-style four-panel icon.
fn draw_windows(gfx: &mut Graphics, x: i32, y: i32, size: i32, color: Color) {
    let gap = (size / 10).max(1);
    let half = (size - gap) / 2;

    for row in 0..2 {
        for column in 0..2 {
            gfx.draw_rect(
                x + column * (half + gap),
                y + row * (half + gap),
                half,
                half,
                color,
            );
        }
    }
}

// Minimalist Linux/terminal-style symbol.
fn draw_linux(gfx: &mut Graphics, x: i32, y: i32, size: i32, color: Color) {
    gfx.draw_triangle(
        (x + size / 2, y),
        (x, y + size),
        (x + size / 2, y + size * 3 / 4),
        color,
    );

    gfx.draw_triangle(
        (x + size / 2, y),
        (x + size / 2, y + size * 3 / 4),
        (x + size, y + size),
        color,
    );
}

// Microchip-style firmware icon.
fn draw_firmware(gfx: &mut Graphics, x: i32, y: i32, size: i32, color: Color, background: Color) {
    let pin = (size / 6).max(1);
    let body = size - pin * 2;

    gfx.draw_rect(x + pin, y + pin, body, body, color);

    gfx.draw_rect(
        x + pin * 2,
        y + pin * 2,
        size - pin * 4,
        size - pin * 4,
        background,
    );

    for i in 0..3 {
        let offset = pin + i * body / 3;

        // Top and bottom pins
        gfx.draw_rect(x + offset, y, pin, pin, color);

        gfx.draw_rect(x + offset, y + size - pin, pin, pin, color);

        // Left and right pins
        gfx.draw_rect(x, y + offset, pin, pin, color);

        gfx.draw_rect(x + size - pin, y + offset, pin, pin, color);
    }
}
