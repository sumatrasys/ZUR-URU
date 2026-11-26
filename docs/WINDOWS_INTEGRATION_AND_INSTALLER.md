# Windows Subsystem Architecture, Shell Extension & Installer Guide

> **Document Version:** `1.2.0`  
> **Project Version:** `0.4.2-beta1`  
> **Target OS:** Windows 10 (1809+) & Windows 11 (21H2+) x64 / ARM64  
> **Author & Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary

The Windows integration subsystem of the URU ecosystem is designed to provide a native, seamless, commercial-grade desktop experience. Unlike legacy utilities that rely on outdated Win32 dialogs or static registry hacks, URU implements:

1. **An In-Process Dual COM Shell Extension (`UruShellExt.dll`):** Supports both the Windows 11 Modern Context Menu (`IExplorerCommand`) and the classic Windows 10 / Windows 11 "Show more options" menu (`IShellExtInit`, `IContextMenu3`) with dynamic file/folder classification, crisp 16x16 icon bitmaps, and zero-flicker background CLI execution.
2. **A Modern WPF .NET 10 Desktop Application (`Uru.App`):** High-performance dual-pane file management interface with DynamicResource theming, Win32 DWM caption synchronization, and P/Invoke integration into the core Rust engine (`uru.dll`).
3. **An Enterprise-Grade Inno Setup 7 Installer:** High-DPI resilient wizard with custom billboard showcase, interactive system scanning, clean uninstaller engine, and Authenticode SHA-256 + RFC 3161 digital code signing.

---

## 🏛️ Subsystem Topography

```
platforms/windows/
├── Uru.App/                      # Modern WPF .NET 10 Desktop Application
│   ├── App.xaml / App.xaml.cs    # Application entry point, CLI arguments dispatcher, theme initialization
│   ├── MainWindow.xaml / .cs     # Main dual-pane archive manager & high-density Explorer view
│   ├── Models/                   # AppSettings, LanguageManager, ThemeManager, FileModel
│   ├── Native/UruNative.cs       # P/Invoke C-ABI bridge into uru.dll
│   ├── Views/                    # AboutWindow, AddArchiveDialog, ExtractDialog, ProgressWindow, etc.
│   ├── Languages/                # Localization JSON files (en-US, de-DE, es-ES, fr-FR, ja-JP, zh-CN)
│   └── Uru.App.csproj            # MSBuild project file (targeting net10.0-windows, win-x64)
│
├── Uru.ShellExt/                 # Dual COM In-Process Shell Extension
│   ├── UruShellExt.h             # COM class definition, interface declarations, GUIDs
│   ├── UruShellExt.cpp           # IShellExtInit, IContextMenu3, IExplorerCommand, Win32 process launcher
│   ├── UruShellExt.def           # Exported COM entry points (DllGetClassObject, DllRegisterServer, etc.)
│   ├── resource.rc               # Win32 resource script (IDI_URU_ICON = 101)
│   └── uru.ico                   # Multi-resolution icon asset (16x16 to 256x256 32-bpp RGBA)
│
└── installer/                    # Inno Setup 7 Single-File Packaging Suite
    ├── uru_setup.iss             # Inno Setup Pascal script (Billboard showcase, sponsor card, scan engine)
    ├── build_installer.sh        # WSL automation script to compile installer via ISCC.exe
    ├── sign_installer.ps1        # PowerShell Authenticode SHA-256 & RFC 3161 timestamping pipeline
    ├── register_shell.bat        # Standalone COM registration script
    └── unregister_shell.bat      # Clean COM unregistration script
```

---

## 🐚 Dual COM Windows Shell Extension (`UruShellExt.dll`)

### 1. Architectural Motivation: Why Static Registry Verbs Failed

During early iterations of URU, static registry verbs (`HKCR\*\shell\URU\shell\...`) were tested. This approach exhibited four critical architectural defects:

1. **No Target File Discrimination:** Static registry keys cannot query file magic, extensions, or attributes prior to display. Normal files were shown "Extract Here" options, while archives were shown "Compress" options.
2. **Missing Custom Icons:** Static submenu verbs on Windows 10/11 frequently drop icons or require complex, fragile `MUIVerb` and `Icon` subkey definitions that fail across localized Windows builds.
3. **Heavy GUI Popup Stalls:** Executing operations through static verbs launched `UruApp.exe`, introducing WPF framework initialization latency (200–400ms) and rendering window chrome even when the user requested a silent extraction or compression.
4. **Explorer Instability & Stale Subkeys:** If an uninstall or update occurred, orphaned subkeys lingered in the Windows registry, causing dead menu items and Explorer crashes.

