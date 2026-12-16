# Project Specification

Project Name
Yugen Boot (幽玄)
Objective
Develop a standalone animated UEFI boot manager
with a Japanese minimalist interface.
Target Platform
- Architecture: x86_64
- Firmware: UEFI
- Development OS: Windows 11
- Testing: QEMU + EDK II / OVMF
Visual Requirements
- Dark forest background
- Sage green accent color
- Japanese typography
- Layered mountain landscape
- Minimal OS selection menu
Animation Requirements
- Fade-in and fade-out
- Floating particles
- Parallax background
- Pulsating circles
- Smooth selection transition
- Animated countdown
- Boot transition
- Loading spinner
Functional Requirements
- Keyboard navigation
- Operating system discovery
- Windows Boot Manager chainloading
- Linux GRUB chainloading
- Configurable timeout and default entry
- Configurable animation quality and frame limit
- Theme configuration remains a future requirement
Safety Requirements
- Never overwrite existing bootloaders.
- Never modify host EFI during development.
- Test every milestone in QEMU.
- Preserve Windows and Linux boot entries.
- Never disable Secure Boot automatically.
Non-goals
- Developing a new operating system.
- Replacing the Windows kernel.
- Replacing the Linux kernel.
- Installing on physical hardware during development.

## Implementation status

M1–M2 were previously reported by the developer; M3–M4 passed their
documented QEMU acceptance scope. M5 acceptance is complete within isolated
QEMU: Debian 12 and Windows Server 2025 Evaluation reached their login prompts,
and native unsupported firmware was tested. Windows 10/11 and physical
deployment remain unverified. See `BOOT_MANAGEMENT.md` and `CONFIGURATION.md`.

M6 is ready for planning and compatibility preparation, not implementation or
physical deployment approval. See `MILESTONE_5_CLOSURE.md` and `BACKLOG.md`.