# M6.1 Release Preparation Test Report

## Scope and environment

Windows 11 x64, PowerShell, Rust/Cargo 1.98.1, target `x86_64-unknown-uefi`, QEMU 11.1.0 and EDK II; q35/TCG, 512 MiB, virtual FAT via `ich9-ahci` and `ide-hd` on `ahci.0`, copied virtual VARS, network disabled. HEAD `fdf6ba063423e7d59f010e5f6c3a84159dd92917`; the working tree was dirty before and after packaging. Prior M5 test results remain historical and were not rerun here.

## Results

| Test | Actual result | Status / evidence |
| --- | --- | --- |
| `cargo build --release --locked` | Optimized target build succeeded. | PASS |
| PE structure | Packaged image is 253440 bytes, `MZ`, `PE\0\0`, machine `0x8664`, PE32+ magic `0x20b`, EFI application subsystem 10. | PASS; SHA-256 `6ae0843957453bd6f32acbe6027370ab24f6d53f8be16b5d01d1a536dc53d6e5` |
| Signature | Windows `Get-AuthenticodeSignature` returned `NotSigned`. | LIMITATION; Secure Boot not tested |
| Default package config | Countdown and generic targets false; animations true, quality high, 30 FPS cap. | PASS; `dist/yugen-boot/EFI/YUGEN/config.ini` |
| Checksums | Git for Windows' native `sha256sum.exe -c SHA256SUMS` verified all 36 listed files; Python `hashlib` independently matched the first package. | PASS; manifest excludes itself |
| Output collision | A second invocation against an existing output refused to overwrite it and exited nonzero. | PASS |
| Independent build reproducibility | Plain release builds in two target directories differed in PE timestamp and PDB-related metadata. `/Brepro` alone still differed. Two independent builds with `/Brepro` and `/debug:none` were byte-identical. | PASS for the final flags on this machine only; SHA-256 above |
| Package reproducibility | Moved the first generated package to a separate `target/` directory, rebuilt and repackaged, and compared the two `SHA256SUMS` files byte-for-byte. They matched. | PASS on this machine and working tree; not a cross-machine proof |
| Release QEMU smoke | `scripts/test-release.ps1` booted the packaged release binary and safe packaged config; empty menu displayed. The runner exited 0. | PASS; [menu](evidence/m6_1/release-menu.png), run `target/release-smoke/e3f77d7a158f49058d6d4cd398e348c0/` |
| Generic EFI chainload | Fixture mode enabled one generic target only on a fresh virtual copy. Selecting it produced `BOOTLOADER RETURNED: SUCCESS`; the child log reported `DEVICE OK RETURN SUCCESS`. Runner exited 0. | PASS; [menu](evidence/m6_1/fixture-menu.png), [result](evidence/m6_1/fixture-result.png), [log](evidence/m6_1/fixture-output.txt), run `target/release-smoke/48d2bd865e12441db8c8dd403daa3d9c/` |
| License inventory | No project license exists in the repository or package manifest. The font OFL matches the current Google Fonts upstream notice; all Cargo metadata license expressions and discovered notice files were included. `ucs2` reports MPL-2.0 and `unicode-ident` includes Unicode-3.0. | Project-license decision and legal review required before public distribution |

The first `sha256sum -c` through the session's built-in implementation reported two binary mismatches; native Git `sha256sum.exe` and Python byte hashing both verified those files and all other manifest entries. This was a checksum-tool discrepancy, not evidence of corruption; use native tools or PowerShell `Get-FileHash` for verification.

The fixture is not an operating system; its return status is not proof of OS boot. Release smoke and fixture tested the first package, then a second package with an identical manifest was retained at `dist/yugen-boot/`. No OS image was reinstalled, no physical disk attached, and no host EFI, BCD, physical firmware or Secure Boot setting was touched.

## Findings and readiness

M6.1 has produced and tested a local release-preparation package. Its 0.1.0 Git HEAD, dirty-state indicator, Cargo.lock, flags and toolchain are recorded in `METADATA.txt`; dirty source is not snapshotted, so the Git revision alone is insufficient to reconstruct it. Exact font generator inputs and cross-host reproducibility remain unverified. Package contents and license inventory are not legal approval for redistribution. Firmware signing, Secure Boot enforcement, Windows 10/11, physical deployment and recovery were not tested.

M6.2 may be planned with these documented limitations; **physical deployment and public release are not approved**. No commit, push, merge or GitHub Release was performed.
