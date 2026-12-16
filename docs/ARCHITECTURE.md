# System Architecture

Yugen Boot is an x86_64 UEFI application built in Rust. In development,
QEMU boots it from a directory-backed virtual FAT disk via AHCI. No host
EFI partition or physical disk is involved.

## Current modules

- `main.rs`: UEFI initialization, input polling, measured frame loop and GOP presentation.
- `clock.rs`: validated firmware calendar conversion used for TSC calibration.
- `timing.rs`: high-resolution elapsed time and frame pacing.
- `animation.rs`: clamped interpolation and easing.
- `graphics.rs`: reusable back buffer, blending, clipping, primitives and GOP BLT.
- `scene.rs`: regression pattern, cached sky, moon, particles and parallax mountains.
- `font.rs`: embedded YGF1 bitmap parsing, glyph lookup, measurement and drawing.
- `icons.rs`: procedural Windows, Linux-style and firmware icons.
- `input.rs`: UEFI keyboard polling and action mapping.
- `ui.rs`: simulated entries, explicit animation states, layout and countdown.

The display pipeline is scene and UI rendering → software back buffer → GOP
BLT. The 640×360 virtual UI is scaled and centered to the current GOP mode.
The font contains a fixed subset of Unicode; missing characters use `?`.

Keyboard input updates the UI state. Navigation pauses the countdown; Enter
confirms or returns from the demo loading screen, and Escape returns to
firmware. Startup input is reset after the graphics regression screen.
The elapsed-time source is the UEFI Timestamp protocol or a TSC calibrated
against the firmware clock; see `ANIMATION_ENGINE.md` for timing limitations.
The cached sky is copied to a bounded 512×320 scene buffer before drawing
moving layers. The scene is scaled to GOP resolution; UI text is drawn at
native resolution. An optional profiling feature reports measured frame rate.

## Not implemented

OS discovery, EFI chainloading and deployment are later milestones. Menu
entries and the animated loading screen are demonstrations only.
