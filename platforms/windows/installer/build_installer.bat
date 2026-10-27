@echo off
setlocal EnableDelayedExpansion
:: ==============================================================================
:: URU Archiving Suite - Automated Inno Setup 7 Compiler Script (Windows Batch)
:: Project Architect: Saleesh (https://github.com/saleesh4u)
:: ==============================================================================

set "SCRIPT_DIR=%~dp0"
if "%SCRIPT_DIR:~-1%"=="\" set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"
set "REPO_ROOT=%SCRIPT_DIR%\..\..\.."

set "ISCC=C:\Program Files\Inno Setup 7\ISCC.exe"
if not exist "%ISCC%" set "ISCC=C:\Program Files (x86)\Inno Setup 7\ISCC.exe"

if not exist "%ISCC%" (
    echo [-] Error: Inno Setup 7 compiler (ISCC.exe) not found.
    echo     Please ensure Inno Setup 7 is installed in: C:\Program Files\Inno Setup 7
    pause
    exit /b 1
)

echo [*] Compiling URU Archiving Suite Installer with Inno Setup 7...
"%ISCC%" "%SCRIPT_DIR%\uru_setup.iss"

if %ERRORLEVEL% equ 0 (
    echo.
    echo [+] Compilation successful!
    if exist "%REPO_ROOT%\dist_installer\UruSetup-v0.3.0-win64.exe" (
        copy /y "%REPO_ROOT%\dist_installer\UruSetup-v0.3.0-win64.exe" "%REPO_ROOT%\release_windows\UruSetup.exe" >nul
        echo     Saved to: %REPO_ROOT%\release_windows\UruSetup.exe
        echo.
        echo [*] Running automated digital code signing...
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%\sign_installer.ps1"
    )
) else (
    echo [-] Installer build failed with error code %ERRORLEVEL%.
)

pause
exit /b %ERRORLEVEL%
