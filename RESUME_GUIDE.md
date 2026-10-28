# URU & ZUR — Developer Resumption & Continuity Guide

> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`  
> **Current Version:** `0.3.3` (Dual MIT / Apache-2.0 License)  
> **Verification State:** **114 Passed, 0 Failed, 100% Pass Rate**  
> **Release Artifacts:** Standalone GUI `UruApp.exe` (**68 MB**), Production Installer `UruSetup-v0.3.0-win64.exe` (**76 MB**)  
> **Last Updated:** October 2026  

---

## 🧭 Immediate Resumption Quick-Start

If you are a new developer or an AI assistant resuming work on this repository after an abrupt session failure or context loss, **this is your primary guide**. Follow these steps to verify system health and continue development without lost context:

### 1. Zero-Tolerance Single-Command Windows Build & Package
The entire Windows release pipeline (Rust MSVC binaries, C++ COM shell extension, .NET 10 WPF self-contained GUI, strict staging, and Inno Setup 7 compilation) is automated in one unified, zero-tolerance script:

```bash
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU"
bash platforms/windows/installer/build_all_release.sh
```
> [!IMPORTANT]
> **Zero-Tolerance Build Policy:** This script strictly checks that every binary exists and meets minimum size thresholds (e.g. `UruApp.exe >= 50MB`, `uru.exe >= 4MB`, `UruSetup.exe >= 20MB`). If any component is missing, uncompiled, or an AppHost stub, the build **fails immediately with exit code 1**.

### 2. Manual Component Verification Commands

```bash
# 1. Health Check: Run full test suite across all crates (all 114 tests MUST pass)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU Utility"
CARGO_INCREMENTAL=0 cargo test

cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR Format"
CARGO_INCREMENTAL=0 cargo test

# 2. C99 Minimal Library Verification (-Wall -Wextra -pedantic -std=c99)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR Format/libzur-minimal"
make clean && make

# 3. Cross-Compile Windows MSVC Release Binaries (CLI, FFI DLL, SFX PE Stub)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU Utility"
CARGO_INCREMENTAL=0 cargo xwin build --release --target x86_64-pc-windows-msvc -p uru-cli -p uru-ffi -p uru-sfx

# 4. Build .NET 10 WPF Desktop GUI (MANDATORY: Self-Contained Single-File)
# DO NOT build with --no-self-contained! That produces an unusable 320 KB AppHost stub.
dotnet.exe publish "$(wslpath -w /home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/UruApp.csproj)" \
    -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true \
    -o "C:\Temp\UruSelfContained"

# 5. Build Debian Linux Distribution (.deb package & portable tarball)
bash platforms/linux/build_deb.sh
# Final Outputs:
#   dist_linux/uru_0.3.0_amd64.deb (2.5 MB)
#   dist_linux/uru-v0.3.0-linux-x86_64.tar.gz (5.4 MB)
```

> [!NOTE]
> **Disk Space Rule:** Always run cargo with `CARGO_INCREMENTAL=0` to prevent the incremental compiler cache from exhausting the local disk partition.

---

## 📦 What Was Built & Verified (Complete Feature Roster)

All core features, native formats, advanced capabilities, and recent diagnostic enhancements are 100% implemented, tested, and passing:

### 1. Core Archiving & Algorithmic Capabilities
1. **Locality-Sensitive Hashing (LSH) & Near-Duplicate Clustering:**
   - [`uru-core/src/lsh.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/lsh.rs): 256-bit SimHash, 5-byte shingles, Charikar cosine similarity metric ($\cos(\pi \cdot \text{distance}/256)$).
   - Solid block sorting sequences near-duplicates adjacent to maximize compression dictionary hit rates.
   - CLI: `uru near-dupes <dir> [--threshold 75]`
2. **FastCDC-Powered Binary Delta Patching (`.urpatch`):**
   - [`uru-core/src/patch.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/patch.rs): Container magic `b"ZURPATC1"`, base and target BLAKE3 verification, FastCDC chunk indexing, novel chunk isolation with Zstd compression, bit-exact target reconstruction.
   - CLI: `uru diff <a_zur> <b_zur> --emit-patch <out.urpatch>` and `uru patch <base> <patch> -o <target>`
3. **Pre-Flight DLP & Secret Interception:**
   - [`uru-policy/src/dlp.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-policy/src/dlp.rs): Pre-flight scanner intercepting private keys (RSA, OpenSSH, EC, PGP), cloud API tokens (AWS, GitHub, Stripe, Slack, GCP), and high-entropy passwords.
   - Built-in `redact_secrets` replaces sensitive tokens with `[REDACTED_...]` placeholders.
   - CLI: `uru a <archive> <src> --check-secrets` and `uru dlp <target> [--redact]`
