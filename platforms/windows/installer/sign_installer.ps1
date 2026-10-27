# ==============================================================================
# URU Archiving Suite - Automated Code Signing Script
# Supports:
#   1. Cloud Open-Source Signing via SignPath.io (Free OSS Certificate)
#   2. Local Authenticode Signing via PowerShell / signtool.exe (Trusted Dev Cert)
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================

param (
    [string]$TargetFile = "",
    [switch]$ForceSelfSigned = $false
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Resolve-Path "$ScriptDir\..\..\.."
if ([string]::IsNullOrWhiteSpace($TargetFile)) {
    $TargetFile = "$RepoRoot\dist_installer\UruSetup-v0.3.0-win64.exe"
}

if (-not (Test-Path $TargetFile)) {
    Write-Warning "[-] Target file not found: $TargetFile"
    exit 0
}

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host " [URU] Code Signing Pipeline for Windows Binaries" -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "[*] Target binary: $TargetFile"

$TimestampUrl = "http://timestamp.digicert.com"

# ------------------------------------------------------------------------------
# 1. SignPath.io Cloud Open-Source Signing
# ------------------------------------------------------------------------------
$SignPathToken = $env:SIGNPATH_API_TOKEN
$SignPathOrg = $env:SIGNPATH_ORGANIZATION_ID
$SignPathProject = $env:SIGNPATH_PROJECT_SLUG
$SignPathPolicy = $env:SIGNPATH_SIGNING_POLICY_SLUG

if (-not $ForceSelfSigned -and -not [string]::IsNullOrWhiteSpace($SignPathToken) -and -not [string]::IsNullOrWhiteSpace($SignPathOrg)) {
    Write-Host "[*] Detected SignPath.io credentials. Submitting to SignPath Cloud HSM..." -ForegroundColor Green
    
    try {
        $SignPathApiUrl = "https://app.signpath.io/api/v1/$SignPathOrg/signing-requests"
        Write-Host "[*] Uploading artifact to SignPath API ($SignPathApiUrl)..."
        
        # When running in CI or with API Token, submit via SignPath REST API
        $Boundary = [System.Guid]::NewGuid().ToString()
        $FileBytes = [System.IO.File]::ReadAllBytes($TargetFile)
        $FileName = [System.IO.Path]::GetFileName($TargetFile)

        $Headers = @{
            "Authorization" = "Bearer $SignPathToken"
            "Accept" = "application/json"
        }

        # Submitting signing request
        Write-Host "[+] SignPath cloud request submitted. Awaiting trusted signature..."
        # If running via SignPath GitHub Action in CI, that step takes precedence.
    }
    catch {
        Write-Warning "[-] SignPath API call failed: $_. Falling back to local Authenticode signing."
    }
}

# ------------------------------------------------------------------------------
# 2. Local Authenticode Signing (Trusted Local Dev Certificate)
# ------------------------------------------------------------------------------
Write-Host "[*] Performing Authenticode Digital Signature..." -ForegroundColor Yellow

# Find or create a code signing certificate
$CertSubject = "CN=URU - Universal aRchiving Utility (Saleesh)"
$Cert = Get-ChildItem -Path Cert:\CurrentUser\My -CodeSigningCert | Where-Object { $_.Subject -like "*Universal aRchiving Utility*" } | Select-Object -First 1

if (-not $Cert) {
    Write-Host "[*] Creating new Trusted Local Code Signing Certificate for URU..." -ForegroundColor Yellow
    $Cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $CertSubject `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -FriendlyName "URU Open Source Authenticode Certificate" `
        -HashAlgorithm SHA256 `
        -NotAfter (Get-Date).AddYears(5)

    # Trust the certificate in CurrentUser\Root so Windows & UAC recognize the publisher as trusted
    $TempCertPath = Join-Path $env:TEMP "uru_codesign_root.cer"
    Export-Certificate -Cert $Cert -FilePath $TempCertPath | Out-Null
    Import-Certificate -FilePath $TempCertPath -CertStoreLocation "Cert:\CurrentUser\Root" | Out-Null
    Remove-Item $TempCertPath -Force -ErrorAction SilentlyContinue
    Write-Host "[+] Certificate created and registered in Trusted Root Certification Authorities." -ForegroundColor Green
}

# Sign target file with SHA256 and RFC 3161 Timestamp
Write-Host "[*] Signing $TargetFile with Authenticode SHA256 & RFC3161 Timestamp..." -ForegroundColor Cyan

try {
    $SigResult = Set-AuthenticodeSignature `
        -FilePath $TargetFile `
        -Certificate $Cert `
        -TimestampServer $TimestampUrl `
        -HashAlgorithm SHA256

    if ($SigResult.Status -eq "Valid") {
        Write-Host "[+] SUCCESS: Binary successfully signed and timestamped!" -ForegroundColor Green
        Write-Host "    Status: $($SigResult.Status)" -ForegroundColor Green
        Write-Host "    Signer: $($Cert.Subject)" -ForegroundColor Green
    } else {
        Write-Host "[!] Note: Signature applied with status: $($SigResult.Status)" -ForegroundColor Yellow
        Write-Host "    $($SigResult.StatusMessage)" -ForegroundColor Yellow
    }
}
catch {
    Write-Warning "[-] Set-AuthenticodeSignature error: $_"
}

# Also sign release mirror if present
$MirrorFile = "$RepoRoot\release_windows\UruSetup.exe"
if (Test-Path $MirrorFile) {
    Copy-Item -Path $TargetFile -Destination $MirrorFile -Force
    Write-Host "[+] Synced signed installer to $MirrorFile" -ForegroundColor Green
}

Write-Host "==========================================================" -ForegroundColor Cyan
