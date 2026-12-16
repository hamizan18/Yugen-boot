# Configuration

Yugen reads `\EFI\YUGEN\config.ini` from the same firmware filesystem volume that loaded Yugen, not from an arbitrary discovered volume. It is optional and read-only. Use only isolated virtual media for development; never change a host EFI partition. The file is UTF-8 without BOM, at most 16 KiB, with one `key=value` per line. Whitespace around keys and values is trimmed; blank lines and lines beginning with `#` are ignored. Values and keys are case-sensitive. Booleans are exactly `true` or `false`; numbers are decimal digits.

Missing, unreadable, oversized, malformed, unknown-key, invalid-value or duplicate non-`target` key files are discarded **in their entirety** and safe defaults used. Repeated `target` is permitted, but duplicate paths ignoring case are invalid. Do not rely on a partial configuration being applied.

| Key | Default | Accepted values and behavior |
| --- | --- | --- |
| `timeout_seconds` | `10` | Integer 1–300; used only when countdown is enabled. |
| `countdown_enabled` | `false` | `true` or `false`; default never automatically starts an image. |
| `default_entry` | `auto` | `auto` selects the first valid recognized Windows/Linux entry in stable-ID order. Otherwise use the exact 32-digit uppercase ID displayed when the desired image is selected. A missing ID pauses automatic boot. Generic targets require their explicit ID for automatic selection. |
| `animations` | `true` | `true` or `false`. |
| `animation_quality` | `high` | `high` (up to 512×320 scene) or `low` (up to 320×200). |
| `fps_limit` | `30` | Integer 1–144; pacing limit, not a frame-rate guarantee. |
| `show_firmware_settings` | `true` | Show settings action only if firmware also reports support. |
| `show_unknown_entries` | `false` | Enable discovery of explicitly configured generic targets, not a general disk scan. |
| `target` | none | Up to 32 `name|path` entries. |

The parser accepts other nonempty, non-control default-entry strings, but only an exact displayed ID can match an image. IDs depend on firmware device paths and can change when virtual topology changes. Navigation pauses the countdown; image return or failure does not retry automatically.

A target name is 1–80 printable ASCII bytes, excluding `|`. Its path is at most 255 ASCII bytes, absolute with backslashes, starts with `\EFI\`, and ends in `.efi`. Empty components, traversal, ambiguous FAT short-name aliases (`~`), trailing dots/spaces, and forbidden FAT characters are rejected. The fallback `\EFI\BOOT\BOOTX64.EFI` is excluded. Targets are checked on every accessible volume and remain subject to image validation and recursion guards.

## Safe example

```ini
# Defaults; no automatic boot
countdown_enabled=false
timeout_seconds=10
default_entry=auto
animations=true
animation_quality=high
fps_limit=30
show_firmware_settings=true
show_unknown_entries=false
```

## Isolated fixture example

The following opts in to a generic fixture and a countdown. It is for the fresh virtual media created by the test script only; the generic image is not an operating system. Select the generic entry and copy its displayed ID into `default_entry` in a separate run if automatic selection of that entry is needed. IDs can change with topology; a missing ID will not automatically boot another entry.

```powershell
$config = @'
countdown_enabled=true
timeout_seconds=10
default_entry=auto
show_unknown_entries=true
target=Test fixture|\EFI\TOOLS\test.efi
'@
.\scripts\test-boot.ps1 -Scenario Multi -ConfigText $config
```

`auto` selects a recognized valid Windows/Linux-labelled fixture, not the generic target. Close QEMU before modifying any virtual FAT directory; never edit it while the VM is running. Firmware settings selection writes virtual `OsIndications` and resets the VM; see [Boot Management](BOOT_MANAGEMENT.md).
