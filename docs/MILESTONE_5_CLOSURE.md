# Milestone 5 Closure

## Decision and accepted scope

- **Milestone 5: COMPLETED — ISOLATED QEMU ACCEPTANCE SCOPE.**
- **Milestone 6: READY FOR PLANNING AND COMPATIBILITY PREPARATION.**
- **Physical deployment: NOT APPROVED.**

The owner accepts functional closure within the documented isolated-QEMU scope. Windows 10/11-specific compatibility, physical firmware, Secure Boot enforcement, installation, recovery and production deployment are M6 work, not M5 closure prerequisites. A firmware `StartImage` return, even success, is not by itself proof of an OS boot. No critical M5 blocker was identified in this bounded review; see [Backlog](BACKLOG.md) for deferred risks.

## Previously documented results

[M3](TEST_REPORT_M3.md) reports 21/21 functional checks, [M4](TEST_REPORT_M4.md) reports 25/25 scenarios, and [M5](TEST_REPORT_M5.md) reports 54/54 acceptance cases for their stated QEMU scopes. Those are historical results, not tests rerun during closure. The reports describe generic fixture chainloading and recovery, Debian 12 reaching its login prompt, Windows Server 2025 Evaluation reaching its initial Administrator password-change prompt, and firmware-settings cases both supported and unsupported. Windows Server is not Windows 10/11; no guest login was claimed. M3/M4 demo entries are not evidence of real OS boot.

## New closure validation

On 2026-12-16: Windows 11 x64, Rust/Cargo 1.98.1, `x86_64-unknown-uefi`, host `x86_64-pc-windows-gnu`, QEMU 11.1.0, EDK II; branch `feature/boot-management` at `fdf6ba063423e7d59f010e5f6c3a84159dd92917` with the existing uncommitted documentation changes noted below. Each requested command was run once in this closure, with exit 0:

| Command | Result |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo check --locked` | PASS |
| `cargo build --locked` | PASS |
| `cargo clippy --locked -- -D warnings` | PASS |
| `cargo clippy --locked --features profiling -- -D warnings` | PASS |
| `cargo test --offline --locked --manifest-path tests/host/Cargo.toml --target x86_64-pc-windows-gnu` | PASS: 8 tests, 0 failed; 0 doctests |
| `.\scripts\run.ps1` | PASS: normal empty menu displayed; QEMU window closed and script exited 0. The script itself also invokes `cargo build`. |

The smoke used the existing q35/TCG virtual FAT ESP, `ich9-ahci` and `ide-hd` on `ahci.0`, local virtual VARS and no network; no OS disk was attached. `NO BOOTABLE ENTRIES FOUND` was expected. It establishes startup and the sampled menu, not chainloading. No fixture regression or historical 54-case rerun was needed.

## Evidence reviewed and preserved

The representative files below were inspected during closure and copied from their original local runs to [evidence/m5](evidence/m5/). They are small screenshots and sanitized-by-selection logs, not disk images, binaries or entire VM directories. The run IDs identify original locations in the historical report. Earlier reports did not record exact source commit hashes, so historical artifacts must not be attributed to `fdf6ba0` solely from their capture dates. The new closure smoke used the source at that HEAD with no tracked Rust changes in the initial working tree.

| Scenario | Preserved evidence | Original run / limitation |
| --- | --- | --- |
| New normal smoke | [menu](evidence/m5/closure-smoke.png) | New closure run; empty virtual ESP |
| Windows Server 2025 Evaluation | [menu](evidence/m5/windows-menu.png), [first-login prompt](evidence/m5/windows-login.png) | `m5-windows-yugen/9c181c8a75db4921bc4c70e44641b340`; no login, not Windows 10/11 |
| Debian 12 | [menu](evidence/m5/debian-menu.png), [login](evidence/m5/debian-login.png) | `m5-linux-run/07465da559d041bd9dfa716055501fc1`; original serial log records failed SSH service, cause uninvestigated |
| Generic EFI fixture | [selection](evidence/m5/fixture-selected.png), [returned SUCCESS](evidence/m5/fixture-return.png), [fixture log](evidence/m5/fixture-log.txt) | `boot-fixtures/5bc25a218843445faf1f8d0665e43bb7`; not an OS boot |
| Deliberate failure and recovery | [error](evidence/m5/failure.png), [menu recovery](evidence/m5/recovery.png), [fixture log](evidence/m5/failure-log.txt) | `boot-fixtures/679b41b9b0384e7a876b4b1dfba18b35`; deliberate fixture error |
| Native unsupported firmware | [probe](evidence/m5/unsupported-probe.txt), [menu](evidence/m5/unsupported-menu.png), [return](evidence/m5/unsupported-return.png), [serial](evidence/m5/unsupported-serial.txt) | Native U-Boot probe `3fff2656cae84a6c8d7a2afad645d19a` and Yugen run `5f49f702de7f425089bf9998296d5340`, separate VMs with the same reported firmware/topology. U-Boot printed `Boot failed (err=-14)` after Yugen exited and reached its prompt; cause unknown. |

All specifically sampled artifacts existed during review. This was not an exhaustive check of every path in the historical reports; other `target/` evidence remains ephemeral and can be removed by cleaning. Evidence is not proof of physical hardware or universal firmware compatibility.

## Repository condition and closure boundary

At the start of closure the branch tracked `origin/feature/boot-management`; HEAD was `fdf6ba063423e7d59f010e5f6c3a84159dd92917`. Eight tracked files had pre-existing uncommitted documentation edits: `README.md`, `docs/ARCHITECTURE.md`, `docs/BOOT_MANAGEMENT.md`, `docs/DECISIONS.md`, `docs/HANDOFF.md`, `docs/PROGRESS.md`, `docs/PROJECT_SPEC.md`, and `docs/TEST_REPORT_M5.md`. No tracked Rust or test script changes appeared in the initial status. `AGENTS.md` was empty. Closure adds this report, the backlog, representative evidence, and further documentation reconciliation; all remain uncommitted. No unrelated changes were discarded.

A sensible review/commit boundary is the existing M5 documentation updates plus this closure report, backlog, and selected evidence as one documentation/evidence change, after owner review. Do not include `target/`, virtual disks, ISO files, firmware images or generated binaries. No commit, push, merge or M6 implementation was performed.

## Remaining limitations and M6 readiness

No demonstrated critical blocker remains within the accepted M5 scope. Non-blocking items include cooperative self-recursion and TOCTOU limitations, RTC/TSC timing assumptions, limited glyph coverage, extreme graphics-coordinate overflow, unpinned font regeneration, the U-Boot return message and the Debian guest SSH failure. Compatibility work for Windows 10/11, real firmware, Secure Boot, installation and recovery is deferred to M6. Theme configuration is a future enhancement. The detailed classification and acceptance criteria are in [BACKLOG.md](BACKLOG.md).

M6 is ready for planning and compatibility preparation only; **physical deployment is not approved**. No deployment, host EFI/BCD/firmware changes, or physical disk attachment occurred during closure.
