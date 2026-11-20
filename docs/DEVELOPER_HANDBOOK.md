# URU & ZUR — Master Developer Handbook & Resumption Bible

> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Project Contact & Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Target Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`  
> **Current Version:** `0.4.2-beta1` (Decoupled 3-Tier Licensing: Format Apache-2.0 / Engine GPL-3.0 / Brand Proprietary)  
> **Status:** Production-Ready Core, 114 Unit & Integration Tests Passing (100% Pass Rate)  
> **Authoritative Releases:** `dist/` (16 canonical lean distribution packages, ~446 MB)  
> **Last Updated:** November 2026  

---

## ⚡ Emergency Resumption Runbook (Quick Start for New Agents / Developers)

> [!CAUTION]
> **CRITICAL GOLDEN RULES FOR AI AGENTS & VIBECODERS:**
> 1. **STRICTLY NO GIT PUSH:** Never execute `git push` under any circumstances without explicit user permission. All commits remain strictly local on branch `main`.
> 2. **CARGO BUILD CACHE:** Always set `CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target` when invoking cargo to keep the source tree clean of heavy compilation artifacts.
> 3. **DO NOT CREATE DUPLICATE DIST TREES:** All release artifacts live exclusively in `dist/`. Never regenerate deleted intermediate directories (`dist_cli_binaries/`, `dist_gui/`, `dist_installer/`).
> 4. **NAVIGATION:** Inspect `PROJECT_STRUCTURE.md` at root for directory ownership and file locations.

If a developer or AI assistant resumes development unexpectedly after a disconnect, server restart, or context compaction, execute these verification commands in sequence:

### 0. Quick Sanity & Health Verification (Run First)
```bash
# Verify all 15 crates compile cleanly without workspace pollution:
CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target cargo check --workspace --manifest-path "URU Utility/Cargo.toml"

# Verify academic reproducibility & paper data claims:
python3 scripts/generate_joss_tables.py \
  --json "Academic Research/Benchmarks_And_Data/db26_tier1_basic_results.json" \
  --outdir "Academic Research/Benchmarks_And_Data/joss_generated" \
  --expect-trials 5 --manifest-bytes 516266718 \
  --check-text "Academic Research/Papers/JOSS_URU_Software_Paper.md"
```

### 1. Automated Zero-Tolerance Full Windows Build (Rust + ShellExt + .NET 10 GUI + Inno Setup)
The entire Windows release pipeline (Rust MSVC binaries, C++ COM shell extension, .NET 10 WPF self-contained GUI, strict staging, and Inno Setup 7 compilation) is automated in one unified master script:

```bash
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU"
bash platforms/windows/installer/build_all_release.sh
```

> [!IMPORTANT]
> **Zero-Tolerance Build Policy:** This script strictly validates every binary size and terminates immediately (`exit 1`) if any component is missing, uncompiled, or an AppHost stub (assertions: `UruApp.exe >= 50MB`, `uru.exe >= 4MB`, `uru.dll >= 2.5MB`, `uru-v0.4.2-beta1-windows-x64-setup.exe >= 20MB`).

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

# 4. Standalone Self-Contained .NET 10 WPF GUI Compilation:
# MANDATORY: NEVER build with --no-self-contained! That produces an unusable 320 KB AppHost stub!
# Always publish self-contained single-file with bundled CLR runtime and native libraries:
dotnet.exe publish "$(wslpath -w /home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.App/UruApp.csproj)" \
    -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true \
    -o "C:\Temp\UruSelfContained"

# 5. Build Debian Linux Distribution (.deb package & portable tarball)
bash platforms/linux/build_deb.sh
# Final Outputs:
#   dist/uru_0.4.2-beta1_amd64.deb (~8.8 MB)
#   dist/uru-cli-v0.4.2-beta1-linux-x64.tar.gz (~8.6 MB)
```

> [!NOTE]
> **Disk Space Rule:** Always prefix cargo invocations with `CARGO_INCREMENTAL=0` on development machines to prevent incremental compilation cache from filling the system disk partition.

---

## 🎯 Executive Summary & Architectural Mission

**URU** is an ultra-high-throughput systems archiver and compression engine designed to saturate modern multi-core NVMe hardware while maintaining mathematical immutability and safe-by-default execution. 

