# Milestone 4 — Animation Engine Test Report

## Environment and baseline

- Windows 11 x64; Rust `1.98.1`, Cargo `1.98.1`; `x86_64-unknown-uefi`; `uefi` 0.41.0.
- QEMU 11.1.0, q35, TCG, 512 MiB, EDK II/OVMF. The primary test used 1280×800 GOP; an additional standard VGA run used 800×600.
- M1 and M2 completion are recorded in `PROGRESS.md` as developer-reported earlier verification. M3's documented QEMU acceptance and its limitations are in `TEST_REPORT_M3.md`; the baseline `cargo build --locked` passed before M4 edits.
- `scripts/run.ps1` was used to launch the project with its unchanged AHCI configuration. Separate, isolated monitor-enabled runs used the same virtual FAT/AHCI devices and copies of firmware VARS; an alternate-resolution run used a standard VGA device with 800×600 EDID. The test VMs were explicitly stopped after capture. Stopping the GUI VM externally causes the script to report a nonzero QEMU exit; it is not evidence of an application crash.
- All disk attachments were local virtual ESP directories or firmware files. No physical disk, host EFI partition, BCD, real firmware entry, Secure Boot setting or existing bootloader was modified.

## Static validation

`cargo fmt --check`, `cargo check --locked`, `cargo build --locked`, and `cargo clippy --locked -- -D warnings` passed on the final source. `cargo clippy --locked --features profiling -- -D warnings` also passed. Standalone `rustc --test src/animation.rs` ran two passing easing/clamping tests; `rustc --test src/clock.rs` ran one passing calendar rollover test. These host tests do not replace UEFI runtime testing.

## Acceptance results

PASS describes the observed QEMU scenario only, not all physical firmware. PNG evidence under `target/` is local and ignored by Git; cleaning the build directory removes it.

| ID | Expected | Actual and evidence | Status |
|---|---|---|---|
| M4-01 | Preserve M3 behavior | Test pattern, menu, fonts/icons, selection, timeout, return and firmware exit observed; M3 remains demo-only | PASS |
| M4-02 | Intro | Landscape, moon, title and staggered menu appeared in order in `m4final-boot-096.png`, `-098.png`, `-100.png`, `-104.png`; Enter skipped intro without selecting (`m4extra-skip-menu.png`) | PASS |
| M4-03 | Fade-in | Dark-to-landscape/UI reveal observed in successive boot captures | PASS |
| M4-04 | Floating particles | Particle positions differ across `m4final-ambient-00.png` through `-06.png` | PASS |
| M4-05 | Mountain parallax | Layer silhouettes shift across successive ambient frames; profiles remain filled to the edges | PASS |
| M4-06 | Moon pulsation | Center color varied across ambient captures, e.g. RGB `(43,57,43)` and `(45,60,45)`; outline also changes | PASS |
| M4-07 | Smooth selection | Bar top positions were 300, 328, 364, 380, 384, 390, 393 and 394 pixels in successive 1280×800 captures | PASS |
| M4-08 | Rapid input | Down/Up/Down/Up preserved valid Kali selection; a one-second held Enter returned to menu without immediately reconfirming | PASS |
| M4-09 | Countdown updates | `m4final-countdown-three.png` and `-six.png` show decreasing seconds and bar; default loading appeared automatically | PASS |
| M4-10 | Navigation pauses countdown | `m4live-paused-before.png` and `m4live-paused-after.png` show unchanged progress after 12 seconds | PASS |
| M4-11 | Progress bar animates | Twenty sampled widths decreased from 321 to 202 pixels in 3.32 seconds, `m4extra-bar-*.png` | PASS |
| M4-12 | Confirmation transition | Fade-out and demo loading were captured in `m4final-transition-*.png` and `m4final-spinner-00.png` | PASS |
| M4-13 | Fade-out | `m4final-transition-04.png` shows the dimmed menu during selection | PASS |
| M4-14 | Animated spinner | Spinner crop differs between `m4final-spinner-00.png` and `-03.png` | PASS |
| M4-15 | Correct selected entry | Kali remained selected after rapid keys and appeared on the loading screen | PASS |
| M4-16 | Return to menu | Enter returned to paused Kali menu, `m4final-returned.png` | PASS |
| M4-17 | Escape to firmware | EDK II menu observed, `m4final-firmware.png` | PASS |
| M4-18 | No unexpected panic/crash | No crash observed during exercised sequences; no long-duration or physical-hardware guarantee | PASS |
| M4-19 | Responsive animation | Input, moving background and subsequent transition/return observed while continuously rendering | PASS |
| M4-20 | No obvious clipping/gaps | No obvious blank landscape edges in sampled 1280×800 ambient frames or 800×600 menu/loading captures | PASS |
| M4-21 | Multiple resolutions | Final 1280×800 and 800×600 GOP menu/loading/return tested; `m4final-small-*.png` | PASS |
| M4-22 | Timing verified | Default loading detected 11.17 s after the first fully bright menu frame; this includes the tail of intro, selection transition, capture/poll overhead and clock calibration uncertainty | PASS |
| M4-23 | Performance measured | Optional FPS overlay measured 16.8–18.7 FPS in sampled 1280×800 TCG runs with a 30 FPS cap; see below | PASS |
| M4-24 | AHCI preserved | `scripts/run.ps1` retains `fat:rw:esp`, `ich9-ahci` and `ide-hd` on `ahci.0` | PASS |
| M4-25 | No physical bootloader modification | Reviewed and executed launcher/monitor commands use only virtual files and no physical disk | PASS |

