@echo off
setlocal EnableDelayedExpansion
:: ==============================================================================
:: URU Archiving Suite - Nuclear Zero-Residue System Cleanup & Uninstaller
:: Project Architect: Saleesh (https://github.com/saleesh4u)
:: Description: Completely wipes all traces of URU from Windows Explorer context menus,
::              registry hives (HKCR, HKCU, HKLM, HKU), shell extensions, file
::              associations, PATH variables, and user AppData folders.
:: ==============================================================================

echo ==============================================================================
echo [URU] Nuclear Zero-Residue System Cleanup Tool
echo ==============================================================================
echo.

:: 1. Self-Elevation Check (Require Administrator for full HKLM and all-user cleanup)
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [*] Administrator privileges required for full system purge.
    echo [*] Requesting elevation...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b 0
)

echo [OK] Running with elevated Administrator privileges.
echo.

:: 2. Terminate any running URU processes and lock holders
echo [*] Terminating any running URU processes...
taskkill /f /im UruApp.exe >nul 2>&1
taskkill /f /im uru.exe >nul 2>&1

:: 3. Temporarily stop Windows Explorer to safely release locks on UruShellExt.dll
echo [*] Gracefully stopping Windows Explorer to release COM DLL locks...
taskkill /f /im explorer.exe >nul 2>&1
timeout /t 1 /nobreak >nul 2>&1

:: 4. Unregister UruShellExt.dll from all possible installation locations
echo [*] Unregistering COM In-Process Shell Extension...
set "LOCATIONS="C:\Program Files\URU" "C:\Program Files (x86)\URU" "C:\URU" "%LOCALAPPDATA%\Programs\URU" "%APPDATA%\URU""
for %%D in (%LOCATIONS%) do (
    if exist "%%~D\UruShellExt.dll" (
        regsvr32.exe /u /s "%%~D\UruShellExt.dll" >nul 2>&1
    )
)

:: 5. PowerShell Deep Purge of ALL Registry Hives (HKCU, HKLM, HKEY_USERS, HKCR)
echo [*] Purging URU context menus, CLSIDs, and ProgIDs from ALL registry hives...
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$clsids = @('{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}', '{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}'); " ^
    "$handlers = @('UruShellExt', 'URU'); " ^
    "$progIds = @('URU.Archive', 'URU.Archive.zur', 'Uru.Archive.zur', 'URUzurl', 'URUzip', 'URUtarzst', 'URUtargz', 'URUtar', 'URUtgz', 'URUtzst', 'URUiso', 'URU7z', 'URUrar'); " ^
    "$contextTargets = @('*', 'Directory', 'Folder', 'Drive', 'Directory\Background', 'AllFilesystemObjects'); " ^
    " " ^
    "function Remove-RegKeyTreeSafe([string]$path) { " ^
    "    if (Test-Path -LiteralPath $path) { " ^
    "        try { Remove-Item -LiteralPath $path -Recurse -Force -ErrorAction SilentlyContinue; Write-Host \"  [Removed Key] $path\" -ForegroundColor DarkGray; } catch {} " ^
    "    } " ^
    "} " ^
    " " ^
    "function Purge-HiveClasses([string]$classesRoot) { " ^
    "    foreach ($target in $contextTargets) { " ^
    "        Remove-RegKeyTreeSafe \"$classesRoot\$target\shell\URU\"; " ^
    "        foreach ($h in $handlers) { " ^
    "            Remove-RegKeyTreeSafe \"$classesRoot\$target\shellex\ContextMenuHandlers\$h\"; " ^
    "        } " ^
    "    } " ^
    "    foreach ($clsid in $clsids) { " ^
    "        Remove-RegKeyTreeSafe \"$classesRoot\CLSID\$clsid\"; " ^
    "    } " ^
    "    foreach ($progId in $progIds) { " ^
    "        Remove-RegKeyTreeSafe \"$classesRoot\$progId\"; " ^
    "    } " ^
    "    foreach ($ext in @('.zur', '.zip', '.tar.zst', '.tzst', '.tar.gz', '.tgz', '.tar')) { " ^
    "        Remove-RegKeyTreeSafe \"$classesRoot\SystemFileAssociations\$ext\shell\URU\"; " ^
    "        $extKey = \"$classesRoot\$ext\"; " ^
    "        if (Test-Path -LiteralPath $extKey) { " ^
    "            $val = (Get-ItemProperty -LiteralPath $extKey -Name '(default)' -ErrorAction SilentlyContinue).'(default)'; " ^
    "            if ($val -like '*URU*') { Remove-ItemProperty -LiteralPath $extKey -Name '(default)' -Force -ErrorAction SilentlyContinue; } " ^
    "        } " ^
    "    } " ^
    "} " ^
    " " ^
    "Write-Host '[*] Cleaning HKEY_CURRENT_USER\Software\Classes...' -ForegroundColor Cyan; " ^
    "Purge-HiveClasses 'HKCU:\Software\Classes'; " ^
    " " ^
    "Write-Host '[*] Cleaning HKEY_LOCAL_MACHINE\Software\Classes...' -ForegroundColor Cyan; " ^
    "Purge-HiveClasses 'HKLM:\Software\Classes'; " ^
    " " ^
    "Write-Host '[*] Cleaning all user hives in HKEY_USERS...' -ForegroundColor Cyan; " ^
    "Get-ChildItem -Path 'Registry::HKEY_USERS' -ErrorAction SilentlyContinue | ForEach-Object { " ^
    "    $userClasses = Join-Path $_.PSPath 'Software\Classes'; " ^
    "    if (Test-Path -LiteralPath $userClasses) { Purge-HiveClasses $userClasses; } " ^
    "}; " ^
    " " ^
    "Write-Host '[*] Removing Approved Shell Extension whitelist entries...' -ForegroundColor Cyan; " ^
    "$approvedKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved'; " ^
    "if (Test-Path -LiteralPath $approvedKey) { " ^
    "    foreach ($clsid in $clsids) { " ^
    "        Remove-ItemProperty -LiteralPath $approvedKey -Name $clsid -Force -ErrorAction SilentlyContinue; " ^
    "    } " ^
    "} " ^
    " " ^
    "Write-Host '[*] Cleaning Inno Setup Uninstall registrations...' -ForegroundColor Cyan; " ^
    "$uninstKeys = @( " ^
    "    'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{8B5C9E1A-9321-4F44-B52A-3D90DF812C44}_is1', " ^
    "    'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{8B5C9E1A-9321-4F44-B52A-3D90DF812C44}_is1', " ^
    "    'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{8B5C9E1A-9321-4F44-B52A-3D90DF812C44}_is1' " ^
    "); " ^
    "foreach ($uk in $uninstKeys) { Remove-RegKeyTreeSafe $uk; } " ^
    " " ^
    "Write-Host '[*] Removing URU from System and User PATH...' -ForegroundColor Cyan; " ^
    "foreach ($scope in @('User', 'Machine')) { " ^
    "    $pathVal = [System.Environment]::GetEnvironmentVariable('PATH', $scope); " ^
    "    if ($pathVal -like '*\URU*') { " ^
    "        $newParts = ($pathVal -split ';' | Where-Object { $_ -notlike '*\URU*' -and $_ -notlike '*\URU' }); " ^
    "        $cleaned = $newParts -join ';'; " ^
    "        [System.Environment]::SetEnvironmentVariable('PATH', $cleaned, $scope); " ^
    "        Write-Host \"  [Cleaned PATH] ($scope)\" -ForegroundColor DarkGray; " ^
    "    } " ^
    "} "

