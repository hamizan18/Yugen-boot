[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Dist = Join-Path $Root 'dist'
$Output = Join-Path $Dist 'yugen-boot'
$Target = 'x86_64-unknown-uefi'
$TargetDir = Join-Path $Root 'target'
$Binary = Join-Path $TargetDir "$Target/release/yugen-boot.efi"
$DeterministicFlags = '-C link-arg=/Brepro -C link-arg=/debug:none'
$PreviousRustFlags = $env:RUSTFLAGS
$HadRustFlags = Test-Path Env:RUSTFLAGS


function Get-Revision {
    $value = @(& git rev-parse --verify HEAD)
    if ($LASTEXITCODE -ne 0 -or $value.Count -ne 1) {
        throw 'Could not determine the Git revision.'
    }
    return $value[0]
}

function Get-DirtyStatus {
    # Include staged, unstaged and untracked files; ignored files are not reported.
    $status = @(& git status --porcelain=v1 --untracked-files=all)
    if ($LASTEXITCODE -ne 0) {
        throw 'Could not determine Git working-tree status.'
    }
    return ($status.Count -gt 0)
}

function Write-NewText([string]$Path, [string]$Text) {
    $encoding = New-Object System.Text.UTF8Encoding($false)
    $bytes = $encoding.GetBytes($Text.Replace("`r`n", "`n"))
    $stream = [System.IO.File]::Open($Path, [System.IO.FileMode]::CreateNew, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
    try {
        $stream.Write($bytes, 0, $bytes.Length)
    }
    finally {
        $stream.Dispose()
    }
}

Push-Location $Root
try {
    if (Test-Path -LiteralPath $Output) {
        throw "Release output already exists: $Output. Move or remove it yourself before retrying."
    }

    if ($env:CARGO_ENCODED_RUSTFLAGS) {
        throw 'Unset CARGO_ENCODED_RUSTFLAGS before packaging; it overrides deterministic release flags.'
    }
    $env:RUSTFLAGS = $DeterministicFlags

    $revisionBefore = Get-Revision
    $dirtyBefore = Get-DirtyStatus
    $rustVersion = @(& rustc -vV)
    if ($LASTEXITCODE -ne 0 -or $rustVersion.Count -eq 0) {
        throw 'Could not determine the Rust compiler version.'
    }
    $cargoVersion = @(& cargo --version)
    if ($LASTEXITCODE -ne 0 -or $cargoVersion.Count -ne 1) {
        throw 'Could not determine the Cargo version.'
    }

    & cargo build --release --locked --target $Target --target-dir $TargetDir
    if ($LASTEXITCODE -ne 0) {
        throw 'Release build failed; no package was created.'
    }
    foreach ($required in @($Binary, (Join-Path $Root 'Cargo.lock'), (Join-Path $Root 'assets/fonts/OFL.txt'))) {
        if (-not (Test-Path -LiteralPath $required -PathType Leaf)) {
            throw "Required package input is missing: $required"
        }
    }
    $revisionAfter = Get-Revision
    $metadataJson = @(& cargo metadata --format-version 1 --locked --filter-platform $Target)
    if ($LASTEXITCODE -ne 0) {
        throw 'Could not obtain dependency metadata; no package was created.'
    }
    $cargoMetadata = ($metadataJson -join "`n") | ConvertFrom-Json
    if (-not $cargoMetadata.packages) {
        throw 'Dependency metadata contains no packages; no package was created.'
    }
    $rootPackage = @($cargoMetadata.packages | Where-Object { $_.id -eq $cargoMetadata.resolve.root })
    if ($rootPackage.Count -ne 1) {
        throw 'Could not determine the root package version; no package was created.'
    }

    $dirtyAfter = Get-DirtyStatus
    if ($revisionBefore -ne $revisionAfter) {
        throw 'Git revision changed during the build; no package was created.'
    }

    # Never replace an existing package, even if another process created it during the build.
    if (-not (Test-Path -LiteralPath $Dist)) {
        New-Item -ItemType Directory -Path $Dist -ErrorAction Stop | Out-Null
    }
    New-Item -ItemType Directory -Path $Output -ErrorAction Stop | Out-Null
    $efiDir = Join-Path $Output 'EFI/YUGEN'
    New-Item -ItemType Directory -Path $efiDir -ErrorAction Stop | Out-Null

    [System.IO.File]::Copy($Binary, (Join-Path $efiDir 'yugen-boot.efi'), $false)
    [System.IO.File]::Copy((Join-Path $Root 'Cargo.lock'), (Join-Path $Output 'Cargo.lock'), $false)
    $licensesDir = Join-Path $Output 'DEPENDENCY-LICENSES'
    New-Item -ItemType Directory -Path $licensesDir -ErrorAction Stop | Out-Null
    $dependencyReport = @(
        'Dependency license metadata and included notices'
        'License expressions are from Cargo metadata; inclusion is not a legal-compliance determination.'
        'Packages without a discovered license or notice file are explicitly marked below.'
        ''
    )
    foreach ($package in ($cargoMetadata.packages | Sort-Object name, version)) {
        if ($package.id -eq $cargoMetadata.resolve.root) {
            continue
        }
        $packageName = "$($package.name)-$($package.version)"
        $expression = if ($package.license) { $package.license } else { '(not specified)' }
        $dependencyReport += "${packageName}: $expression"
        $packageRoot = Split-Path -Parent $package.manifest_path
        $noticeFiles = @(Get-ChildItem -LiteralPath $packageRoot -File | Where-Object {
            $_.Name -match '^(?i:license|licence|copying|notice)([._-].*)?$'
        })
        if ($package.license_file) {
            $licenseFile = Get-Item -LiteralPath $package.license_file -ErrorAction Stop
            if (-not ($noticeFiles.FullName -contains $licenseFile.FullName)) {
                $noticeFiles += $licenseFile
            }
        }
        if ($noticeFiles.Count -eq 0) {
            $dependencyReport += '  No license or notice file was found in the package source root.'
            continue
        }
        $packageDir = Join-Path $licensesDir $packageName
        New-Item -ItemType Directory -Path $packageDir -ErrorAction Stop | Out-Null
        foreach ($notice in ($noticeFiles | Sort-Object Name)) {
            [System.IO.File]::Copy($notice.FullName, (Join-Path $packageDir $notice.Name), $false)
            $dependencyReport += "  DEPENDENCY-LICENSES/$packageName/$($notice.Name)"
        }
    }
    $dependencyReport += ''
    $dependencyReport += 'ucs2 0.3.3 MPL-2.0 source: https://crates.io/crates/ucs2/0.3.3'
    $dependencyReport += ''
    Write-NewText (Join-Path $Output 'DEPENDENCIES.txt') (($dependencyReport -join "`n") + "`n")
    [System.IO.File]::Copy((Join-Path $Root 'assets/fonts/OFL.txt'), (Join-Path $Output 'FONT-LICENSE.txt'), $false)

    Write-NewText (Join-Path $efiDir 'config.ini') @'
# Safe defaults: no automatic boot or generic targets.
countdown_enabled=false
timeout_seconds=10
default_entry=auto
animations=true
animation_quality=high
fps_limit=30
show_firmware_settings=true
show_unknown_entries=false
'@
    Write-NewText (Join-Path $Output 'LICENSE.txt') @'
No project license grant has been provided for Yugen Boot. This package does not
itself grant permission to use, copy, modify, or distribute the project.
The embedded font is subject to its separate license in FONT-LICENSE.txt.
'@
    Write-NewText (Join-Path $Output 'README.txt') @'
Yugen Boot release package

EFI/YUGEN/yugen-boot.efi is the x86_64 UEFI application and
EFI/YUGEN/config.ini contains safe defaults: automatic boot and generic target
discovery are disabled. Configuration is read from the same filesystem that
loaded the application. This package is for isolated virtual-machine testing;
physical deployment is not approved. Do not alter host EFI partitions, firmware,
Secure Boot, or Windows BCD for testing.

Cargo.lock is the lockfile used with cargo build --release --locked. METADATA.txt
records the source revision, working-tree status and tool versions. SHA256SUMS
contains SHA-256 hashes of all package files except itself, sorted by path.
LICENSE.txt describes the absence of a project license grant; FONT-LICENSE.txt
contains the embedded font's separate license. DEPENDENCIES.txt records Cargo
license metadata and available notices in DEPENDENCY-LICENSES. Missing notice
files are identified there; this package does not claim legal compliance.

The release build uses rust-lld /Brepro and /debug:none. A same-machine comparison
must still be performed; the build is not hermetic and different toolchains,
environments, dependencies, paths or host tools may affect the result.
Git status includes untracked but not ignored files; a dirty tree is not captured
by its revision. The source was not snapshotted and may change during the build.
The embedded font asset's original source revision and generator version were not
recorded, so regenerating it may not reproduce the committed asset.
'@
    $dirtyBeforeText = $dirtyBefore.ToString().ToLowerInvariant()
    $dirtyAfterText = $dirtyAfter.ToString().ToLowerInvariant()
    $metadata = @(
        "application_version=$($rootPackage[0].version)"
        "revision=$revisionBefore"
        "working_tree_dirty_before_build=$dirtyBeforeText"
        "working_tree_dirty_after_build=$dirtyAfterText"
        "target=$Target"
        "rustflags=$DeterministicFlags"
        "build_command=cargo build --release --locked --target $Target --target-dir target"
        "cargo=$($cargoVersion[0])"
        'rustc -vV:'
        ($rustVersion -join "`n")
        ''
    ) -join "`n"
    Write-NewText (Join-Path $Output 'METADATA.txt') $metadata

    $files = @(Get-ChildItem -LiteralPath $Output -Recurse -File | ForEach-Object {
        $_.FullName.Substring($Output.Length + 1).Replace('\', '/')
    })
    [Array]::Sort($files, [System.StringComparer]::Ordinal)
    $checksums = foreach ($file in $files) {
        $hash = (Get-FileHash -LiteralPath (Join-Path $Output $file) -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $file"
    }
    Write-NewText (Join-Path $Output 'SHA256SUMS') (($checksums -join "`n") + "`n")
    Write-Host "Release package created: $Output"
}
finally {
    if ($HadRustFlags) { $env:RUSTFLAGS = $PreviousRustFlags } else { Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue }
    Pop-Location
}
