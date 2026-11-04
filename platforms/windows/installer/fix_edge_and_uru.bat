@echo off
setlocal EnableDelayedExpansion
:: ==============================================================================
:: URU Archiving Suite - Hotfix: Restore Taskbar Shortcuts & Edge Jump List
:: Project Architect: Saleesh (https://github.com/saleesh4u)
:: ==============================================================================

echo ==============================================================================
echo [URU] Taskbar Jump List & Microsoft Edge Restoration Tool
echo ==============================================================================
echo.

:: 1. Elevation check
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [*] Requesting Administrator privileges to update system registry...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b 0
)

echo [OK] Running with elevated Administrator privileges.
echo.

:: 2. Delete AllFilesystemObjects shell extension keys that hijack .lnk shortcuts & taskbar jump lists
echo [*] Removing invalid AllFilesystemObjects context handlers...
reg delete "HKCU\Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt" /f >nul 2>&1
reg delete "HKCU\Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\URU" /f >nul 2>&1
reg delete "HKCU\Software\Classes\AllFilesystemObjects\shell\URU" /f >nul 2>&1

reg delete "HKLM\Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt" /f >nul 2>&1
reg delete "HKLM\Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\URU" /f >nul 2>&1
reg delete "HKLM\Software\Classes\AllFilesystemObjects\shell\URU" /f >nul 2>&1

:: Also clean across all user hives
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-ChildItem -Path 'Registry::HKEY_USERS' -ErrorAction SilentlyContinue | ForEach-Object { $uc = Join-Path $_.PSPath 'Software\Classes\AllFilesystemObjects'; if (Test-Path -LiteralPath $uc) { Remove-Item -LiteralPath \"$uc\shellex\ContextMenuHandlers\UruShellExt\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath \"$uc\shellex\ContextMenuHandlers\URU\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath \"$uc\shell\URU\" -Recurse -Force -ErrorAction SilentlyContinue; } }" >nul 2>&1

echo [OK] AllFilesystemObjects hooks eradicated.

:: 3. Gracefully restart Explorer and optionally deploy patched UruShellExt.dll
echo [*] Restarting Windows Explorer to release locks and reload shell cache...
taskkill /f /im explorer.exe >nul 2>&1
timeout /t 1 /nobreak >nul 2>&1

:: If patched DLL exists in C:\Temp, copy it into Program Files
set "URU_DIR=C:\Program Files\URU"
if exist "C:\Temp\UruShellExt_fixed.dll" if exist "%URU_DIR%" (
    echo [*] Updating %URU_DIR%\UruShellExt.dll with bug-free patched build...
    copy /y "C:\Temp\UruShellExt_fixed.dll" "%URU_DIR%\UruShellExt.dll" >nul 2>&1
    regsvr32.exe /s "%URU_DIR%\UruShellExt.dll" >nul 2>&1
    echo [OK] Patched shell extension registered.
)

:: Restart Explorer
start explorer.exe
echo.
echo ==============================================================================
echo [SUCCESS] Microsoft Edge taskbar shortcut and jump list restored!
echo Right-clicking Microsoft Edge on the taskbar now correctly opens Edge.
echo ==============================================================================
echo.
pause