### 2. The Solution: In-Process Dual COM Architecture

`UruShellExt.dll` is compiled as a native C++ Win32 DLL using `clang-cl` and targeting `x86_64-pc-windows-msvc`. It implements both classic and modern COM shell interfaces:

```mermaid
graph TD
    Explorer[Windows Explorer Process] -->|Right Click| ShellExt[UruShellExt.dll InprocServer32]
    ShellExt --> QueryInit[IShellExtInit::Initialize]
    QueryInit --> ExtractHDROP[Query IDataObject for CF_HDROP]
    ExtractHDROP --> Classify[Classify Files: Archive vs Non-Archive]
    Classify -->|Win10 or Classic Menu| ContextMenu[IContextMenu3::QueryContextMenu]
    Classify -->|Windows 11 Modern Menu| ExplorerCmd[IExplorerCommand::GetState / GetTitle]
    ContextMenu --> BuildMenu[Generate Dynamic Menu + 16x16 DIB Bitmaps]
    ExplorerCmd --> BuildModern[Expose Modern Subcommands]
    BuildMenu --> UserClick[User Clicks Menu Action]
    UserClick --> Invoke[IContextMenu3::InvokeCommand]
    Invoke --> SilentSpawn[Spawn uru.exe CLI with CREATE_NO_WINDOW & SW_HIDE]
```

### 3. COM Class ID & Registration

The shell extension is registered under a unique Class ID (CLSID):
```cpp
// {7F38A8D5-3E71-4B96-A69A-7355B8CF826E}
static const CLSID CLSID_UruShellExt = 
{ 0x7f38a8d5, 0x3e71, 0x4b96, { 0xa6, 0x9a, 0x73, 0x55, 0xb8, 0xcf, 0x82, 0x6e } };
```

Exported entry points defined in `UruShellExt.def`:
* `DllGetClassObject`: Creates instances of `UruClassFactory`.
* `DllCanUnloadNow`: Tracks internal COM reference count (`g_cRef`).
* `DllRegisterServer`: Self-registration into `HKEY_CLASSES_ROOT`.
* `DllUnregisterServer`: Self-removal and registry cleanup.

### 4. Dynamic Target Classification & Menu Construction

When the user right-clicks on one or more items:
1. **`IShellExtInit::Initialize`** receives an `IDataObject` pointer. It retrieves the list of selected file and directory paths using `DragQueryFileW`:
   ```cpp
   FORMATETC fe = { CF_HDROP, NULL, DVASPECT_CONTENT, -1, TYMED_HGLOBAL };
   STGMEDIUM medium;
   if (SUCCEEDED(pDataObj->GetData(&fe, &medium))) {
       HDROP hDrop = (HDROP)GlobalLock(medium.hGlobal);
       UINT count = DragQueryFileW(hDrop, 0xFFFFFFFF, NULL, 0);
       for (UINT i = 0; i < count; i++) {
           wchar_t path[MAX_PATH];
           DragQueryFileW(hDrop, i, path, MAX_PATH);
           m_selectedFiles.push_back(path);
       }
       GlobalUnlock(medium.hGlobal);
       ReleaseStgMedium(&medium);
   }
   ```
