# Milestone 5 — Boot Management Test Report

## State and scope

**M5 is in progress, not completed or ready for M6 deployment.** Fixture chainloads were followed by an actual Debian 12 virtual boot to the login prompt. `StartImage` returning success still means only that a child returned successfully, not that an OS booted. Real Windows boot and firmware lacking settings-indication support remain blocked. No commit, push or merge is implied.

PASS means only the stated host or isolated QEMU observation, not universal firmware or physical-hardware acceptance. Evidence paths below are local, ignored, ephemeral `target/` artifacts; a clean may remove them, and they are not committed proof. Filenames are relative to `target/boot-fixtures/` unless otherwise noted.

## Environment, commands and setup

- Windows 11 x64; Rust and Cargo 1.98.1, host `x86_64-pc-windows-gnu`, target `x86_64-unknown-uefi`, `uefi` 0.41.0. QEMU 11.1.0, q35, TCG, 512 MiB and EDK II firmware from the QEMU installation.
- Baseline `cargo build --locked` passed. Final application checks passed: `cargo fmt --check`, `cargo check --locked`, `cargo build --locked`, `cargo clippy --locked -- -D warnings`, and `cargo clippy --locked --features profiling -- -D warnings`.
- The reusable host harness passed eight tests without warnings using `CARGO_TARGET_DIR=target/m5-hosttests/target cargo test --offline --locked --manifest-path tests/host/Cargo.toml --target x86_64-pc-windows-gnu`. In addition to configuration and path tests, two tests cover the firmware indication bit and read errors. They exercise the decision logic on the host, not unsupported firmware in QEMU. An earlier MSVC-target attempt failed because that target was not installed; the GNU target passed. Fixture `rustc` builds used `-D warnings`.
- `.\scripts\run.ps1` launched the primary empty-menu run with its existing AHCI configuration; closing its window returned exit 0. `scripts/test-boot.ps1` builds and creates fresh isolated fixture directories using `scripts/prepare-boot-fixtures.ps1`. Scenarios include `Multi`, `Single`, `Empty`, `SelfCopy`, and `ShimPreferred`; `-ConfigText`, `-Profiling`, and `-HotplugTest` enable further isolated tests.
- The fixture script compiles A and B into separate FAT-directory volumes at the Windows loader path, writes per-volume markers, places deliberately invalid shim bytes on B, copies B as a GRUB-path fixture, and copies A as an explicit generic target. A returns SUCCESS; B deliberately returns LOAD_ERROR. The isolated runner copies Yugen into the virtual fallback path and copies firmware VARS per run. Firmware CODE is read-only, NIC disabled. Virtual disks, not physical disks, are attached. All test QEMU processes stopped normally.
- Config resides on the application's own volume at `\EFI\YUGEN\config.ini`, UTF-8 without BOM. Invalid, unreadable, missing, unknown-key, duplicate-key or oversized files fall back as a whole to safe defaults; maximum size is 16 KiB. Defaults include disabled countdown, 10-second timeout, 30 FPS cap, enabled firmware settings and disabled generic targets. Explicit generic `target=name|\EFI\vendor\file.efi` entries require `show_unknown_entries=true`; auto-selection of a generic target requires its exact displayed ID. IDs derive from device path and normalized file path and can change with virtual device topology.
- Real Linux test: official Debian 12 genericcloud amd64 image, build `20261209-2687`, from [Debian cloud images](https://cloud.debian.org/images/cloud/bookworm/latest/). Its SHA-512 was `b2d62a18c4b9101f7c554b23488933d8bd7dffcfc5c0da3126b541601381bab4cd63fd12c75b25dd1cd3fbbcc43a98f796815daedd8f0e73c96e504c047292ab`, matching Debian's published checksum before and after the run. QEMU used 1024 MiB, two virtual CPUs, copied VARS, a separate virtual AHCI ESP, a snapshot-backed virtio qcow2 disk and no network. Command: `.\scripts\test-real-linux.ps1 -ImagePath target/m5-real-linux/debian.qcow2 -MonitorPort 45511 -Headless`.
- The Debian serial log reached `multi-user.target` and a Debian login prompt. SSH failed to start in that guest; the cause was not investigated. No guest login or Windows boot was claimed.

## Acceptance results

The evidence column gives the most relevant observed artifact or host test. References to source behavior identify implementation scope, not a substitute for a physical test. All PASS rows are scoped as above.

| ID | Expected | Actual | Status | Evidence |
|---|---|---|---|---|
| M5-01 | Existing graphics engine remains functional | Empty and populated menus rendered in QEMU | PASS | `target/m5-primary-window.png`; `17bc4baaec234a7e93b621cb473b7de8/multi-menu.png` |
| M5-02 | Japanese and Latin typography remain functional | Existing interface typography rendered in the sampled menu | PASS | `target/m5-primary-window.png`; M3/M4 QEMU reports |
| M5-03 | Existing icons render correctly | Menu icons rendered in the sampled QEMU interface | PASS | `target/m5-primary-window.png`; M3/M4 QEMU reports |
| M5-04 | Milestone 4 animations remain functional | Ambient frames changed and transition was captured | PASS | `f41e5ebb91624e17bd3fe2ac5593c235/ambient-a.png`, `ambient-b.png`; `3d386e1c12724af3991c6bf6f1b37d2f/transition-mid.png` |
| M5-05 | Keyboard navigation remains responsive | Selection, wrap and scrolling worked in sampled runs | PASS | `2d7b08758aa94aef8e4b23ee97673c84/wrap.png` |
| M5-06 | AHCI configuration remains unchanged | Primary launcher ran with existing AHCI configuration | PASS | `.\scripts\run.ps1`; `target/m5-primary-window.png` |
| M5-07 | Accessible filesystem handles are discovered | Both isolated fixture volumes were found after firmware connection | PASS | `17bc4baaec234a7e93b621cb473b7de8/multi-menu.png` |
| M5-08 | EFI directories are inspected safely | Missing and malformed candidates did not prevent menu operation; host path bounds tests passed | PASS | `target/m5-primary-window.png`; `17bc4baaec234a7e93b621cb473b7de8/invalid-disabled.png`; host harness |
| M5-09 | Valid EFI targets are discovered | Windows-path and GRUB-path fixtures were discovered and executed | PASS | `6c285b1af37e4dc4a8e6667e78dae4f6/m5-boot-a.png`; `5bc25a218843445faf1f8d0665e43bb7/grub-fixture-return.png` |
| M5-10 | Missing targets are handled | Missing targets at discovery produced safe empty menu | PASS | `target/m5-primary-window.png` |
| M5-11 | Multiple virtual volumes are supported | Both volume fixtures were listed; B reported its device marker | PASS | `17bc4baaec234a7e93b621cb473b7de8/multi-menu.png`, `multi-child-b.png`, `debug.log` |
| M5-12 | Duplicate entries are prevented | Valid shim was preferred without a duplicate GRUB entry | PASS | `f41e5ebb91624e17bd3fe2ac5593c235/shim-menu.png`, `shim-last.png` |
| M5-13 | Self-chainloading is prevented | Tested modified-overlay cooperative self-copy was excluded | PASS | `90a296eca98f475faf36e83612918bf3/self-guard.png`; marker limitation below |
| M5-14 | Empty boot menu is handled safely | No bootable entries message and safe actions displayed | PASS | `target/m5-primary-window.png` |
| M5-15 | Default configuration works | Default tests passed; countdown defaults off | PASS | Eight-test host harness; `target/m5-primary-window.png` |
| M5-16 | Custom timeout works | Three-second automatic run reached fixture B; nominal five-second run reached its child | PASS | `679b41b9b0384e7a876b4b1dfba18b35/auto-result.png`; `91426e36125a44708fb094bb9c991b02/timing-probe.png`, `debug.log` |
| M5-17 | Configured default entry works | Configured displayed ID selected fixture A and returned SUCCESS | PASS | `1d1c2900162d49d0aec98dac12ae66cc/configured-default.png`, `debug.log` |
| M5-18 | Missing default entry is handled safely | No child ran after more than 15 seconds | PASS | `2d7b08758aa94aef8e4b23ee97673c84/missing-default.png`, empty `debug.log` |
| M5-19 | Invalid configuration is handled safely | Unknown key caused safe defaults and no automatic execution after 15 seconds | PASS | `4a99d25249fc42ababc5b716b4c8226a/single-malformed.png`, empty `debug.log`; host harness |
| M5-20 | Configuration size limits work | Oversized file rejected and countdown disabled | PASS | `c017d13343614b209a93a08fae1d2164/oversized.png`, empty `debug.log`; host harness |
| M5-21 | Valid EFI image loads successfully | Firmware loaded fixture A | PASS | `6c285b1af37e4dc4a8e6667e78dae4f6/m5-boot-a.png`, `debug.log` |
| M5-22 | Valid EFI image executes successfully | Fixture A executed and reported its volume marker | PASS | `6c285b1af37e4dc4a8e6667e78dae4f6/m5-boot-a.png`, `debug.log` |
| M5-23 | Child image can return successfully | Fixture A returned SUCCESS | PASS | `6c285b1af37e4dc4a8e6667e78dae4f6/debug.log` |
| M5-24 | Child image error is handled | Fixture B deliberately returned LOAD_ERROR; status was displayed | PASS | `17bc4baaec234a7e93b621cb473b7de8/multi-child-b.png`, `debug.log` |
| M5-25 | Invalid EFI image is rejected | Invalid shim displayed as invalid and was not executed | PASS | `17bc4baaec234a7e93b621cb473b7de8/invalid-disabled.png` |
| M5-26 | Missing image does not crash the application | After virtual USB removal, the stale target reported INVALID_PARAMETER and Enter returned to the menu | PASS | `99cad4f514e741f0b5cc8f42a9a61824/hotplug-before.png`, `hotplug-result.png`, `hotplug-recovery.png`; `device_del fixture_usb` |
| M5-27 | Boot failure returns to the menu | Deliberate fixture B error returned to menu | PASS | `679b41b9b0384e7a876b4b1dfba18b35/auto-return.png`, `debug.log` |
| M5-28 | Failed automatic boot does not cause an infinite retry loop | B returned LOAD_ERROR and no retry occurred after more than six seconds | PASS | `679b41b9b0384e7a876b4b1dfba18b35/auto-result.png`, `auto-return.png`, `debug.log` |
| M5-29 | Image execution preserves the correct device context | Fixtures A and B reported their respective volume markers | PASS | `6c285b1af37e4dc4a8e6667e78dae4f6/debug.log`; `17bc4baaec234a7e93b621cb473b7de8/debug.log` |
| M5-30 | Real Windows Boot Manager discovery | No authorized Windows virtual OS image available | BLOCKED | No real OS evidence |
| M5-31 | Real Windows Boot Manager chainloading | Not attempted without authorized virtual image | BLOCKED | No real OS evidence |
| M5-32 | Real Windows boot process verified | Not attempted; fixture SUCCESS is not a Windows boot | BLOCKED | No real OS evidence |
| M5-33 | Real Linux GRUB or shim discovery | Yugen listed the recognized Debian EFI loader from the official cloud image | PASS | `target/m5-linux-run/6155436bc23943c9badc171e4762dc44/linux-menu.png` |
| M5-34 | Real Linux bootloader chainloading | Selecting Debian transferred control to its loader and Linux boot sequence | PASS | `linux-menu.png`, `linux-after.png`, and `linux-serial.log` in the same run directory |
| M5-35 | Real Linux boot process verified | Debian reached `multi-user.target` and a login prompt; SSH failed to start | PASS | `target/m5-linux-run/6155436bc23943c9badc171e4762dc44/linux-login.png`, `linux-serial.log` |
| M5-36 | Dynamic boot menu renders correctly | Discovered entries and invalid candidate rendered | PASS | `17bc4baaec234a7e93b621cb473b7de8/multi-menu.png` |
| M5-37 | Variable boot entry counts are handled | Empty, single and multiple-entry cases rendered | PASS | `target/m5-primary-window.png`; `4a99d25249fc42ababc5b716b4c8226a/single-malformed.png`; `17bc4baaec234a7e93b621cb473b7de8/multi-menu.png` |
| M5-38 | Long boot entry names are handled | 70-character generic label clipped with ellipsis | PASS | `3d386e1c12724af3991c6bf6f1b37d2f/long-menu.png` |
| M5-39 | Selection highlight follows the selected target | Navigation and selection displayed for the exercised entries | PASS | `2d7b08758aa94aef8e4b23ee97673c84/wrap.png`; `5bc25a218843445faf1f8d0665e43bb7/generic-selected.png` |
| M5-40 | Countdown launches the configured valid default target | Configured automatic fixture B ran after three seconds | PASS | `679b41b9b0384e7a876b4b1dfba18b35/auto-result.png`, `debug.log` |
| M5-41 | Navigation pauses the countdown | No child ran after navigation and more than 12 seconds | PASS | `e7f8f0cd688c4062acc4dfaf4e05051f/pause-result.png`, empty `debug.log` |
| M5-42 | Boot transition animation works | Dimmed transition captured | PASS | `3d386e1c12724af3991c6bf6f1b37d2f/transition-mid.png` |
| M5-43 | Selected target remains consistent during transition | Selected generic target ran fixture A | PASS | `5bc25a218843445faf1f8d0665e43bb7/generic-selected.png`, `generic-return.png`, `debug.log` |
| M5-44 | Error screen renders correctly | Deliberate LOAD_ERROR result displayed | PASS | `17bc4baaec234a7e93b621cb473b7de8/multi-child-b.png` |
| M5-45 | Return-to-menu recovery works | Menu recovered after fixture error | PASS | `679b41b9b0384e7a876b4b1dfba18b35/auto-return.png` |
| M5-46 | Firmware settings support is detected correctly | Supported EDK II action was offered and reached setup | PASS | `17bc4baaec234a7e93b621cb473b7de8/firmware-selected.png`, `firmware-result.png` |
| M5-47 | Unsupported firmware settings are handled safely | Host tests reject absent support bit and read errors; firmware without indication support was unavailable for runtime verification | BLOCKED | Eight-test host harness; no unsupported-firmware runtime evidence |
| M5-48 | Firmware settings action works in QEMU where supported | Explicit virtual OsIndications reset reached EDK II setup | PASS | `17bc4baaec234a7e93b621cb473b7de8/firmware-selected.png`, `firmware-result.png` |
| M5-49 | Return-to-firmware action works | Explicit return action reached EDK II; Escape also returned | PASS | `2d7b08758aa94aef8e4b23ee97673c84/action-return.png`; `90a296eca98f475faf36e83612918bf3/return-firmware.png` |
| M5-50 | No physical disks are accessed | Only isolated virtual disks were attached in these runs | PASS | QEMU fixture setup |
| M5-51 | No host EFI files are modified | Runs used fresh virtual FAT directories, not host ESP | PASS | QEMU fixture setup |
| M5-52 | No host firmware settings are modified | Settings test used copied virtual VARS | PASS | Isolated QEMU firmware setup |
| M5-53 | No host BCD changes occur | No host BCD was accessed or modified in these runs | PASS | Isolated QEMU fixture setup |
| M5-54 | No unexpected panic or crash occurs | None observed in the exercised sequences; not a long-duration guarantee | PASS | Primary and fixture QEMU runs and logs |

## Bugs and limitations

- Initial fixture A/B testing revealed that firmware had not connected the second drive, so discovery missed it. A one-time firmware `ConnectController` step was added; the subsequent multi-volume capture and B marker demonstrate the fix in this VM.
- A deliberately invalid shim must not hide a valid GRUB candidate; the implementation checks candidates individually, and the invalid-shim/valid-GRUB fixture run demonstrates this case. Missing default IDs, malformed configuration and a returned automatic child likewise fail safely in the runs above.
- After a child returns, the FPS measurement clock is recreated; stale profiling counters and label must therefore be reset. The fix resets both. `056566ecabd649beacf0935f81874173/profiler-after-return.png` shows `FPS: measuring`, followed by `profiler-remeasured.png` showing `FPS: 30.0`; `debug.log` confirms fixture A returned. This is a virtual fixture observation, not an OS or physical-host result.
- Exact self, fallback path and byte-identical copies are guarded; the compiled cooperative marker also catches the tested modified-overlay copy. A maliciously modified binary can remove that marker, and indirect recursion is not comprehensively prevented. This is not a security boundary. Candidate validation and later loading also have an inherent time-of-check/time-of-use window.
- Normal discovery is read-only and does not scan or write `BootOrder`/`Boot####`; the firmware settings action explicitly sets `OsIndications` only after checking support and then resets. No `ExitBootServices` is issued by Yugen for child boot; firmware retains its own image validation. No signature enforcement or Secure Boot test, host hardware test, or universal firmware claim is made.
- The 29.9–30.0 FPS overlay is one 1280×800 QEMU sample with a 30 FPS cap, not a controlled benchmark or 60 FPS guarantee. M4 documented 16.8–18.7 FPS in earlier runs and firmware-clock/TSC calibration limitations. The 4.67-second observation includes frame-detection overhead and clock calibration uncertainty; it does not establish countdown precision.

## Isolated manual follow-up

Use only authorized, disposable VM disk images and copies of virtual firmware VARS. Never attach a host ESP, physical disk, BCD store or host firmware device; never modify a FAT directory while QEMU is running. Keep the VM network disabled. Record the exact VM configuration and external evidence; do not label fixture execution as OS boot.

1. **M5-26 reproduction:** Run `.\scripts\test-boot.ps1 -Headless -MonitorPort 45505 -HotplugTest`, connect a local QEMU monitor client to `127.0.0.1:45505`, wait for the Linux fixture on the second virtual volume, then issue `device_del fixture_usb`. Select the stale entry and verify the error screen and menu recovery. Do not modify the backing FAT directories while the VM runs.
2. **M5-30–32:** Obtain an authorized disposable Windows UEFI VM disk image with its own virtual ESP. Attach it alongside a separate Yugen virtual boot disk and a fresh copy of VARS. Boot Yugen, record discovery and the selected Windows path, launch it, and record both Windows Boot Manager and an unmistakable successful Windows OS boot. Shut down the VM normally; retain only authorized evidence. A fixture at the same pathname does not satisfy this test.
   Microsoft's [Windows 11 Enterprise evaluation](https://www.microsoft.com/en-us/evalcenter/evaluate-windows-11-enterprise) requires registration and a Microsoft account. No credentials were used or license accepted during this audit.
3. **M5-33–35 reproduction:** Download the official Debian genericcloud qcow2 into `target/m5-real-linux/`, verify its SHA-512 against Debian's published checksum, then run `.\scripts\test-real-linux.ps1 -ImagePath target/m5-real-linux/debian.qcow2`. Select the detected Debian entry and capture the login prompt and serial log. Use only a disposable virtual image; the script uses QEMU snapshot mode.
4. **M5-47:** Obtain a compatible virtual firmware build that does not advertise the boot-to-firmware-UI indication in `OsIndicationsSupported`; verify that property inside the isolated VM first. Boot Yugen with fresh copied virtual VARS, inspect and invoke the firmware-settings action if offered, and record the unsupported behavior and continued availability of the separate return action. Do not alter host firmware settings. If no such firmware is available, keep this case blocked rather than extrapolating from EDK II.

Completion requires the blocked scenarios and their evidence to be resolved, along with review of the stated hardware, timing and security limitations.
