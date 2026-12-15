<CodeBlock language="markdown" editable>
# System Architecture

Current Architecture
Windows 11
|
Rust Compiler
|
yugen-boot.efi
|
Virtual EFI System Partition
|
QEMU + UEFI Firmware
|
Yugen Boot Application
Planned Modules
- main.rs
  Application entry point and initialization.
- graphics.rs
  Graphics Output Protocol and rendering.
- animation.rs
  Timing, interpolation and animation state.
- ui.rs
  Layout and operating system menu.
- input.rs
  Keyboard input and navigation.
- boot.rs
  OS discovery and EFI chainloading.
- config.rs
  Boot manager configuration.
Rendering Strategy
Use UEFI Graphics Output Protocol (GOP).

Implement software rendering and framebuffer
management before creating the animation engine.
Current Scope
Only application initialization, compilation,
logging and virtual firmware execution.
</CodeBlock>
File: docs/PROGRESS.md
<CodeBlock language="markdown" editable>
# Project Progress

Milestone 1 - Project Foundation
Status: IN PROGRESS
Checklist
- [ ] Development tools verified
- [ ] Rust UEFI target verified
- [ ] Project structure initialized
- [ ] EFI application compiled
- [ ] Virtual EFI disk prepared
- [ ] QEMU automation script created
- [ ] Application successfully executed in QEMU
- [ ] Initial documentation completed
- [ ] Repository pushed to GitHub
Milestone 2 - Graphics Engine
Status: NOT STARTED
Milestone 3 - User Interface
Status: NOT STARTED
Milestone 4 - Animation Engine
Status: NOT STARTED
Milestone 5 - Boot Management
Status: NOT STARTED
Milestone 6 - Deployment
Status: NOT STARTED
</CodeBlock>

Nantinya, ubah checklist [ ] menjadi [x] berdasarkan hasil pengujian yang benar-benar berhasil.
File: docs/DECISIONS.md
<CodeBlock language="markdown" editable>
# Architecture Decisions

ADR-001: Programming Language
Decision: Rust

Reason:
Memory safety and support for UEFI development.
ADR-002: Development Environment
Decision: Native Windows 11

Reason:
Avoid unnecessary nested virtualization and
simplify the development workflow.
ADR-003: Testing Environment
Decision: QEMU + EDK II / OVMF

Reason:
Isolate experimental firmware applications
from physical hardware.
ADR-004: Rendering Approach
Decision: Custom UEFI graphics engine

Reason:
Standard GRUB themes do not support the desired
animation capabilities.
ADR-005: Existing Bootloaders
Decision: Preserve existing OS bootloaders.

Reason:
Yugen Boot will eventually chainload Windows
Boot Manager and Linux GRUB.
ADR-006: Dependency Version
Decision: uefi 0.41.0

Reason:
Maintain a consistent API during development.
</CodeBlock>
File: docs/HANDOFF.md
<CodeBlock language="markdown" editable>
# Development Handoff

Active Milestone
Milestone 1 - Project Foundation
Environment
- Windows 11
- PowerShell
- Rust stable
- QEMU
- UEFI target: x86_64-unknown-uefi
Current Task
Verify the first EFI application in QEMU.
Commands
Build:
cargo build

Run:
.\scripts\run.ps1
Completion Criteria
QEMU displays:

PROJECT FOUNDATION: SUCCESS
Next Milestone
Graphics Engine
Restrictions
Do not modify the real EFI system partition.
Do not install the application on physical hardware.
Do not start the next milestone before verification.
</CodeBlock>
File: AGENTS.md
<CodeBlock language="markdown" editable>
# Yugen Boot - Agent Instructions

Before Starting
1. Read docs/PROJECT_SPEC.md.
2. Read docs/ARCHITECTURE.md.
3. Read docs/PROGRESS.md.
4. Read docs/HANDOFF.md.
5. Read docs/DECISIONS.md.
6. Inspect git status.
Development Rules
- Use Rust and UEFI-compatible libraries.
- Work only on the active milestone.
- Keep modules separated.
- Avoid unnecessary dependencies.
- Do not introduce features outside the scope.
- Test every meaningful change in QEMU.
- Do not claim tests passed without evidence.
Safety Rules
- Never access or modify the real EFI partition.
- Never overwrite an existing bootloader.
- Never modify Windows BCD or firmware boot entries.
- Never disable Secure Boot.
- Never commit or push without user approval.
After Completing a Task
- Run cargo fmt --check.
- Run cargo build.
- Report actual testing results.
- Update PROGRESS.md.
- Update HANDOFF.md.
- Record architectural decisions.
  </CodeBlock>

  ## Graphics Engine Architecture

### graphics.rs

Responsibilities:
- RGB color representation
- Color interpolation
- Software back buffer
- Pixel clipping
- Rectangle rendering
- Line rendering
- Circle rendering
- Triangle rendering
- Vertical gradient
- GOP presentation

### scene.rs

Responsibilities:
- Graphics test pattern
- Japanese minimalist background
- Mountain layers
- Static particles
- Decorative elements

### main.rs

Responsibilities:
- UEFI initialization
- GOP initialization
- Resolution detection
- Application lifecycle
- Graphics demo execution
- Error reporting

### Rendering Pipeline

Scene
    -> Graphics Engine
    -> Software Back Buffer
    -> GOP BLT
    -> Display

## User Interface Architecture

### font.rs

- Embedded bitmap font parsing
- Unicode glyph lookup
- Text measurement
- Text scaling
- Alpha bitmap rendering
- Centered text rendering

### icons.rs

- Procedural icon rendering
- Windows-style icon
- Linux-style icon
- Firmware icon

### input.rs

- UEFI keyboard polling
- Action mapping

### ui.rs

- UI state
- Menu entry data
- Responsive layout
- Header and title
- OS selection menu
- Countdown display
- Confirmation screen

### Application Pipeline

Keyboard
    -> Input module
    -> UI state
    -> UI renderer
    -> Graphics engine
    -> Software back buffer
    -> GOP BLT
    -> Display