2. **Selection Classification Engine (`ClassifySelection`):**
   * Scans extensions against known archive formats (`.zur`, `.zip`, `.tar`, `.tar.gz`/`.tgz`, `.tar.zst`/`.tzst`, `.tar.bz2`, `.tar.xz`, `.tar.lz4`, `.7z`, `.rar`, `.zst`, `.gz`, `.xz`, `.bz2`, `.iso`, `.cab`, `.wim`) while treating directories purely as non-archives.
   * Classifies every Explorer and WPF dual-pane selection into 5 distinct states:
     1. **Single Archive:** `Open with URU`, `Extract files...`, `Extract Here`, `Extract to "<cleanStem>\"`, and `Test archive integrity` (zero top-level compression clutter).
     2. **Single Folder or Regular File:** `Open folder in URU` (directories only), `Add to "<name>.zur"`, `Add to "<name>.zip"`, and `Add to archive...` (zero extraction or integrity test items).
     3. **Multiple Archives:** Cascading `Extract all selected archives` submenu (`Each archive to separate folders (*\)`, `Each archive to separate folders in...`, `All archives into a single folder...` with collision policy resolution, `Extract Here (All)`), `Test all selected archives`, and `Compare selected archives` (WPF GUI when 2 archives are selected).
     4. **Multiple Folders / Files / Both:** Dual cascading compression submenus separating `Convert each to separate archive` (`.ZUR`, `.ZIP`, `.7z`) from `Compress all into single archive` (`.ZUR`, `.ZIP`, `Add to archive...`).
     5. **Mixed Selection (Archives + Folders/Files):** Clearly separated compression section (`Convert each...` & `Compress all...`) and extraction/verification section targeting the selected archives.
   * Large Explorer selections (>8 paths) serialize cleanly via temporary UTF-8 `--batch-list` files rather than hitting Win32 command-line length limits, and `Uru.App` cleans up temporary `.lst` files upon startup ingestion.
   * Within `Uru.App`, `Models/ContextMenuBuilder.cs` and `Models/BatchWorkflowService.cs` share this 5-state menu & progress orchestration uniformly across both file-manager panes (`DataGridFiles` and `DataGridFilesSecondary`).

### 5. High-DPI Dynamic Icon Bitmaps

To guarantee crisp icons without relying on the Windows icon cache:
1. `QueryContextMenu` loads the embedded `IDI_URU_ICON` (ID 101).
2. It calls `CreateDIBSection` to allocate a 16x16 32-bpp premultiplied RGBA bitmap.
3. The bitmap handle (`HBITMAP`) is assigned to the `hbmpItem` field of `MENUITEMINFOW` with flag `MIIM_BITMAP`:
   ```cpp
   MENUITEMINFOW mii = { sizeof(mii) };
   mii.fMask = MIIM_STRING | MIIM_ID | MIIM_SUBMENU | MIIM_BITMAP;
   mii.wID = idCmdFirst + id;
   mii.hSubMenu = hSubMenu;
   mii.dwTypeData = L"URU";
   mii.hbmpItem = m_hBitmapIcon; // Dynamic 16x16 DIB
   InsertMenuItemW(hMenu, indexMenu, TRUE, &mii);
   ```

### 6. Silent Background Execution

When the user selects an immediate action (such as "Add to '<name>.zur'" or "Extract Here"), `UruShellExt.dll` must never display an intrusive terminal window or load the heavy WPF UI. 

It invokes the lightweight Rust binary (`uru.exe`) using Win32 `CreateProcessW`:
```cpp
STARTUPINFOW si = { sizeof(si) };
PROCESS_INFORMATION pi = { 0 };
si.dwFlags = STARTF_USESHOWWINDOW;
si.wShowWindow = SW_HIDE; // Never show console window

DWORD dwFlags = CREATE_NO_WINDOW; // Suppress console subsystem allocation

BOOL success = CreateProcessW(
    exePath,        // %ProgramFiles%\URU\uru.exe
    cmdLine,        // uru c "archive.zur" "file1" "file2"
    NULL, NULL, FALSE,
    dwFlags,
    NULL,
    workingDir,
    &si,
    &pi
);

if (success) {
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}
```

---

## 🗃️ Windows Registry Specification

The installer and `DllRegisterServer` establish the following registry layout:

### 1. COM In-Process Server Registration
```ini
[HKEY_CLASSES_ROOT\CLSID\{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}]
@="URU Shell Extension"
"AppID"="{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"

[HKEY_CLASSES_ROOT\CLSID\{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}\InprocServer32]
@="C:\\Program Files\\URU\\UruShellExt.dll"
"ThreadingModel"="Apartment"
```

### 2. Context Menu Handlers (Classic & Windows 11)
```ini
; All Files
[HKEY_CLASSES_ROOT\*\shellex\ContextMenuHandlers\URU]
@="{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"

; Directories / Folders
[HKEY_CLASSES_ROOT\Directory\shellex\ContextMenuHandlers\URU]
@="{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"

; Drives
[HKEY_CLASSES_ROOT\Drive\shellex\ContextMenuHandlers\URU]
@="{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"

; Directory Background (Right-clicking blank space inside Explorer)
[HKEY_CLASSES_ROOT\Directory\Background\shellex\ContextMenuHandlers\URU]
@="{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"
```

