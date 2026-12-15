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