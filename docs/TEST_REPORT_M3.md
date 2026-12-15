# Milestone 3 — Audit and Verification Report

## Environment and scope

- Windows 11 x64, Rust `1.98.1`, Cargo `1.98.1`, target `x86_64-unknown-uefi`.
- QEMU `11.1.0` with EDK II `edk2-stable202408-prebuilt.qemu.org`, q35, TCG, 512 MiB, 1280×800 GOP.
- The existing `scripts/run.ps1` was executed and displayed the application; the harness later timed out while QEMU remained open. Its AHCI arguments were not changed.
- To automate keys and capture unoccluded guest frames, a second QEMU instance used the same machine, virtual FAT/AHCI and display settings, plus a localhost monitor and headless display. It used a copy of the firmware VARS file and only the repository's virtual `esp` directory. Screenshots below are under ignored `target/` and are local, not committed artifacts.
- No physical disks, host EFI partition, BCD or real firmware entries were accessed for testing.

## Commands and static results

After the final code changes, `cargo fmt --check`, `cargo build --locked` and `cargo clippy --locked -- -D warnings` exited 0; `cargo check --locked` passed on retry after an initial compiler metadata-stub error. `rustc --test src/clock.rs -o target/clock-tests.exe` followed by `target/clock-tests.exe` passed its calendar rollover test. The existing PowerShell launcher also previously ran its own successful `cargo build` before starting QEMU. The monitor used `screendump`, `sendkey`, and `system_reset` against the isolated guest. Python/Pillow converted guest PPM screenshots to PNG.

The embedded YGF1 asset was parsed independently: magic `YGF1`, base size 48, line height 70, 106 glyphs, exactly 108808 bytes consumed. All non-ASCII characters used by the UI have nonempty glyph bitmaps. This does not establish general Unicode coverage.

## Acceptance results

PASS means the stated observation was made in this environment, not across all hardware or resolutions. Evidence files may disappear when `target/` is cleaned.

| ID | Expected | Actual and evidence | Status |
|---|---|---|---|
| M3-01 | Application launches | Menu displayed, `target/verify-startup.png` | PASS |
| M3-02 | Graphics regression pattern | RGB bars, shapes and lines displayed, `target/m3-auto.png` (filename predates classification) | PASS |
| M3-03 | Japanese landscape | Moon, layered mountains and particles visible in `verify-startup.png` | PASS |
| M3-04 | Latin text | Labels and footer legible in `verify-startup.png` | PASS |
| M3-05 | Japanese characters | 幽玄 and 起動 visible in `verify-startup.png`; 接続 in `verify-confirmed.png` | PASS |
| M3-06 | Windows icon | Four panes visible in menu | PASS |
| M3-07 | Linux icon | Implemented stylized triangular Linux entry icon visible in menu and confirmation; it is not a Tux logo | PASS |
| M3-08 | Firmware icon | Chip visible in menu | PASS |
| M3-09 | Layout aligned | Centered menu and text with no obvious clipping at 1280×800, `verify-startup.png`; other modes not checked | PASS |
| M3-10 | Up navigation | Up from Windows selected firmware, `verify-wrap-up.png` | PASS |
| M3-11 | Down navigation | Down from Windows selected Linux, `verify-down.png` | PASS |
| M3-12 | Wrap-around | Up from first to last and Down from last to first, `verify-wrap-up.png` and `verify-wrap-down.png` | PASS |
| M3-13 | Selection highlight | Sage highlight follows selected entry in navigation screenshots | PASS |
| M3-14 | Countdown updates | Display changed from 07 to 04 seconds and bar shortened, `target/progression-three.png`, `target/progression-six.png` | PASS |
| M3-15 | Navigation pauses countdown | Down sent while countdown active; selection and bar unchanged after 12 seconds, `target/pause-selected.png`, `target/pause-after-12s.png` | PASS |
| M3-16 | Expiry confirms default | Isolated final run displayed Windows confirmation 9.49 seconds after menu detection, `target/opt-expired.png`; firmware clock resolution and measurement add uncertainty | PASS |
| M3-17 | Enter displays confirmation | Linux confirmation, `verify-confirmed.png` | PASS |
| M3-18 | Enter returns to menu | Linux selected again, `verify-returned.png` | PASS |
| M3-19 | Escape returns to firmware | EDK II menu, `verify-firmware.png` | PASS |
| M3-20 | No unexpected crash | No crash observed during the exercised startup, navigation, confirmation and exit sequence; not a long-duration stability guarantee | PASS |
| M3-21 | AHCI configuration unchanged | `scripts/run.ps1` retains `fat:rw:esp`, `ich9-ahci`, and `ide-hd` on `ahci.0`; runtime used these arguments | PASS |

