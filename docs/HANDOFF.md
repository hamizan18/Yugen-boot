# Development Handoff

## Active milestone

Milestone 3 — User Interface: completed for the documented QEMU acceptance
scope. Milestone 4 has not been started; see `TEST_REPORT_M3.md` for
evidence and remaining limitations.

## Environment and commands

Windows 11, PowerShell, Rust stable, `x86_64-unknown-uefi`, QEMU and EDK II.

```powershell
cargo fmt --check
cargo check --locked
cargo build --locked
cargo clippy --locked -- -D warnings
.\scripts\run.ps1
```

Preserve the `fat:rw:esp`, `ich9-ahci`, and `ide-hd`/`ahci.0` configuration.
Use only the virtual ESP and firmware files. Do not modify host EFI, BCD,
firmware entries, existing bootloaders or Secure Boot.

## Known limitations

- Entries and confirmation are simulated; no OS is loaded.
- Countdown uses the UEFI real-time clock, which can have one-second
  resolution or be adjusted. Slow rendering can delay the displayed update.
- Font glyph coverage and small-size rendering are limited; source font
  regeneration is not pinned to a reproducible revision.
- Very large graphics coordinates can overflow primitive arithmetic.
- Some visual and input scenarios may still require manual verification;
  follow the test report rather than assuming a pass.

The startup input buffer is reset after the first menu frame to discard
keystrokes queued on the startup screens. See `docs/DECISIONS.md`.