4. **OS-Native Copy-on-Write Reflink / Block Cloning Engine:**
   - [`uru-core/src/io/reflink.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/io/reflink.rs): Zero-disk extraction via `ioctl(FICLONE)` on Linux and `clonefile` on macOS.
5. **Storage Triage & "Compress & Evict":**
   - [`uru-core/src/triage.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/triage.rs): Space-hog scanner (`node_modules`, `target`, caches) compressing bloated directories into `.zur` and leaving `.uru-evicted.json` restoration stubs.
   - CLI: `uru sweep <target> [--top N] [--min-size MB] [--evict] [--restore <stub>]`
6. **Automated Content Disarm & Reconstruction (CDR):**
   - [`uru-policy/src/cdr.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-policy/src/cdr.rs): Strips weaponized VBA macros, ActiveX controls, and relationship web bugs from Office documents. Neutralizes PDF `/JavaScript`, `/Launch`, and `/EmbeddedFiles`. Purges SVG `<script>` tags.
   - CLI: `uru x <archive> --sanitize` and `uru cdr <file_or_dir> [--in-place]`
7. **Universal In-Terminal QuickLook:**
   - [`uru-cli/src/view.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-cli/src/view.rs): 24-bit Truecolor half-block (`▀`) ANSI terminal rasterizer for images and syntax-highlighted code viewer. Streaming extraction without temp files.
   - CLI: `uru view <archive> [entry]` or `uru view <file> [-n lines]`
8. **Driverless Windows Virtual Drive Letter Mounting:**
   - [`uru-vfs/src/winfsp.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-vfs/src/winfsp.rs) & [`projfs.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-vfs/src/projfs.rs): Bridges virtual drive letter mounting (`Z:`) directly to Windows ProjFS using `DefineDosDeviceW`.

### 2. File Explorer & Diagnostic UI Enhancements (v0.3.3)
1. **Live Search Bar (`Ctrl+F`):**
   - Added instant search bar to [`MainWindow.xaml`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/MainWindow.xaml). Real-time case-insensitive filtering across filenames and extensions via WPF `CollectionViewSource.Filter`.
