# URU & ZUR — Master Developer Handbook & Resumption Bible

> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`  
> **Current Version:** `0.3.0` (Dual MIT / Apache-2.0 License)  
> **Status:** Production-Ready Core, Active Continuous Integration  

---

## 🎯 Executive Summary & Purpose of this Handbook

This document is the **single source of truth** for anyone resuming development on URU and the `.zur` format—whether a human software architect, engineer, or an agentic AI assistant. If an active development session terminates abruptly, reading this handbook allows immediate resumption with **zero lost context, zero architectural confusion, and zero guesswork**.

URU is a next-generation systems archiving, compression, and storage ecosystem engineered in Rust, C99, and modern .NET 10. It replaces legacy 1990s archivers (7-Zip, WinRAR, Tar) by providing:
1. **Hardware-Saturating Multi-Threading & SIMD Pipelines:** AVX-512, AVX2, ARM NEON, AES-NI vectorization.
2. **Safe-by-Default Zero-Trust Architecture:** Strict rejection of Zip Slip, path traversal, malicious symlinks, memory ceiling governance.
3. **The Native `.zur` Container Format:** Content-Defined Chunking (FastCDC), stream deduplication, BLAKE3 Merkle integrity, and Cauchy Reed-Solomon bitrot self-healing.
4. **Native Windows 11 Desktop GUI:** Modern WPF (.NET 10) application with dark/light themes, internationalization, and plugin manager.
5. **Dual COM Windows Shell Extension (`UruShellExt.dll`):** Seamless integration with both Windows 11 Modern Context Menu (`IExplorerCommand`) and Windows 10/11 Classic Context Menu (`IShellExtInit` + `IContextMenu3`) featuring dynamic file/folder detection and silent CLI background processing.
6. **Commercial-Grade Inno Setup 7 Installer:** Authenticode SHA256 + RFC3161 timestamped setup package with interactive billboard showcase, upgrade/clean scan, and portable mode.

---

## 🧭 Repository Topography & Architecture Map

```
URU/
├── URU Utility/                      # Rust Systems Archiving Workspace (10 Crates)
│   ├── Cargo.toml                    # Root workspace manifest with profile optimizations
│   ├── crates/
│   │   ├── uru-policy/               # Zero-trust path sanitizer, Zip Slip firewall, permission masks
│   │   ├── uru-crypto/               # SIMD multi-hash tee (BLAKE3 + SHA-256 + XXH64) in single pass
│   │   ├── uru-codec/                # Compression engines (Store, Deflate, Zstd, LZ4, LZMA2, Numeric, Audio)
│   │   ├── uru-hardware/             # CPU SIMD/topology discovery, RAM Governor, memory ceiling limits
│   │   ├── uru-core/                 # Archive pipeline orchestrator, tar/zip/7z parsers, SFX, Git auditor
│   │   ├── uru-vfs/                  # Ghost-Mount virtual filesystem (FUSE / WinFsp) & cluster mesh
│   │   ├── uru-plugin-abi/           # Frozen C-ABI loader, .npack container parser & Ed25519 signature checks
│   │   ├── uru-manifest/             # Package/desktop manifest, uninstall registry tracker, zero-residue engine
│   │   ├── uru-ffi/                  # Native C dynamic library export (`liburu.so` / `uru.dll`, `include/uru.h`)
│   │   └── uru-cli/                  # Command-line executable (`uru`), 13 subcommands, rich ANSI terminal UI
│   └── bindings/python/              # Universal Python wrapper (`uru-py`) using ctypes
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
│   │   ├── Views/                    # AboutWindow, AddArchiveDialog, ExtractDialog, ProgressWindow, etc.
│   │   └── Languages/                # Translation packs (en-US, en-INT, de-DE, es-ES, fr-FR, ja-JP, zh-CN)
│   ├── Uru.ShellExt/                 # Dual COM In-Process Shell Extension (`UruShellExt.dll`)
│   │   ├── UruShellExt.h / .cpp      # IShellExtInit, IContextMenu3, IExplorerCommand, 16x16 icon bitmap generator
│   │   ├── UruShellExt.def           # DllGetClassObject, DllCanUnloadNow, DllRegisterServer, DllUnregisterServer
│   │   ├── resource.rc / .res        # Embedded 16x16 / 32x32 / 256x256 multi-resolution icon (ID 101)
│   │   └── uru.ico                   # Application icon asset
│   └── installer/                    # Inno Setup 7 Single-File Installer Suite
│       ├── uru_setup.iss             # Inno Setup Pascal script (Billboard showcase, sponsor card, scan engine)
│       ├── build_installer.sh        # WSL/Linux automation script to compile installer via ISCC.exe
│       ├── sign_installer.ps1        # PowerShell Authenticode SHA256 & RFC3161 timestamping pipeline
│       ├── install.bat               # Windows batch setup fallback
│       ├── register_shell.bat        # Standalone COM shell registration script
│       ├── register_shell.reg        # Windows Registry import definition
│       └── unregister_shell.bat      # Clean shell extension and registry removal script
│
├── pdk/                              # Plugin Development Kit (PDK)
│   ├── include/uru_plugin.h          # Frozen C-ABI header for third-party C/C++/Rust hardware plugins
│   ├── packages/                     # Pre-packaged signed `.npack` capability packs
│   ├── plugins/                      # Source implementations of official capability packs:
│   │   ├── uru_audio_pcm/            # Audio PCM pre-filtering accelerator
│   │   ├── uru_dna_compact/          # Genomic 2-bit DNA base pair compressor
│   │   ├── uru_fin_tick/             # Financial L3 tick-level delta compression
│   │   ├── uru_lidar_spatial/        # Point cloud spatial Morton octree packer
│   │   ├── uru_secret_scrub/         # Memory-sanitizing regex token scrubber
│   │   └── uru_tensor_shuffler/      # Neural network FP16/BF16/FP8 tensor shuffler
│   └── examples/                     # Starter templates (c_starter, rust_starter, cuda_starter)
│
├── release_windows/                  # Staging directory for Windows binaries packaged into installer
│   ├── UruApp.exe                    # Self-contained single-file WPF application
│   ├── uru.exe                       # High-performance native CLI
│   ├── uru.dll                       # Shared C-ABI engine
│   ├── UruShellExt.dll               # Dual COM Shell Extension
│   ├── uru.ico                       # Icon
│   ├── Languages/                    # Localization JSON files
│   ├── docs/                         # Offline documentation
│   └── pdk/                          # PDK templates and headers
│
├── dist_installer/                   # Release build artifact directory
│   └── UruSetup-v0.3.0-win64.exe     # Final signed single-file installer executable
│
├── docs/                             # Deep architectural documentation & specifications
│   ├── ARCHITECTURE_DEEP_DIVE.md     # In-depth architectural decomposition of all sub-systems
│   ├── ZUR_CONTAINER_SPECIFICATION.md# Complete binary wire format specification for .zur
│   ├── WINDOWS_INTEGRATION_AND_INSTALLER.md # Explorer integration, COM mechanics, and installer pipeline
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
cargo build --release --target x86_64-pc-windows-msvc --bin uru
# Output: target/x86_64-pc-windows-msvc/release/uru.exe
```

### 2. Build the Shared C-ABI Dynamic Library (`uru.dll` / `liburu.so`)

```bash
cd "URU Utility"
cargo build --release --target x86_64-pc-windows-msvc -p uru-ffi
# Output: target/x86_64-pc-windows-msvc/release/uru.dll
# Copy to staging:
cp target/x86_64-pc-windows-msvc/release/uru.dll ../release_windows/uru.dll
cp target/x86_64-pc-windows-msvc/release/uru.dll ../platforms/windows/Uru.App/uru.dll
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