Key architectural pillars:
1. **Decoupled Deduplication & Compression:** Sub-file FastCDC (variable chunking, 16–64 KiB) separated from macro-block compression (4 MiB blocks).
2. **Deterministic Cryptographic Verification:** End-to-end BLAKE3 Merkle integrity tree; zero reliance on vulnerable CRC32 for security.
3. **Hardware Bitrot Self-Healing:** Integrated systematic Cauchy Reed-Solomon Erasure Coding ($GF(2^8)$) and Additive FFT RS16 for automatic in-place data recovery.
4. **Zero-Trust Security Sandbox:** Rejection of Zip Slip, path traversal, Windows reserved names (`CON`, `PRN`, `AUX`), NTFS Alternate Data Streams (`::$DATA`), and automated disarming of malicious Office VBA macros and PDF JavaScript (CDR).
5. **Zero-Allocation C99 Streaming Reader (`libzur-minimal`):** Pure C99 reference reader operating in $O(1)$ memory without dynamic heap allocations, suitable for embedded systems and `libarchive` / `bsdtar`.

---

## 📦 What Was Built & Verified (Complete Feature Roster)

All core features, native formats, advanced capabilities, and diagnostic UI enhancements are 100% implemented, tested, and passing:

### 1. Core Archiving & Algorithmic Capabilities
1. **Locality-Sensitive Hashing (LSH) & Near-Duplicate Clustering:**
   - [`uru-core/src/lsh.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/lsh.rs): 256-bit SimHash, 5-byte shingles, Charikar cosine similarity metric ($\cos(\pi \cdot \text{distance}/256)$).
   - Solid block sorting sequences near-duplicates adjacent to maximize compression dictionary hit rates.
   - CLI: `uru near-dupes <dir> [--threshold 75]`
2. **FastCDC-Powered Binary Delta Patching (`.urpatch`):**
   - [`uru-core/src/patch.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/patch.rs): Container magic `b"ZURPATC1"`, base and target BLAKE3 verification, FastCDC chunk indexing, novel chunk isolation with Zstd compression, bit-exact target reconstruction.
   - CLI: `uru diff <a_zur> <b_zur> --emit-patch <out.urpatch>` and `uru patch <base> <patch> -o <target>`
3. **Pre-Flight DLP & Secret Interception:**
   - [`uru-policy/src/dlp.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-policy/src/dlp.rs): Pre-flight scanner intercepting private keys (RSA, OpenSSH, EC, PGP), cloud API tokens (AWS, GitHub, Stripe, Slack, GCP), and high-entropy passwords.
   - Built-in `redact_secrets` replaces sensitive tokens with `[REDACTED_...]` placeholders.
   - CLI: `uru a <archive> <src> --check-secrets` and `uru dlp <target> [--redact]`
4. **OS-Native Copy-on-Write Reflink / Block Cloning Engine:**
   - [`uru-core/src/io/reflink.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/io/reflink.rs): Zero-disk extraction via `ioctl(FICLONE)` on Linux and `clonefile` on macOS.
5. **Storage Triage & "Compress & Evict":**
   - [`uru-core/src/triage.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/triage.rs): Space-hog scanner (`node_modules`, `target`, caches) compressing bloated directories into `.zur` and leaving `.uru-evicted.json` restoration stubs.
   - CLI: `uru sweep <target> [--top N] [--min-size MB] [--evict] [--restore <stub>]`
6. **Automated Content Disarm & Reconstruction (CDR):**
   - [`uru-policy/src/cdr.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-policy/src/cdr.rs): Strips weaponized VBA macros, ActiveX controls, and relationship web bugs from Office documents. Neutralizes PDF `/JavaScript`, `/Launch`, and `/EmbeddedFiles`. Purges SVG `<script>` tags.
   - CLI: `uru x <archive> --sanitize` and `uru cdr <file_or_dir> [--in-place]`
