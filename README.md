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

The animated interface now discovers EFI applications on firmware-exposed
filesystems and can chainload them. M5 is **complete for its documented
isolated-QEMU acceptance scope**: Debian 12 and Windows Server 2025 Evaluation
reached their login prompts, and unsupported firmware settings were tested
with U-Boot. Windows 10/11 and physical deployment remain unverified.
M3 and M4 were verified only for their documented QEMU acceptance scope; see
[M4's report](docs/TEST_REPORT_M4.md). See [Boot Management](docs/BOOT_MANAGEMENT.md),
[Configuration](docs/CONFIGURATION.md) and [Animation Engine](docs/ANIMATION_ENGINE.md).

M6.1 has prepared an unsigned, virtual-test-only release package. See the
[release process](docs/RELEASE_PROCESS.md), [M6.1 test report](docs/TEST_REPORT_M6_1.md),
[M5 closure](docs/MILESTONE_5_CLOSURE.md) and [backlog](docs/BACKLOG.md).
The project license is unspecified; public distribution and physical
deployment are **not approved**.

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
