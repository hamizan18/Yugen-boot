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
documented QEMU acceptance scope. M5 is in progress: discovery and
chainloading have been exercised with isolated EFI fixtures, not actual
Windows or Linux boots. Unsupported firmware behavior remains unverified.
Deployment is not ready. See `BOOT_MANAGEMENT.md` and `CONFIGURATION.md`.