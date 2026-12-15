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

Keep keyboard polling separate from UI state and rendering. The menu and
confirmation screen are simulated; no boot entry is chainloaded.

## ADR-012: Event-Based Redrawing

Redraw the static UI on state changes rather than continuously. The visible
update waits until rendering returns.

Compile the application at optimization level 2 in the development profile;
the software renderer remains debuggable but spends less time drawing each
frame. Dependencies retain their normal development profile.

## ADR-013: Startup Input

Reset UEFI console input after presenting the initial menu. This discards
keys queued during the startup and regression-test screens rather than
letting them unexpectedly select or exit the menu.

## ADR-014: Countdown Clock

Use UEFI `GetTime` rather than counting polling delays or timer events. The
timer-event implementation was observed running behind wall time in QEMU,
although concurrent orphaned QEMU instances confounded that measurement.
Calendar time includes time spent rendering. Firmware clock resolution
and adjustments can affect accuracy; a backward adjustment does not decrease
the last observed time. A firmware clock error is reported rather than silently
using an inaccurate fallback. Navigation pauses the countdown; returning
from confirmation leaves it paused.
