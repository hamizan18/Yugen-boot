# Yugen Boot (幽玄)

An experimental standalone x86_64 UEFI boot manager with a Japanese
minimalist interface. Development and testing use QEMU and EDK II/OVMF.

## Build and run

Requirements: Windows, PowerShell, Rust stable with the
`x86_64-unknown-uefi` target, and QEMU with compatible UEFI firmware.

```powershell
cargo fmt --check
cargo check --locked
cargo build --locked
cargo clippy --locked -- -D warnings
.\scripts\run.ps1
```

The script copies the build to the repository's virtual `esp` directory and
uses a local firmware VARS file. It attaches no physical disk. Never install
this development build to a real EFI partition or change Windows BCD,
firmware boot entries, or Secure Boot for testing.

## Current state

The graphics engine and simulated UI include an animated landscape, a
staged intro, moving selection highlight, countdown and demo loading screen.
Milestones 3 and 4 were verified for the documented QEMU acceptance scope;
see [the test report](docs/TEST_REPORT_M4.md) for evidence and limitations.
See [Animation Engine](docs/ANIMATION_ENGINE.md) for design and customization.
Entries do not discover or load operating systems. Chainloading and
deployment have not been implemented.

## Font assets

The embedded bitmap is derived from Noto Sans JP and distributed with
`assets/fonts/OFL.txt`. To regenerate it, obtain the Noto Sans JP variable
font from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/notosansjp),
place it at `assets/fonts/NotoSansJP.ttf`, then run:

```powershell
py -m pip install Pillow
py scripts/generate_fonts.py
```

The source TTF is ignored by Git. Its original revision and Pillow version
were not recorded, so a newly generated binary is not guaranteed to match
the committed asset byte-for-byte.
