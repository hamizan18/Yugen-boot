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
- `scene.rs`: cached sky, moon, particles and parallax mountains; an optional graphics-test pattern.
- `font.rs`: embedded YGF1 bitmap parsing, glyph lookup, measurement and drawing.
- `icons.rs`: procedural Windows, Linux-style and firmware icons.
- `input.rs`: UEFI keyboard polling and action mapping.
- `config.rs`: fail-safe, read-only configuration on the image volume.
- `discovery.rs`: one-time SimpleFS enumeration, candidate checks and IDs.
- `boot.rs`: self-recursion guards and firmware image loading.
- `firmware.rs`: explicit firmware-settings request.
- `ui.rs`: discovered entries, animation states, layout and countdown.

The display pipeline is scene and UI rendering → software back buffer → GOP
BLT. The 640×360 virtual UI is scaled and centered to the current GOP mode.
The font contains a fixed subset of Unicode; missing characters use `?`.

Keyboard input updates the UI state. Navigation pauses the optional countdown;
Enter selects an entry and Escape returns to firmware. Startup input is reset
after discovery and clock initialization.
The elapsed-time source is the UEFI Timestamp protocol or a TSC calibrated
against the firmware clock; see `ANIMATION_ENGINE.md` for timing limitations.
The cached sky is copied to a bounded 512×320 scene buffer before drawing
moving layers. The scene is scaled to GOP resolution; UI text is drawn at
native resolution. An optional profiling feature reports measured frame rate.

## Boot boundary

Discovery uses connected UEFI Simple File System volumes, not firmware boot
entries. The selected volume and path form the full device path passed to
firmware LoadImage/StartImage. GOP and clock protocols are released before
the call and reacquired afterwards; Yugen does not call ExitBootServices or
bypass firmware validation. See `BOOT_MANAGEMENT.md` for checks and risks.
Fixture chainloading and Debian 12 and Windows Server 2025 Evaluation boots to
their login prompts were exercised in QEMU. A native U-Boot run covered the
unsupported firmware-settings case. Windows 10/11 and deployment remain unverified.
