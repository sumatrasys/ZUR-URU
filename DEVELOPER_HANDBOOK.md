# URU & ZUR — Master Developer Handbook & Resumption Bible

> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`  
> **Current Version:** `0.3.3` (Dual MIT / Apache-2.0 License)  
> **Status:** Production-Ready Core, 114 Unit & Integration Tests Passing (100% Pass Rate)  
> **Release Artifacts:** Standalone GUI `UruApp.exe` (**68 MB**), Production Installer `UruSetup-v0.3.0-win64.exe` (**76 MB**)  

---

## ⚡ Emergency Resumption Runbook (Quick Start for New Agents / Developers)

If a developer or AI agent resumes development unexpectedly after a disconnect or compaction, execute these verification commands in sequence:

```bash
# 1. Automated Zero-Tolerance Full Windows Build (Rust + ShellExt + .NET 10 GUI + Inno Setup)
# This master script strictly validates every binary size (fails loudly if any stub is detected)
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU"
bash platforms/windows/installer/build_all_release.sh

# 2. Verify workspace health and run all 114 tests (must pass with 0 failures)
cd "URU Utility" && CARGO_INCREMENTAL=0 cargo test
cd "../ZUR Format" && CARGO_INCREMENTAL=0 cargo test

# 3. Check minimal C99 library compilation
cd "ZUR Format/libzur-minimal" && make clean && make

# 4. Standalone Self-Contained .NET 10 WPF GUI Compilation:
# CRITICAL: NEVER build with --no-self-contained! It produces an empty 320 KB AppHost stub!
# Always publish self-contained single-file with bundled CLR runtime and native libraries:
dotnet.exe publish "$(wslpath -w platforms/windows/Uru.App/UruApp.csproj)" \
    -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true \
    -o "C:\Temp\UruSelfContained"