## Findings and fixes

- **Startup key queue:** Enter sent during the graphics pattern could be read after the menu appeared and immediately confirm an entry. The startup delay did not clear pending UEFI console input. `src/main.rs` now resets console input after presenting the first menu frame. In the post-fix monitor run, Enter was sent during the pattern; the default menu appeared instead of confirmation (`verify-startup.png`), and subsequent navigation and confirmation worked.
- **Countdown ran slowly:** The original loop subtracted 50 ms per poll without counting drawing time. One-shot UEFI timer events improved the result but the visible countdown still ran late in instrumented QEMU runs. The final implementation uses UEFI `GetTime` elapsed calendar time, including time spent drawing; the development profile optimizes application code. Five orphaned audit QEMU processes were also found competing for host resources and stopped before the final run, so the individual effects of the code and environment changes were not isolated. With one QEMU instance, default confirmation was observed 9.49 seconds after initial menu detection for the nominal 10-second countdown. The firmware clock can have one-second resolution.
- **Inconsistent documentation:** Earlier progress and architecture files contained duplicate, contradictory milestone states and unrelated pasted documents. They have been reconciled with the observed evidence; older claims are attributed to the developer rather than presented as results of this audit.
- **Font regeneration instructions:** The untracked source TTF is required but was not mentioned. README now provides its source and notes that the original source revision and Pillow version are not recorded.

## Remaining limitations and risks

- `GetTime` is a wall clock, not a monotonic clock. A forward adjustment can advance the countdown; a backward adjustment freezes it until the clock catches up. Firmware errors are reported. Limited clock resolution and rendering can shift the visible timeout.
- Only 1280×800 was visually checked. Very small modes may make thin glyphs disappear because scaled dimensions are truncated; other aspect ratios and small displays need manual verification.
- The firmware confirmation icon draws its center with a solid dark color over the landscape; appearance on a nonuniform background should be reviewed. Held-key repeat behavior and extreme graphics coordinates have not been runtime tested. Primitive arithmetic can overflow at extreme coordinates.
- Font subset is finite; absent glyphs fall back to `?`. The embedded asset is assumed trusted by its parser and malformed asset data can panic. Font source revision is unknown.
- QEMU/EDK II tests do not prove behavior on physical firmware. OS entries are demos; no chainloading exists. No Milestone 4 work was performed.

## Manual follow-up

For independent verification, run `.\scripts\run.ps1` in PowerShell, click the QEMU window, and measure the countdown from the first menu frame to Windows confirmation. Restart the guest and use Up/Down, Enter twice and Escape to repeat navigation and exit. Test supported alternative GOP resolutions and inspect Japanese text, thin punctuation, panel alignment and the UEFI Settings confirmation icon; record resolution and screenshots. Do not attach a physical disk or modify host boot settings.

## Readiness

Milestone 3 is **COMPLETED for the documented QEMU acceptance scope**: all 21 functional checks were observed passing and the final isolated countdown measurement was 9.49 seconds. The project is ready for Milestone 4 planning, subject to the limitations above. No Milestone 4 implementation was started.
