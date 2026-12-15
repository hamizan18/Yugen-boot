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

