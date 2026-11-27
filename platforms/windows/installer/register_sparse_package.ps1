<#
.SYNOPSIS
    Registers URU as a Windows 11 Sparse MSIX Package (Package with External Location).
    Enables native, top-level Windows 11 File Explorer context menu integration without "Show more options".
.DESCRIPTION
    Project Architect: Saleesh (https://github.com/saleesh4u)
    Requires Windows 10 Build 19041+ or Windows 11.
#>

[CmdletBinding()]
param(
    [string]$AppDir = $PSScriptRoot,
    [switch]$Silent
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

if (-not $Silent) {
    Write-Host "==================================================================" -ForegroundColor Cyan
    Write-Host " URU Windows 11 Modern Context Menu (Sparse Package MSIX) Reg" -ForegroundColor Cyan
    Write-Host "==================================================================" -ForegroundColor Cyan
}

# 1. Verify OS Support (Build 19041+)
$osBuild = [System.Environment]::OSVersion.Version.Build
if ($osBuild -lt 19041) {
    if (-not $Silent) {
        Write-Warning "Windows 10 build 19041 or Windows 11 is required for Sparse MSIX packages. (Detected Build: $osBuild)"
    }
    exit 0
}

$manifestPath = Join-Path $AppDir "AppxManifest.xml"
if (-not (Test-Path -LiteralPath $manifestPath)) {
    if (-not $Silent) {
        Write-Error "AppxManifest.xml not found at: $manifestPath"
    }
    exit 1
}

# 2. Only remove/re-register if installed from a different directory; same-location upgrades refresh in-place cleanly via COM DLL + Explorer reload
$existing = Get-AppxPackage -Name "URU.Archiving.Suite" -ErrorAction SilentlyContinue
if ($existing) {
    $normExisting = ""
    if ($existing.InstallLocation) { $normExisting = $existing.InstallLocation.TrimEnd('\') }
    $normApp = $AppDir.TrimEnd('\')
    if ($normExisting -ieq $normApp) {
        if (-not $Silent) {
            Write-Host "[i] Sparse package URU.Archiving.Suite is already registered at $AppDir." -ForegroundColor Gray
        }
        exit 0
    }
    try {
        Remove-AppxPackage -Package $existing.PackageFullName -ErrorAction SilentlyContinue
    }
    catch {
    }
}

# 3. Register Sparse Package
try {
    if (-not $Silent) {
        Write-Host "[+] Registering Sparse Package: $manifestPath" -ForegroundColor Yellow
        Write-Host "    External Location: $AppDir" -ForegroundColor Yellow
    }
    
    Add-AppxPackage -Register -Path $manifestPath -ExternalLocation $AppDir -ErrorAction Stop
    
    if (-not $Silent) {
        Write-Host "[✓] Successfully registered URU Windows 11 Top-Level Context Menu!" -ForegroundColor Green
    }
}
catch {
    $err = $_.Exception.Message
    if (-not $Silent) {
        Write-Warning "Direct registration returned: $err"
        Write-Host "[*] Attempting Developer Mode or certificate verification..." -ForegroundColor Gray
    }
    
    # If signing/trust is required, install self-signed root cert if present
    $cerFile = Join-Path $AppDir "uru_package.cer"
    if (Test-Path -LiteralPath $cerFile) {
        try {
            Import-Certificate -FilePath $cerFile -CertStoreLocation "Cert:\CurrentUser\Root" -ErrorAction SilentlyContinue | Out-Null
            Add-AppxPackage -Register -Path $manifestPath -ExternalLocation $AppDir -ErrorAction Stop
            if (-not $Silent) {
                Write-Host "[✓] Registered successfully after certificate trust verification!" -ForegroundColor Green
            }
            exit 0
        }
        catch {
            # Log failure
        }
    }
    
    if (-not $Silent) {
        Write-Host "[!] Notice: On some Windows 11 systems, Windows Developer Mode must be enabled to register unsigned sparse manifests." -ForegroundColor DarkYellow
        Write-Host "    To enable: Settings -> System -> For developers -> Developer Mode: ON" -ForegroundColor DarkYellow
    }
}
