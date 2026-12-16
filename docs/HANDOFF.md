# Development Handoff

## Active milestone

Milestone 5 — Boot Management: **in progress**, not complete or deployment
ready. An official Debian 12 virtual image reached its login prompt through
Yugen; real Windows and unsupported-firmware cases remain unverified. See
`TEST_REPORT_M5.md`, `BOOT_MANAGEMENT.md` and `CONFIGURATION.md`.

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

- A returned EFI status is not proof of an OS boot. Debian was observed to reach
  its login prompt; actual Windows and unsupported firmware remain untested.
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