### 3. Windows Shell Approved Extension Whitelist
```ini
[HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved]
"{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"="URU Shell Extension"
```

### 4. File Associations (ProgID `URU.Archive`)
```ini
[HKEY_CLASSES_ROOT\.zur]
@="URU.Archive"

[HKEY_CLASSES_ROOT\URU.Archive]
@="ZUR Archival Container"
"FriendlyTypeName"="ZUR Archival Container"

[HKEY_CLASSES_ROOT\URU.Archive\DefaultIcon]
@="C:\\Program Files\\URU\\uru.ico,0"

[HKEY_CLASSES_ROOT\URU.Archive\shell\open\command]
@="\"C:\\Program Files\\URU\\UruApp.exe\" \"%1\""
```

> **Important:** Whenever file associations are modified, the application executes `SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, NULL, NULL)` to force Windows Explorer to flush its icon and association cache immediately.

---

## 🖥️ Modern WPF .NET 10 Desktop Application (`Uru.App`)

### 1. Application Architecture

`Uru.App` is written in modern C# targeting `.NET 10.0-windows` and compiled with Ahead-of-Time / Single-File self-contained optimizations.

* **Non-Blocking Architecture:** All file scanning, decompression, and archiving tasks run on thread pool background workers. The UI thread communicates via thread-safe progress reporters (`IProgress<ProgressReport>`).
* **P/Invoke C-ABI Bridge (`Native/UruNative.cs`):** Directly invokes native functions from `uru.dll` (`uru_init`, `uru_archive_create`, `uru_archive_extract`, `uru_archive_list`, `uru_archive_test`) without intermediate process spawning when running inside the GUI.
* **DynamicResource Theming Engine (`ThemeManager.cs`):** All XAML brushes are bound using `{DynamicResource}` tokens. Theme changes instantly alter the visual tree without reloading windows.
* **Win32 DWM Caption Synchronization:** When switching themes, `ThemeManager` calls the Desktop Window Manager API:
  ```csharp
  [DllImport("dwmapi.dll")]
  private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

  // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
  int darkMode = isDark ? 1 : 0;
  DwmSetWindowAttribute(hwnd, 20, ref darkMode, sizeof(int));

  // DWMWA_CAPTION_COLOR = 35
  int captionColor = isDark ? 0x0012111A : 0x00F8FAFC;
  DwmSetWindowAttribute(hwnd, 35, ref captionColor, sizeof(int));
  ```

### 2. Available Desktop Themes
1. **Obsidian Dark (Default):** Deep space grey (`#12111A`) with violet accents (`#8B5CF6`).
2. **Midnight OLED:** Pure pitch black (`#000000`) with high-contrast amber highlights (`#F59E0B`).
3. **Slate Dark:** Professional steel blue-grey (`#0F172A`) with sky blue accents (`#38BDF8`).
4. **Nordic Light:** Clean, low-glare daylight palette (`#F8FAFC`) with deep slate typography (`#0F172A`).
5. **System Default:** Automatically queries `AppsUseLightTheme` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` and adapts dynamically.

---

## 📦 Commercial-Grade Inno Setup 7 Installer Suite

### 1. Script Architecture & Features (`platforms/windows/installer/uru_setup.iss`)

The installer is engineered using Inno Setup 7, delivering a single-file executable (`uru-v0.4.2-beta1-windows-x64-setup.exe`):

1. **Modern Wizard Style:** `WizardStyle=modern`, `WizardResizable=no`, custom 32-bpp sidebar graphics and wizard icons.
2. **DPI Scaling Resiliency:** Dynamic coordinate scaling using `ScaleX()` and `ScaleY()`.
3. **Billboard Showcase:** An interactive rotating feature showcase during installation highlighting hardware acceleration, self-healing erasure coding, and zero-trust security.
4. **Clean Upgrade Scanner:** Automatically queries `HKLM` and `HKCU` for older installations, cleanly unregisters the COM shell extension, terminates running instances of `UruApp.exe` and `uru.exe`, and removes obsolete registry keys before writing new binaries.
5. **Zero-Residue Uninstaller:** Unregisters COM classes, removes file associations, deletes installed binaries, and prompts the user whether to preserve or remove user configuration in `%APPDATA%\URU`.

### 2. High-DPI Scaling Geometry Fix

To avoid font clipping across 100%, 125%, 150%, and 200% Windows display scaling settings:
```pascal
procedure InitializeWizard;
begin
  // First Wizard Page (Welcome Screen)
  WizardForm.WelcomeLabel2.Top := ScaleY(86);
  WizardForm.WelcomeLabel2.Height := ScaleY(44);
  
  // Custom Feature Showcase Panel
  BillboardPanel.Top := ScaleY(138);
  BillboardPanel.Height := ScaleY(160);
  
  // Final Wizard Page (Finished Screen)
  WizardForm.FinishedLabel.Top := ScaleY(86);
  WizardForm.FinishedLabel.Height := ScaleY(44);
  
  // Sponsor Badge (Emerald Green styling)
  SponsorPanel.Top := ScaleY(138);
  SponsorPanel.Height := ScaleY(64);
