#![no_main]
#![no_std]

extern crate alloc;

mod font;
mod graphics;
mod icons;
mod input;
mod scene;
mod ui;

use core::time::Duration;

use log::{error, info};

use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

use font::Font;
use graphics::Graphics;
use input::Action;
use ui::UiState;

// ======================================
// APPLICATION ENTRY POINT
// ======================================

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    match run() {
        Ok(()) => {
            info!("USER INTERFACE: SUCCESS");
            boot::stall(Duration::from_secs(3));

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
    info!("================================");
    info!("       YUGEN BOOT v0.3");
    info!("================================");

    // 1. Initialize graphics.
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;

    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;

    let (width, height) = gop.current_mode_info().resolution();

    info!("Resolution: {}x{}", width, height);

    let mut gfx = Graphics::new(width, height);

    // 2. Load the embedded font.
    let font = Font::load();

    info!("[OK] Font loaded");
    info!("[OK] Graphics initialized");
    info!("[OK] User interface initialized");

    boot::stall(Duration::from_secs(2));

    // 3. Run a short graphics regression test.
    scene::render_test_pattern(&mut gfx);

    gfx.present(&mut gop)?;

    boot::stall(Duration::from_secs(2));

    // 4. Create UI state.
    let mut state = UiState::new();

    // 5. Render the first frame.
    ui::render(&mut gfx, &font, &state);

    gfx.present(&mut gop)?;

    const POLL_INTERVAL_MS: u32 = 50;

    // ==================================
    // APPLICATION LOOP
    // ==================================

    loop {
        let mut redraw = false;

        // Read keyboard input.
        if let Some(action) = input::poll()? {
            match action {
                Action::Exit => {
                    break;
                }

                Action::Up if !state.confirmed => {
                    state.move_up();
                    redraw = true;
                }

                Action::Down if !state.confirmed => {
                    state.move_down();
                    redraw = true;
                }

                Action::Confirm => {
                    if state.confirmed {
                        state.return_to_menu();
                    } else {
                        state.confirm();
                    }

                    redraw = true;
                }

                _ => {}
            }
        }

        // Wait before polling again.
        boot::stall(Duration::from_millis(u64::from(POLL_INTERVAL_MS)));

        // Store the previous state.
        let old_seconds = state.seconds_left();
        let old_confirmed = state.confirmed;

        // Update countdown.
        state.tick(POLL_INTERVAL_MS);

        // Detect changes.
        if state.seconds_left() != old_seconds || state.confirmed != old_confirmed {
            redraw = true;
        }

        // Render only when the UI changes.
        if redraw {
            ui::render(&mut gfx, &font, &state);

            gfx.present(&mut gop)?;
        }
    }

    Ok(())
}
