# URU & ZUR — Project Status, Engineering Milestones & Strategic Roadmap

> **Document Version:** `1.0.0`  
> **Project Version:** `0.3.0`  
> **Target Release:** `v0.3.1` (Patch) / `v0.4.0` (Minor) / `v1.0.0 LTS` (Major)  
> **Last Updated:** October 2026  
> **Author & Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary & Document Mission

This document serves as the **operational control log and strategic engineering roadmap** for the URU Systems Archiving Ecosystem and the native `.zur` container format. 

If development terminates unexpectedly, any engineer or agentic AI can inspect this document to determine:
1. **Exactly what has been built, verified, and released in v0.3.0**.
2. **Every critical bug, UX issue, and architectural pitfall that was investigated and solved** (with root causes and permanent fixes).
3. **Known technical debt and temporary architectural compromises**.
4. **The prioritized backlog and actionable milestones** for v0.3.1, v0.4.0, and v1.0.0 LTS.
5. **Exact test verification procedures** to ensure no regressions occur during feature additions.

---

## 🏆 Current Release Status: v0.3.0

The URU ecosystem has achieved full end-to-end functionality across core systems, the native container format, desktop integration, shell integration, and distribution packaging.

| Subsystem | Component | Status | Verification State |
|---|---|---|---|
| **Core Systems** | `URU Utility` (10 Rust Crates) | **Production-Ready** | 100% tests passing across all crates (`cargo test --workspace`). |
| **Container Engine** | `ZUR Format` (`zur-spec`, `zur-core`) | **Production-Ready** | FastCDC chunking, BLAKE3 Merkle integrity, Cauchy Reed-Solomon erasure coding verified. |
| **C99 Reader** | `libzur-minimal` (`libzur.h`, `libzur.c`) | **Production-Ready** | Zero-heap streaming verification passed, `libarchive` integration plugin verified. |
| **Desktop Application** | `platforms/windows/Uru.App` (.NET 10 WPF) | **Production-Ready** | Multi-threaded dual-pane UI, DynamicResource theme engine, DWM caption sync, P/Invoke bridge to `uru.dll`. |
| **Shell Extension** | `platforms/windows/Uru.ShellExt` (C++ COM) | **Production-Ready** | Dual COM implementation (`IShellExtInit` + `IContextMenu3` + `IExplorerCommand`), dynamic icons, silent CLI execution. |
| **Installer Suite** | `platforms/windows/installer` (Inno Setup 7) | **Production-Ready** | Single-file installer (`UruSetup-v0.3.0-win64.exe`, ~79 MB), high-DPI billboard UI, Authenticode SHA-256 + RFC 3161 signed. |
| **Plugin Subsystem** | `pdk/` & 6 Capability Packs | **Production-Ready** | C-ABI frozen header (`uru_plugin.h`), `.npack` container format, 6 official plugins compiled and tested. |
| **Python Wrapper** | `URU Utility/bindings/python` | **Production-Ready** | `ctypes` bindings for Python 3.9+ covering extraction, creation, and integrity verification. |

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

### Phase 1: Milestone v0.3.1 (Quality, Polish & Localization)
* **Target:** Q4 2026
* **Objectives:**
  - [ ] **Multi-Lingual Shell Extension:** Expand `UruShellExt.dll` to query system UI language and dynamically localize menu item strings (German, Spanish, French, Japanese, Simplified Chinese) matching `Uru.App`.
  - [ ] **Installer Quiet Mode (`/SILENT`, `/VERYSILENT`):** Test unattended enterprise deployment scripts with silent registry file association options.
  - [ ] **Desktop App Drag-and-Drop Optimization:** Improve large file multi-selection drag-and-drop from Windows Explorer directly into the `Uru.App` file grid.
  - [ ] **Automated GitHub Actions Matrix:** Implement automated Windows x64, Linux x86_64, Linux aarch64, and macOS universal builds with release asset publishing.

### Phase 2: Milestone v0.4.0 (Virtual Filesystems & Distributed Mesh)
* **Target:** Q1 2027
* **Objectives:**
  - [ ] **Integrated WinFsp Mounting:** Provide an optional checkbox in the Inno Setup installer to download and install WinFsp, enabling out-of-the-box Windows Explorer drive mounting (`Z:\` virtual drive).
  - [ ] **Distributed P2P Mesh Ingestion:** Activate the peer-to-peer chunk retrieval protocol in `uru-vfs`, allowing multiple network nodes to stream chunks of large archives via Content-Addressed Storage (CAS) over TLS/QUIC.
  - [ ] **Linux Packaging Suite:** Generate native `.deb`, `.rpm`, `.AppImage`, and Flatpak distributions alongside current Homebrew and shell script installers.

### Phase 3: Milestone v0.5.0 (Sandboxed Plugins & Hardware Acceleration)
* **Target:** Q2 2027
* **Objectives:**
  - [ ] **WebAssembly / Wasmtime Plugin Sandboxing:** Provide an alternative runtime for PDK capability packs running inside a zero-trust WASM sandbox with strict CPU cycle and memory limits.
  - [ ] **NVIDIA CUDA Hardware Pack Acceleration:** Finalize production benchmarks for `pack-accel-cuda` offloading FastCDC chunk hashing and parallel Huffman decoding to GPU tensor/CUDA cores.
  - [ ] **macOS Finder Extension:** Implement macOS Finder Sync Extension providing right-click contextual compression and extraction on Apple Silicon.

### Phase 4: Milestone v1.0.0 LTS (Enterprise Stability & ABI Lock)
* **Target:** Q3 2027
* **Objectives:**
  - [ ] **Independent Security & Cryptography Audit:** Engage external cryptographic researchers to audit BLAKE3 Merkle integrity verification, Cauchy Reed-Solomon implementations, and zero-trust path sanitization.
  - [ ] **Frozen C-ABI & Long Term Support Guarantee:** Declare `liburu` and `libzur` C-ABI frozen with 3-year backwards compatibility guarantees.
  - [ ] **Global Package Manager Deployment:** Official submissions to Microsoft `winget`, Chocolatey, Scoop, Homebrew Core, Debian/Ubuntu repositories, and Arch Linux AUR.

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