end;
```

### 4. Zero-Residue Uninstallation Engine & Multi-Hive Cleanup

When Windows uninstalls an application, it runs elevated under UAC. This creates a known Windows architectural trap: `HKEY_CURRENT_USER` in the elevated uninstaller process points to the Administrator's hive, leaving the standard logged-in user's context menus (`*\shell\URU`, `Directory\shell\URU`, `shellex\ContextMenuHandlers`) intact.

To guarantee zero residues and eliminate ghost right-click menus permanently:
1. **Multi-Hive Registry Purge (`PurgeUruFromHive`):** Inno Setup wipes keys from both `HKEY_CURRENT_USER` and `HKEY_LOCAL_MACHINE`.
2. **Multi-User SID Enumeration:** Uninstaller invokes a PowerShell command that enumerates all user profiles in `HKEY_USERS` and deletes URU shell verbs, shellex handlers, and CLSIDs from every user hive.
3. **Approved Whitelist Cleanup:** Automatically removes CLSIDs from `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved`.
4. **Filesystem Purge:** Automatically removes `%APPDATA%\URU` (custom configurations, favorites, themes) and `%LOCALAPPDATA%\Temp\URU`.
5. **Standalone Nuclear Cleanup Script (`clean_uru_residues.bat`):** Shipped alongside the application for immediate, one-click manual system remediation if needed.

---

## 🚀 Building & Packaging from Source

To compile the entire Windows subsystem and package the installer:

```bash
# 1. Compile Native Rust Binaries & DLLs (uru.exe, uru.dll)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU Utility"
cargo build --release --target x86_64-pc-windows-msvc --bin uru -p uru-cli
cargo build --release --target x86_64-pc-windows-msvc --lib -p uru-ffi
cp target/x86_64-pc-windows-msvc/release/uru.exe ../release_windows/
cp target/x86_64-pc-windows-msvc/release/uru.dll ../release_windows/

# 2. Compile Native COM Shell Extension (UruShellExt.dll)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.ShellExt"
/home/saleeshwsl2/.local/bin/clang-cl /O2 /LD /std:c++17 \
  -imsvc ~/.cache/cargo-xwin/xwin/crt/include \
  -imsvc ~/.cache/cargo-xwin/xwin/sdk/include/ucrt \
  -imsvc ~/.cache/cargo-xwin/xwin/sdk/include/um \
  -imsvc ~/.cache/cargo-xwin/xwin/sdk/include/shared \
  UruShellExt.cpp /Fe:UruShellExt.dll /link \
  /LIBPATH:~/.cache/cargo-xwin/xwin/crt/lib/x86_64 \
  /LIBPATH:~/.cache/cargo-xwin/xwin/sdk/lib/um/x86_64 \
  /LIBPATH:~/.cache/cargo-xwin/xwin/sdk/lib/ucrt/x86_64 \
  /DEF:UruShellExt.def shell32.lib ole32.lib user32.lib gdi32.lib advapi32.lib shlwapi.lib
cp UruShellExt.dll ../../../release_windows/

# 3. Publish WPF .NET 10 Desktop Application (UruApp.exe)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App"
# Copy to local temporary path to avoid WSL SMB file locks
rm -rf /mnt/c/URU/build_tmp
mkdir -p /mnt/c/URU/build_tmp
cp -r . /mnt/c/URU/build_tmp/
"/mnt/c/Program Files/dotnet/dotnet.exe" publish "C:\\URU\\build_tmp\\Uru.App.csproj" \
  -c Release -r win-x64 --self-contained true \
  -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true \
  -o "C:\\URU\\build_tmp\\out"
