<CodeBlock language="markdown" editable>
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
- Configurable timeout
- Configurable default operating system
- Theme configuration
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
  </CodeBlock>