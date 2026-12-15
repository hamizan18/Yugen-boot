# Development Handoff

## Active Milestone

Milestone 3 - User Interface

## Development Environment

- Windows 11
- PowerShell
- Rust stable
- UEFI 0.41.0
- QEMU + EDK II

## Important Baseline

Preserve the working AHCI and writable
virtual FAT configuration in scripts/run.ps1.

## New Modules

- src/font.rs
- src/icons.rs
- src/input.rs
- src/ui.rs

## Updated Modules

- src/main.rs
- src/graphics.rs
- src/scene.rs

## Font Assets

Font generator:
    scripts/generate_fonts.py

Generated asset:
    assets/fonts/ui-font.bin

## Verification Commands

    cargo fmt --check
    cargo check --locked
    cargo build --locked
    .\scripts\run.ps1

## Next Milestone

Milestone 4 - Animation Engine

Planned implementation:

- Accurate frame timing
- Animation state
- Easing functions
- Background caching
- Floating particles
- Parallax mountain layers
- Pulsating moon
- Smooth selection highlight
- Intro animation
- Animated progress bar
- Selection transition
- Loading spinner

## Restrictions

- Do not modify scripts/run.ps1 AHCI setup.
- Do not modify host EFI.
- Do not install on physical hardware.
- Do not implement OS chainloading yet.