## Performance and bugs fixed during verification

The optional `profiling` feature counts completed presentations over measured intervals of at least three seconds and shows the result on screen. It adds an overlay and occasional formatting overhead. One full-resolution-scene run showed **5.9 FPS** (`m4profile-fps-a.png`). After moving the animated scene to a bounded 512×320 buffer and scaling it to GOP while drawing UI text at native resolution, sampled runs showed **16.8–18.7 FPS** (`m4refined-return.png`, `m4refined-fps-a.png`). These are different runs, not a controlled benchmark, and do not establish 60 FPS. A separate monitor experiment captured 17 distinct full-screen images in 20 samples over 2.80 s; capture throughput is not the application's FPS.

- The initial transition overlaid the loading text on the still-visible menu. The transition was split into menu fade-out followed by loading fade-in; revised transition frames no longer require both screens to occupy the same space at once.
- On slow frames the original interpolation could clamp immediately to its target, making the highlight jump. A delta-dependent blend now retains intermediate positions; the final captured bar positions above demonstrate movement.
- Repeated Enter events could otherwise trigger an unintended next action. Confirmation now requires a 250 ms quiet interval; this is a debounce, not reliable key-release detection on every firmware.
- Several QEMU test processes left from the earlier audit were found competing for host resources. Only audit-owned instances were stopped before isolated timing/performance runs.

## Remaining limitations

- QEMU TCG measured below the 30 FPS pacing target on this host. Actual hardware/firmware and other resolutions can behave differently; no 60 FPS claim is made. The scene-resolution cap trades landscape edge sharpness for throughput; UI text stays at GOP resolution.
- The UEFI Timestamp protocol is optional. The TSC fallback requires calibration against the firmware RTC and assumes a stable synchronized counter. RTC accuracy, CPU frequency behavior, VM migration and scheduling can affect timing; unsupported or invalid timing reports an error. Real hardware was not tested.
- Basic UEFI keyboard input has no key-release event; unusually spaced firmware repeats may still be treated as distinct Enter presses. Other resolutions and very small glyphs need additional visual checks.
- Entries, loading and firmware icon are demonstrations only. No OS discovery, chainloading or firmware settings launch is implemented. M5 and deployment remain out of scope.

## Readiness

All listed M4 functional acceptance scenarios were observed in the tested QEMU configurations, with the timing and performance limits above. Milestone 4 is complete for this documented virtual test scope and ready for user review; no M5 implementation or deployment was started.
