param(
    [string]$QemuDir = "C:\Program Files\qemu",
    [string]$FirmwareCode = "",
    [string]$FirmwareVars = ""
)

$ErrorActionPreference = "Stop"

Push-Location (Join-Path $PSScriptRoot "..")

try {
    # 1. Locate QEMU
    Write-Host "[1/6] Locating QEMU..." -ForegroundColor Cyan

    $QemuExe = Join-Path $QemuDir "qemu-system-x86_64.exe"

    if (-not (Test-Path $QemuExe)) {
        $QemuExe = (Get-Command qemu-system-x86_64 `
            -ErrorAction Stop).Source
        $QemuDir = Split-Path $QemuExe -Parent
    }

    # 2. Locate UEFI Firmware
    Write-Host "[2/6] Locating UEFI firmware..." -ForegroundColor Cyan

    if (-not $FirmwareCode -and -not $FirmwareVars) {

        $Pairs = @(
            @{
                Code = "edk2-x86_64-code.fd"
                Vars = "edk2-i386-vars.fd"
            },
            @{
                Code = "OVMF_CODE_4M.fd"
                Vars = "OVMF_VARS_4M.fd"
            },
            @{
                Code = "OVMF_CODE.fd"
                Vars = "OVMF_VARS.fd"
            }
        )

        foreach ($Pair in $Pairs) {
            $CodeMatch = Get-ChildItem `
            -Path $QemuDir `
            -Recurse -File `
            -Filter $Pair.Code |
            Select-Object -First 1
        
        if ($CodeMatch) {
            $VarsPath = Join-Path `
                $CodeMatch.DirectoryName $Pair.Vars

            if (Test-Path $VarsPath) {
                $FirmwareCode = $CodeMatch.FullName
                $FirmwareVars = $VarsPath
                break
            }
        }
    }
}

        if (
        -not $FirmwareCode -or
        -not $FirmwareVars -or
        -not (Test-Path $FirmwareCode) -or
        -not (Test-Path $FirmwareVars)
    ) {
        throw "Compatible firmware pair not found."
    }

    $FirmwareCode = (Resolve-Path $FirmwareCode).Path
    $FirmwareVars = (Resolve-Path $FirmwareVars).Path

    Write-Host "CODE: $FirmwareCode"
    Write-Host "VARS: $FirmwareVars"

    # 3. Build project
    Write-Host "[3/6] Building Yugen Boot..." -ForegroundColor Cyan

    cargo build

    if ($LASTEXITCODE -ne 0) {
        throw "Rust build failed."
    }

    # 4. Prepare virtual EFI disk
    Write-Host "[4/6] Preparing virtual ESP..." -ForegroundColor Cyan

    New-Item `
        -ItemType Directory `
        -Force `
        "esp/EFI/BOOT" | Out-Null

    Copy-Item `
        "target/x86_64-unknown-uefi/debug/yugen-boot.efi" `
        "esp/EFI/BOOT/BOOTX64.EFI" `
        -Force

    # 5. Prepare virtual NVRAM
    Write-Host "[5/6] Preparing virtual firmware..." -ForegroundColor Cyan

    New-Item `
        -ItemType Directory `
        -Force firmware | Out-Null

    $LocalVars = "firmware/uefi-vars.fd"

    if (-not (Test-Path $LocalVars)) {
        Copy-Item $FirmwareVars $LocalVars
    }

    # 6. Launch QEMU
    Write-Host "[6/6] Starting QEMU..." -ForegroundColor Green

$QemuArgs = @(
        "-machine", "q35",
        "-accel", "tcg",
        "-m", "512M",
        "-drive", "if=pflash,format=raw,readonly=on,file=$FirmwareCode",
        "-drive", "if=pflash,format=raw,file=$LocalVars",
        "-drive", "if=none,id=esp_disk,file=fat:rw:esp,format=raw",
        "-device", "ich9-ahci,id=ahci",
        "-device", "ide-hd,drive=esp_disk,bus=ahci.0",
        "-vga", "std",
        "-nic", "none",
        "-boot", "menu=on"
    )

    & $QemuExe @QemuArgs

    if ($LASTEXITCODE -ne 0) {
        throw "QEMU exited with error."
    }

}
finally {
    Pop-Location

}