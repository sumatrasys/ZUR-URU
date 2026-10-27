@echo off
setlocal EnableDelayedExpansion
:: ==============================================================================
:: URU Archiving Suite - Windows Shell & Context Menu Clean Removal
:: Project Architect: Saleesh (https://github.com/saleesh4u)
:: ==============================================================================

echo [URU] Thoroughly removing Shell Extension, Context Menus, and File Associations...

:: Run unregister COM DLL if present
set "LOCATIONS="C:\Program Files\URU" "C:\Program Files (x86)\URU" "C:\URU" "%LOCALAPPDATA%\Programs\URU" "%APPDATA%\URU" "%~dp0""
for %%D in (%LOCATIONS%) do (
    if exist "%%~D\UruShellExt.dll" (
        regsvr32.exe /u /s "%%~D\UruShellExt.dll" >nul 2>&1
    )
)

:: PowerShell Deep Purge of all context menu keys from HKCU, HKLM, and HKU
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$clsids = @('{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}', '{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}'); " ^
    "$handlers = @('UruShellExt', 'URU'); " ^
    "$progIds = @('URU.Archive', 'URU.Archive.zur', 'Uru.Archive.zur', 'URUzurl', 'URUzip', 'URUtarzst', 'URUtargz', 'URUtar', 'URUtgz', 'URUtzst', 'URUiso', 'URU7z', 'URUrar'); " ^
    "$contextTargets = @('*', 'Directory', 'Folder', 'Drive', 'Directory\Background', 'AllFilesystemObjects'); " ^
    " " ^
    "function Remove-RegKeyTreeSafe([string]$path) { " ^
    "    if (Test-Path -LiteralPath $path) { " ^
    "        try { Remove-Item -LiteralPath $path -Recurse -Force -ErrorAction SilentlyContinue; } catch {} " ^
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
    "Purge-HiveClasses 'HKCU:\Software\Classes'; " ^
    "Purge-HiveClasses 'HKLM:\Software\Classes'; " ^
    "Get-ChildItem -Path 'Registry::HKEY_USERS' -ErrorAction SilentlyContinue | ForEach-Object { " ^
    "    $userClasses = Join-Path $_.PSPath 'Software\Classes'; " ^
    "    if (Test-Path -LiteralPath $userClasses) { Purge-HiveClasses $userClasses; } " ^
    "}; " ^
    "$approvedKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved'; " ^
    "if (Test-Path -LiteralPath $approvedKey) { " ^
    "    foreach ($clsid in $clsids) { " ^
    "        Remove-ItemProperty -LiteralPath $approvedKey -Name $clsid -Force -ErrorAction SilentlyContinue; " ^
    "    } " ^
    "} "

:: Flush Explorer cache
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$code = 'using System; using System.Runtime.InteropServices; public class UruNotifier2 { [DllImport(\"shell32.dll\")] public static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2); }'; " ^
    "Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue; " ^
    "[UruNotifier2]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero);"

ie4uinit.exe -show >nul 2>&1
ie4uinit.exe -ClearIconCache >nul 2>&1

echo [OK] Shell registrations and context menus removed cleanly across all hives.
exit /b 0
