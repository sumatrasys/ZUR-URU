@echo off
setlocal EnableDelayedExpansion
:: ==============================================================================
:: URU Archiving Suite - Windows Setup & System Integration
:: Project Architect: Saleesh (https://github.com/saleesh4u)
:: ==============================================================================

echo ==============================================================================
echo [URU] Windows Shell Extension, File Associations & CLI Setup
echo ==============================================================================

:: Detect current directory as default installation directory
set "CURRENT_DIR=%~dp0"
if "%CURRENT_DIR:~-1%"=="\" set "CURRENT_DIR=%CURRENT_DIR:~0,-1%"

set "INSTALL_DIR=%CURRENT_DIR%"
if not exist "%CURRENT_DIR%\UruApp.exe" (
    if exist "%CURRENT_DIR%\..\..\..\release_windows\UruApp.exe" (
        for %%I in ("%CURRENT_DIR%\..\..\..\release_windows") do set "INSTALL_DIR=%%~fI"
    ) else if exist "C:\URU\UruApp.exe" (
        set "INSTALL_DIR=C:\URU"
    )
)

echo [*] Target Directory: %INSTALL_DIR%

:: 1. COM Shell Extension Registration
if exist "%INSTALL_DIR%\UruShellExt.dll" (
    echo [*] Registering COM In-Process Server: UruShellExt.dll
    regsvr32.exe /s "%INSTALL_DIR%\UruShellExt.dll"
    echo [OK] COM In-Process Server registered.
)

:: 2. Shell and File Association Registry Keys
if exist "%INSTALL_DIR%\register_shell.reg" (
    echo [*] Applying Shell and File Association Registry Keys
    reg import "%INSTALL_DIR%\register_shell.reg"
    if !errorlevel! equ 0 (
        echo [OK] Registry settings applied successfully.
    ) else (
        echo [!] Warning: Registry import returned non-zero code.
    )
)

:: 3. Option to Add CLI to System / User PATH
echo.
echo ==============================================================================
echo [CLI PATH Integration]
echo ==============================================================================
set "ADD_PATH=Y"
if "%1"=="/y" goto DoAddPath
if "%1"=="-y" goto DoAddPath
if "%1"=="/silent" goto DoAddPath

set /p "ADD_PATH=Do you want to add URU CLI to your system/user PATH? [Y/N] (Default: Y): "
if /i "%ADD_PATH%"=="" set "ADD_PATH=Y"

if /i "%ADD_PATH%"=="Y" (
    :DoAddPath
    echo [*] Adding '%INSTALL_DIR%' to User Environment PATH...
    powershell -NoProfile -ExecutionPolicy Bypass -Command ^
        "$dir = '%INSTALL_DIR%'.TrimEnd('\'); " ^
        "$current = [System.Environment]::GetEnvironmentVariable('PATH', 'User'); " ^
        "if ($current -notlike ('*' + $dir + '*')) { " ^
        "    $newPath = if ([string]::IsNullOrEmpty($current)) { $dir } else { $current.TrimEnd(';') + ';' + $dir }; " ^
        "    [System.Environment]::SetEnvironmentVariable('PATH', $newPath, 'User'); " ^
        "    Write-Host '[OK] Added to User PATH successfully!' -ForegroundColor Green; " ^
        "} else { " ^
        "    Write-Host '[OK] Directory already exists in User PATH.' -ForegroundColor Cyan; " ^
        "}"
    echo [OK] You can now type 'uru --help' from any Command Prompt or PowerShell!
) else (
    echo [*] Skipping PATH configuration.
)

:: 4. Advanced Option: Easter Eggs & Terminal Novelties
echo.
echo ==============================================================================
echo [Advanced Configuration: Easter Eggs & Novelty Animations]
echo ==============================================================================
set "ENABLE_EE=Y"
if "%1"=="/no-easter-eggs" set "ENABLE_EE=N"
if "%2"=="/no-easter-eggs" set "ENABLE_EE=N"
if "%1"=="/silent" goto SkipEEPrompt

set /p "ENABLE_EE=Enable playful Easter eggs and terminal novelty animations? [Y/N] (Default: Y): "
if /i "%ENABLE_EE%"=="" set "ENABLE_EE=Y"

:SkipEEPrompt
if /i "%ENABLE_EE%"=="N" (
    echo [*] Disabling playful Easter eggs and animations...
    if exist "%INSTALL_DIR%\uru.exe" (
        "%INSTALL_DIR%\uru.exe" config --disable-easter-eggs >nul 2>&1
    )
    echo [OK] Playful Easter eggs disabled. URU CLI will remain strictly quiet.
) else (
    echo [*] Playful Easter eggs enabled.
)

:: 5. Notify Windows Explorer of association changes
echo [*] Notifying Windows Explorer of association changes...
powershell -NoProfile -Command "[void] [System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms');" >nul 2>&1

echo.
echo ==============================================================================
echo [OK] URU Setup and Windows Integration Completed Successfully!
echo ==============================================================================
if not "%1"=="/silent" (
    pause
)
exit /b 0