```

> [!NOTE]
> Always prefix cargo invocations with `CARGO_INCREMENTAL=0` on development machines to prevent incremental compilation cache from filling the system disk partition.

---

## 🎯 Executive Summary & Architectural Mission

This document is the **single source of truth** for anyone resuming development on URU and the `.zur` format. URU is a modern systems archiving, compression, storage triage, and sanitization ecosystem engineered in Rust, C99, and modern .NET 10. It replaces legacy 1990s archivers (7-Zip, WinRAR, Tar) by providing:

1. **Hardware-Saturating Multi-Threading & SIMD Pipelines:** AVX-512, AVX2, ARM NEON, AES-NI vectorization.
2. **Safe-by-Default Zero-Trust Architecture:** Strict rejection of Zip Slip, path traversal, malicious symlinks, memory ceiling governance.
3. **The Native `.zur` Container Format:** Content-Defined Chunking (FastCDC), stream deduplication, BLAKE3 Merkle integrity, and Cauchy Reed-Solomon bitrot self-healing.
4. **Locality-Sensitive Hashing (LSH):** 256-bit SimHash with Charikar cosine similarity ordering near-duplicates adjacently in solid blocks.
5. **FastCDC Binary Delta Patching (`.urpatch`):** Forward-only and bi-directional binary delta patches with BLAKE3 integrity verification.
6. **Pre-Flight DLP & Secret Interception:** Scans and redacts cloud API tokens (AWS, GitHub, Stripe, Slack, GCP), private keys (RSA, OpenSSH, PGP), and high-entropy passwords in configs.
7. **Storage Triage & "Compress & Evict":** Recursive space-hog scanner (`node_modules`, `target`, cache dirs) replacing bloated folders with `.uru-evicted.json` restoration stubs.
8. **Automated Content Disarm & Reconstruction (CDR):** Strips weaponized VBA macros, ActiveX controls, and relationship web bugs from Office documents; neutralizes PDF `/JavaScript` and `/Launch` actions in-place.
9. **Universal In-Terminal QuickLook:** 24-bit Truecolor half-block (`▀`) ANSI terminal rasterizer for PNG, BMP, PPM images and syntax-highlighted code viewer.
10. **Driverless Virtual Drive Letter Mounting:** Native Windows ProjFS projected virtual filesystem with `DefineDosDeviceW` drive letter mapping (`Z:`).
11. **Native Windows 11 Desktop GUI:** Modern WPF (.NET 10) application with dark/light themes, internationalization, and plugin manager.
12. **Dual COM Windows Shell Extension (`UruShellExt.dll`):** Seamless integration with both Windows 11 Modern Context Menu (`IExplorerCommand`) and Windows 10/11 Classic Context Menu (`IShellExtInit` + `IContextMenu3`).
13. **Commercial-Grade Inno Setup 7 Installer:** Authenticode SHA256 + RFC3161 timestamped setup package (`UruSetup-v0.3.0-win64.exe`, 76 MB) with interactive showcase, upgrade/clean scan, portable mode, and zero-tolerance compile-time ISPP assertions.
14. **Advanced File Explorer Suite:** Real-time live search filter (`Ctrl+F`), customizable column headers context menu with settings persistence, in-place rename (`F2`), new folder (`Ctrl+Shift+N`), copy path (`Ctrl+Shift+C`), selective subfolder extraction, and in-archive item preview.
15. **Native File Unlocker (`FileUnlockerWindow`):** Windows Restart Manager integration identifying locking processes by PID/Name/Path with graceful close, forced kill, and reboot-delayed kernel deletion.
16. **TreeSize SpaceLens Disk & Archive Analyzer (`SpaceLensWindow`):** Proportional 4-category visual storage breakdown bar, ranked top space wasters, and surgical in-archive trim.
17. **Dual-Track Ultrafuturistic Engine:** Dual-track architecture providing proven battle-tested defaults alongside research-grade experimental algorithms (VectorCDC, Odess resemblance, Vortex columnar, Courgette instruction diffing, ML-DSA post-quantum signatures).

---

## 🚫 Features Strictly Excluded (Do Not Implement)

In accordance with architectural review, the following three feature classes are **strictly prohibited**:
1. **Bootable Media & OS Image Flasher (Rufus / BalenaEtcher):** Raw sector writes to physical drives (`/dev/sdX` or `\\.\PhysicalDriveX`) carry catastrophic drive-wiping and system elevation liabilities.
2. **Heavyweight Format Validators (JHOVE / veraPDF / MuPDF):** Require heavy Java/C++ runtime dependencies that bloat the clean ~6MB native binary.
3. **P2P Wormhole File Transfer (Croc / WebRTC):** Maintaining public STUN/TURN relays and rendezvous servers introduces external operational overhead and reliability dependencies.

---

## 🧭 Repository Topography & Architecture Map

```
URU/
├── URU Utility/                      # Rust Systems Archiving Workspace (10 Crates)
│   ├── Cargo.toml                    # Root workspace manifest with profile optimizations
│   ├── crates/
│   │   ├── uru-policy/               # Zero-trust path sanitizer, Zip Slip firewall, DLP scanner, CDR engine
│   │   │   ├── src/lib.rs            # CanonicalPath, ExtractionPolicy, path sanitization
│   │   │   ├── src/dlp.rs            # Pre-flight secret/PII interception (AWS, GitHub, keys, high-entropy)
│   │   │   └── src/cdr.rs            # Content Disarm & Reconstruction (Office VBA/ActiveX, PDF JS, SVG)
│   │   ├── uru-crypto/               # SIMD multi-hash tee (BLAKE3 + SHA-256 + XXH64) in single pass
│   │   ├── uru-codec/                # Compression engines (Store, Deflate, Zstd, LZ4, LZMA2, Numeric, Tensor)
│   │   ├── uru-hardware/             # CPU SIMD/topology discovery, RAM Governor, memory ceiling limits
│   │   ├── uru-core/                 # Archive pipeline orchestrator, tar/zip/7z parsers, SFX, Git auditor
│   │   │   ├── src/lib.rs            # UruEngine facade, multi-format extraction and creation
│   │   │   ├── src/lsh.rs            # 256-bit SimHash, Charikar cosine metric, near-duplicate clustering
│   │   │   ├── src/patch.rs          # FastCDC binary delta patching (.urpatch container, ZURPATC1)
│   │   │   ├── src/triage.rs         # Storage Triage & "Compress & Evict", .uru-evicted.json stubs
│   │   │   └── src/io/reflink.rs     # OS Copy-on-Write block cloning (FICLONE ioctl, clonefile)
│   │   ├── uru-vfs/                  # Ghost-Mount virtual filesystem (ProjFS / FUSE) & cluster mesh
│   │   │   ├── src/projfs.rs         # Native Windows Projected File System (ProjectedFSLib.dll)
│   │   │   ├── src/winfsp.rs         # Virtual drive letter mapping via ProjFS + DefineDosDeviceW
│   │   │   ├── src/cloud.rs          # Cloud HTTP/S3 Range reader & on-demand block streamer
│   │   │   └── src/distributed.rs    # Distributed chunk provider & cluster mesh transport
│   │   ├── uru-plugin-abi/           # Frozen C-ABI loader, .npack container parser & Ed25519 signature checks
│   │   ├── uru-manifest/             # Package/desktop manifest, uninstall registry tracker, zero-residue engine
│   │   ├── uru-ffi/                  # Native C dynamic library export (liburu.so / uru.dll, include/uru.h)
│   │   └── uru-cli/                  # Command-line executable (uru) with 16 subcommands & ANSI terminal UI
│   │       ├── src/main.rs           # CLI entry point, argument parsing, dispatch handlers
│   │       └── src/view.rs           # Universal In-Terminal QuickLook (24-bit half-block RGB ANSI rasterizer)
│   └── bindings/python/              # Universal Python wrapper (uru-py) using ctypes
│
├── ZUR Format/                       # Native Next-Generation Archive Container Format
│   ├── Cargo.toml                    # Workspace manifest for zur-spec and zur-core
│   ├── crates/
│   │   ├── zur-spec/                 # Binary layout constants, frame header definitions, magic bytes
│   │   └── zur-core/                 # FastCDC deduplication, BLAKE3 Merkle trees, Reed-Solomon FEC, writer/reader
│   └── libzur-minimal/               # Pure C99 zero-allocation streaming reader & libarchive plugin
│       ├── include/libzur.h          # Public C header
│       ├── src/libzur.c              # Minimal C99 parser
│       └── src/archive_read_support_format_zur.c # Adapter for libarchive / bsdtar
│
├── platforms/windows/                # Windows Native Desktop Subsystem
│   ├── Uru.App/                      # Modern WPF .NET 10 Desktop Application
│   │   ├── App.xaml / App.xaml.cs    # Application entry point, command-line silent dispatcher, theme loader
│   │   ├── MainWindow.xaml / .cs     # Main dual-pane archive manager & high-density Explorer view
│   │   ├── Models/                   # AppSettings, LanguageManager, ThemeManager, FileModel
│   │   ├── Native/UruNative.cs       # P/Invoke C-ABI bridge into uru.dll
│   │   ├── Views/                    # AboutWindow, AddArchiveDialog, ExtractDialog, ProgressWindow, MountDriveWindow
│   │   └── Languages/                # Translation packs (12 languages: en, de, es, fr, ja, zh, it, pt, ru, pl, cs, tr)
│   ├── Uru.ShellExt/                 # Dual COM In-Process Shell Extension (UruShellExt.dll)
│   │   ├── UruShellExt.h / .cpp      # IShellExtInit, IContextMenu3, IExplorerCommand, 16x16 icon generator
│   │   ├── UruShellExt.def           # DllGetClassObject, DllCanUnloadNow, DllRegisterServer, DllUnregisterServer
│   │   ├── resource.rc / .res        # Embedded 16x16 / 32x32 / 256x256 multi-resolution icon (ID 101)
│   │   └── uru.ico                   # Application icon asset
│   └── installer/                    # Inno Setup 7 Single-File Installer Suite
│       ├── uru_setup.iss             # Inno Setup Pascal script (Billboard showcase, sponsor card, scan engine)
│       ├── stage_release.sh          # Automated staging script for release binaries & assets
│       ├── build_installer.sh        # WSL/Linux automation script to compile installer via ISCC.exe
│       ├── sign_installer.ps1        # PowerShell Authenticode SHA256 & RFC3161 timestamping pipeline
│       ├── install.bat               # Windows batch setup fallback
│       ├── register_shell.bat        # Standalone COM shell registration script
│       ├── register_shell.reg        # Windows Registry import definition
│       └── unregister_shell.bat      # Clean shell extension and registry removal script
│
├── pdk/                              # Plugin Development Kit (PDK)
│   ├── include/uru_plugin.h          # Frozen C-ABI header for third-party C/C++/Rust hardware plugins
│   ├── packages/                     # Pre-packaged signed .npack capability packs (6 official packs)
│   └── examples/                     # Starter templates (c_starter, rust_starter, cuda_starter)
│
├── release_windows/                  # Staging directory for Windows binaries packaged into installer
│   ├── UruApp.exe                    # .NET 10 WPF application executable
│   ├── uru.exe                       # High-performance native CLI
│   ├── uru.dll                       # Shared C-ABI engine
│   ├── uru-sfx.exe                   # SFX standalone PE stub
│   ├── UruShellExt.dll               # Dual COM Shell Extension
│   ├── uru.ico / zur.ico             # Application & file format icons
│   ├── Languages/                    # 12 localization JSON files
│   ├── docs/                         # Offline documentation
│   └── pdk/                          # PDK templates and headers
│
├── dist_installer/                   # Release build artifact directory
│
├── docs/                             # Deep architectural documentation & specifications
│   ├── WINDOWS_INTEGRATION_AND_INSTALLER.md # Explorer integration, COM mechanics, and installer pipeline
│   ├── ZUR_CONTAINER_SPECIFICATION.md# Complete binary wire format specification for .zur
│   ├── PDK_ARCHITECTURE_AND_CAPABILITY_PACKS.md # Plugin engineering and ABI specification
│   ├── DISTRIBUTED_COMPUTING_SPEC.md # Distributed storage and cluster mesh specification
│   ├── LICENSING_AND_IP_STRATEGY.md  # Dual MIT / Apache-2.0 licensing and IP framework
│   └── PLUGIN_DEVELOPMENT_GUIDE.md   # Developer guide for writing custom hardware accelerators
│
├── DEVELOPER_HANDBOOK.md             # This document (Master Development Bible)
├── PROJECT_STATUS_AND_ROADMAP.md     # Current project status, solved problems, and future roadmap
├── CONTRIBUTING.md                   # Contribution guidelines and coding conventions
└── README.md                         # Public repository overview
```

---

## 🛠️ Toolchains, Build Environments & Prerequisites

The URU project supports development on Linux, macOS, and Windows. The official development environment uses **Ubuntu/Debian on WSL2 (Windows Subsystem for Linux 2)**, enabling seamless cross-compilation of Linux and Windows binaries with automated testing.

### 1. Required Installed Tooling
| Tool | Minimum Version | Installation / Location | Usage in URU |
|---|---|---|---|
| **Rust Toolchain** | `1.80.0+` | `rustup default stable` | Builds `URU Utility`, `ZUR Format`, `pdk` |
| **Windows Rust Target** | `x86_64-pc-windows-msvc` | `rustup target add x86_64-pc-windows-msvc` | Cross-compiling Windows `uru.exe` and `uru.dll` |
| **LLVM / Clang** | `19.0+` | `/usr/bin/clang-cl-19`, `lld-link` | Compiles C/C++ shell extension (`UruShellExt.dll`) |
| **Cargo xwin** | `latest` | `~/.cache/cargo-xwin/xwin/` | MSVC CRT and Windows SDK headers for cross-compilation |
| **.NET SDK** | `10.0+` | `/mnt/c/Program Files/dotnet/dotnet.exe` | Compiles WPF GUI (`Uru.App`) |
| **Inno Setup** | `7.0+` | `/mnt/c/Program Files/Inno Setup 7/ISCC.exe` | Compiles single-file setup package |
| **PowerShell** | `7+` or `5.1` | `powershell.exe` | Executes Authenticode code signing script |

---

## 🚀 Step-by-Step Build Pipeline

### 1. Build the Rust CLI & Core (`URU Utility`)

#### Native Linux Build:
```bash
cd "URU Utility"
cargo build --release --bin uru
# Output: target/release/uru
```

#### Windows Cross-Compilation (from WSL2/Linux):
```bash
cd "URU Utility"
CARGO_INCREMENTAL=0 cargo xwin build --release --target x86_64-pc-windows-msvc -p uru-cli -p uru-ffi -p uru-sfx
# Outputs:
#   target/x86_64-pc-windows-msvc/release/uru.exe
#   target/x86_64-pc-windows-msvc/release/uru.dll
#   target/x86_64-pc-windows-msvc/release/uru-sfx.exe
```

### 2. Build the Windows Desktop GUI (`UruApp.exe`)

```bash
cd /home/saleeshwsl2/VirtualSSD/Projects/PC/URU
"/mnt/c/Program Files/dotnet/dotnet.exe" build platforms/windows/Uru.App/UruApp.csproj -c Release -r win-x64 --no-self-contained
# Output: platforms/windows/Uru.App/bin/Release/net10.0-windows/win-x64/UruApp.exe
```

### 3. Build the Dual COM Windows Shell Extension (`UruShellExt.dll`)

```bash
cd platforms/windows/Uru.ShellExt

