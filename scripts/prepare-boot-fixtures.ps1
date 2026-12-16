# Create a fresh, isolated set of virtual FAT directories. The only output on
# the success stream is the directory path, for use by test-boot.ps1.
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$RunDir = Join-Path $Root ("target/boot-fixtures/" + [guid]::NewGuid().ToString("N"))
$Source = Join-Path $Root "tests/fixtures/boot-child.rs"

New-Item -ItemType Directory -Path $RunDir -Force | Out-Null
$VolumeA = Join-Path $RunDir "volume-a"
$VolumeB = Join-Path $RunDir "volume-b"
$WindowsA = Join-Path $VolumeA "EFI/Microsoft/Boot"
$WindowsB = Join-Path $VolumeB "EFI/Microsoft/Boot"
$LinuxB = Join-Path $VolumeB "EFI/ubuntu"
$Boot = Join-Path $VolumeA "EFI/BOOT"
$ToolsA = Join-Path $VolumeA "EFI/TOOLS"
New-Item -ItemType Directory -Path $WindowsA, $WindowsB, $LinuxB, $Boot, $ToolsA -Force | Out-Null

# Separate rustc invocations produce children with different expected devices
# and return statuses; each reads only its marker on an isolated virtual disk.
& rustc --edition 2024 --target x86_64-unknown-uefi --crate-type bin -C panic=abort -D warnings `
    $Source -o (Join-Path $WindowsA "bootmgfw.efi")
if ($LASTEXITCODE -ne 0) { throw "Failed to compile fixture A." }
& rustc --edition 2024 --target x86_64-unknown-uefi --crate-type bin -C panic=abort -D warnings `
    --cfg fixture_b $Source -o (Join-Path $WindowsB "bootmgfw.efi")
if ($LASTEXITCODE -ne 0) { throw "Failed to compile fixture B." }

[System.IO.File]::WriteAllText((Join-Path $VolumeA "YUGEN-A.TXT"), "volume A`r`n")
[System.IO.File]::WriteAllText((Join-Path $VolumeB "YUGEN-B.TXT"), "volume B`r`n")
# A recognized Linux path with deliberately invalid image bytes exercises PE
# validation. It is never used as the firmware's fallback boot image.
[System.IO.File]::WriteAllText((Join-Path $LinuxB "shimx64.efi"), "not an EFI image`r`n")
# Valid children exercise fallback after a bad shim and explicit generic targets.
Copy-Item -LiteralPath (Join-Path $WindowsB "bootmgfw.efi") -Destination (Join-Path $LinuxB "grubx64.efi")
Copy-Item -LiteralPath (Join-Path $WindowsA "bootmgfw.efi") -Destination (Join-Path $ToolsA "test.efi")

Write-Output $RunDir
