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