# Compile and link using clang-cl and lld-link with MSVC SDK:
/home/saleeshwsl2/.local/bin/clang-cl /std:c++20 /EHsc /O2 /MD /LD /W0 -fuse-ld=lld \
  /I/home/saleeshwsl2/.cache/cargo-xwin/xwin/crt/include \
  /I/home/saleeshwsl2/.cache/cargo-xwin/xwin/sdk/include/ucrt \
  /I/home/saleeshwsl2/.cache/cargo-xwin/xwin/sdk/include/um \
  /I/home/saleeshwsl2/.cache/cargo-xwin/xwin/sdk/include/shared \
  UruShellExt.cpp resource.res /link /DEF:UruShellExt.def \
  /LIBPATH:/home/saleeshwsl2/.cache/cargo-xwin/xwin/crt/lib/x86_64 \
  /LIBPATH:/home/saleeshwsl2/.cache/cargo-xwin/xwin/sdk/lib/ucrt/x86_64 \
  /LIBPATH:/home/saleeshwsl2/.cache/cargo-xwin/xwin/sdk/lib/um/x86_64 \
  shell32.lib shlwapi.lib ole32.lib user32.lib advapi32.lib uuid.lib gdi32.lib /OUT:UruShellExt.dll
```

### 4. Stage Release Artifacts & Compile Single-File Inno Setup 7 Installer

```bash
cd /home/saleeshwsl2/VirtualSSD/Projects/PC/URU

