<#
.SYNOPSIS
    Unregisters URU Windows 11 Sparse MSIX Package.
.DESCRIPTION
    Project Architect: Saleesh (https://github.com/saleesh4u)
#>

[CmdletBinding()]
param([switch]$Silent)

$ErrorActionPreference = "SilentlyContinue"

try {
    $packages = Get-AppxPackage -Name "URU.Archiving.Suite" -ErrorAction SilentlyContinue
    foreach ($pkg in $packages) {
        if (-not $Silent) {
            Write-Host "[-] Removing Sparse Package: $($pkg.PackageFullName)" -ForegroundColor Yellow
        }
        Remove-AppxPackage -Package $pkg.PackageFullName -ErrorAction SilentlyContinue
    }
    if (-not $Silent) {
        Write-Host "[✓] Unregistered URU Sparse Package." -ForegroundColor Green
    }
}
catch {
    if (-not $Silent) {
        Write-Warning "Failed to unregister sparse package: $_"
    }
}
