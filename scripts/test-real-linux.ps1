param(
    [Parameter(Mandatory = $true)]
    [string]$ImagePath,
    [string]$QemuDir = "C:\Program Files\qemu",
    [ValidateRange(0, 65535)]
    [int]$MonitorPort = 0,
    [switch]$Headless
)

$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Target = (Resolve-Path (Join-Path $Root "target")).Path.TrimEnd('\') + '\'
$Image = (Resolve-Path -LiteralPath $ImagePath).Path
if (-not $Image.StartsWith($Target, [StringComparison]::OrdinalIgnoreCase) -or
    [IO.Path]::GetExtension($Image) -ne '.qcow2' -or $Image.Contains(',')) {
    throw "ImagePath must be a local qcow2 file inside the project's target directory."
}
$Qemu = Join-Path $QemuDir "qemu-system-x86_64.exe"
$Code = Join-Path $QemuDir "share/edk2-x86_64-code.fd"
$Vars = Join-Path $QemuDir "share/edk2-i386-vars.fd"
foreach ($File in @($Qemu, $Code, $Vars)) {
    if (-not (Test-Path -LiteralPath $File -PathType Leaf)) { throw "Missing file: $File" }
}

Push-Location $Root
try {
    & cargo build --locked
    if ($LASTEXITCODE -ne 0) { throw "Yugen build failed." }
    $Run = Join-Path $Target ("m5-linux-run/" + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path (Join-Path $Run 'esp/EFI/BOOT') -Force | Out-Null
    Copy-Item -LiteralPath 'target/x86_64-unknown-uefi/debug/yugen-boot.efi' `
        -Destination (Join-Path $Run 'esp/EFI/BOOT/BOOTX64.EFI')
    Copy-Item -LiteralPath $Vars -Destination (Join-Path $Run 'vars.fd')
    Write-Host "Isolated run: $Run"
    Write-Host "Linux image is attached using QEMU's temporary snapshot; networking is disabled."
    Push-Location $Run
    try {
        $ArgsQemu = @(
            '-machine', 'q35', '-accel', 'tcg', '-m', '1024M', '-smp', '2',
            '-drive', "if=pflash,format=raw,readonly=on,file=$Code",
            '-drive', 'if=pflash,format=raw,file=vars.fd',
            '-drive', 'if=none,id=esp_disk,file=fat:rw:esp,format=raw',
            '-device', 'ich9-ahci,id=ahci',
            '-device', 'ide-hd,drive=esp_disk,bus=ahci.0,bootindex=1',
            '-drive', "if=none,id=linux_disk,file=$Image,format=qcow2,snapshot=on",
            '-device', 'virtio-blk-pci,drive=linux_disk',
            '-vga', 'std', '-nic', 'none', '-serial', 'file:linux-serial.log'
        )
        if ($MonitorPort -ne 0) {
            $ArgsQemu += @('-monitor', "tcp:127.0.0.1:$MonitorPort,server=on,wait=off")
        }
        if ($Headless) { $ArgsQemu += @('-display', 'none') }
        & $Qemu @ArgsQemu
        if ($LASTEXITCODE -ne 0) { throw "QEMU exited with error $LASTEXITCODE." }
    } finally { Pop-Location }
} finally { Pop-Location }
