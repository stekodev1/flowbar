#Requires -Version 5.1
<#
.SYNOPSIS
    Build Flowbar in release mode and install it permanently with instant Windows logon startup.
#>
$ErrorActionPreference = 'Stop'

Write-Host '[Flowbar] Building release binary...' -ForegroundColor Cyan
Push-Location $PSScriptRoot
try {
    cargo build --release --locked -p flowbar-shell
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    $exe = Join-Path $PSScriptRoot 'target\release\flowbar.exe'
    if (-not (Test-Path $exe)) { throw "Binary not found: $exe" }

    Write-Host '[Flowbar] Stopping any running instance...' -ForegroundColor DarkGray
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

    Write-Host '[Flowbar] Installing to %LOCALAPPDATA%\Programs\Flowbar and launching...' -ForegroundColor Cyan
    & $exe --install

    # Remove Windows Explorer's artificial ~10s startup app delay for instant boot.
    $ser = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize'
    if (-not (Test-Path $ser)) { New-Item -Path $ser -Force | Out-Null }
    Set-ItemProperty -Path $ser -Name 'StartupDelayInMSec' -Value 0 -Type DWord

    Write-Host '[Flowbar] Installed and running!' -ForegroundColor Green
} finally {
    Pop-Location
}
