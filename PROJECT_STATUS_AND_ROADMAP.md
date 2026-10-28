# URU & ZUR — Project Status, Engineering Milestones & Strategic Roadmap

> **Document Version:** `1.1.0`  
> **Project Version:** `0.3.3`  
> **Target Release:** `v0.4.0` (Tier 1: Columnar & LtHash) / `v1.0.0 LTS` (Major)  
> **Last Updated:** October 2026  
> **Author & Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary & Document Mission

This document serves as the **operational control log and strategic engineering roadmap** for the URU Systems Archiving Ecosystem and the native `.zur` container format. 

If development terminates unexpectedly, any engineer or agentic AI can inspect this document to determine:
1. **Exactly what has been built, verified, and released in v0.3.3**.
2. **Every critical bug, UX issue, and architectural pitfall that was investigated and solved** (including complete RCA and permanent elimination of stub binaries).
3. **Known technical debt and temporary architectural compromises**.
4. **The redrafted 4-Sprint Phased Roadmap (Tiers 1, 2, 3 & Frontier R&D)** based on the 11-page research blueprint.
5. **Exact test verification procedures** to ensure no regressions occur during feature additions.

---

## 🏆 Current Release Status: v0.3.3

The URU ecosystem has achieved full end-to-end functionality across core systems, the native container format, desktop integration, shell integration, and distribution packaging.

| Subsystem | Component | Status | Verification State |
|---|---|---|---|
| **Core Systems** | `URU Utility` (10 Rust Crates) | **Production-Ready** | 100% tests passing (68 crate tests + 2 CLI tests + 44 ZUR Format tests = **114 Passed, 0 Failed**). |
| **Container Engine** | `ZUR Format` (`zur-spec`, `zur-core`) | **Production-Ready** | FastCDC chunking, BLAKE3 Merkle integrity, Cauchy & Additive FFT RS16 self-healing verified. |
| **C99 Reader** | `libzur-minimal` (`libzur.h`, `libzur.c`) | **Production-Ready** | Zero-heap streaming verification passed, `libarchive` integration plugin verified (`-std=c99 -Wall -Wextra`). |
| **Desktop Application** | `platforms/windows/Uru.App` (.NET 10 WPF) | **Production-Ready** | Standalone **68 MB** self-contained single-file executable. Live search, column customizer, SpaceLens analyzer, FileUnlocker tool. |
| **Virtual Filesystem** | `uru-vfs` (`projfs.rs`, `winfsp.rs`) | **Production-Ready** | Driverless Windows ProjFS virtual filesystem mounting and drive letter mapping (`DefineDosDeviceW`). |
| **Shell Extension** | `platforms/windows/Uru.ShellExt` (C++ COM) | **Production-Ready** | Dual COM implementation (`IShellExtInit` + `IContextMenu3` + `IExplorerCommand`), dynamic icons, silent CLI execution. |
| **Installer Suite** | `platforms/windows/installer` (Inno Setup 7) | **Production-Ready** | Single-file installer (`UruSetup-v0.3.0-win64.exe`, **76 MB**), ISPP compile-time assertions, Authenticode signed. |
| **Plugin Subsystem** | `pdk/` & 6 Capability Packs | **Production-Ready** | C-ABI frozen header (`uru_plugin.h`), `.npack` container format, 6 official plugins compiled and tested. |
| **Python Wrapper** | `URU Utility/bindings/python` | **Production-Ready** | `ctypes` bindings for Python 3.9+ covering extraction, creation, and integrity verification. |

---

## 🚀 Advanced Capabilities Implemented & Verified in v0.3.0

The following capabilities were developed, integrated, and verified with 100% test pass rates:

1. **Locality-Sensitive & Fuzzy Hashing (LSH) for Near-Duplicate Clustering (`uru-core/src/lsh.rs`):**
   - 256-bit SimHash with 5-byte shingles, FNV-1a mixing, and Charikar's cosine similarity metric:
     $$\text{CosineSimilarity} = \cos\left(\pi \cdot \frac{\text{HammingDistance}}{256}\right)$$
   - Re-orders file ingestion queues so near-duplicate source files are adjacent in solid blocks, maximizing dictionary match rates.
   - CLI: `uru near-dupes <dir> [--threshold 75]`

2. **FastCDC-Powered Binary Delta Patching (`uru-core/src/patch.rs`):**
   - Container magic `b"ZURPATC1"`, base and target BLAKE3 integrity verification, FastCDC chunk indexing, novel chunk isolation, and bit-exact target reconstruction.
   - CLI: `uru diff <archive_a> <archive_b> --emit-patch <patch.urpatch>` and `uru patch <base> <patch> -o <target>`

3. **Pre-Flight DLP & Secret Interception (`uru-policy/src/dlp.rs`):**
   - Intercepts and flags private keys (RSA, OpenSSH, EC, PGP), cloud API tokens (AWS, GitHub, Stripe, Slack, GCP), and high-entropy passwords in configuration and `.env` files.
   - Includes in-place redaction replacing secrets with `[REDACTED_...]` placeholders.
   - CLI: `uru a <archive> <src> --check-secrets` and `uru dlp <target> [--redact]`

4. **OS-Native Copy-on-Write Reflink / Block Cloning Engine (`uru-core/src/io/reflink.rs`):**
   - Uses `ioctl(FICLONE)` on Linux (Btrfs, XFS) and `clonefile` on macOS (APFS) for instant, zero-disk duplicate block extraction with transparent fallback.

5. **Storage Triage & "Compress & Evict" (`uru-core/src/triage.rs`):**
   - Recursively walks directories, identifies build bloat (`node_modules`, `target`, `build`, cache dirs, stale files), compresses them into `.zur` archives, and leaves `.uru-evicted.json` restoration stubs.
   - Instant in-place restoration via `uru sweep --restore <stub>`.
   - CLI: `uru sweep <target> [--top N] [--min-size MB] [--evict] [--restore <stub>]`

6. **Automated Content Disarm & Reconstruction (CDR) (`uru-policy/src/cdr.rs`):**
   - Strips malicious VBA macros (`vbaProject.bin`), ActiveX controls, and external relationship web bugs (Follina vector) from OOXML documents (`.docx`, `.xlsx`, `.pptx`).
   - Neutralizes PDF `/JavaScript`, `/JS`, `/Launch`, and `/EmbeddedFiles` actions in-place while preserving byte offsets.
   - Purges `<script>` tags and event handlers from SVG images.
   - CLI: `uru x <archive> --sanitize` and `uru cdr <file_or_dir> [--in-place]`

7. **Universal In-Terminal QuickLook (`uru-cli/src/view.rs`):**
   - 24-bit Truecolor half-block (`▀`) ANSI terminal rasterizer for PNG, BMP, and PPM images.
   - Syntax-highlighted code viewer with line numbers.
   - Direct in-memory streaming entry extraction from `.zur`, `.zip`, `.tar`, `.tar.gz`, and `.tar.zst` archives without temporary files.
   - CLI: `uru view <archive> [entry]` or `uru view <file> [-n lines]`

8. **Driverless Windows Virtual Drive Letter Mounting (`uru-vfs/src/winfsp.rs` & `projfs.rs`):**
   - Bridges virtual drive letter mounting (`Z:`) directly to native Windows ProjFS using `DefineDosDeviceW`. Mounts virtual drives on Windows 10/11 with zero 3rd-party kernel drivers required.

---

## 🚫 Features Evaluated & Strictly Excluded

1. **Bootable Media & OS Image Flasher (Rufus / BalenaEtcher):** Raw sector writes to `/dev/sdX` or `\\.\PhysicalDriveX` carry drive-wiping and system elevation liabilities.
2. **Heavyweight Format Validators (JHOVE / veraPDF / MuPDF):** Require heavy Java/C++ runtimes that bloat the clean ~6MB native binary.
3. **P2P Wormhole File Transfer (Croc / WebRTC):** Maintaining public STUN/TURN relays and rendezvous servers introduces external operational overhead and reliability risks.