# 1. Run automated staging:
bash platforms/windows/installer/stage_release.sh

# 2. Compile and sign installer:
bash platforms/windows/installer/build_installer.sh
# Final Output: dist_installer/UruSetup-v0.3.0-win64.exe (~16 MB)
```
What `build_installer.sh` performs automatically:
1. Executes `stage_release.sh` to stage Rust binaries (`uru.exe`, `uru.dll`, `uru-sfx.exe`), C++ COM DLL (`UruShellExt.dll`), .NET 10 GUI (`UruApp.exe`), icons, docs, 12 language localization packs, PDK packages, and shell scripts.
2. Invokes `/mnt/c/Program Files/Inno Setup 7/ISCC.exe` to compile `platforms/windows/installer/uru_setup.iss`.
3. Produces `dist_installer/UruSetup-v0.3.0-win64.exe` using `lzma2/ultra64` solid compression.
4. Invokes `platforms/windows/installer/sign_installer.ps1` via PowerShell to sign the setup executable with Authenticode SHA256 and an RFC3161 timestamp.
5. Mirrors the verified installer to `release_windows/UruSetup.exe`.

---

## 🔑 Crucial Architectural Knowledge & Historical Pitfalls

### 1. Windows Context Menu Mechanics (The "Show More Options" Trap)
* **The Trap:** Windows 11 context menus have two completely different layers:
  1. The top-level Modern Menu queries **`IExplorerCommand`**.
  2. The Classic Menu ("Show more options", or standard Windows 10 Explorer) queries **`IShellExtInit`** and **`IContextMenu` / `IContextMenu3`** via `shellex\ContextMenuHandlers`.
* **The Failure:** If a DLL only implements `IExplorerCommand`, Explorer in classic mode fails with `E_NOINTERFACE`. If someone tries to fix this by writing static subcommands (`*\shell\URU\shell\cmd1..cmd6`) into the registry, Explorer treats the menu as static. Static registry verbs cannot dynamically determine whether the selected target is a folder or an archive. This caused folders to show extraction verbs and archives to show compression verbs, with missing icons and broken command routing!
* **The Solution in URU:**
  * `CUruShellExt` implements **both** `IShellExtInit` + `IContextMenu3` AND `IExplorerCommand`.
  * `IShellExtInit::Initialize` extracts paths via `CF_HDROP` (`pdtobj`). If all files are archives, `m_isArchive = true`; otherwise `m_isArchive = false`.
  * `QueryContextMenu` renders:
    * **Archives:** `Open with URU`, `Extract files...`, `Extract Here`, `Extract to "<BaseName>\"`, `Test archive integrity`.
    * **Non-Archives (Folders/Files):** `Add to archive...`, `Add to "<BaseName>.zur"`, `Add to "<BaseName>.zip"`.
  * Every menu item has `mii.hbmpItem` set to a 16x16 32-bit DIB bitmap created from icon resource 101.
  * `InvokeCommand` calls `uru.exe` CLI directly with `CREATE_NO_WINDOW` and `SW_HIDE`, creating/extracting archives silently in the background with default settings (parity with 7-Zip).
  * `AppSettings.cs` actively purges legacy static subcommands and delegates exclusively to `regsvr32.exe /s UruShellExt.dll`.

