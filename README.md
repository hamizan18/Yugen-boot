<CodeBlock language="markdown" editable>
# Yugen Boot (幽玄)


An animated UEFI boot manager inspired by
Japanese minimalist aesthetics and cinematic
anime interfaces.
Development Environment
- Windows 11
- Rust
- QEMU
- EDK II / OVMF
- PowerShell
Requirements
- Rust stable
- x86_64-unknown-uefi target
- QEMU with compatible UEFI firmware
- Git
Build
cargo build
Run
.\scripts\run.ps1
Development Roadmap
1. Project Foundation
2. Graphics Engine
3. User Interface
4. Animation Engine
5. Boot Management
6. Deployment
Safety
This project is experimental.

Use QEMU for development and testing.
Do not install it on physical hardware
until the deployment milestone.
</CodeBlock>

## Current Features

- Standalone UEFI application
- QEMU-based development environment
- Software graphics engine
- Software back buffer
- RGB color system
- Graphics primitives
- Japanese minimalist background
- Embedded bitmap font renderer
- Latin and Japanese typography
- Alpha blending
- Responsive menu layout
- Procedural operating system icons
- Keyboard navigation
- Selection confirmation
- Simulated boot countdown

## Font Assets

Yugen Boot uses Noto Sans JP under the
SIL Open Font License.

Font assets can be regenerated using:

    py -m pip install Pillow
    py scripts/generate_fonts.py

The generated font is embedded into
the EFI executable.

## Current Limitations

Operating system entries are simulated.
Actual EFI chainloading is not implemented.