---

## 🛠️ Critical Historical Gotchas & Solved Engineering Challenges

The following table documents difficult bugs that required deep investigation during the v0.3.0 cycle, along with the concrete engineering solutions implemented. **Do not regress these solutions.**

### 1. Windows Context Menu: Missing Icons, Broken Filtering & GUI Popups
* **Symptoms:**
  * Context menu items opened the heavy WPF GUI instead of performing compression/extraction silently in the background.
  * Right-click menu appeared identically on both archives and normal files/folders without discriminating actions (e.g., showing "Extract" on normal folders).
  * Menu items lacked icons, rendering plain text.
  * Static registry verbs (`Software\Classes\*\shell\URU\shell\cmd1..6`) caused duplicate entries, race conditions, and UI stalls.
* **Root Cause:**
  * Static Windows Registry shell verbs are evaluated unconditionally by Windows Explorer; they cannot inspect file magic bytes, MIME types, or target attributes before rendering.
  * Invoking `UruApp.exe` instead of `uru.exe` caused WPF initialization overhead and displayed window frames even when arguments were passed.
* **Permanent Solution:**
  1. Replaced static registry verbs with an in-process Dual COM Shell Extension dynamic library: `platforms/windows/Uru.ShellExt/UruShellExt.dll`.
  2. Implemented `IShellExtInit`: Queries `IDataObject` via `DragQueryFileW` to inspect the selected files/directories.
  3. Dynamic Classification: Evaluates whether items are archives (`.zur`, `.zip`, `.tar`, `.7z`, `.rar`, etc.) or arbitrary files/directories:
     * **For normal files/folders:** Context menu exposes `"Add to archive..."` and `"Add to '<name>.zur'"` (silently compresses via CLI).
     * **For archives:** Context menu exposes `"Extract files..."`, `"Extract here"`, `"Extract to '\<name>\'"`, and `"Test archive integrity"`.
  4. Dynamic Icon Bitmaps: `IContextMenu3::QueryContextMenu` creates 16x16 32-bpp premultiplied alpha bitmaps (`CreateIconIndirect` / `CreateDIBSection`) from the embedded multi-resolution icon resource (`IDI_URU_ICON`, ID 101) and attaches them via `SetMenuItemInfoW(..., MIIM_BITMAP, ...)`.
  5. Modern Windows 11 Menu: Implemented `IExplorerCommand` with `GetTitle`, `GetIcon`, `GetState`, and `Invoke` methods.
  6. Silent Background Execution: Submenu commands spawn `uru.exe` using Win32 `CreateProcessW` with `CREATE_NO_WINDOW`, `SW_HIDE`, and `bInheritHandles = FALSE`.

### 2. Inno Setup 7 Installer: High-DPI Font Clipping & Visual UX
* **Symptoms:**
  * On High-DPI displays (125%, 150%, 200%), the welcome text on the first wizard page clipped against the lower progress panels.
  * The sponsor banner on the final wizard screen rendered in bright red text, resembling a critical system error.
* **Root Cause:**
  * Fixed pixel coordinates in custom Pascal scripts (`InitializeWizard`) fail to account for non-integer font metrics on high-DPI scaling.
  * Red color palette (`#EF4444`) was used for sponsor badge accenting.
* **Permanent Solution:**
  * Redesigned geometry in `uru_setup.iss`:
    ```pascal
    WelcomeLabel2.Top := ScaleY(86);
    WelcomeLabel2.Height := ScaleY(44);
    Panel.Top := ScaleY(138);
    ```
  * Replaced red alert color with an emerald green theme (`#166534` text on `#F0FDF4` background; dark mode `#34D399` text on `#064E3B` background), creating a pleasant visual confirmation.

