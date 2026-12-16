# Architecture Decisions

## ADR-007: QEMU Virtual FAT and AHCI

Use the directory-backed `fat:rw:esp` disk with `ich9-ahci` and `ide-hd`
on `ahci.0`. Firmware CODE is read-only and firmware VARS is a local file.
This is the existing developer-verified configuration; do not attach physical
disks or change the host boot configuration.

## ADR-008: Graphics Rendering

Use UEFI GOP with a `Vec<BltPixel>` software back buffer and
buffer-to-video BLT. This avoids direct framebuffer access, but does not
guarantee vertical synchronization or frame rate.

## ADR-009: Embedded Bitmap Font

Generate a limited Noto Sans JP bitmap subset in YGF1 format with Pillow and
embed it in the EFI binary. This avoids a runtime TrueType parser; glyph
coverage, shaping and scaling are limited.

## ADR-010: UI Layout

Scale and center a 640×360 virtual design to the GOP resolution.

## ADR-011: Input and UI State

Keep keyboard polling separate from UI state and rendering. M3 used simulated
entries; M5 replaces them with discovered entries and firmware actions.

## ADR-012: Redrawing Strategy

M3 redrew only on state changes. M4 continuously redraws animated layers
at a 30 FPS pacing target and caches the static sky. The application package
uses development optimization level 2; dependencies retain their normal
development profile. GOP, blending and TCG performance remain variable.

## ADR-013: Startup Input

Reset UEFI console input after startup initialization. This discards keys queued
during firmware startup and discovery rather than unexpectedly selecting or
exiting the menu. The old test pattern is opt-in via `graphics-test`.

## ADR-014: Countdown Clock

M3 used UEFI `GetTime`. M4 uses the higher-resolution UEFI Timestamp
protocol where available, otherwise an x86 TSC calibrated against the
firmware RTC. Calibration is bounded; an unusable time source returns an
error. TSC stability and RTC resolution can affect accuracy. Navigation
pauses the countdown; returning from confirmation leaves it paused.

## ADR-015: Filesystem Discovery and Image Handoff

Discover only firmware-exposed SimpleFS volumes and recognized paths, plus
explicit opt-in generic paths; do not scan or rewrite BootOrder/Boot####
variables. Identify entries by a checked device-path/file-path hash and hand
the full path to firmware LoadImage/StartImage. Prechecks and cooperative
self-recursion guards reduce accidents but do not replace firmware security
or eliminate races. Debian 12 and Windows Server 2025 Evaluation reached their
login prompts through Yugen in isolated QEMU; Windows 10/11 remain unverified.

## ADR-016: Safe Configuration and Firmware Actions

Read the optional configuration from the loaded image's volume; reject the
entire file on errors and disable automatic countdown by default. Firmware
settings are requested only by explicit selection and only when supported;
this writes OsIndications and resets the virtual machine in testing. Returning
to firmware is a separate action. Never use host firmware for development.

## ADR-017: M5 Closure Boundary

The owner accepts M5 as complete within the documented isolated-QEMU
acceptance scope. M6 may be planned for Windows 10/11, physical firmware,
Secure Boot, installation and recovery compatibility. No physical deployment is
approved by this decision. Preserve the historical results and evidence
limitations in `MILESTONE_5_CLOSURE.md`; defer outstanding work in `BACKLOG.md`.

## ADR-018: Release Packaging Boundary

Build a local locked release with rust-lld `/Brepro` and `/debug:none`, record
the toolchain, revision and dirty status, and include checksums and available
dependency notices. Two independent builds matched on the test machine; this is
not a hermetic or cross-machine reproducibility guarantee. No project license
has been selected, and the unsigned package is for isolated VM review only.
Neither public distribution nor physical installation is authorized.