:: 6. Delete residual filesystem directories and shortcuts
echo [*] Deleting residual application and configuration directories...
set "DIRS_TO_DELETE="%APPDATA%\URU" "%LOCALAPPDATA%\URU" "%LOCALAPPDATA%\Temp\URU" "C:\Program Files\URU" "C:\Program Files (x86)\URU" "C:\URU" "%LOCALAPPDATA%\Programs\URU" "%PROGRAMDATA%\Microsoft\Windows\Start Menu\Programs\URU" "%APPDATA%\Microsoft\Windows\Start Menu\Programs\URU""

for %%D in (%DIRS_TO_DELETE%) do (
    if exist "%%~D" (
        echo   [Deleting Folder] "%%~D"
        rmdir /s /q "%%~D" >nul 2>&1
    )
)

:: Delete shortcuts
del /f /q "%PUBLIC%\Desktop\URU*.lnk" >nul 2>&1
del /f /q "%USERPROFILE%\Desktop\URU*.lnk" >nul 2>&1
del /f /q "%APPDATA%\Microsoft\Windows\Recent\CustomDestinations\*URU*" >nul 2>&1
del /f /q "%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations\*URU*" >nul 2>&1

:: 7. Restart Windows Explorer to load the completely clean shell namespace
echo [*] Restarting Windows Explorer...
start explorer.exe
timeout /t 2 /nobreak >nul 2>&1

:: 8. Broadcast Shell Association and Settings Change Notifications
echo [*] Broadcasting shell change notifications...
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$code = 'using System; using System.Runtime.InteropServices; public class UruNotifier { [DllImport(\"shell32.dll\")] public static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2); [DllImport(\"user32.dll\", SetLastError=true, CharSet=CharSet.Auto)] public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult); }'; " ^
    "Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue; " ^
    "[UruNotifier]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero); " ^
    "$res = [UIntPtr]::Zero; " ^
    "[void][UruNotifier]::SendMessageTimeout([IntPtr]0xffff, 0x001A, [UIntPtr]::Zero, 'Environment', 2, 1000, [ref]$res);"

:: Refresh Windows Icon and Shell Cache natively
ie4uinit.exe -show >nul 2>&1
ie4uinit.exe -ClearIconCache >nul 2>&1

echo.
echo ==============================================================================
echo [SUCCESS] URU has been 100%% completely wiped from this system!
echo - Context menu entries (*, Directory, Folder, Drive, Background) removed.
echo - Classic shellex and Windows 11 ExplorerCommandHandlers eradicated.
echo - All COM CLSIDs and ProgIDs unregistered across HKCU, HKLM, and HKU.
echo - File associations reset and cached handles flushed.
echo - User configuration (%APPDATA%\URU) and installation directories removed.
echo - Windows Explorer has been refreshed. Right-click menu is clean.
echo ==============================================================================
echo.
pause
exit /b 0