### 2. Inno Setup Label Height & DPI Clipping Gotcha
* **The Trap:** Setting static pixel heights on `WelcomeLabel2` or `FinishedLabel` (e.g. `Height := ScaleY(32)`) or positioning them at `ScaleY(72)` directly collides with Inno Setup's two-line header labels (`WelcomeLabel1`, `FinishedHeadingLabel`). This clipped the top or bottom of multi-line sentences into horizontal dots.
* **The Solution in URU:** Always set `WelcomeLabel2.Top := ScaleY(86);`, `Height := ScaleY(44);`, and place subsequent panels (`BbPanel`, `FinishedSponsorPanel`) at `ScaleY(138)`. This guarantees clean layout across standard (96 DPI) and high-DPI (150%, 200%) displays.

### 3. WSL2 UNC Path Locks During WPF Compilation
* **The Trap:** When running `/mnt/c/Program Files/dotnet/dotnet.exe` directly on WSL filesystem paths (e.g. `\\wsl.localhost\Debian\...`), MSBuild's `GenerateTemporaryTargetAssembly` XAML task frequently throws UNC security or file-locking warnings.
* **The Solution in URU:** Always stage the `platforms/windows/Uru.App/` source tree to `C:\URU\build_tmp\` before invoking `dotnet publish`, then copy the output back to `release_windows/`.

### 4. PDK / Staging Directory Hygiene
* **The Trap:** Copying the entire `pdk/` folder to `release_windows/pdk` can inadvertently copy intermediate `target/` directories containing gigabytes of compiler artifacts. This causes Inno Setup's LZMA2 compressor to stall or run out of memory.
* **The Solution in URU:** Always ensure `find release_windows/pdk -type d -name "target" -exec rm -rf {} +` is executed before compiling the installer. The PDK payload should only contain headers, manifests, source templates, and `.npack` packages (< 1 MB total).

### 5. Clean Uninstallation & Multi-User Registry Purge
* **The Trap:** In Windows, uninstallers run elevated via UAC. When elevated, `HKEY_CURRENT_USER` points to the elevated administrator account rather than the standard logged-in user profile who installed URU. Deleting only from `HKCU` leaves the user's `Software\Classes` completely intact, causing context menus ("URU") to persist even across system reboots.
* **The Solution in URU:** The uninstaller executes `PurgeUruFromHive` against both `HKCU` and `HKLM`, invokes a PowerShell script enumerating all user SIDs in `HKEY_USERS` to purge context menu verbs and CLSIDs from every loaded profile, removes `%APPDATA%\URU`, and ships with a standalone nuclear purge script (`scripts/clean_uru_residues.bat`).

---

## 🧪 Testing & Quality Assurance Suite

### 1. Run Complete Rust Unit & Integration Tests
```bash
# Test URU Utility (10 crates, policy checks, crypto vectors, codecs, VFS)
cd "URU Utility" && cargo test --workspace -- --nocapture

# Test ZUR Format (spec validation, FastCDC chunking, Reed-Solomon Cauchy self-healing)
cd "../ZUR Format" && cargo test --workspace -- --nocapture
```

### 2. Malicious Corpus & Security Fuzz Testing
```bash
# Run security test verifying Zip-Slip and path traversal mitigation
cd "URU Utility"
cargo test --test malicious_corpus
```

### 3. Verify Python Bindings
```bash
cd "URU Utility/bindings/python"
pytest tests/test_uru.py
```

### 4. Verify Authenticode Digital Signature
```powershell
Get-AuthenticodeSignature "dist_installer\UruSetup-v0.3.0-win64.exe"
# Expected Status: Valid
# Signer: CN=URU - Universal aRchiving Utility (Saleesh)
```

---

## 📞 Architectural Contacts & Maintenance

* **Project Architect:** Saleesh
* **GitHub Repository:** [https://github.com/saleesh4u/URU](https://github.com/saleesh4u/URU)
* **Sponsorship & Development Support:** [https://github.com/sponsors/saleesh4u](https://github.com/sponsors/saleesh4u)
* **Licensing:** Dual-licensed under MIT and Apache-2.0. Third-party plugins and bindings may link freely via standard C-ABI.
