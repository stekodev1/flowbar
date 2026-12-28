#Requires -Version 5.1
<#
.SYNOPSIS
    Download the latest Flowbar release from GitHub, verify SHA-256, and install it on Windows 11.
#>
$ErrorActionPreference = 'Stop'

$repo = 'stekodev1/flowbar'
$base = "https://github.com/$repo/releases/latest/download"
$tmp  = Join-Path $env:TEMP ("flowbar-setup-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null

$exePath  = Join-Path $tmp 'flowbar.exe'
$hashPath = Join-Path $tmp 'flowbar.exe.sha256'

try {
    Write-Host '[Flowbar] Downloading latest release...' -ForegroundColor Cyan
    Invoke-WebRequest -Uri "$base/flowbar-x86_64.exe" -OutFile $exePath -UseBasicParsing
    Invoke-WebRequest -Uri "$base/flowbar-x86_64.exe.sha256" -OutFile $hashPath -UseBasicParsing

    $expected = (Get-Content $hashPath -Raw).Trim().Split()[0].ToUpperInvariant()
    $actual   = (Get-FileHash $exePath -Algorithm SHA256).Hash.ToUpperInvariant()
    if ($expected -ne $actual) {
        throw "SHA-256 mismatch! Expected $expected, got $actual."
    }
    Write-Host "[Flowbar] SHA-256 verified ($($actual.Substring(0, 12))...)" -ForegroundColor Green

    $installed = Join-Path $env:LOCALAPPDATA 'Programs\Flowbar\flowbar.exe'
    if ((Get-Process flowbar -ErrorAction SilentlyContinue) -and (Test-Path $installed)) {
        & $installed --quit
        for ($i = 0; $i -lt 15; $i++) {
            if (-not (Get-Process flowbar -ErrorAction SilentlyContinue)) { break }
            Start-Sleep -Milliseconds 100
        }
    }
    Get-Process flowbar -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 300

    Write-Host '[Flowbar] Installing and launching...' -ForegroundColor Cyan
    & $exePath --install

    $ser = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize'
    if (-not (Test-Path $ser)) { New-Item -Path $ser -Force | Out-Null }
    Set-ItemProperty -Path $ser -Name 'StartupDelayInMSec' -Value 0 -Type DWord

    Write-Host '[Flowbar] Done! Press Win + Space for Spotlight.' -ForegroundColor Green
} finally {
    Start-Sleep -Milliseconds 600
    Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
