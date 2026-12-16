# Development Handoff

## Active milestone

Milestone 5 — Boot Management: **complete within its isolated-QEMU acceptance
scope**, not physical deployment approval. Debian 12 and Windows Server 2025
Evaluation reached their login prompts through Yugen; native U-Boot without
firmware-settings support was tested. Windows 10/11 remain unverified. See
`TEST_REPORT_M5.md`, `BOOT_MANAGEMENT.md` and `CONFIGURATION.md`.

M6.1 produced a local unsigned package under `dist/yugen-boot` and tested its
release EFI with a generic fixture in isolated QEMU. M6.2 may be planned, but
project licensing, signing and physical deployment remain unresolved. See
`RELEASE_PROCESS.md`, `TEST_REPORT_M6_1.md` and `BACKLOG.md`.

## Environment and commands

Windows 11, PowerShell, Rust stable, `x86_64-unknown-uefi`, QEMU and EDK II.

```powershell
cargo fmt --check
cargo check --locked
cargo build --locked
cargo clippy --locked -- -D warnings
.\scripts\run.ps1
cargo test --locked --manifest-path tests/host/Cargo.toml --target x86_64-pc-windows-gnu
```

Use the installed host target for the host harness; `CARGO_TARGET_DIR` can
point to the root `target/host-tests` directory. The final application
format, check, build, Clippy and profiling Clippy checks passed. The reusable
host harness passed 8/8 tests offline with the Windows GNU target.

Preserve the `fat:rw:esp`, `ich9-ahci`, and `ide-hd`/`ahci.0` configuration.
Use only the virtual ESP and firmware files. Do not modify host EFI, BCD,
firmware entries, existing bootloaders or Secure Boot.

## Known limitations

- A returned EFI status is not proof of an OS boot. The Debian and Windows
  Server virtual guests reached their login prompts through Yugen. Windows
  10/11 and physical hardware remain unverified; see `TEST_REPORT_M5.md`.
- Candidate validation has a time-of-check/time-of-use race; the cooperative
  self marker is not a security boundary against modified binaries.
- Timing uses UEFI Timestamp or a TSC calibrated against the firmware RTC;
  an unreliable RTC, unstable TSC or VM migration can affect accuracy.
- Measured 16.8–18.7 FPS in sampled 1280×800 QEMU TCG profiling runs; the
  30 FPS pacing target is not guaranteed.
- Font glyph coverage and small-size rendering are limited; source font
  regeneration is not pinned to a reproducible revision.
- Very large graphics coordinates can overflow primitive arithmetic.
- Some visual and input scenarios may still require manual verification;
  follow the test report rather than assuming a pass.

The startup input buffer is reset after initialization to discard keystrokes
queued during firmware startup and discovery. See `docs/DECISIONS.md`.