# Copy to staging:
cp UruShellExt.dll ../../../release_windows/UruShellExt.dll
```

### 4. Build the Windows Desktop GUI (`UruApp.exe`)

```bash
# Sync sources to Windows build directory (bypasses WSL UNC path locks during XAML compilation):
mkdir -p /mnt/c/URU/build_tmp
cp -rf platforms/windows/Uru.App/* /mnt/c/URU/build_tmp/

# Publish self-contained single-file binary using .NET 10:
"/mnt/c/Program Files/dotnet/dotnet.exe" publish -c Release -r win-x64 \
  --self-contained false -p:PublishSingleFile=true \
  -o "C:\URU\build_out" "C:\URU\build_tmp\UruApp.csproj"

# Copy resulting binary to staging:
cp -f /mnt/c/URU/build_out/UruApp.exe release_windows/UruApp.exe
```

### 5. Build and Sign the Inno Setup Installer (`UruSetup-v0.3.0-win64.exe`)

```bash
# Run the master installer build script:
./platforms/windows/installer/build_installer.sh
```
What this script performs automatically:
1. Verifies that all staged binaries in `release_windows/` are present and up to date.
2. Invokes `/mnt/c/Program Files/Inno Setup 7/ISCC.exe` to compile `platforms/windows/installer/uru_setup.iss`.
3. Produces `dist_installer/UruSetup-v0.3.0-win64.exe` using `lzma2/ultra64` compression.
4. Automatically invokes `platforms/windows/installer/sign_installer.ps1` via PowerShell to sign the setup executable with Authenticode SHA256 and an RFC3161 timestamp.
5. Copies the verified, signed installer to `release_windows/UruSetup.exe`.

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
