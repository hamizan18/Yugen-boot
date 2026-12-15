#![no_main]
#![no_std]

extern crate alloc;

mod graphics;
mod scene;

use core::time::Duration;
use log::{error, info};
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

use graphics::{Color, Graphics};

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    match run_graphics_demo() {
        Ok(()) => {
            info!("GRAPHICS ENGINE: SUCCESS");

            boot::stall(Duration::from_secs(3));

            Status::SUCCESS
        }

        Err(err) => {
            error!("Graphics Engine error: {:?}", err);

            boot::stall(Duration::from_secs(10));

            err.status()
        }
    }
}

fn run_graphics_demo() -> uefi::Result {
    info!("================================");
    info!("        YUGEN BOOT v0.2");
    info!("================================");
    info!("Initializing Graphics Engine...");

    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;

    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;

    let mode = gop.current_mode_info();

    let (width, height) = mode.resolution();

    info!("Resolution: {}x{}", width, height);
    info!("Pixel format: {:?}", mode.pixel_format());

    boot::stall(Duration::from_secs(2));

    let mut gfx = Graphics::new(width, height);

    // ==================================
    // PHASE 1 - Graphics primitives
    // ==================================

    scene::render_test_pattern(&mut gfx);

    gfx.present(&mut gop)?;

    boot::stall(Duration::from_secs(5));

    // ==================================
    // PHASE 2 - Japanese background
    // ==================================

    scene::render_background(&mut gfx);

    gfx.present(&mut gop)?;

    boot::stall(Duration::from_secs(5));

    // ==================================
    // PHASE 3 - Back buffer motion test
    // ==================================

    render_motion_test(&mut gfx, &mut gop)?;

    // ==================================
    // PHASE 4 - Final background
    // ==================================

    scene::render_background(&mut gfx);

    gfx.present(&mut gop)?;

    boot::stall(Duration::from_secs(30));

    Ok(())
}

// A simple animation to test frame rendering
fn render_motion_test(gfx: &mut Graphics, gop: &mut GraphicsOutput) -> uefi::Result {
    let width = gfx.width() as i32;
    let height = gfx.height() as i32;

    let dark = Color::new(16, 19, 16);
    let sage = Color::new(154, 175, 146);

    let radius = (width.min(height) / 20).max(1);

    let start_x = radius;
    let end_x = (width - radius - 1).max(start_x);

    let total_frames = 180;

    for frame in 0..total_frames {
        let t = frame as f32 / (total_frames - 1) as f32;

        // Smoothstep interpolation
        let eased = t * t * (3.0 - 2.0 * t);

        let x = start_x + ((end_x - start_x) as f32 * eased) as i32;

        gfx.clear(dark);

        // Movement track
        gfx.draw_line(
            (start_x, height / 2),
            (end_x, height / 2),
            Color::new(52, 66, 52),
        );

        // Moving circle
        gfx.draw_circle(x, height / 2, radius, sage);

        // Progress bar
        let bar_width = width * 60 / 100;
        let bar_x = (width - bar_width) / 2;

        gfx.draw_rect(
            bar_x,
            height * 80 / 100,
            bar_width,
            4,
            Color::new(52, 66, 52),
        );

        gfx.draw_rect(
            bar_x,
            height * 80 / 100,
            (bar_width as f32 * t) as i32,
            4,
            sage,
        );

        gfx.present(gop)?;

        boot::stall(Duration::from_millis(16));
    }

    Ok(())
}
