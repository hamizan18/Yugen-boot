# Release Preparation — M6.1

This is a local, unsigned, review-only package. It is **not an installation**, boot entry, USB installer, publication or approval to deploy on physical hardware. Do not access host EFI partitions, host BCD or physical firmware, or change Secure Boot. M6.2 and later are not implemented here.

## Build and package

Prerequisites: Windows PowerShell, Git, Rust with `x86_64-unknown-uefi`, Cargo dependencies accessible from the lockfile, and QEMU with its own matching EDK II firmware. From the project root:

```powershell
cargo build --release --locked
.\scripts\package-release.ps1
```

The packaging script builds again with `cargo build --release --locked --target x86_64-unknown-uefi --target-dir target` and `RUSTFLAGS=-C link-arg=/Brepro -C link-arg=/debug:none`. It rejects `CARGO_ENCODED_RUSTFLAGS`, which would override these flags. `/Brepro` removes time-dependent PE linker output; `/debug:none` avoids a target-directory-dependent PDB identifier observed in testing. It refuses to replace an existing `dist/yugen-boot`; move that directory elsewhere deliberately before creating another package. It never deletes an old package. If an interrupted invocation leaves a partial output, inspect and move it out of the way before retrying.

The generated, Git-ignored directory contains:

- `EFI/YUGEN/yugen-boot.efi`: x86_64 PE32+ EFI application, **not** the fallback `EFI/BOOT/BOOTX64.EFI` and not installed into firmware.
- `EFI/YUGEN/config.ini`: countdown disabled, generic targets disabled, animations enabled, high quality and 30 FPS cap. Discovery retains its existing behavior. The application reads this config only from its own filesystem.
- `README.txt`, `LICENSE.txt`, `FONT-LICENSE.txt`, `DEPENDENCIES.txt` and `DEPENDENCY-LICENSES/`: package and license notices.
- `Cargo.lock` and `METADATA.txt`: pinned dependency resolution, version, Git HEAD, dirty status, compiler/Cargo versions, target, flags and build command.
- `SHA256SUMS`: ordinal-sorted SHA-256 hashes of all other package files. It intentionally cannot include its own hash.

A distribution file becomes a boot manager only if a separate authorized installation configures firmware and storage appropriately. No such operation is provided here. The virtual test runner copies the packaged binary to a **fresh virtual** fallback path only for QEMU.

## Verify checksums

From a trusted, unmodified local package directory in PowerShell:

```powershell
Push-Location .\dist\yugen-boot
Get-Content .\SHA256SUMS | ForEach-Object {
    $expected, $path = $_ -split '  ', 2
    $actual = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($actual -ine $expected) { throw "Checksum mismatch: $path" }
}
Pop-Location
```

Checksums detect accidental changes; they are not signatures and do not authenticate the publisher. Treat an untrusted manifest or package as untrusted input.

## Isolated QEMU testing

```powershell
.\scripts\test-release.ps1 -ReleaseBinary .\dist\yugen-boot\EFI\YUGEN\yugen-boot.efi
.\scripts\test-release.ps1 -ReleaseBinary .\dist\yugen-boot\EFI\YUGEN\yugen-boot.efi -Fixture
```

The runner copies the supplied package binary and configuration to a fresh directory under `target/release-smoke`, uses a fresh copy of QEMU's virtual VARS, disables networking and keeps the q35/AHCI virtual-disk baseline. It does not rebuild Yugen or touch the package. Fixture mode compiles a harmless EFI child and changes only the **virtual copy** of the configuration to enable that explicitly configured generic target; it is not an OS. For automation, `-Headless -MonitorPort <port>` exposes a local QEMU monitor. Close QEMU before changing its virtual FAT directory. `scripts/run.ps1` builds a debug image and must not be used as evidence for the packaged release.

## Reproducibility and provenance limits

On the documented machine, two independent target directories built with the release flags yielded identical EFI bytes, and two consecutive packaging runs produced identical manifests. This is a same-machine observation, not proof of cross-machine or cross-toolchain reproducibility. Rust and system tools are not pinned by a toolchain manifest; environment, dependencies, build paths and tool versions can change outputs. The package records Git HEAD and dirty state, but does not snapshot a dirty tree or ignored inputs; HEAD alone cannot reconstruct uncommitted changes. `Cargo.lock` pins Cargo dependency versions, not the Rust compiler. The font generator's original source revision and Pillow version remain unpinned. See [M6.1 test report](TEST_REPORT_M6_1.md).

## Licensing and publication

`Cargo.toml` has no project license and the repository contains no project LICENSE. The generated `LICENSE.txt` is only a notice of that absence; it does not select a license or grant rights. The owner must resolve project licensing before redistribution or publication. The Noto Sans JP-derived font has a separate SIL OFL 1.1 notice, included verbatim; its repository notice matches Google's current upstream OFL text. Cargo metadata reports MIT/Apache-2.0 and MIT dependencies, `ucs2` 0.3.3 under MPL-2.0, and `unicode-ident` under `(MIT OR Apache-2.0) AND Unicode-3.0`. Available license texts are included; the MPL source location is recorded in the package. This is an engineering inventory, not a legal-compliance opinion. Review license obligations and source availability before distribution.

The EFI image is **unsigned**. No Secure Boot acceptance was tested or bypassed. Windows 10/11, physical firmware, installation, recovery and production signing remain outside M6.1.