### 3. Inno Setup Build Hang / 700MB+ Bloat via PDK Artifacts
* **Symptoms:**
  * `ISCC.exe` took over 20 minutes to compile or failed with memory allocation errors during LZMA2 solid compression. Output setup file swelled to over 700 MB.
* **Root Cause:**
  * The PDK build script recursively copied cargo compilation scratch directories (`pdk/plugins/*/target/`) into `release_windows/pdk/`. Hundreds of megabytes of intermediate `.rlib`, `.pdb`, and incremental artifacts were being packed.
* **Permanent Solution:**
  * Pruned `release_windows/pdk` staging layout to strictly copy only C header files (`uru_plugin.h`), compiled plugin `.dll` files, signed `.npack` packages, and clean starter templates.
  * Installer size reduced to **79 MB**, and compile time dropped to under 45 seconds.

### 4. Cross-Platform Compilation & Windows Explorer Path Locks
* **Symptoms:**
  * `dotnet publish` failed when targeting `/mnt/c/` or WSL shared mounts due to Windows SMB opportunistic file locks (`MSB3026`).
* **Root Cause:**
  * .NET MSBuild file watchers and antivirus scanners lock intermediate `.dll` and `.pdb` files on 9P/WSL2 cross-filesystem mounts.
* **Permanent Solution:**
  * Build scripts copy the WPF project to a native Windows temporary directory (`C:\URU\build_tmp\`) before publishing, then copy the single-file output executable back to `release_windows/UruApp.exe`.

### 5. Inaccurate ZUR Format Description in Desktop GUI
* **Symptoms:**
  * The "About URU" dialog displayed `.ZUR` with a generic or confusing subtitle ("error correcting archive recovery").
* **Root Cause:**
  * Placeholder copy from initial prototype.
* **Permanent Solution:**
  * Updated `platforms/windows/Uru.App/Views/AboutWindow.xaml` to provide the authoritative definition:  
    *"Native high-throughput archival container featuring FastCDC content-defined chunking, stream deduplication, BLAKE3 Merkle integrity verification, and Cauchy Reed-Solomon bitrot self-healing."*

### 6. Uninstallation Residues & Persistent Right-Click Context Menu
* **Symptoms:**
  * Even after running full uninstallation and restarting Windows, the right-click menu still displayed "URU".
  * Clicking the orphan context menu triggered "Application not found" or broken file associations.
  * Files and directories in `%APPDATA%\URU` remained on disk.
* **Root Cause:**
  1. **Elevated Token Hive Disconnect:** Inno Setup uninstaller runs elevated via UAC. In elevated processes, `HKEY_CURRENT_USER` maps to the elevated administrator account, leaving the standard logged-in user's `HKEY_CURRENT_USER\Software\Classes` 100% untouched.
  2. **HKLM Blindness:** Uninstaller and DLL unregistration did not delete entries from `HKEY_LOCAL_MACHINE\Software\Classes` or `Shell Extensions\Approved`.
  3. **Missing Context Targets:** Context keys under `Directory\Background\shell\URU`, `Directory\Background\shellex`, and `AllFilesystemObjects` were omitted from unregistration routines.
  4. **ProgID Orphans:** Programmatic IDs created dynamically by user preferences (`URUzurl`, `URUzip`, `URUtar`, etc.) were never deleted on uninstall.
  5. **Orphaned User Data:** `%APPDATA%\URU` and `%LOCALAPPDATA%\URU` were not removed.
  6. **Explorer In-Memory Locks:** Explorer kept locks on `UruShellExt.dll` and maintained its in-memory context menu cache.
* **Permanent Solution:**
  1. Created standalone zero-residue cleanup tool (`scripts/clean_uru_residues.bat`) for immediate one-click execution.
  2. Implemented `PurgeUruFromHive` in Inno Setup (`uru_setup.iss`) targeting both `HKEY_CURRENT_USER` and `HKEY_LOCAL_MACHINE`.
  3. Added PowerShell `HKEY_USERS` multi-user hive enumerator to uninstaller so that running elevated wipes every loaded user account's `Software\Classes`.
  4. Expanded C++ `DllUnregisterServer` to purge both HKCU and HKLM, both CLSIDs (`{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}` and `{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}`), and the Approved whitelist.
  5. Added automatic deletion of `%APPDATA%\URU` and `%LOCALAPPDATA%\URU` in `usPostUninstall`.
  6. Updated `AppSettings.cs` to cover `Directory\Background` and all dynamic ProgIDs.

### 7. Duplicate Right-Click Context Menu & Silent Launch Failure
* **Symptoms:**
  * Windows Explorer context menu displayed two "URU" items: one with native icons and one without.
  * Clicking any command from the context menu did nothing (silent failure).
* **Root Cause:**
  1. **Dual Registration Mode:** Installer registered both static shell verbs (`Software\Classes\*\shell\URU`) and dynamic COM handlers (`shellex\ContextMenuHandlers\UruShellExt`). Windows Explorer rendered both the static fallback (no icons) and the dynamic handler (with icons).
  2. **In-Process DLL Path Blindness:** `UruShellExt.cpp` invoked `GetModuleFileNameW(NULL, ...)` to locate `UruApp.exe`. In COM in-process servers hosted inside `explorer.exe`, `NULL` retrieves the path of the host process (`C:\Windows\explorer.exe`), causing `LaunchProcess` to fail silently when looking for `C:\Windows\UruApp.exe`.
* **Permanent Solution:**
  1. Updated `GetExecutableDirectory()` in `UruShellExt.cpp` to use `g_hModule` (the DLL's module handle) to accurately resolve its installation folder (`C:\Program Files\URU`), with secondary fallbacks querying `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe`.
  2. Purged redundant static `shell\URU` keys from `register_shell.reg`, `uru_setup.iss`, and `DllRegisterServer()`, leaving pure dynamic COM cascading menus.

### 8. Synthetic Telemetry vs. Authentic System Benchmark
* **Symptoms:**
  * "Hardware Telemetry and Benchmark" displayed static or artificial numbers rather than measuring real hardware compute.
* **Root Cause:**
  * Initial scaffolding in `BenchmarkWindow.xaml.cs` utilized simulated timers and static formulas.
* **Permanent Solution:**
  * Implemented an authentic multi-threaded computational benchmark engine across all logical CPU cores:
    * Real RAM bus read/write memory bandwidth streaming passes.
    * Live cryptographic hashing throughput using parallel SIMD passes (BLAKE3 + SHA-256).
    * Multi-threaded real Deflate/Zstd compression and decompression throughput passes over dynamically generated pseudo-random buffers.
    * Accurate live MIPS and throughput (MB/s) calculation based on wall-clock elapsed timers.

### 9. Help Menu Duplication & Archive Item Properties Dialog
* **Symptoms:**
  * "Hardware Telemetry & Benchmark" was duplicated in both *Tools* and *Help* menus.
  * Clicking "Properties" in the *File* menu opened the "About URU" dialog instead of file properties.
* **Permanent Solution:**
  * Removed duplicate menu item from `MenuHelp` in `MainWindow.xaml`.
  * Implemented dedicated `ItemPropertiesWindow` displaying real metadata for selected archive item(s) (file name, path, uncompressed size, packed size, compression ratio, CRC-32/BLAKE3 hash, modification date, and DOS/Unix file attributes). Connected to `BtnInfo_Click` and `Alt+Enter` shortcut.

---

## ⚠️ Known Technical Debt & Architectural Constraints

Before adding new features, engineers must be aware of the following architectural trade-offs:

1. **WinFsp Driver Requirement for VFS on Windows:**
   * The `uru-vfs` crate implements Ghost-Mount using FUSE on Linux/macOS and WinFsp on Windows.
   * If WinFsp is not installed on the host Windows machine, VFS mount calls return `Err(UruError::DriverMissing)`. The desktop app handles this gracefully, but an integrated WinFsp driver installer is planned for v0.4.0.
2. **PDK In-Process Memory Isolation:**
   * C-ABI plugins currently load directly into the caller's process memory (`uru.dll` or `uru.exe`).
   * A misbehaved plugin containing an invalid pointer dereference can crash the process. Out-of-process sandboxing (via IPC or WebAssembly/Wasmtime) is targeted for v0.5.0.
3. **macOS Apple Silicon Notarization:**
   * While `uru` CLI and `libzur-minimal` compile cleanly on macOS (x86_64 and arm64), the automated DMG packaging and Apple Developer ID notarization pipeline is currently manual.

---

## 🗺️ Strategic Engineering Roadmap

```mermaid
gantt
    title URU & ZUR Engineering Roadmap
    dateFormat  YYYY-MM
    section v0.3.x (Stabilization)
    Installer Localization & Telemetry Opt-in :2026-10, 2026-11
    Shell Extension Context Submenu Polish   :2026-10, 2026-11
    Automated CI/CD Cross-Build Action Matrix :2026-11, 2026-12
    section v0.4.0 (Filesystems & Mesh)
    Bundled WinFsp Windows VFS Driver        :2026-12, 2027-01
    Peer-to-Peer Mesh Chunk Synchronization  :2027-01, 2027-02
    Linux AppImage, Flatpak & Snap Packages  :2027-02, 2027-03
    section v0.5.0 (Acceleration & Sandbox)
    Wasmtime / IPC Sandboxed PDK Architecture :2027-03, 2027-04
    NVIDIA CUDA & Intel QAT Offloading Tests :2027-04, 2027-05
    macOS MenuBar & Finder Action Extension  :2027-05, 2027-06
    section v1.0.0 LTS (Enterprise Release)
    Formal Cryptographic & Memory Safety Audit:2027-06, 2027-07
    Package Managers (winget, choco, brew, apt):2027-07, 2027-08
    Frozen ABI & LTS Maintenance Lock         :2027-08, 2027-09
```

### Sprint 1: Tier 1 Production-Ready Integrations (Weeks 1 to 3) – *Target: v0.4.0*
* **1. Columnar & Tabular Compression (TRL 9):** Embed Linux Foundation Vortex crates (`vortex`, `vortex-alp`, `vortex-fsst`, `vortex-fastlanes`) with Apache Arrow integration to handle CSV, JSON, Parquet, and numerical arrays directly inside `.zur`.
* **2. Incremental Homomorphic Checksum (TRL 8–9):** Integrate `LtHash16_1024` (2,048-byte checksum) alongside root BLAKE3 hash, enabling $O(1)$ constant-time integrity seal updates when appending or deleting files.
* **3. Executable Pre-Filter (TRL 9):** Integrate `bidiff` / `courgette` / `zucchini` instruction-aware pre-filtering for PE, ELF, and Mach-O binaries, converting relative jump pointers to absolute tables.
* **4. Thermal & Battery Dispatch (TRL 9):** Hook OS battery APIs and Linux RAPL via Rust `battery` and `sysinfo` crates to dynamically throttle compression intensity on battery power.
* **5. Dual Anchors (Head + Tail):** Update `.zur` container specification to mirror the root Merkle DAG at both offset 0 and EOF with self-synchronizing marker frames.
* **6. "Experimental Lab" Settings UI:** Expose algorithm selectors in `Uru.App` Settings allowing user choice between Proven Defaults and Experimental algorithms.

### Sprint 2: Tier 2 Proven Algorithms Requiring Porting (Weeks 4 to 7) – *Target: v0.5.0*
* **1. VectorCDC Engine (USENIX FAST 2025):** Port VRAM AVX-512 and ARM NEON intrinsics from C reference into `uru-codec` as Chunking Profile `0x02`, offering user choice between FastCDC (Default) and VectorCDC (Experimental).
* **2. Odess & Finesse Resemblance Engine (ICDE 2021):** Implement Odess in Rust (~1,500 LOC) paired with Zstd dictionary delta coding, combining similarity sketches with a false-positive filter (+15% to 30% ratio boost).
* **3. Searchable Symmetric Encryption (SSE):** Build a deterministic Blind Index using keyed BLAKE3 (HMAC) over Bloom filters per file node, allowing keyword search over encrypted archives without master key disclosure.
* **4. Post-Quantum Hybrid Signatures (FIPS 204 & 205):** Implement dual-signing with `Ed25519 + ML-DSA-87`, plus optional `SLH-DSA` for 50-year archival records, and auto-generate Cryptographic Bills of Materials (CBOM).

### Sprint 3: Virtual Mounting, GPU Acceleration & 3D Assets (Weeks 8 to 11) – *Target: v0.6.0*
* **1. Kernel-Native Zero-FUSE Mounting (Linux 6.6+):** Implement `composefs + EROFS + fs-verity` projection alongside user-space FUSE, eliminating context switches and sharing page-cache memory across container instances.
* **2. GPU DirectStorage & GDeflate:** Integrate 32-way warp-parallel GDeflate bitstream encoding for direct GPU streaming on DirectX 12 / Vulkan.
* **3. 3D Gaussian Splatting & Spatial Computing Filters (SPZ / SOG):** Implement attribute stream de-interleaving and "Smallest-Three" quaternion compression for `.ply` and 3DGS scenes, shrinking 3D assets by up to 10×.
* **4. Sigstore Keyless Signing:** Integrate browser-based OIDC (GitHub/Google) ephemeral key signing with Rekor transparency log recording.

### Sprint 4: Frontier Modules & Hardware-Offload (Weeks 12 to 16) – *Target: v1.0.0 LTS*
* **1. OpenZL Dynamic Graph Engine:** Implement self-describing transform graphs embedded in the container header with a universal decoder.
* **2. CXL (Compute Express Link) DAX Memory Tiering:** Direct Access memory mapping on byte-addressable CXL pools without OS block-layer overhead.
* **3. zk-STARKs Proof of Storage:** Lightweight enterprise capability pack (`uru-pack-zk`) proving BLAKE3 Merkle paths for remote cold storage auditing.
* **4. Computational Storage eBPF Driver (SNIA CSD TP4091):** eBPF bytecode package for offloading chunk search into SSD controller firmware.

---

## 🔬 Regression Testing & Verification Checklist

Whenever code changes are made to any crate, UI file, or shell extension, execute this checklist sequentially:

```bash
# 1. Verify Rust Workspace Integrity
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU Utility"
cargo check --workspace --all-targets
cargo test --workspace

# 2. Verify ZUR Container Specification & Reader Tests
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR Format"
cargo test --workspace

# 3. Verify C99 Minimal Reader Clean Compilation
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR Format/libzur-minimal"
gcc -std=c99 -Wall -Wextra -pedantic -Iinclude -c src/libzur.c -o /tmp/libzur.o

# 4. Rebuild Native Windows Shell Extension
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/Uru.ShellExt"
# Use clang-cl with MSVC headers from xwin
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

# 5. Compile & Sign Installer Package
cd "/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/windows/installer"
bash build_installer.sh
```

---

## 📞 Architecture & Support Contacts

* **Chief Architect & Maintainer:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))
* **Primary Repository:** [https://github.com/saleesh4u/URU](https://github.com/saleesh4u/URU)
* **Bug Tracker & Feature Requests:** [https://github.com/saleesh4u/URU/issues](https://github.com/saleesh4u/URU/issues)
* **Licensing Enquiries:** Dual MIT / Apache-2.0 (See [LICENSING_AND_IP_STRATEGY.md](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/LICENSING_AND_IP_STRATEGY.md))
