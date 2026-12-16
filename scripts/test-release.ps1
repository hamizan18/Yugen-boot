param(
    [Parameter(Mandatory = $true)]
    [string]$ReleaseBinary,
    [string]$QemuDir = "C:\Program Files\qemu",
    [ValidateRange(0, 65535)]
    [int]$MonitorPort = 0,
    [switch]$Headless,
    [switch]$Fixture
)

$ErrorActionPreference = "Stop"
$Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path
$Binary = (Resolve-Path -LiteralPath $ReleaseBinary -ErrorAction Stop).Path
if (-not (Test-Path -LiteralPath $Binary -PathType Leaf) -or
    [System.IO.Path]::GetExtension($Binary) -ine ".efi") {
    throw "ReleaseBinary must be an existing EFI file."
}
$Dist = [System.IO.Path]::GetFullPath((Join-Path $Root "dist")).TrimEnd('\') + '\'
$Target = [System.IO.Path]::GetFullPath((Join-Path $Root "target")).TrimEnd('\') + '\'
$InDist = $Binary.StartsWith($Dist, [System.StringComparison]::OrdinalIgnoreCase)
$InTarget = $Binary.StartsWith($Target, [System.StringComparison]::OrdinalIgnoreCase)
if (-not $InDist -and -not $InTarget) {
    throw "ReleaseBinary must be under this project's dist or target directory."
}
$Relative = if ($InDist) { $Binary.Substring($Dist.Length) } else { $Binary.Substring($Target.Length) }
$Parts = $Relative -split '[\\/]'
if ($Parts -icontains 'debug' -or ($InTarget -and $Parts -inotcontains 'release')) {
    throw "ReleaseBinary must not be a debug artifact; target artifacts must be in a release directory."
}

$QemuExe = Join-Path $QemuDir "qemu-system-x86_64.exe"
if (-not (Test-Path -LiteralPath $QemuExe -PathType Leaf)) {
    $QemuExe = (Get-Command qemu-system-x86_64 -ErrorAction Stop).Source
    $QemuDir = Split-Path -Parent $QemuExe
}
$QemuExe = (Resolve-Path -LiteralPath $QemuExe).Path
$QemuDir = (Resolve-Path -LiteralPath $QemuDir).Path
$Pairs = @(
    @{ Code = "edk2-x86_64-code.fd"; Vars = "edk2-i386-vars.fd" },
    @{ Code = "OVMF_CODE_4M.fd"; Vars = "OVMF_VARS_4M.fd" },
    @{ Code = "OVMF_CODE.fd"; Vars = "OVMF_VARS.fd" }
)
$FirmwareCode = $null
$FirmwareVars = $null
foreach ($Pair in $Pairs) {
    foreach ($Code in @(Get-ChildItem -LiteralPath $QemuDir -Recurse -File -Filter $Pair.Code)) {
        $Vars = Join-Path $Code.DirectoryName $Pair.Vars
        if (Test-Path -LiteralPath $Vars -PathType Leaf) {
            $FirmwareCode = $Code.FullName
            $FirmwareVars = $Vars
            break
        }
    }
    if ($FirmwareCode) { break }
}
if (-not $FirmwareCode) { throw "Compatible QEMU distribution firmware pair not found under $QemuDir." }
if ($FirmwareCode.Contains(',')) { throw "QEMU firmware path cannot contain a comma." }

$RunDir = Join-Path $Root ("target/release-smoke/" + [guid]::NewGuid().ToString("N"))
$Volume = Join-Path $RunDir "volume"
$Boot = Join-Path $Volume "EFI/BOOT"
New-Item -ItemType Directory -Path $Boot -Force | Out-Null
Copy-Item -LiteralPath $Binary -Destination (Join-Path $Boot "BOOTX64.EFI")
Copy-Item -LiteralPath $FirmwareVars -Destination (Join-Path $RunDir "vars.fd")

# Exercise the packaged configuration when the binary is supplied from dist.
# Fixture mode replaces only the fresh virtual copy, never the package.
if ($InDist) {
    $PackagedConfig = Join-Path (Split-Path -Parent $Binary) 'config.ini'
    if (-not (Test-Path -LiteralPath $PackagedConfig -PathType Leaf)) {
        throw "Packaged configuration is missing: $PackagedConfig"
    }
    $ConfigDir = Join-Path $Volume 'EFI/YUGEN'
    New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null
    Copy-Item -LiteralPath $PackagedConfig -Destination (Join-Path $ConfigDir 'config.ini')
}

if ($Fixture) {
    $Tools = Join-Path $Volume "EFI/TOOLS"
    $Config = Join-Path $Volume "EFI/YUGEN"
    New-Item -ItemType Directory -Path $Tools, $Config -Force | Out-Null
    $Source = Join-Path $Root "tests/fixtures/boot-child.rs"
    & rustc --edition 2024 --target x86_64-unknown-uefi --crate-type bin -C panic=abort -D warnings `
        $Source -o (Join-Path $Tools "test.efi")
    if ($LASTEXITCODE -ne 0) { throw "Failed to compile generic fixture." }
    [System.IO.File]::WriteAllText((Join-Path $Volume "YUGEN-A.TXT"), "volume A`r`n")
    [System.IO.File]::WriteAllText(
        (Join-Path $Config "config.ini"),
        "show_unknown_entries=true`ntarget=Generic fixture|\EFI\TOOLS\test.efi`n",
        (New-Object System.Text.UTF8Encoding($false))
    )
}

Write-Host "Release binary: $Binary"
Write-Host "Isolated test data: $RunDir"
Write-Host "Debug output: $(Join-Path $RunDir 'debug.log')"
if ($Fixture) { Write-Host "Generic test fixture enabled; it is not an operating system." }
if ($MonitorPort -ne 0) { Write-Host "QEMU monitor: 127.0.0.1:$MonitorPort" }

# All writable media are fresh and fully prepared before QEMU opens them.
Push-Location $RunDir
try {
    $QemuArgs = @(
        "-machine", "q35",
        "-accel", "tcg",
        "-m", "512M",
        "-drive", "if=pflash,format=raw,readonly=on,file=$FirmwareCode",
        "-drive", "if=pflash,format=raw,file=vars.fd",
        "-drive", "if=none,id=esp_disk,file=fat:rw:volume,format=raw",
        "-device", "ich9-ahci,id=ahci",
        "-device", "ide-hd,drive=esp_disk,bus=ahci.0,bootindex=1",
        "-vga", "std",
        "-nic", "none",
        "-boot", "menu=on",
        "-debugcon", "file:debug.log"
    )
    if ($MonitorPort -ne 0) {
        $QemuArgs += @("-monitor", "tcp:127.0.0.1:$MonitorPort,server=on,wait=off")
    }
    if ($Headless) { $QemuArgs += @("-display", "none") }
    & $QemuExe @QemuArgs
    if ($LASTEXITCODE -ne 0) { throw "QEMU exited with error $LASTEXITCODE." }
}
finally { Pop-Location }
