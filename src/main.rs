#![no_main]
#![no_std]

extern crate alloc;

mod animation;
mod boot;
mod clock;
mod config;
mod discovery;
mod firmware;
mod font;
mod graphics;
mod icons;
mod input;
mod scene;
mod timing;
mod ui;

use core::time::Duration;

use log::{error, info};

use uefi::boot as uefi_boot;
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

use discovery::{BootEntry, EntryKind};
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
            info!("BOOT MANAGER: EXIT");
            Status::SUCCESS
        }

        Err(err) => {
            error!("Yugen Boot error: {:?}", err);

            uefi_boot::stall(Duration::from_secs(10));

            err.status()
        }
    }
}

// ======================================
// MAIN APPLICATION
// ======================================

fn run() -> uefi::Result {
    info!("YUGEN BOOT — boot manager");

    let handle = uefi_boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = uefi_boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    let (mut width, mut height) = gop.current_mode_info().resolution();
    info!("Resolution: {}x{}", width, height);

    let mut gfx = Graphics::new(width, height);
    let font = Font::load();

    // The old primitive test is available only in explicitly requested builds.
    #[cfg(feature = "graphics-test")]
    {
        scene::render_test_pattern(&mut gfx);
        gfx.present(&mut gop)?;
        uefi_boot::stall(Duration::from_secs(1));
    }

    // Display the dark first frame while the timer and cached scene initialize.
    gfx.clear(graphics::Color::new(16, 19, 16));
    gfx.present(&mut gop)?;
    let config = config::load();
    let (mut entries, discovery_error) =
        match discovery::discover(&config.targets, config.show_unknown_entries) {
            Ok(entries) => (entries, None),
            Err(err) => (alloc::vec::Vec::new(), Some(err.status())),
        };
    if config.show_firmware_settings && firmware::firmware_supported() {
        entries.push(BootEntry {
            id: "firmware-settings".into(),
            name: "UEFI Settings".into(),
            kind: EntryKind::FirmwareSettings,
            device: None,
            path: None,
            valid: true,
        });
    }
    entries.push(BootEntry {
        id: "return-to-firmware".into(),
        name: "Return to Firmware".into(),
        kind: EntryKind::ReturnToFirmware,
        device: None,
        path: None,
        valid: true,
    });
    let (mut scene_gfx, mut scene, mut x_map) =
        make_scene(width, height, &config.animation_quality);
    let mut state = UiState::new(entries, &config);
    if let Some(status) = discovery_error {
        state.set_discovery_error(status);
    }
    // Discovery must not count as menu countdown or as animation frame time.
    let mut clock = timing::FrameClock::new()?;
    // Ignore keys queued during firmware startup and discovery.
    uefi::system::with_stdin(|stdin| stdin.reset(false))?;
    let mut elapsed_seconds = 0.0_f32;
    let mut delta_seconds = 0.0_f32;
    let frame_duration = Duration::from_micros(1_000_000 / u64::from(config.fps_limit));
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
        let scene_time = if state.animations_enabled() {
            elapsed_seconds
        } else {
            0.0
        };
        scene.render(&mut scene_gfx, scene_time, state.ambient_reveal());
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

        if let Some(entry) = state.take_boot_request() {
            if entry.kind == EntryKind::ReturnToFirmware {
                return Ok(());
            }

            // Child EFI applications may need both protocols. Keep neither
            // exclusive handle across LoadImage/StartImage or a firmware reset.
            drop(clock);
            drop(gop);
            let (status, started) = if entry.kind == EntryKind::FirmwareSettings {
                let status = firmware::request_firmware_ui()
                    .map_or_else(|err| err.status(), |_| Status::SUCCESS);
                (status, false)
            } else {
                match boot::launch(&entry) {
                    Ok(status) => (status, true),
                    Err(err) => (err.status(), false),
                }
            };

            let handle = uefi_boot::get_handle_for_protocol::<GraphicsOutput>()?;
            gop = uefi_boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
            let resolution = gop.current_mode_info().resolution();
            if resolution != (width, height) {
                (width, height) = resolution;
                gfx = Graphics::new(width, height);
                (scene_gfx, scene, x_map) = make_scene(width, height, &config.animation_quality);
            }
            uefi::system::with_stdin(|stdin| stdin.reset(false))?;
            clock = timing::FrameClock::new()?;
            #[cfg(feature = "profiling")]
            {
                profile_label = alloc::string::String::from("FPS: measuring");
                profile_frames = 0;
                profile_start = 0.0;
            }
            state.boot_result(status, started);
        }

        // Pace against measured work; the next tick includes the actual wait.
        clock.pace(frame_duration)?;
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

// Keep animated landscape buffers bounded; typography remains at GOP resolution.
fn make_scene(
    width: usize,
    height: usize,
    quality: &config::AnimationQuality,
) -> (Graphics, scene::Scene, alloc::vec::Vec<usize>) {
    let (max_width, max_height) = match quality {
        config::AnimationQuality::Low => (320, 200),
        config::AnimationQuality::High => (512, 320),
    };
    let (scene_width, scene_height) = if width <= max_width && height <= max_height {
        (width, height)
    } else if width * max_height > height * max_width {
        (max_width, (height * max_width / width).max(1))
    } else {
        ((width * max_height / height).max(1), max_height)
    };
    let scene_gfx = Graphics::new(scene_width, scene_height);
    let scene = scene::Scene::new(&scene_gfx);
    let x_map = (0..width).map(|x| x * scene_width / width).collect();
    (scene_gfx, scene, x_map)
}
