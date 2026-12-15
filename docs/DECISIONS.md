## ADR-007: QEMU Virtual Storage Configuration

Decision:
Use an explicit AHCI controller with a writable
virtual FAT disk.

Configuration:
- if=none
- id=esp_disk
- file=fat:rw:esp
- ich9-ahci
- ide-hd
- bus=ahci.0

Reason:
The updated configuration successfully boots
Yugen Boot in QEMU on the Windows 11
development environment.

Status: Accepted

## ADR-007: QEMU Virtual FAT and AHCI Configuration

### Problem

QEMU failed to launch with the following error:

    Block node is read-only

### Suspected Root Cause

The virtual FAT disk was read-only while
the storage configuration required write access.

### Solution

- Enable writable virtual FAT using fat:rw:esp.
- Configure an explicit AHCI controller.
- Attach esp_disk to ahci.0.

### Verification

PROJECT FOUNDATION: SUCCESS was displayed.

### Safety

- Only the generated ESP directory is writable.
- Firmware CODE remains read-only.
- No physical disks are attached.
- Host boot configuration remains untouched.

### Status

Accepted and runtime verified by developer.

## ADR-008: Graphics Rendering Strategy

Decision:
Use UEFI Graphics Output Protocol with
a software back buffer.

Implementation:
- Vec<BltPixel> for frame storage.
- GOP BufferToVideo for presentation.
- Runtime screen resolution detection.
- Software rendering primitives.

Reason:
Avoid direct hardware framebuffer access
and simplify future animation development.

Limitations:
- No guaranteed vertical synchronization.
- No guaranteed frame rate.
- Software rendering may require optimization.

Status: Accepted

## ADR-009: Embedded Bitmap Font Rendering

Decision:
Generate bitmap glyph data during development
and embed it into the EFI executable.

Implementation:
- Noto Sans JP
- Python and Pillow
- Custom YGF1 binary format
- Rust bitmap font renderer
- Alpha blending

Reason:
Avoid runtime TrueType parsing inside UEFI.

Limitations:
- Limited glyph coverage
- No advanced text shaping
- Basic font scaling

Status: Accepted

## ADR-010: Responsive UI Layout

Decision:
Use a virtual design resolution of 640x360.

Reason:
Preserve UI proportions across different
GOP display resolutions.

Status: Accepted

## ADR-011: Input and UI State

Decision:
Separate keyboard polling, UI state,
and graphics rendering.

Implementation:
- input.rs
- ui.rs
- UiState
- Action enum

Reason:
Prepare the application for the future
animation and boot management modules.

Status: Accepted

## ADR-012: Event-based UI Redrawing

Decision:
Redraw the static interface only when
the UI state changes.

Reason:
Reduce unnecessary software rendering
before the animation engine is implemented.

Status: Accepted