7. **Universal In-Terminal QuickLook:**
   - [`uru-cli/src/view.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-cli/src/view.rs): 24-bit Truecolor half-block (`▀`) ANSI terminal rasterizer for images and syntax-highlighted code viewer. Streaming extraction without temp files.
   - CLI: `uru view <archive> [entry]` or `uru view <file> [-n lines]`
8. **Driverless Windows Virtual Drive Letter Mounting:**
   - [`uru-vfs/src/winfsp.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-vfs/src/winfsp.rs) & [`projfs.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-vfs/src/projfs.rs): Bridges virtual drive letter mounting (`Z:`) directly to Windows ProjFS using `DefineDosDeviceW`.

### 2. File Explorer & Diagnostic UI Enhancements (v0.3.3)
1. **Live Search Bar (`Ctrl+F`):**
   - Added instant search bar to [`MainWindow.xaml`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/MainWindow.xaml). Real-time case-insensitive filtering across filenames and extensions via WPF `CollectionViewSource.Filter`.
2. **Customizable Column Headers:**
   - Right-click context menu on DataGrid headers (`ColumnHeaderContextMenu`). Allows users to toggle visibility for all 9 columns (Format, Status, Size, Packed, Ratio, Modified, Method, Attributes, CRC-32), persisted dynamically in [`AppSettings.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/Models/AppSettings.cs).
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
6. **Dedicated File & Archive Properties Window (`ItemPropertiesWindow.xaml`):**
   - Complete metadata inspector displaying file name, format type, location, uncompressed size (with exact bytes), packed size, compression ratio, algorithm, modified timestamp, CRC-32 checksum, file attributes, and security/compliance badges.