2. **Customizable Column Headers:**
   - Right-click context menu on DataGrid headers (`ColumnHeaderContextMenu`). Allows users to toggle visibility for all 9 columns (Format, Status, Size, Packed, Ratio, Modified, Method, Attributes, CRC-32), persisted dynamically in [`AppSettings.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/Models/AppSettings.cs).
3. **Advanced File Operations:**
   - In-place File/Folder Rename (`F2`).
   - New Folder creation (`Ctrl+Shift+N`).
   - Copy Full Path to clipboard (`Ctrl+Shift+C`).
   - Selective Extraction (`MenuExtractSelected_Click`): Extract only selected items to a custom subfolder.
   - Double-click preview for individual archive contents without extracting the entire container.
4. **Native File Unlocker (`FileUnlockerWindow.xaml`):**
   - Implements native Windows Restart Manager (`rstrtmgr.dll`: `RmStartSession`, `RmRegisterResources`, `RmGetList`).
   - Detects all processes locking a selected file or folder, showing Process ID, Application Name, and executable path.
   - Offers graceful process close, forced termination (`Process.Kill()`), and kernel delayed-deletion on next reboot via `MoveFileExW(..., MOVEFILE_DELAY_UNTIL_REBOOT)`.
5. **SpaceLens Disk & Archive Space Analyzer (`SpaceLensWindow.xaml`):**
   - TreeSize-style storage composition breakdown with a proportional 4-category visual bar (Code/Text, Media/Assets, Documents/Data, Compressed/Binaries).
   - Ranked list of top space-wasting items with selective trim and archive repacking.

---

## 🚫 Features Strictly Excluded (DO NOT IMPLEMENT)

In accordance with architectural decisions, the following features are **strictly prohibited**:
1. **Bootable Media Flasher (Rufus / BalenaEtcher):** Raw sector writes to `/dev/sdX` or `\\.\PhysicalDriveX` carry drive-wiping and elevation liabilities.
2. **Heavyweight Format Validators (JHOVE / veraPDF / MuPDF):** Bloat the clean ~6MB native binary with heavy Java/C++ runtimes.
3. **P2P Wormhole File Transfer (Croc / WebRTC):** Public STUN/TURN relays and rendezvous servers create external operational overhead and reliability risks.

---

## 🗺️ Key Source File Map

| Subsystem | Key Files | Responsibility |
|---|---|---|
| **Pipeline & Engine** | [`uru-core/src/lib.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/lib.rs) | `UruEngine` facade: multi-format extraction, creation, verification, SFX |
| **LSH Clustering** | [`uru-core/src/lsh.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/lsh.rs) | SimHash, Charikar metric, solid block dictionary queue optimization |
| **Delta Patching** | [`uru-core/src/patch.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/patch.rs) | FastCDC binary delta patches (`.urpatch` format, `ZURPATC1`) |
| **Storage Sweep** | [`uru-core/src/triage.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/triage.rs) | Space-hog detection, `compress_and_evict`, `restore_evicted` |
| **Block Cloning** | [`uru-core/src/io/reflink.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/io/reflink.rs) | CoW reflink block cloning (`FICLONE`, `clonefile`) |
| **Self-Healing** | [`uru-core/src/seal.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-core/src/seal.rs) | Reed-Solomon Cauchy & Additive FFT RS16 bit-rot self-healing |
| **Path Sanitizer** | [`uru-policy/src/lib.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-policy/src/lib.rs) | Zero-trust path firewall, Zip Slip, absolute path, ADS rejection |
| **DLP Scanner** | [`uru-policy/src/dlp.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-policy/src/dlp.rs) | Cloud tokens, private keys, Shannon entropy password scanner |
| **CDR Sanitizer** | [`uru-policy/src/cdr.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-policy/src/cdr.rs) | Office VBA/ActiveX, PDF JS/Launch, SVG script disarming |
| **Virtual Filesystem** | [`uru-vfs/src/projfs.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-vfs/src/projfs.rs) | Windows Projected File System native driverless virtualization |
| **Drive Letter Bridge** | [`uru-vfs/src/winfsp.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-vfs/src/winfsp.rs) | `DefineDosDeviceW` drive letter mapping to ProjFS session |
| **Cloud Streaming** | [`uru-vfs/src/cloud.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-vfs/src/cloud.rs) | HTTP/S3 Range reader & on-demand block streaming |
| **CLI & QuickLook** | [`uru-cli/src/main.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-cli/src/main.rs) & [`view.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-cli/src/view.rs) | 16 subcommands, 24-bit Truecolor ANSI terminal QuickLook |
| **C-ABI Export** | [`uru-ffi/src/lib.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/crates/uru-ffi/src/lib.rs) | Frozen C API for external consumers & .NET 10 GUI (`UruNative.cs`) |
| **ZUR Engine** | [`zur-core/src/lib.rs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR%20Format/crates/zur-core/src/lib.rs) | FastCDC deduplication, post-quantum ML-KEM/Argon2id encryption |
| **Minimal C99 Reader** | [`libzur-minimal/src/libzur.c`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR%20Format/libzur-minimal/src/libzur.c) | Standalone C99 streaming reader & `libarchive` adapter |
| **Windows Desktop App** | [`platforms/windows/Uru.App/MainWindow.xaml.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/MainWindow.xaml.cs) | WPF .NET 10 GUI, dual-pane navigation, theme engine, dialogs |
| **File Unlocker** | [`platforms/windows/Uru.App/Views/FileUnlockerWindow.xaml.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/Views/FileUnlockerWindow.xaml.cs) | Windows Restart Manager process un-locker and boot delayed deletion |
| **SpaceLens Analyzer** | [`platforms/windows/Uru.App/Views/SpaceLensWindow.xaml.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/Views/SpaceLensWindow.xaml.cs) | Proportional storage breakdown, top space wasters, selective trim |
| **Properties Dialog** | [`platforms/windows/Uru.App/Views/ItemPropertiesWindow.xaml.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/Views/ItemPropertiesWindow.xaml.cs) | Detailed item, multi-item, and archive container properties (sizes, CRC, ratios) |
| **Benchmark & Telemetry** | [`platforms/windows/Uru.App/Views/BenchmarkWindow.xaml.cs`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/Views/BenchmarkWindow.xaml.cs) | Genuine multi-threaded throughput, real CPU/RAM probing, live MIPS |
| **Windows Shell Ext** | [`platforms/windows/Uru.ShellExt/UruShellExt.cpp`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.ShellExt/UruShellExt.cpp) | Dual COM shell extension (`IExplorerCommand` + `IContextMenu3`) |
| **Master Build Script** | [`platforms/windows/installer/build_all_release.sh`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/installer/build_all_release.sh) | End-to-end zero-tolerance automated release pipeline |
| **Installer Staging** | [`platforms/windows/installer/stage_release.sh`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/installer/stage_release.sh) | Validates sizes, checks for stubs, stages fresh release artifacts |
| **Installer Script** | [`platforms/windows/installer/uru_setup.iss`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/installer/uru_setup.iss) | Inno Setup 7 Pascal script with ISPP compile-time assertions |
| **Debian Packaging** | [`platforms/linux/build_deb.sh`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/linux/build_deb.sh) | Builds `dist_linux/uru_0.3.0_amd64.deb` and `dist_linux/uru-v0.3.0-linux-x86_64.tar.gz` |

---

## 💡 Important Pitfalls & Lessons Learned

1. **NEVER Publish .NET as Framework-Dependent (`--no-self-contained`):** Doing so generates only a 320 KB AppHost launcher stub without the CLR runtime or compiled WPF windows. Always publish with `--self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true`, producing a true 68 MB standalone application.
2. **Zero-Tolerance Build Assertions:** Build scripts (`stage_release.sh`, `build_all_release.sh`, and `uru_setup.iss`) must never silently ignore missing files or warn without failing. Always enforce strict size assertions (`UruApp.exe >= 50MB`, `uru.exe >= 4MB`, `uru.dll >= 2.5MB`) and terminate immediately with `exit 1` if violated.
3. **Charikar's Theorem for SimHash:** Linear Hamming distance $(1 - \text{dist}/128)$ underestimates cosine similarity on small files. Always use Charikar's formula: $\cos(\pi \cdot \text{distance}/256)$.
4. **COM In-Process DLL Path Resolution:** In Windows Explorer COM extensions, calling `GetModuleFileNameW(NULL, ...)` returns Explorer's host process path (`C:\Windows\explorer.exe`), breaking relative path resolution. Always pass `g_hInst` (the DLL's instance) to locate `UruApp.exe` and `uru.exe` in the DLL's install directory, and query `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe` as fallback.
5. **Duplicate Context Menu Groups:** Registering both `shellex\ContextMenuHandlers` and static `shell\URU` keys causes Windows Explorer to display duplicate context menu items (one with icons, one without). Context menus should register purely dynamic COM handlers (`shellex\ContextMenuHandlers\UruShellExt`) and purge static `shell\URU` registry keys.
6. **Borrow Lifetimes in Reader Loops:** Calling `reader.get_path(entry_id)` borrows `reader` immutably. Always clone the path before calling `reader.read_entry(&entry, &mut buf)` to prevent borrow checker conflicts.
7. **C# SIMD Intrinsics Qualification:** When importing both `System.Runtime.Intrinsics.X86` and `System.Runtime.Intrinsics.Arm`, references to `Aes` are ambiguous. Always qualify explicitly: `System.Runtime.Intrinsics.X86.Aes.IsSupported`.
8. **Inno Setup Dark Theme Font Visibility & UxTheme Trap:** In Inno Setup Modern wizard, `TNewRadioButton` and `TNewStaticText` are Win32 windowed controls (`WC_BUTTON` / `STATIC`). When Windows visual styles (`UxTheme.dll`) are active, Windows ignores `Font.Color` and forcefully draws text using the system theme text color (`#000000` / black). In contrast, `TLabel` is a non-windowed `TGraphicControl` painted directly by Delphi VCL via GDI `SetTextColor`, which strictly respects `Font.Color`. Therefore, for custom dark installer pages, always set `TNewRadioButton.Caption := ''` (using only its circular glyph) and place adjacent `TLabel` controls for both the option title and description text. Additionally, set `CloseApplications=no` in `[Setup]` to avoid Restart Manager halting installation to prompt closing Windows Explorer.
9. **WSL to Windows Process Interop Redirection:** When executing Windows console executables (like `ISCC.exe` or `powershell.exe`) from WSL bash scripts, always redirect standard input with `</dev/null` to prevent Windows console pipes from blocking indefinitely waiting for terminal input.
