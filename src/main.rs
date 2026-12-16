#![no_main]
#![no_std]

extern crate alloc;

mod animation;
mod clock;
mod font;
mod graphics;
mod icons;
mod input;
mod scene;
mod timing;
mod ui;

use core::time::Duration;

use log::{error, info};

use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

use font::Font;
use graphics::Graphics;
use ui::UiState;

// ======================================
// APPLICATION ENTRY POINT
// ======================================

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    match run() {
        Ok(()) => {
            info!("ANIMATION ENGINE: EXIT");
            Status::SUCCESS
        }

        Err(err) => {
            error!("Yugen Boot error: {:?}", err);

            boot::stall(Duration::from_secs(10));

            err.status()
        }
    }
}

// ======================================
// MAIN APPLICATION
// ======================================

fn run() -> uefi::Result {
    info!("YUGEN BOOT — animation engine");

    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    let (width, height) = gop.current_mode_info().resolution();
    info!("Resolution: {}x{}", width, height);

    let mut gfx = Graphics::new(width, height);
    let font = Font::load();

    // Preserve the graphics regression pattern without delaying menu access.
    scene::render_test_pattern(&mut gfx);
    gfx.present(&mut gop)?;
    boot::stall(Duration::from_secs(1));
    uefi::system::with_stdin(|stdin| stdin.reset(false))?;

    // Display the dark first frame while the timer and cached scene initialize.
    gfx.clear(graphics::Color::new(16, 19, 16));
    gfx.present(&mut gop)?;
    let mut clock = timing::FrameClock::new()?;
    // Render the animated landscape at bounded resolution, then scale it
    // before drawing the interface at native GOP resolution.
    const MAX_SCENE_WIDTH: usize = 512;
    const MAX_SCENE_HEIGHT: usize = 320;
    let (scene_width, scene_height) = if width <= MAX_SCENE_WIDTH && height <= MAX_SCENE_HEIGHT {
        (width, height)
    } else if width * MAX_SCENE_HEIGHT > height * MAX_SCENE_WIDTH {
        (MAX_SCENE_WIDTH, (height * MAX_SCENE_WIDTH / width).max(1))
    } else {
        ((width * MAX_SCENE_HEIGHT / height).max(1), MAX_SCENE_HEIGHT)
    };
    let mut scene_gfx = Graphics::new(scene_width, scene_height);
    let x_map: alloc::vec::Vec<usize> = (0..width).map(|x| x * scene_width / width).collect();
    let mut scene = scene::Scene::new(&scene_gfx);
    let mut state = UiState::new();
    let mut elapsed_seconds = 0.0_f32;
    let mut delta_seconds = 0.0_f32;
    const FRAME_DURATION: Duration = Duration::from_micros(33_333);
    #[cfg(feature = "profiling")]
    let mut profile_label = alloc::string::String::from("FPS: measuring");
    #[cfg(feature = "profiling")]
    let mut profile_frames = 0_u32;
    #[cfg(feature = "profiling")]
    let mut profile_start = 0.0_f32;

    loop {
        // Bound input work so a stream of repeated keys cannot starve rendering.
        for _ in 0..16 {
            let Some(action) = input::poll()? else {
                break;
            };
            if state.handle(action) {
                return Ok(());
            }
        }

        state.update(delta_seconds);
        scene.render(&mut scene_gfx, elapsed_seconds, state.ambient_reveal());
        gfx.scale_from(&scene_gfx, &x_map);
        gfx.fade_to_black(state.scene_dim());
        ui::render(&mut gfx, &font, &state);
        #[cfg(feature = "profiling")]
        font.draw_text(
            &mut gfx,
            &profile_label,
            12,
            36,
            16,
            graphics::Color::new(225, 231, 220),
        );
        gfx.present(&mut gop)?;

        // Pace against measured work; the next tick includes the actual wait.
        clock.pace(FRAME_DURATION)?;
        let frame = clock.tick()?;
        delta_seconds = frame.delta_seconds;
        elapsed_seconds = frame.elapsed_seconds;
        #[cfg(feature = "profiling")]
        {
            profile_frames += 1;
            let interval = elapsed_seconds - profile_start;
            if interval >= 3.0 {
                profile_label = alloc::format!("FPS: {:.1}", profile_frames as f32 / interval);
                profile_frames = 0;
                profile_start = elapsed_seconds;
            }
        }
    }
}
