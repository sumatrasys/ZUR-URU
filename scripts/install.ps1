# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u
#
# URU Universal Systems Archiver - Windows PowerShell Web Installer

$ErrorActionPreference = "Stop"

$repo = "sumatrasys/ZUR-URU"
$githubUrl = "https://github.com/$repo"
$binaryName = "uru.exe"

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "  URU Universal Systems Archiver - Windows Setup Engine   " -ForegroundColor Cyan
Write-Host "  Safe-by-default, Hardware-saturating Systems Archiver   " -ForegroundColor DarkCyan
Write-Host "==========================================================" -ForegroundColor Cyan

# 1. Architecture Check
$arch = [System.Environment]::GetEnvironmentVariable("PROCESSOR_ARCHITECTURE")
if ($arch -ne "AMD64" -and $arch -ne "ARM64") {
    Write-Error "Unsupported Windows architecture: $arch. URU requires 64-bit Windows."
    exit 1
}

$target = "x86_64-pc-windows-msvc"

# 2. Determine Installation Directory
$installDir = "$env:LOCALAPPDATA\Programs\uru"
if (-not (Test-Path -Path $installDir)) {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
}

$finalExe = Join-Path $installDir $binaryName
$downloadUrl = "$githubUrl/releases/latest/download/uru-$target.zip"
$tmpZip = Join-Path $env:TEMP "uru-win.zip"

Write-Host "==> Downloading URU package from $downloadUrl..." -ForegroundColor Green

try {
    [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $downloadUrl -OutFile $tmpZip -UseBasicParsing
    Expand-Archive -Path $tmpZip -DestinationPath $installDir -Force
    Remove-Item -Path $tmpZip -Force
} catch {
    Write-Warning "Precompiled release package not yet reachable online at $downloadUrl."
    Write-Host "Attempting fallback installation via Cargo if Rust is present..." -ForegroundColor Yellow
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "==> Compiling via 'cargo install --locked uru-cli'..." -ForegroundColor Green
        cargo install --locked uru-cli --root (Split-Path $installDir -Parent)
        Write-Host "✔ Successfully installed URU from crates.io!" -ForegroundColor Green
        exit 0
    } else {
        Write-Error "Failed to download binary and Cargo is not available. Please visit $githubUrl/releases"
        exit 1
    }
}

# 3. Environment PATH Update
$userPath = [System.Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*$installDir*") {
    Write-Host "==> Adding $installDir to User PATH..." -ForegroundColor Green
    [System.Environment]::SetEnvironmentVariable("PATH", "$userPath;$installDir", "User")
    $env:PATH = "$env:PATH;$installDir"
}

# 4. Context Menu Integration
$regScript = @"
Windows Registry Editor Version 5.00

[HKEY_CURRENT_USER\Software\Classes\*\shell\uru.extract]
@="Extract with URU"
"Icon"="\"$($finalExe.Replace('\', '\\'))\",0"

[HKEY_CURRENT_USER\Software\Classes\*\shell\uru.extract\command]
@="\"$($finalExe.Replace('\', '\\'))\" x \"%1\" -o \"%1_extracted\""

[HKEY_CURRENT_USER\Software\Classes\*\shell\uru.mount]
@="Mount with URU Ghost-VFS"
"Icon"="\"$($finalExe.Replace('\', '\\'))\",0"

[HKEY_CURRENT_USER\Software\Classes\*\shell\uru.mount\command]
@="\"$($finalExe.Replace('\', '\\'))\" mount \"%1\" \"%1_mount\""
"@

$regPath = Join-Path $installDir "uru_context_menu.reg"
Set-Content -Path $regPath -Value $regScript
Write-Host "==> Generated shell context menu registry script at $regPath" -ForegroundColor Green

# 5. Zero-Residue Manifest
$configDir = Join-Path $env:USERPROFILE ".config\uru"
if (-not (Test-Path -Path $configDir)) {
    New-Item -ItemType Directory -Path $configDir -Force | Out-Null
}

$manifestPath = Join-Path $configDir "install-manifest.json"
$manifest = @"
{
  "version": "latest",
  "install_time_secs": $([DateTimeOffset]::UtcNow.ToUnixTimeSeconds()),
  "binaries": [
    "$($finalExe.Replace('\', '\\'))"
  ],
  "capability_packs": [],
  "shell_integrations": [
    "$($regPath.Replace('\', '\\'))"
  ],
  "config_files": [
    "$($configDir.Replace('\', '\\'))"
  ],
  "registry_keys": [
    "HKEY_CURRENT_USER\\Software\\Classes\\*\\shell\\uru.extract",
    "HKEY_CURRENT_USER\\Software\\Classes\\*\\shell\\uru.mount"
  ]
}
"@
Set-Content -Path $manifestPath -Value $manifest

Write-Host "`n✔ URU Installation Complete!" -ForegroundColor Green
Write-Host "Binary Location: $finalExe" -ForegroundColor Cyan
Write-Host "`nRun 'uru --help' in a new PowerShell window to verify installation." -ForegroundColor Yellow
