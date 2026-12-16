# Boot Management

M5 acceptance is **complete within the documented isolated-QEMU scope**. Debian 12 and Windows Server 2025 Evaluation reached their login prompts through Yugen, and native U-Boot was tested without firmware-settings support. Windows 10/11 and physical deployment remain unverified. No host hardware, Secure Boot enforcement, host ESP, host BCD or physical firmware testing was performed.

## Discovery

UEFI exposes accessible filesystems through Simple File System (SimpleFS) handles; these need not correspond one-to-one with physical disks or Windows drive letters. Yugen asks firmware to connect controllers once, then scans connected, openable SimpleFS volumes read-only. It does not rescan each frame or inspect or change BootOrder/Boot#### variables. Inaccessible volumes may be skipped; a discovery failure is displayed, and an empty result says `NO BOOTABLE ENTRIES FOUND`.

On each volume Yugen checks `\EFI\Microsoft\Boot\bootmgfw.efi` and enumerates vendor directories under `\EFI` for `shimx64.efi` and `grubx64.efi`. A valid shim takes precedence; an invalid shim does not hide a valid GRUB. Explicit generic targets are checked on all connected volumes only when enabled in configuration. This is not an exhaustive search for all bootloaders or operating systems.

Candidates are prechecked as x86_64 PE32+ EFI applications. Invalid candidates appear as `[INVALID]` and cannot be started. Duplicate labels receive visible `[1]`, `[2]` prefixes. The selected image's 32-digit uppercase ID is displayed in the UI: it is a 128-bit FNV-derived identifier of the volume device path and normalized file path, not a label or content hash. It remains stable only while those paths remain stable; changed VM topology can change it. Detected ID collisions fail closed. See [Configuration](CONFIGURATION.md) for selecting an ID.

## Handoff and status

Yugen constructs a full device-and-file path and calls firmware `LoadImage` and `StartImage`. It releases exclusive graphics and timer protocols before handoff, then reacquires them and restores the clock if control returns. It does not call `ExitBootServices` itself or bypass firmware signature policy. A load failure means the child did not start; a StartImage return status describes the returned child. In particular, `SUCCESS` means the child returned successfully, **not** that Windows or Linux booted. On return or failure the menu displays status and does not automatically retry.

The exact running image, fallback `\EFI\BOOT\BOOTX64.EFI`, byte-identical copies, and images containing a cooperative Yugen marker are excluded. The marker also catches ordinary altered-overlay copies, but can be deliberately removed and cannot prevent every indirect recursion. It is not a security boundary. Files may change between checking and loading (TOCTOU); PE prechecks do not authenticate code. Firmware policy remains authoritative.

## Firmware actions

Escape and `Return to Firmware` return from the application. `UEFI Settings` is separate: when enabled and `OsIndicationsSupported` advertises support, explicit selection sets the boot-to-firmware-UI bit in `OsIndications` and performs a cold reset. This writes a firmware variable; it was tested only with copied virtual VARS. On native U-Boot without support, the settings action was hidden and return to firmware worked. Discovery alone writes no firmware variables.

## Isolated manual testing

Use Windows PowerShell, Rust with `x86_64-unknown-uefi`, QEMU and its EDK II firmware files. Never attach a host ESP, physical disk, host firmware variable store, or modify BCD, firmware entries or Secure Boot. The fixture script builds the application and children, creates fresh virtual FAT directories and copies virtual firmware VARS under `target/boot-fixtures`; firmware CODE is read-only. Do not modify a directory-backed virtual FAT while QEMU is running.

```powershell
.\scripts\test-boot.ps1 -Scenario Multi
.\scripts\test-boot.ps1 -Scenario Empty
.\scripts\test-boot.ps1 -Scenario SelfCopy
.\scripts\test-boot.ps1 -Scenario ShimPreferred
```

Close each VM before starting or changing its media. In Multi, inspect duplicate Windows-labelled fixtures, the invalid shim and valid GRUB fixture; select each valid entry and check its returned status and the run's `debug.log`. The labels represent fixture copies, not installed operating systems. Empty shows no bootable entries; SelfCopy exercises the cooperative self guard; ShimPreferred exercises shim preference. Test settings only in the isolated VM and expect a virtual reset into firmware when supported. Test countdown via `-ConfigText` as described in [Configuration](CONFIGURATION.md); navigate to pause it and check that returned images do not retry.

Observed isolated runs covered multi-volume fixture success and deliberate error returns, invalid images, shim preference, configured IDs, countdown safety, generic targets, self-copy, virtual USB removal and supported and unsupported firmware-settings cases. Debian 12 and Windows Server 2025 Evaluation reached their login prompts through Yugen; the Windows test used a separate virtual disk and snapshot. A nominal five-second countdown was observed at 4.67 seconds from the first detected menu frame, not a precision benchmark. Windows 10/11 and physical deployment remain unverified. See `TEST_REPORT_M5.md` for evidence and limits.
