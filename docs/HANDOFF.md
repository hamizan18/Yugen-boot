# Development Handoff

## Active Milestone

Milestone 2 - Graphics Engine

## Development Environment

Windows 11, PowerShell, Rust, QEMU.

## Important Baseline

Preserve the working AHCI and writable
virtual FAT configuration in scripts/run.ps1.

## New Modules

- src/graphics.rs
- src/scene.rs

## Rendering Strategy

Software back buffer and GOP BufferToVideo.

## Verification Required

Run:

    cargo fmt --check
    cargo check --locked
    cargo build --locked
    .\scripts\run.ps1

Verify test pattern, background, and motion.

## Next Milestone

Milestone 3 - User Interface

Planned features:
- Font rendering
- Japanese typography
- Operating system icons
- Menu layout
- Selection highlight
- Countdown display

## Restrictions

Do not modify host EFI.
Do not modify Windows BCD.
Do not install on physical hardware.