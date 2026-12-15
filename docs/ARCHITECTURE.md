# System Architecture

Yugen Boot is an x86_64 UEFI application built in Rust. In development,
QEMU boots it from a directory-backed virtual FAT disk via AHCI. No host
EFI partition or physical disk is involved.

## Current modules

- `main.rs`: UEFI initialization, GOP setup, startup graphics test and event loop.
- `clock.rs`: conversion of validated firmware calendar time for countdown timing.
- `graphics.rs`: software back buffer, RGB blending, clipped drawing primitives
  and GOP buffer-to-video presentation.
- `scene.rs`: regression pattern and static Japanese landscape.
- `font.rs`: embedded YGF1 bitmap parsing, glyph lookup, measurement and drawing.
- `icons.rs`: procedural Windows, Linux-style and firmware icons.
- `input.rs`: UEFI keyboard polling and action mapping.
- `ui.rs`: simulated menu data, layout, state, countdown and confirmation screen.

The display pipeline is scene and UI rendering → software back buffer → GOP
BLT. The 640×360 virtual UI is scaled and centered to the current GOP mode.
The font contains a fixed subset of Unicode; missing characters use `?`.

Keyboard input updates the UI state. Navigation pauses the countdown; Enter
toggles confirmation and Escape returns to firmware. Startup input is reset
after the first menu frame so keys queued on the regression screen do not
activate the menu. The countdown reads the UEFI real-time clock and includes
time spent rendering. Clock resolution, clock adjustments and slow frame
presentation can affect the visible deadline.

## Not implemented

Animation, OS discovery, EFI chainloading and configuration are later
milestones. Menu entries and confirmation are demonstrations only.