7. **Genuine Hardware Telemetry & Benchmarking (`BenchmarkWindow.xaml`):**
   - True CPU model probing via registry, system RAM detection via Win32 `GlobalMemoryStatusEx`, and real hardware SIMD instruction set detection (`AVX-512`, `AVX2`, `AES-NI`, `CLMUL`, `SSE4.2`, `BMI2`, `ARM NEON`).
   - Real multi-threaded compression and decompression throughput passes with 100% byte-for-byte integrity verification and standardized MIPS ratings.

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
| **Pipeline & Engine** | [`uru-core/src/lib.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/lib.rs) | `UruEngine` facade: multi-format extraction, creation, verification, SFX |
| **LSH Clustering** | [`uru-core/src/lsh.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/lsh.rs) | SimHash, Charikar metric, solid block dictionary queue optimization |
| **Delta Patching** | [`uru-core/src/patch.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/patch.rs) | FastCDC binary delta patches (`.urpatch` format, `ZURPATC1`) |
| **Storage Sweep** | [`uru-core/src/triage.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/triage.rs) | Space-hog detection, `compress_and_evict`, `restore_evicted` |
| **Block Cloning** | [`uru-core/src/io/reflink.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/io/reflink.rs) | CoW reflink block cloning (`FICLONE`, `clonefile`) |
| **Self-Healing** | [`uru-core/src/seal.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-core/src/seal.rs) | Reed-Solomon Cauchy & Additive FFT RS16 bit-rot self-healing |
| **Path Sanitizer** | [`uru-policy/src/lib.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-policy/src/lib.rs) | Zero-trust path firewall, Zip Slip, absolute path, ADS rejection |
| **DLP Scanner** | [`uru-policy/src/dlp.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-policy/src/dlp.rs) | Cloud tokens, private keys, Shannon entropy password scanner |
| **CDR Sanitizer** | [`uru-policy/src/cdr.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-policy/src/cdr.rs) | Office VBA/ActiveX, PDF JS/Launch, SVG script disarming |
| **Virtual Filesystem** | [`uru-vfs/src/projfs.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-vfs/src/projfs.rs) | Windows Projected File System native driverless virtualization |
| **Drive Letter Bridge** | [`uru-vfs/src/winfsp.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-vfs/src/winfsp.rs) | `DefineDosDeviceW` drive letter mapping to ProjFS session |
| **Cloud Streaming** | [`uru-vfs/src/cloud.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-vfs/src/cloud.rs) | HTTP/S3 Range reader & on-demand block streaming |
| **CLI & QuickLook** | [`uru-cli/src/main.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-cli/src/main.rs) & [`view.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-cli/src/view.rs) | 16 subcommands, 24-bit Truecolor ANSI terminal QuickLook |
| **C-ABI Export** | [`uru-ffi/src/lib.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/URU%20Utility/crates/uru-ffi/src/lib.rs) | Frozen C API for external consumers & .NET 10 GUI (`UruNative.cs`) |
| **ZUR Engine** | [`zur-core/src/lib.rs`](https://github.com/sumatrasys/ZUR-URU/blob/main/ZUR%20Format/crates/zur-core/src/lib.rs) | FastCDC deduplication, post-quantum ML-KEM/Argon2id encryption |
| **Minimal C99 Reader** | [`libzur-minimal/src/libzur.c`](https://github.com/sumatrasys/ZUR-URU/blob/main/ZUR%20Format/libzur-minimal/src/libzur.c) | Standalone C99 streaming reader & `libarchive` adapter |
| **Windows Desktop App** | [`platforms/windows/Uru.App/MainWindow.xaml.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/MainWindow.xaml.cs) | WPF .NET 10 GUI, dual-pane navigation, theme engine, dialogs |
| **File Unlocker** | [`platforms/windows/Uru.App/Views/FileUnlockerWindow.xaml.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/Views/FileUnlockerWindow.xaml.cs) | Windows Restart Manager process un-locker and boot delayed deletion |
| **SpaceLens Analyzer** | [`platforms/windows/Uru.App/Views/SpaceLensWindow.xaml.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/Views/SpaceLensWindow.xaml.cs) | Proportional storage breakdown, top space wasters, selective trim |
| **Properties Dialog** | [`platforms/windows/Uru.App/Views/ItemPropertiesWindow.xaml.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/Views/ItemPropertiesWindow.xaml.cs) | Detailed item, multi-item, and archive container properties (sizes, CRC, ratios) |
| **Benchmark & Telemetry** | [`platforms/windows/Uru.App/Views/BenchmarkWindow.xaml.cs`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.App/Views/BenchmarkWindow.xaml.cs) | Genuine multi-threaded throughput, real CPU/RAM probing, live MIPS |
| **Windows Shell Ext** | [`platforms/windows/Uru.ShellExt/UruShellExt.cpp`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/Uru.ShellExt/UruShellExt.cpp) | Dual COM shell extension (`IExplorerCommand` + `IContextMenu3`) |
| **Master Build Script** | [`platforms/windows/installer/build_all_release.sh`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/installer/build_all_release.sh) | End-to-end zero-tolerance automated release pipeline |
| **Installer Staging** | [`platforms/windows/installer/stage_release.sh`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/installer/stage_release.sh) | Validates sizes, checks for stubs, stages fresh release artifacts |
| **Installer Script** | [`platforms/windows/installer/uru_setup.iss`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/windows/installer/uru_setup.iss) | Inno Setup 7 Pascal script with ISPP compile-time assertions |
| **Debian Packaging** | [`platforms/linux/build_deb.sh`](https://github.com/sumatrasys/ZUR-URU/blob/main/platforms/linux/build_deb.sh) | Builds `dist/uru_0.4.2-beta1_amd64.deb` and `dist/uru-cli-v0.4.2-beta1-linux-x64.tar.gz` |

---

## 🛠️ Toolchains, Build Environments & Prerequisites

### 1. Required Installed Tooling

| Toolchain / Runtime | Version | Path / Executable | Purpose |
|---|---|---|---|
| **Rust Toolchain** | `1.80+` | `cargo`, `rustc` | Core logic, codecs, CLI, and FFI layer |
| **Cargo-XWin** | `0.18+` | `cargo-xwin` | Cross-compiles MSVC targets from Linux without a Windows host |
| **.NET SDK** | `10.0+` | `/mnt/c/Program Files/dotnet/dotnet.exe` | Compiles WPF GUI (`UruApp.exe`) |
| **LLVM / Clang** | `19.0+` | `/home/saleeshwsl2/.local/bin/clang-cl`, `lld-link` | Compiles C/C++ shell extension (`UruShellExt.dll`) |
| **Inno Setup** | `7.0+` | `/mnt/c/Program Files/Inno Setup 7/ISCC.exe` | Compiles the production Windows installer (`uru-v0.4.2-beta1-windows-x64-setup.exe`) |
| **GCC / Make** | `12.0+` | `gcc`, `make` | Builds standalone C99 `libzur-minimal` and C PDK plugins |
| **PowerShell** | `7.0+` | `powershell.exe` | Authenticode code-signing and Windows sparse package management |

---

## 🚀 Step-by-Step Build Pipeline

### 1. Build the Rust CLI & Core (`URU Utility`)

#### Native Linux Build:
```bash
cd "URU Utility"
CARGO_INCREMENTAL=0 cargo build --release -p uru-cli -p uru-ffi -p uru-sfx
# Outputs:
#   target/release/uru (CLI)
#   target/release/liburu.so (C-ABI Shared Library)
#   target/release/uru-sfx (SFX Stub)
```

#### Windows Cross-Compilation (from WSL2/Linux):
```bash
cd "URU Utility"
CARGO_INCREMENTAL=0 cargo xwin build --release --target x86_64-pc-windows-msvc \
  -p uru-cli -p uru-ffi -p uru-sfx
# Outputs:
#   target/x86_64-pc-windows-msvc/release/uru.exe
#   target/x86_64-pc-windows-msvc/release/uru.dll
#   target/x86_64-pc-windows-msvc/release/uru-sfx.exe
```

### 2. Build the Windows Desktop GUI (`UruApp.exe`)

```bash
dotnet.exe publish "$(wslpath -w platforms/windows/Uru.App/UruApp.csproj)" \
    -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true \
    -o "C:\Temp\UruSelfContained"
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
# Final Output: dist/uru-v0.4.2-beta1-windows-x64-setup.exe (~64 MB)
```

---

## 🔑 Crucial Architectural Knowledge & Historical Pitfalls

1. **NEVER Publish .NET as Framework-Dependent (`--no-self-contained`):**
   Doing so generates only a 320 KB AppHost launcher stub without the CLR runtime or compiled WPF windows. Always publish with `--self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true`, producing a true 68 MB standalone application.

2. **Zero-Tolerance Build Assertions:**
   Build scripts (`stage_release.sh`, `build_all_release.sh`, and `uru_setup.iss`) must never silently ignore missing files or warn without failing. Always enforce strict size assertions (`UruApp.exe >= 50MB`, `uru.exe >= 4MB`, `uru.dll >= 2.5MB`) and terminate immediately with `exit 1` if violated.

3. **Windows Context Menu Mechanics (The "Show More Options" Trap & Duplicate Groups):**
   - Windows 11 context menus query `IExplorerCommand`.
   - Windows 10 Explorer / "Show more options" queries `IShellExtInit` and `IContextMenu3` via `shellex\ContextMenuHandlers`.
   - If static subcommands (`*\shell\URU\shell\...`) are also registered, Explorer displays two "URU" menus (one with icons, one without).
   - `CUruShellExt` implements **both** `IShellExtInit` + `IContextMenu3` AND `IExplorerCommand`.
   - Static `shell\URU` keys must be permanently unregistered to prevent duplicate context menus.

4. **COM In-Process DLL Path Resolution:**
   In Windows Explorer COM extensions, calling `GetModuleFileNameW(NULL, ...)` returns Explorer's host process path (`C:\Windows\explorer.exe`), breaking relative path resolution. Always pass `g_hInst` (the DLL's module handle) to locate `UruApp.exe` and `uru.exe` in the DLL's install directory, and query `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe` as fallback.

5. **Inno Setup Dark Theme Font Visibility & UxTheme Trap:**
   In Inno Setup Modern wizard, `TNewRadioButton` and `TNewStaticText` are Win32 windowed controls (`WC_BUTTON` / `STATIC`). When Windows visual styles (`UxTheme.dll`) are active, Windows ignores `Font.Color` and forcefully draws text using the system theme text color (`#000000` / black). In contrast, `TLabel` is a non-windowed `TGraphicControl` painted directly by Delphi VCL via GDI `SetTextColor`, which strictly respects `Font.Color`. Therefore, for custom dark installer pages, always set `TNewRadioButton.Caption := ''` (using only its circular glyph) and place adjacent `TLabel` controls for both the option title and description text. Additionally, set `CloseApplications=no` in `[Setup]` to avoid Restart Manager halting installation to prompt closing Windows Explorer.

6. **WSL to Windows Process Interop Redirection:**
   When executing Windows console executables (like `ISCC.exe` or `powershell.exe`) from WSL bash scripts, always redirect standard input with `</dev/null` to prevent Windows console pipes from blocking indefinitely waiting for terminal input.

7. **Charikar's Theorem for SimHash:**
   Linear Hamming distance $(1 - \text{dist}/128)$ underestimates cosine similarity on small files. Always use Charikar's formula: $\cos(\pi \cdot \text{distance}/256)$.

8. **Borrow Lifetimes in Reader Loops:**
   Calling `reader.get_path(entry_id)` borrows `reader` immutably. Always clone the path before calling `reader.read_entry(&entry, &mut buf)` to prevent borrow checker conflicts.

9. **C# SIMD Intrinsics Qualification:**
   When importing both `System.Runtime.Intrinsics.X86` and `System.Runtime.Intrinsics.Arm`, references to `Aes` are ambiguous. Always qualify explicitly: `System.Runtime.Intrinsics.X86.Aes.IsSupported`.

10. **Clean Uninstallation & Multi-User Registry Purge:**
    Windows Explorer caches shell extensions aggressively. Uninstallation scripts must unregister the CLSID from `Software\Classes\CLSID\{...}`, purge shell extensions from `*\shellex\ContextMenuHandlers\UruShellExt`, and unregister file type associations.

11. **The Taskbar Jump List & Default Verb Trap (`AllFilesystemObjects` & Command ID Collisions):**
    - Pinned taskbar items are `.lnk` files in `%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\`.
    - Explorer evaluates `AllFilesystemObjects` context handlers when building taskbar jump lists.
    - When a user clicks a pinned app like Microsoft Edge, Windows invokes verb offset `0` (`LOWORD(pici->lpVerb) == 0`) with `CMF_DEFAULTONLY`.
    - If a shell extension has an action enum mapping to `0` without verifying `m_addedCmdMap`, or if it accepts generic `"open"`, Explorer invokes the extension and launches URU instead of Edge!
    - **Permanent Prevention Rules:**
      a) Never register archiving shell extensions under `AllFilesystemObjects`. Only `*`, `Directory`, `Folder`, `Drive`, and `Directory\Background`.
      b) In `IShellExtInit::Initialize` and `IExplorerCommand::GetState`, reject files ending in `.lnk` or `.url`.
      c) Enforce strictly non-zero command enum IDs (`CMD_OPEN = 100`, etc.).
      d) In `InvokeCommand`, verify `m_addedCmdMap.find(offset)`. If not added by URU, return `E_FAIL` immediately so Windows routes to the default handler.
      e) Reject generic string verbs (`"open"`, `"runas"`). Only accept namespaced `uru.*` verbs.
      f) Run `platforms/windows/installer/fix_edge_and_uru.bat` for instant remediation on affected systems.

12. **Cross-Platform Native GUI Parity (Slint Linux/macOS vs. .NET 10 WPF Windows):**
    - Windows utilizes a rich, hardware-accelerated .NET 10 WPF interface (`UruApp.exe`, ~68 MB self-contained).
    - Linux and macOS utilize native compiled Rust + Slint UI applications (`uru-gui-linux`, `uru-gui-macos`) backed by the shared `uru-app-state` crate, weighing only ~12–18 MB.
    - Both platforms implement the **Dual-Mode Architecture**:
      1. **Archive Browser Mode:** Browses `.zur`, `.zip`, `.tar`, `.gz`, `.zst` archives with live search, path breadcrumbs, extract/test/sanitize toolbars.
      2. **Standalone File Manager Mode:** Full filesystem explorer with drive selection, directory navigation, file selection, and archive creation.
    - Complete menubar functional parity across File, Edit, Actions, View, and Help menus.

13. **Windows 11 ARM64 Native Cross-Toolchain:**
    - To compile native ARM64 Windows shell extensions from Linux/WSL:
      ```bash
      clang-cl --target=aarch64-pc-windows-msvc /std:c++20 /EHsc /O2 /MD /LD /W0 -fuse-ld=lld \
        /I~/.cache/cargo-xwin/xwin/crt/include /I~/.cache/cargo-xwin/xwin/sdk/include/ucrt \
        /I~/.cache/cargo-xwin/xwin/sdk/include/um /I~/.cache/cargo-xwin/xwin/sdk/include/shared \
        UruShellExt.cpp resource.res /link /DEF:UruShellExt.def \
        /LIBPATH:~/.cache/cargo-xwin/xwin/crt/lib/aarch64 \
        /LIBPATH:~/.cache/cargo-xwin/xwin/sdk/lib/ucrt/aarch64 \
        /LIBPATH:~/.cache/cargo-xwin/xwin/sdk/lib/um/aarch64 \
        shell32.lib shlwapi.lib ole32.lib user32.lib advapi32.lib uuid.lib gdi32.lib /OUT:UruShellExt_arm64.dll
      ```
    - Inno Setup ARM64: Set `ArchitecturesAllowed=arm64` and `ArchitecturesInstallIn64BitMode=arm64` in `uru_setup_arm64.iss`.

---

## 🚀 Master Distribution Packager (`scripts/package_distributions.py`)

A single master packager script builds, verifies, and packages all 7 target platforms into the `dist/` directory with automated SHA-256 verification and distribution manifest generation:

```bash
python3 scripts/package_distributions.py
```

### Canonical Lean Distribution Roster (v0.4.2-beta1):

| # | Target Platform | Distribution Package | Size | Contents & Features |
|---|---|---|---|---|
| **1** | **Windows 11 x86-64** | `uru-v0.4.2-beta1-windows-x64-setup.exe`<br>`uru-cli-v0.4.2-beta1-windows-x64.zip` | ~64 MB<br>~5 MB | Single-file Inno installer + Portable CLI zip. Self-contained .NET 10 WPF GUI (`UruApp.exe`), C++ COM shell extension (`UruShellExt.dll`), native Rust CLI (`uru.exe`), C-ABI DLL (`uru.dll`), SFX engine (`uru-sfx.exe`). |
| **2** | **Windows 11 ARM64** | `uru-v0.4.2-beta1-windows-arm64-setup.exe`<br>`uru-cli-v0.4.2-beta1-windows-arm64.zip` | ~61 MB<br>~4 MB | Native ARM64 installer + Portable CLI zip. Native ARM64 WPF GUI, native ARM64 COM shell extension (`UruShellExt.dll`), native ARM64 Rust CLI. |
| **3** | **macOS Apple Silicon** | `uru-v0.4.2-beta1-macos-arm64-gui.tar.gz`<br>`uru-cli-v0.4.2-beta1-macos-arm64.tar.gz` | ~21 MB<br>~5 MB | Native macOS application bundle (`Uru.app`) for M1/M2/M3/M4. Native Slint GUI, native Apple Silicon CLI. |
| **4** | **macOS Intel Silicon** | `uru-v0.4.2-beta1-macos-x86_64-gui.tar.gz`<br>`uru-cli-v0.4.2-beta1-macos-x86_64.tar.gz` | ~21 MB<br>~5 MB | Native Intel Mac application bundle (`Uru.app`) + headless CLI. |
| **5** | **Linux Universal (All Distros)** | `uru-v0.4.2-beta1-linux-x86_64.AppImage`<br>`uru-cli_0.4.2~beta1_amd64.deb`<br>`uru-cli-v0.4.2-beta1-linux-x86_64.tar.gz` | ~23 MB<br>~16 MB<br>~10 MB | Universal standalone AppImage (Slint GUI + embedded CLI), Debian/Ubuntu package, and standalone headless CLI tarball. |
| **6** | **Linux ARM Silicon (arm64)** | `uru-cli-v0.4.2-beta1-linux-arm64.tar.gz` | ~9 MB | Native 64-bit ARM headless engine for Raspberry Pi, AWS Graviton, and Ampere servers. |
| **7** | **Corpora & Research** | `dungbeetle26_tier1_basic_v0.7.1.zip`<br>`dungbeetle26_tier2_standard_v0.7.1.zur`<br>`uru_research_papers_and_benchmarks_v1.2.zur` | ~157 MB<br>~921 MB<br>~48 MB | Canonical frozen DungBeetle26 benchmark corpuses (Tier 1 & Tier 2) and academic research papers bundle in .ZUR container. |

---

## 📜 Intellectual Property, Patents & Academic Publications

URU contains multiple high-novelty algorithmic and systems contributions. Complete technical specifications, patent claims, prior art differentiations, and academic research paper methodologies are formally documented in [`Academic Research/Methodology/PATENT_AND_RESEARCH_SPECIFICATION.md`](../Academic%20Research/Methodology/PATENT_AND_RESEARCH_SPECIFICATION.md).

### 1. Patent-Worthy Algorithmic Inventions:
1. **Semantic Storage Triage with Reversible Eviction Stubs (`uru-core/src/triage.rs`):** Heuristic identification of deterministic build/cache bloat, automated `.zur` compression, and atomic `.uru-evicted.json` restoration metadata.
2. **FastCDC-Powered Binary Delta Patching with Cryptographic Base Grounding (`uru-core/src/patch.rs`):** Content-defined variable chunk indexing, isolated delta chunk streams, and BLAKE3 bit-exact verification.
3. **Deterministic Locality-Sensitive Sorting for Dictionary Compression Maximization (`uru-core/src/lsh.rs`):** 256-bit SimHash with Charikar cosine metric re-ordering ingestion queues for massive compression dictionary gain.
4. **Self-Healing Reed-Solomon Invariant Container Format (`zur-core`):** Systematic Cauchy $GF(2^8)$ and Additive FFT RS16 parity blocks stored directly inside container structures for transparent hardware bitrot recovery.
5. **Content Disarm & Reconstruction with Byte-Offset Invariant Sanitization (`uru-policy/src/cdr.rs`):** Office OOXML macro purging, PDF action neutralization, and SVG script stripping without corrupting document structure.

### 2. Academic Research Publications (Target Venues):
- **Paper 1 (Systems):** *FastCDC-Based Content-Defined Compression and Near-Duplicate Ordering for Extreme Archival Throughput* (Target: USENIX ATC / FAST).
- **Paper 2 (Security):** *Zero-Trust Ingestion: Content Disarm and Reconstruction in Systems-Level Archiving Engines* (Target: ACM CCS / IEEE S&P).
- **Paper 3 (Data Structures):** *Self-Healing Container Formats: Integrating Erasure Coding at the File Container Layer for Bitrot Resilience* (Target: IEEE Transactions on Computers).
- **Paper 4 (Storage):** *Autonomous Storage Triage: Reversible Eviction and Content-Aware In-Place Compression for Developer Workstations* (Target: ACM SAC / IEEE BigData).

---

## 🧪 Testing & Quality Assurance Suite

### 1. Run Complete Rust Unit & Integration Tests

```bash
# Test URU Utility (10 crates, policy checks, crypto vectors, codecs, VFS)
cd "URU Utility" && CARGO_INCREMENTAL=0 cargo test --workspace

# Test ZUR Format (spec validation, FastCDC chunking, Reed-Solomon Cauchy self-healing)
cd "../ZUR Format" && CARGO_INCREMENTAL=0 cargo test --workspace
```
*Expected Result:* **114 Passed, 0 Failed** (100% Pass Rate).

### 2. Malicious Corpus & Security Fuzz Testing

```bash
cd "URU Utility"
cargo test --test malicious_corpus
```
*Verifies:* Rejection of Zip-Slip, path traversal (`../`), null bytes, Windows reserved filenames (`CON`, `PRN`), and NTFS Alternate Data Streams (`file.txt:evil.exe`).

### 3. Verify Python Bindings

```bash
cd "URU Utility/bindings/python"
pytest tests/ -v
```

### 4. Verify Authenticode Digital Signature

```powershell
Get-AuthenticodeSignature "dist\uru-v0.4.2-beta1-windows-x64-setup.exe"
```
*Expected Status:* Valid, Signed by `CN=URU - Universal aRchiving Utility (Saleesh)`.

---

## 📞 Architectural Contacts & Maintenance

* **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))
* **Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))
* **Sponsorship:** [https://github.com/sponsors/saleesh4u](https://github.com/sponsors/saleesh4u)

