param(
    [string]$QemuDir = "C:\Program Files\qemu",
    [ValidateRange(0, 65535)]
    [int]$MonitorPort = 0,
    [switch]$Headless,
    [ValidateSet("Multi", "Single", "Empty", "SelfCopy", "ShimPreferred")]
    [string]$Scenario = "Multi",
    [string]$ConfigText = "",
    [switch]$Profiling,
    [switch]$HotplugTest
)

$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$QemuExe = Join-Path $QemuDir "qemu-system-x86_64.exe"
if (-not (Test-Path -LiteralPath $QemuExe -PathType Leaf)) {
    $QemuExe = (Get-Command qemu-system-x86_64 -ErrorAction Stop).Source
    $QemuDir = Split-Path $QemuExe -Parent
}
$QemuExe = (Resolve-Path -LiteralPath $QemuExe).Path
$QemuDir = (Resolve-Path -LiteralPath $QemuDir).Path

# Only use distribution firmware files in the QEMU installation, never host
# firmware devices or a writable, shared VARS file.
$Pairs = @(
    @{ Code = "edk2-x86_64-code.fd"; Vars = "edk2-i386-vars.fd" },
    @{ Code = "OVMF_CODE_4M.fd"; Vars = "OVMF_VARS_4M.fd" },
    @{ Code = "OVMF_CODE.fd"; Vars = "OVMF_VARS.fd" }
)
$FirmwareCode = $null
$FirmwareVars = $null
foreach ($Pair in $Pairs) {
    $CodeMatch = Get-ChildItem -LiteralPath $QemuDir -Recurse -File -Filter $Pair.Code |
        Select-Object -First 1
    if ($CodeMatch) {
        $VarsPath = Join-Path $CodeMatch.DirectoryName $Pair.Vars
        if (Test-Path -LiteralPath $VarsPath -PathType Leaf) {
            $FirmwareCode = $CodeMatch.FullName
            $FirmwareVars = (Resolve-Path -LiteralPath $VarsPath).Path
            break
        }
    }
}
if (-not $FirmwareCode -or -not $FirmwareVars) {
    throw "Compatible QEMU distribution firmware pair not found under $QemuDir."
}
# QEMU's -drive option treats commas as separators even inside a path.
if ($FirmwareCode.Contains(',')) { throw "QEMU firmware path cannot contain a comma." }

Push-Location $Root
try {
    if ($Profiling) {
        & cargo build --locked --features profiling
    } else {
        & cargo build --locked
    }
    if ($LASTEXITCODE -ne 0) { throw "Yugen Boot build failed." }
    $RunDir = & (Join-Path $PSScriptRoot "prepare-boot-fixtures.ps1")
    Copy-Item -LiteralPath (Join-Path $Root "target/x86_64-unknown-uefi/debug/yugen-boot.efi") `
        -Destination (Join-Path $RunDir "volume-a/EFI/BOOT/BOOTX64.EFI")
    Copy-Item -LiteralPath $FirmwareVars -Destination (Join-Path $RunDir "vars.fd")
    if ($Scenario -in @("Empty", "SelfCopy")) {
        # These paths were created in this run's fresh GUID-named directory.
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-a/EFI/Microsoft/Boot/bootmgfw.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/Microsoft/Boot/bootmgfw.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/ubuntu/shimx64.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/ubuntu/grubx64.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-a/EFI/TOOLS/test.efi")
    }
    if ($Scenario -eq "Single") {
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/Microsoft/Boot/bootmgfw.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/ubuntu/shimx64.efi")
        Remove-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/ubuntu/grubx64.efi")
    }
    if ($Scenario -eq "ShimPreferred") {
        Copy-Item -LiteralPath (Join-Path $RunDir "volume-b/EFI/ubuntu/grubx64.efi") `
            -Destination (Join-Path $RunDir "volume-b/EFI/ubuntu/shimx64.efi") -Force
    }
    if ($Scenario -eq "SelfCopy") {
        $CopyDir = Join-Path $RunDir "volume-b/EFI/kali"
        New-Item -ItemType Directory -Path $CopyDir -Force | Out-Null
        $CopyPath = Join-Path $CopyDir "grubx64.efi"
        Copy-Item -LiteralPath (Join-Path $RunDir "volume-a/EFI/BOOT/BOOTX64.EFI") -Destination $CopyPath
        # Change only the PE overlay: executable code and its guard are retained.
        [System.IO.File]::AppendAllText($CopyPath, "YUGEN SELF-COPY TEST")
    }
    if ($ConfigText) {
        $ConfigDir = Join-Path $RunDir "volume-a/EFI/YUGEN"
        New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null
        [System.IO.File]::WriteAllText(
            (Join-Path $ConfigDir "config.ini"), $ConfigText,
            (New-Object System.Text.UTF8Encoding($false))
        )
    }

    Write-Host "Isolated test data: $RunDir"
    Write-Host "Fixture output: $RunDir\debug.log"
    Write-Host "Scenario: $Scenario. All disks and firmware variables are virtual."
    Write-Host "In Multi, OS-labelled entries are fixtures; the Linux shim is invalid."
    Push-Location $RunDir
    try {
        # Match run.ps1's q35/TCG/ich9-ahci baseline. All writable media are
        # fresh files or directories under this run's target/ directory. Finish
        # preparing them before QEMU opens its virtual FAT drives.
        $QemuArgs = @(
            "-machine", "q35",
            "-accel", "tcg",
            "-m", "512M",
            "-drive", "if=pflash,format=raw,readonly=on,file=$FirmwareCode",
            "-drive", "if=pflash,format=raw,file=vars.fd",
            "-drive", "if=none,id=esp_disk,file=fat:rw:volume-a,format=raw",
            "-drive", "if=none,id=fixture_disk,file=fat:rw:volume-b,format=raw",
            "-device", "ich9-ahci,id=ahci",
            "-device", "ide-hd,drive=esp_disk,bus=ahci.0,bootindex=1",
            "-vga", "std",
            "-nic", "none",
            "-boot", "menu=on",
            "-debugcon", "file:debug.log"
        )
        if ($HotplugTest) {
            # Only the second generated virtual volume is hot-pluggable.
            $QemuArgs += @(
                "-device", "qemu-xhci,id=fixture_xhci",
                "-device", "usb-storage,drive=fixture_disk,bus=fixture_xhci.0,id=fixture_usb"
            )
        } else {
            $QemuArgs += @("-device", "ide-hd,drive=fixture_disk,bus=ahci.1")
        }
        if ($MonitorPort -ne 0) {
            $QemuArgs += @("-monitor", "tcp:127.0.0.1:$MonitorPort,server=on,wait=off")
        }
        if ($Headless) {
            $QemuArgs += @("-display", "none")
        }
        & $QemuExe @QemuArgs
        if ($LASTEXITCODE -ne 0) { throw "QEMU exited with error $LASTEXITCODE." }
    }
    finally { Pop-Location }
}
finally { Pop-Location }