cp /mnt/c/URU/build_tmp/out/Uru.App.exe ../../../release_windows/UruApp.exe

# 4. Compile Inno Setup 7 Package
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/installer"
bash build_installer.sh
```

---

## 🛡️ Critical Post-Release Fix: Taskbar Jump List & Default Verb Safety

### 1. The Incident: Microsoft Edge Taskbar Jump List Hijacking
During field testing on Windows 11, users reported that right-clicking the **Microsoft Edge** icon pinned to the Windows taskbar and selecting "Microsoft Edge" from the Tasks jump list opened URU instead of Edge.

### 2. Root Cause Analysis (RCA)
This critical shell bug was traced to three interacting factors:
1. **`AllFilesystemObjects` Registration:** The shell extension was registered under `Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt`. In Windows, pinned taskbar items are `.lnk` shortcut files located at `%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\`. Explorer evaluates `AllFilesystemObjects` handlers for these shortcuts.
2. **Jump List Default Verb Query:** When the taskbar jump list is displayed, Explorer queries context handlers with `CMF_DEFAULTONLY` and executes the default launch verb passing command offset `0` (`LOWORD(pici->lpVerb) == 0`) or the string `"open"`.
3. **Enum Collision & Unchecked Execution:** In early versions of `UruShellExt.cpp`:
   - `CMD_OPEN_FOLDER` had enum value `0`.
   - `InvokeCommand` assumed that any non-archive item receiving command offset `0` should launch URU to open the folder (`case CMD_OPEN_FOLDER: LaunchProcess(...)`).
   - `InvokeCommand` did not verify whether command index `0` was actually added by URU during `QueryContextMenu`.
   - The handler also accepted the generic string verb `"open"`, hijacking Windows Explorer's standard execution path.

### 3. Concrete Hardening Implemented
To permanently eliminate this vulnerability and ensure zero shell collisions:

1. **Strict Prohibition of `AllFilesystemObjects`:**
   Archiving shell extensions must **never** register under `AllFilesystemObjects`. URU is now strictly registered only on:
   - `*` (standard files)
   - `Directory` and `Folder` (file system directories)
   - `Drive` (logical drives)
   - `Directory\Background` (Explorer white space)
   `DllRegisterServer`, `DllUnregisterServer`, and installer scripts actively purge legacy `AllFilesystemObjects` keys from both HKCU and HKLM.
2. **Explicit `.lnk` and `.url` Shortcut Guards:**
   In both `IShellExtInit::Initialize` and `IExplorerCommand::GetState`, target paths are scanned. If any path ends with `.lnk` or `.url`, the extension immediately bails out with `E_FAIL` / `ECS_HIDDEN`.
3. **Consolidated Non-Zero Command Enums:**
   Command IDs are assigned non-zero, distinct integers (`CMD_OPEN = 100`, `CMD_EXTRACT_DIALOG = 101`, `CMD_OPEN_FOLDER = 200`, etc.). Command index `0` is never valid.
4. **Command Offset Verification Map (`m_addedCmdMap`):**
   In `QueryContextMenu`, every menu item successfully inserted into Explorer's menu records its relative offset in `std::map<UINT, UruCommandType> m_addedCmdMap`. In `InvokeCommand`, if `HIWORD(pici->lpVerb) == 0`:
   ```cpp
   UINT offset = LOWORD(pici->lpVerb);
   auto it = m_addedCmdMap.find(offset);
   if (it == m_addedCmdMap.end()) {
       // Not a command ID added by URU — immediately pass through to Windows default handler!
       return E_FAIL;
   }
   ```
5. **Namespaced String Verbs Only:**
   Generic `"open"` and `"runas"` are rejected. Only explicit `uru.*` verbs (`"uru.open"`, `"uru.extract"`, etc.) are recognized.
6. **Automated Hotfix Script (`fix_edge_and_uru.bat`):**
   A standalone elevation batch script located in `platforms/windows/installer/fix_edge_and_uru.bat` that wipes stray `AllFilesystemObjects` keys, hot-patches `UruShellExt.dll` in `C:\Program Files\URU`, and restarts `explorer.exe` in under two seconds.

---

## ⚡ Windows 11 ARM64 Native Architecture

URU features 100% native execution on Windows 11 ARM64 devices (such as Snapdragon X Elite/Plus PCs):

1. **Native ARM64 .NET 10 WPF Application:**
   Published self-contained targeting `win-arm64`:
   ```bash
   dotnet.exe publish UruApp.csproj -c Release -r win-arm64 --self-contained true \
       -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o "C:\Temp\UruSelfContainedArm64"
   ```
2. **Native ARM64 Shell Extension (`UruShellExt_arm64.dll`):**
   Cross-compiled with `clang-cl` targeting `aarch64-pc-windows-msvc` and linked against MSVC ARM64 CRT/SDK libraries.
3. **ARM64 Inno Setup Installer (`uru-v0.4.2-beta1-windows-arm64-setup.exe`):**
   Compiled via `platforms/windows/installer/uru_setup_arm64.iss` with `ArchitecturesAllowed=arm64` and `ArchitecturesInstallIn64BitMode=arm64`, providing true native 64-bit registry and filesystem staging.

---

## ⚡ Windows Cloud Files API (`cfapi.dll`) Serverless & Driverless Ghost Mount

### 1. Architectural Evolution: Why WebDAV Loopback & WinFsp Were Abandoned
Early prototypes of Windows virtual archive mounting evaluated:
- **WinFsp / Dokany:** Required installing third-party kernel-mode filesystem filter drivers (`.sys`), triggering SmartScreen driver signing warnings, UAC prompts, and installation friction in corporate environments.
- **WebDAV Loopback (`127.0.0.1:port`):** Required running an in-process HTTP/WebDAV server on a TCP port. This triggered Windows Defender Firewall prompts, depended on the legacy Windows `WebClient` service being active, suffered from WebDAV payload size limits (e.g. 50 MB registry key limits), and lacked reliable directory caching.

### 2. The Solution: Windows Cloud Files API (`cldflt.sys` + `cfapi.dll`)
Implemented in `platforms/windows/Uru.App/Native/UruCloudFilterMount.cs`, URU utilizes the official Windows Cloud Files API (the same user-mode virtualization architecture powering OneDrive and iCloud for Windows):
1. **Zero External Drivers & Zero Open Ports:** Relies exclusively on `cldflt.sys` (shipped and enabled out-of-the-box in all editions of Windows 10 1809+ and Windows 11). Operates entirely in user mode with no TCP sockets.
2. **Instant Ghost Placeholder Injection:** Calls `CfRegisterSyncRoot` and `CfCreatePlaceholders` to project the complete archive directory tree within milliseconds. File entries appear in Windows Explorer with full file attributes, exact file sizes, timestamps, and cloud status icons (`FILE_ATTRIBUTE_PINNED` / `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`).
3. **On-Demand Block Hydration:** When a user or application opens or reads a file, the Windows Cloud Filter driver fires `CF_CALLBACK_TYPE_FETCH_DATA`. `UruCloudFilterMount` extracts only the requested byte ranges directly from the underlying ZUR/ZIP/7z archive via `UruNative.ExtractArchiveEntryToStream` and returns them through `CfExecute(CF_OPERATION_TYPE_TRANSFER_DATA)`.
4. **Virtual Drive Letter Mapping:** Optionally maps the projected ghost folder to an available drive letter (e.g. `Z:`) using the Win32 `DefineDosDevice` API for seamless compatibility with legacy applications that require absolute drive roots.

---

## 🪟 Windows PE Self-Extracting Archive Resource Stamping (`uru-sfx.exe`)

The URU SFX generator (`uru sfx <archive.zur>`) embeds a standalone native PE executable stub (`uru-sfx.exe`):
1. **Embedded PE Header & Version Resource:** Contains compiled Win32 PE resources (`RT_ICON` and `RT_VERSION` via `sfx.rc`) providing high-resolution application branding (multi-layer `uru_sfx.ico` from 16x16 to 256x256), product version metadata (`0.4.2-beta1`), and company attribution.
2. **Payload Concatenation & PE Overlay Offset:** The SFX stub automatically locates the appended archive stream via the PE image end offset or the ZUR magic marker (`ZUR\x01`), decompressing and extracting without requiring external runtimes, Python, or .NET dependencies.
