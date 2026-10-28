# Changelog

All notable changes to the URU Project and ZUR Format are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**Project Architect & Contact:** [https://github.com/saleesh4u](https://github.com/saleesh4u)

## [0.3.3] - 2026-10-28 — Permanent Stub Binary Elimination, Advanced Explorer Suite, File Unlocker & SpaceLens

### Fixed & Root Cause Analysis (RCA)

#### Permanent Stub Binary Elimination & Zero-Tolerance Build Pipeline
- **RCA - .NET AppHost Stubbing:** Identified that `dotnet build` or `dotnet publish` without `--self-contained true -p:PublishSingleFile=true` produced an incomplete 320 KB AppHost launcher lacking WPF views and CLR runtimes.
- **RCA - Permissive Staging Fallbacks:** Removed silent fallbacks in `stage_release.sh` that allowed stubs to be copied into `release_windows/`.
- **RCA - Inno Setup Silent Skips:** Removed `skipifsourcedoesntexist` directives from core runtime files in `uru_setup.iss`.
- **ISPP Compile-Time Assertions:** Embedded Inno Setup Preprocessor compile-time checks (`#if FileSize(...) < 50000000 #error ... #endif`) ensuring compilation halts immediately if any binary is missing or undersized.
- **Master Build Script (`build_all_release.sh`):** Created a zero-tolerance master orchestrator that builds Rust MSVC (`uru.exe`, `uru.dll`, `uru-sfx.exe`), C++ shell extension (`UruShellExt.dll`), self-contained .NET 10 WPF GUI (`UruApp.exe`, 68 MB), stages all verified assets, and compiles the signed installer (`UruSetup-v0.3.0-win64.exe`, 76 MB).

#### Zero-Reboot In-Place Upgrade Engine & Shell Recycling
- **Zero Computer Reboots:** Added `AlwaysRestart=no`, `RestartIfNeededByRun=no`, `CloseApplications=no`, and forced `NeedRestart() => False`. Installer will never reboot the host machine under any circumstance.
- **Dynamic Explorer Recycling:** Terminating `UruApp.exe`, `uru.exe`, unregistering `UruShellExt.dll`, and briefly closing `explorer.exe` at `ssInstall` guarantees 100% lock-free file overwriting during upgrades. Relaunching Explorer in `ssPostInstall` with `SHChangeNotify(SHCNE_ASSOCCHANGED)` ensures instant right-click context menu activation without rebooting.

#### High-Contrast Adaptive Modern Theme & Bulletproof Alignment (`uru_setup.iss`)
- **RCA - Win32 UxTheme / Delphi VCL Control Architecture:** Discovered why previous font color changes failed on radio buttons and descriptions. In Delphi/VCL, `TNewRadioButton` and `TNewStaticText` are Win32 windowed controls (`WC_BUTTON` and `STATIC`). When Windows visual styles (`UxTheme.dll`) are active, Windows intercepts their paint cycle and forcibly renders text using the system theme text color (`#000000` / black), completely ignoring `Font.Color`. Conversely, `TLabel` is a non-windowed `TGraphicControl` rendered directly on the parent DC via GDI `SetTextColor` and `DrawTextW`, which strictly honors `Font.Color`.
- **RCA - Text Squishing & Single-Word Vertical Wrapping:** Identified that Delphi `TLabel` / `TNewStaticText` controls with `WordWrap := True` whose widths were evaluated before parent layout initialization or with `AdjustHeight` collapsed to single-word column widths. Implemented dynamic responsive surface scaling in `CurPageChanged` ensuring labels always span `Surface.Width - ScaleX(48)`.
- **Billboard Layout Polish:** Resolved overlap between billboard titles and the `Feature X of 9` badge; stripped accelerator characters (`&`) to prevent unexpected underscores (`_Quarantine`).
- **Decoupled Radio Controls with `TLabel` Captions:** Decoupled all 6 installer radio buttons (`RbUpgrade`, `RbCleanInstall`, `RbDefaults`, `RbAdvanced`, `RbAdvStandard`, `RbAdvPortable`). Set radio button captions to empty string (`Caption := ''`, width 20px) displaying only the native circular glyph, and placed dedicated `TLabel` controls with bold white text (`#F8FAFC`) directly adjacent, wired to toggle the radio buttons on click.
- **Dedicated Welcome & Finished Headings:** Replaced the built-in `WelcomeLabel1`, `WelcomeLabel2`, `FinishedHeadingLabel`, and `FinishedLabel` with custom `TLabel` titles and descriptions, ensuring bold pure white headings on dark backgrounds.
- **Modern Left Sidebar & Small Header Bitmaps (`wizard_large.bmp`, `wizard_small.bmp`):** Replaced default Inno Setup cartoon box and CD bitmap with custom, sleek dark-themed bitmaps featuring the official URU logo, gradient background, and feature highlights (`ZUR Container`, `FastCDC Deduplication`, `Post-Quantum Vault`, `Hardware SIMD`).

#### Ghost-Mount VFS Stability & Crash Elimination
- **RCA - XamlParseException (`Circular` enum):** Traced cascading `TypeConverterMarkupExtension` crashes upon opening `MountDriveWindow` to an invalid enum string `Circular` set on `KeyboardNavigation.TabNavigation`. Replaced with valid enum `Cycle` and eliminated dialog cascade.
- **ProjFS Callback Pointer Lifespan:** Heap-pinned `Box<win_ffi::PRJ_CALLBACKS>` in `uru-vfs` to eliminate access violations (`0xC0000005`) during directory enumeration.
- **Stateful Mount Persistence:** Implemented `PersistedMountInfo` in `AppSettings.cs` to automatically reload and re-attach active virtual drives across app restarts.

### Added

#### Advanced File Explorer Capabilities (`MainWindow.xaml` & `MainWindow.xaml.cs`)
- **Live Search (`Ctrl+F`):** Added dynamic instant filter bar filtering items by filename or extension in real-time via WPF `CollectionViewSource.Filter`.
- **Customizable Column Headers:** Added `ColumnHeaderContextMenu` allowing users to toggle visibility for all 9 DataGrid columns with state persistence in `AppSettings.cs`.
- **Explorer Operations:** Added in-place File/Folder Rename (`F2`), New Folder creation (`Ctrl+Shift+N`), Copy Path (`Ctrl+Shift+C`), and selective subfolder extraction (`MenuExtractSelected_Click`).
- **In-Archive Item Preview:** Enabled double-clicking individual files inside archives to preview them safely without extracting the entire container.

#### Native File Unlocker (`FileUnlockerWindow.xaml` & `FileUnlockerWindow.xaml.cs`)
- Implemented Windows Restart Manager (`rstrtmgr.dll`: `RmStartSession`, `RmRegisterResources`, `RmGetList`).
- Scans and displays processes locking files or directories, showing Process ID, Application Name, and executable paths.
- Provides graceful process termination, forced kill (`Process.Kill()`), and boot delayed-deletion via `MoveFileExW(..., MOVEFILE_DELAY_UNTIL_REBOOT)`.

#### TreeSize SpaceLens Disk & Archive Analyzer (`SpaceLensWindow.xaml` & `SpaceLensWindow.xaml.cs`)
- Implemented proportional 4-category storage composition bar (Code/Text, Media/Assets, Documents/Data, Compressed/Binaries).
- Ranked list of top space-consuming items with selective trim and archive repacking.

---

## [0.3.2] - 2026-10-27 — Context Menu Fixes, Genuine Hardware Telemetry & Item Properties

### Fixed

#### Windows Explorer Context Menu Execution & Duplicate Entry Elimination (`UruShellExt.cpp`)
- **Resolved Non-Functional Context Menu Verbs**: Corrected `GetExecutableDirectory()` in `UruShellExt.cpp` to pass `g_hInst` (the DLL's module handle) rather than `NULL` (which returned Explorer's own host executable `C:\Windows\explorer.exe`).
- **Installed Path Fallbacks**: Added multi-tier fallback querying `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe` and `C:\Program Files\URU\UruApp.exe`.
- **Desktop Process Elevation & Execution**: Enhanced `LaunchProcess` to use `ShellExecuteExW` with `CreateProcessW` fallback, ensuring verbs (`Extract`, `Extract Here`, `Test`, `Add to Archive`, `Compress to .ZUR`) launch successfully under Windows Explorer and UAC.
- **Eliminated Duplicate Context Menu Group**: Purged legacy static `Software\Classes\*\shell\URU` keys from both HKCU and HKLM in `UruShellExt.cpp`, `register_shell.reg`, and `uru_setup.iss`. The classic and Windows 11 context menus now display a single, unified cascading URU menu with high-DPI icons and dynamic localized verbs.

#### Menu Deduplication (`MainWindow.xaml`)
- Removed the duplicate `_Hardware Telemetry & Benchmark` menu item from `MenuHelp`, keeping it cleanly organized under `Tools`.

#### Genuine Hardware Telemetry & Real-Time Performance Benchmarking (`BenchmarkWindow.xaml.cs`)
- **True System Topology Probing**:
  - Implemented real CPU model detection reading `ProcessorNameString` from `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0`.
  - Implemented genuine system RAM measurement using Win32 `GlobalMemoryStatusEx` for installed physical RAM and available RAM.
  - Implemented real SIMD instruction vectorization detection via .NET hardware intrinsics (`AVX-512`, `AVX2`, `AVX`, `AES-NI`, `CLMUL`, `SSE4.2`, `BMI2`, `ARM NEON`).
- **Dynamic SIMD Badging**: Dynamically sets SIMD badges in both `BenchmarkWindow` and `MainWindow` to reflect actual hardware rather than hardcoded text.
- **Genuine Continuous Benchmark Loop**:
  - Removed all mock metrics, static gauge presets, and fabricated throughput numbers.
  - Generates realistic entropy buffers (~50% compressibility) and executes live multi-threaded compression and decompression passes across user-selected threads (1, 2, 4, 8, 16, or All Cores).
  - Measures true MB/s throughput using high-precision `Stopwatch.GetTimestamp()`.
  - Calculates real process CPU utilization and standardized MIPS ratings, updating gauges and byte counters 3-4 times per second.

#### Dedicated File & Archive Item Properties Window (`ItemPropertiesWindow.xaml`)
- **Decoupled File Properties from About Dialog**: Fixed `BtnInfo_Click` (`File -> Properties`, `Alt+Enter`) which previously showed the "About URU" dialog when no file was selected.
- **Created Comprehensive Properties Dialog**:
  - **Single Item**: Displays item name, format type, location, uncompressed size (with exact bytes), packed size, compression ratio, algorithm, modified timestamp, CRC-32 checksum, file attributes, and security/compliance badges.
  - **Multiple Items**: Displays item count, file/folder breakdown, aggregated original size, packed size, combined compression ratio, and attributes.
  - **Archive Container**: Displays container name, type, disk size on filesystem, contained file count, total uncompressed data, overall compression ratio, and cryptographic Merkle root status.
- Added "Copy Path" and "Copy Details" clipboard helpers.

#### Complete Debian Linux Distribution & Packaging (`platforms/linux/`)
- **Official Debian Package (`.deb`)**:
  - Implemented automated packaging script [`platforms/linux/build_deb.sh`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/platforms/linux/build_deb.sh) compiling and assembling `dist_linux/uru_0.3.0_amd64.deb` (2.5 MB).
  - Bundles native release binaries (`/usr/bin/uru`, `/usr/bin/uru-sfx`), native C-ABI shared library (`/usr/lib/x86_64-linux-gnu/liburu.so`), C99 reader library (`libzur.so`, `libzur.a`), and C headers (`/usr/include/uru/uru.h`, `libzur.h`).
  - Includes full UNIX manual page (`/usr/share/man/man1/uru.1.gz`), FreeDesktop shared MIME type XML database (`application/x-zur` & `application/x-urpatch`), XDG desktop entry (`uru.desktop`), and multi-resolution Freedesktop icon caches (16x16 through 256x256).
  - Generated shell auto-completion scripts for Bash, Zsh, and Fish.
  - Added desktop file manager context menu integration: GNOME Nautilus extension (`uru_nautilus.py`) and KDE Dolphin Service Menu (`uru.desktop`).
  - Bundles default system-wide zero-trust security policy (`/etc/uru/policy.json`).
- **Portable Linux Release Tarball (`.tar.gz`)**:
  - Assembles standalone archive `dist_linux/uru-v0.3.0-linux-x86_64.tar.gz` (5.4 MB) with automated `install.sh` and `uninstall.sh` for non-Debian distributions.

---

## [0.3.1] - 2026-10-27 — Advanced Algorithmic Capabilities, DLP, CDR & Storage Triage

### Added

#### Locality-Sensitive & Fuzzy Hashing (LSH) (`uru-core/src/lsh.rs`)
- Implemented 256-bit SimHash with 5-byte sliding window shingles and FNV-1a mixing.
- Integrated Charikar's cosine similarity metric: $\cos(\pi \cdot \text{distance}/256)$.
- Integrated into solid block directory packing (`add_dir_pronom`), ordering near-duplicates adjacently to maximize dictionary compression.
- Added CLI command `uru near-dupes <dir> [--threshold 75]` for interactive cluster analysis.

#### FastCDC Binary Delta Patching (`.urpatch`) (`uru-core/src/patch.rs`)
- Created container specification and binary patch engine with magic `b"ZURPATC1"`.
- Uses FastCDC content-defined chunking to identify matching blocks between base and target archives.
- Only stores novel chunks compressed with Zstd, verifying base and target BLAKE3 hashes for bit-exact reconstruction.
- Added CLI flags `uru diff <a_zur> <b_zur> --emit-patch <out.urpatch>` and `uru patch <base> <patch> -o <target>`.

#### Pre-Flight Secret & PII Interception (DLP) (`uru-policy/src/dlp.rs`)
- Pre-flight security scanner intercepting private keys (RSA, OpenSSH, EC, PGP), cloud API tokens (AWS, GitHub, Stripe, Slack, GCP), and high-entropy passwords in configuration and `.env` files.
- Added automated in-place redaction mode (`[REDACTED_...]`).
- Added CLI flag `uru a <archive> <src> --check-secrets` and command `uru dlp <target> [--redact]`.

#### OS-Native Copy-on-Write Reflink / Block Cloning Engine (`uru-core/src/io/reflink.rs`)
- Added zero-disk extraction using `ioctl(FICLONE)` on Linux (Btrfs, XFS) and `clonefile` on macOS (APFS).
- Transparent fallback to standard copy on unsupported filesystems.

#### Storage Triage & "Compress & Evict" (`uru-core/src/triage.rs`)
- Recursive directory analyzer identifying build bloat (`node_modules`, `target`, `build`, cache dirs, stale files).
- Compresses space hogs into high-density `.zur` archives and writes `.uru-evicted.json` restoration stubs.
- In-place restoration command via `uru sweep --restore <stub>`.
- Added CLI command `uru sweep <target> [--top N] [--min-size MB] [--evict] [--restore <stub>]`.

#### Automated Content Disarm & Reconstruction (CDR) (`uru-policy/src/cdr.rs`)
- Disarms OOXML documents (`.docx`, `.xlsx`, `.pptx`) by stripping VBA macros (`vbaProject.bin`), ActiveX controls, and external relationship web bugs (Follina vector).
- Neutralizes PDF interactive actions (`/JavaScript`, `/JS`, `/Launch`, `/EmbeddedFiles`) in-place preserving xref byte offsets.
- Sanitizes SVG files removing `<script>` tags and inline event handlers.
- Integrated into extraction pipeline via `uru x <archive> --sanitize` and standalone `uru cdr <target> [--in-place]`.

#### Universal In-Terminal QuickLook (`uru-cli/src/view.rs`)
- Native 24-bit Truecolor half-block (`▀`) ANSI terminal rasterizer for PNG, BMP, and PPM images.
- Syntax-highlighted source code viewer with line numbers.
- In-memory streaming entry extraction from `.zur`, `.zip`, `.tar`, `.tar.gz`, and `.tar.zst` without disk temp files.
- Added CLI command `uru view <archive> [entry]` and `uru view <file> [-n lines]`.

#### Driverless Windows Virtual Drive Letter Mounting (`uru-vfs/src/winfsp.rs` & `projfs.rs`)
- Bridged virtual drive letter mounting directly to Windows ProjFS using `DefineDosDeviceW`.
- Mounts virtual drive letters (`Z:`) on Windows 10/11 with zero 3rd-party kernel driver requirements.

#### Automated Windows Release Staging & Pipeline (`platforms/windows/installer/stage_release.sh`)
- Automated staging script cleanly assembling release binaries, COM DLLs, .NET 10 GUI, docs, 12 language localization packs, and PDK capability packs.
- Reduced single-file installer payload to ~16 MB.

---

## [0.3.0] - 2026-10-16 — Native Windows 11 Desktop Suite, Dynamic Themes & Plugin Ecosystem

### Added

#### Native Windows 11 Desktop Application (`platforms/windows/Uru.App`)
- Engineered modern, single-window native desktop archiver built with WPF on .NET 10 (x64) without secondary console windows.
- Dual-pane navigation view (`F9` toggle) with integrated path breadcrumbs, search filtering, and live folder tree.
- Comprehensive 7-Zip/WinRAR style main toolbar: *Add*, *Extract*, *Test*, *Copy*, *Move*, *Delete*, *Info*, *Benchmark*, *Entropy*, *Mount VFS*, *Settings*, and *Plugins*.
- Status bar reporting real-time item counts, selected byte sizes, filesystem drivers, and engine build version.

#### Dynamic Theming & Window Customization (`ThemeManager`)
- Converted all color and brush references across the application to `{DynamicResource}` tokens, allowing instantaneous palette switching at runtime.
- Added 5 curated themes: **Obsidian Dark** (default), **Midnight OLED** (pure black `#000000` with neon amber accents), **Slate Dark** (Nordic steel blue-grey), **Nordic Light** (clean grey with high-contrast text), and **System Default** (automatically adapts to Windows light/dark mode).
- Real-time Win32 Desktop Window Manager (`DwmSetWindowAttribute`) caption color synchronization to match the window frame with the active theme.
- Fixed nested submenu white background visibility issue via dedicated `Role="SubmenuHeader"` ControlTemplate with dark card styling, chevron glyph, and gold hover highlights.

#### Hardware Plugins & Capability Packs Subsystem (`PluginManager`, `PluginsWindow`)
- Added C-ABI plugin architecture for external hardware acceleration packs (`pack-accel-cuda`, `pack-accel-qat`, `pack-rar`, `pack-ai-neural`, `pack-crypto-postquantum`).
- Dedicated Plugins Management dialog (`Tools -> Plugins & Hardware Acceleration Packs...`) displaying capabilities, authors, cryptographic signatures, enable/disable persistence (`%APPDATA%\URU\plugins\plugins_config.json`), and `.npack` extension installer.

#### Options & Preferences Engine (`AppSettings`)
- Replaced dummy controls with persistent settings engine saved to `%APPDATA%\URU\settings.json`.
- Working Windows Registry file association manager (`HKCU\Software\Classes`) for `.zur`, `.zip`, `.tar.zst`, `.tar.gz`, `.tar`, `.7z`, and `.rar` with instant Explorer cache invalidation via `SHChangeNotify(SHCNE_ASSOCCHANGED, ...)`.
- Windows Shell context menu integration (`Directory\shell\URU` and `*\shell\URU`) supporting cascading actions and direct commands.
- Working temporary folder redirection and custom viewer (`F3`) and editor (`F4`) execution bindings.

#### Explorer Navigation & Dynamic Favorites
- Relocated Favorites to the Explorer Navigation sidebar tree with dynamic resolution of redirected shell paths (querying Windows KnownFolder registry `{374DE290-123F-4565-9164-39C4925E467B}` for relocated Downloads drives like `D:\saleesh\Downloads`).
- Context menus ("Add to Favorites", "Remove from Favorites") in both sidebar tree and file grid, persisted across sessions in `%APPDATA%\URU\favorites.txt`.
- Removed developmental "URU Store" shortcut from the file tree.

#### Archiving & Extraction Automation
- Enabled `DeleteAfterArchiving` (clean removal of sources upon success) and immediate `TestArchivedFiles` verification in `AddArchiveDialog`.
- Enabled `DeleteArchiveAfter` and `OpenExplorerAfter` in `ExtractDialog`.
- Integrated comprehensive **Compression & Format Guide** window educating users on compression algorithms, comparisons, and ZUR container architecture.

---

## [0.2.0-draft] - 2026-10-15 — Dynamic Container Customization & Open Substrate Architecture

### Added

#### Open Container Substrate & Dynamic Branding (`zur-spec`, `zur-core`)
- Added `APP_IDENTITY` frame (type `0x09`) encoding brand/company identity, semantic version, preferred custom extension, MIME type, 32-byte BLAKE3 schema hash, and arbitrary key-value metadata pairs.
- Added namespaced entry attributes (`pub attributes: Vec<(String, Vec<u8>)>`) to `EntryRecord` for rich file-level metadata, tags, and extended attributes.
- Backward-compatible binary serialization ensuring legacy `.zur` archives and modern branded archives interoperate seamlessly.
- Builder methods in `ZurWriter`: `with_app_identity`, `with_full_options`, and `add_file_with_attributes`.
- `ZurReader` dynamic scanning and query API: `app_identity()`.

#### C99 Minimal Engine (`libzur-minimal`)
- Added `ZUR_FRAME_APP_ID 0x09` definition with wire parser `parse_app_id_payload`.
- New public getters: `zur_get_brand()` and `zur_get_preferred_extension()`.
- Backward-compatible attribute parsing with boundary check to gracefully skip variable entry attributes.

#### Universal Engine & CLI (`uru-core`, `uru-cli`)
- Added `--brand <STRING>`, `--ext <STRING>`, `--mime <STRING>`, and `--meta <KEY=VALUE>` flags to `uru a` archive creation command.
- Enhanced `uru l` catalog listing with container brand banner, semantic version, MIME type, metadata parameters, and attribute counts in both tabular and JSON (`--json`) output modes.
- Universal magic-based format detection in `UruEngine::detect_format`: any file bearing the ZUR magic header is identified and extracted seamlessly, regardless of whether it uses `.zur` or a custom brand extension (e.g., `.gpk`, `.3zp`, `.model`).

#### Distributed Computing & Cluster OS Integration (`docs/DISTRIBUTED_COMPUTING_SPEC.md`, `uru-vfs`)
- Published comprehensive architecture specification (`docs/DISTRIBUTED_COMPUTING_SPEC.md`) detailing content-addressed global chunk mesh (D-CAS), RDMA/QUIC interconnects, cluster Cauchy Reed-Solomon striping, and demand-paged remote process execution for Rust-based distributed operating systems.
- Defined `DistributedChunkProvider` trait in `uru-vfs` establishing an abstract, pluggable interface for cluster-wide chunk localization, peer-to-peer block fetching, block publication, and telemetry reporting.
- Implemented `TieredVfsBlockCache` supporting multi-level tiered caching: coordinating between local host RAM (L1), local storage (L2), and distributed cluster peers (L3).
- Implemented `MockClusterMeshProvider` for deterministic testing, offline cluster emulation, and zero-network development.

#### Desktop GUI & Systems Cockpit (`uru-desktop`, `uru-cli`, `uru-core`)
- Created interactive dark-mode Cockpit & GUI Server (`uru-core::cockpit`) with zero external runtime dependencies.
- Added `--gui` (`-g`) and `--port <PORT>` flags to `uru cockpit` command, launching an in-browser systems cockpit dashboard with live hardware telemetry, zoomable Shannon entropy heatmap, and archive container inspector.
- Built dedicated standalone desktop application crate `crates/uru-desktop` (`uru-desktop`) for desktop environments and application menus.

---

## [0.1.0] - 2026-10-14 — MVP Release

Initial MVP release of the URU systems archiver and ZUR format ecosystem.

### Added

#### Security & Policy (`uru-policy`)
- Safe-by-default path sanitization envelope preventing Zip Slip (`..`, `.`), absolute paths (`/`, `C:\`), and NTFS Alternate Data Streams (`:`).
- Anti-zip-bomb enforcement with dynamic expansion ratio guards (default 1000:1) and sparse header false-positive bypass.
- Automatic privilege sanitization: strips elevated Unix file modes (`setuid`, `setgid`, `sticky`).
- Null-byte injection prevention in file paths across all archive formats.

#### Cryptography & Verification (`uru-crypto`)
- Single-pass SIMD Multi-Hash Tee: concurrent computation of `BLAKE3`, `SHA-256`, and `XXH64` during a single I/O stream without memory duplication.
- Smart clipboard sniffing (`sniff_clipboard_match`) for automatic hash verification on paste.
- Ed25519 digital signature signing and verification for tamper-proof container distribution.
- Authenticated container encryption using XChaCha20-Poly1305 with Argon2id key derivation.

#### Hardware & Topology (`uru-hardware`)
- Silicon topology prober detecting CPU logical cores, SIMD extensions (AVX2, AVX-512, ARM NEON), system RAM, and GPU accelerators (NVIDIA CUDA, AMD ROCm, Intel OneAPI, Apple Metal).
- Dynamic `MemoryGovernor` tracking resident set size (`/proc/self/statm`) and available system memory (`/proc/meminfo`) to enforce operational memory ceilings.
- Page-aligned `AlignedBuffer` and `BatchIoWriter` for Direct I/O (`O_DIRECT`) saturation on PCIe NVMe drives.

#### Codec Layer (`uru-codec`)
- Extensible `CompressionEngine` trait supporting `Store`, `Deflate`, `Zstd`, and `LZMA2`.
- Safe bounded decompression (`decompress_bounded`) to eliminate decompression memory bombs.

#### Universal Archiving Core (`uru-core`)
- Support for ZIP, TAR, TAR.GZ, TAR.ZST, and native ZUR containers.
- Parallel Rayon chunk extraction and multi-threaded block compression.
- Non-buffering streaming ZIP extraction pipeline to preserve memory bounds.
- Deterministic path sorting in `walk_dir` for reproducible archive builds.
- Self-extracting archive (SFX) compilation and bundling.
- Supply-chain backdoor auditor: directly compares archive file trees against Git commit trees (mitigating CVE-2024-3094 style vulnerabilities).

#### Ghost-Mount Virtual Filesystem (`uru-vfs`)
- Instant zero-extraction mount via FUSE on Linux and WinFsp stubs on Windows.
- High-performance `VfsBlockCache` with LRU eviction and O(1) hash map indexing.
- Cloud HTTP Range reader for mounting remote `.zur` archives over HTTPS.

#### Zero-Residue Lifecycle Management (`uru-manifest`)
- Transactional manifest logging with zero-residue uninstallation (`uru uninstall`).
- Atomic OS shell integration: Linux `.desktop` entries, MIME database updates, and Windows `.reg` context menu templates.

#### Plugin Architecture (`uru-plugin-abi`)
- C-ABI stable boundary for external hardware acceleration packs.
- Signed `.npack` container verification using Ed25519 signatures.

#### FFI & Language Bindings (`uru-ffi`, `bindings/python`, `libzur-minimal`)
- C dynamic library (`liburu.so` / `uru.dll`) exposing core engine capabilities.
- Python bindings (`uru-py`) with zero-latency pre-warmed dynamic linking.
- C99 standalone reader (`libzur-minimal`) with zero heap allocations during header parsing and `libarchive` format adapter.

#### Command-Line Interface (`uru-cli`)
- 13 production subcommands:
  - `x`: Safe archive extraction with memory and privilege controls.
  - `a`: Archive creation with compression profiles (`fast`, `balanced`, `ultra-dense`).
  - `l`: Table and JSON archive catalog listing.
  - `t`: Full decompression verification and block integrity testing.
  - `probe`: Silicon topology and accelerator discovery.
  - `bench`: Throughput and latency benchmarking with `--bench-dir` support.
  - `verify`: Multi-hash, Git commit audit, and Ed25519 signature verification.
  - `keygen`: Cryptographic Ed25519 signing keypair generation.
  - `mount`: Instant Ghost-Mount FUSE filesystem mounting.
  - `seal`: Cauchy Reed-Solomon erasure coding parity injection.
  - `repair`: In-place bit-rot reconstruction and self-healing.
  - `cockpit`: Shannon entropy heatmap and hardware telemetry dashboard.
  - `uninstall`: Zero-residue removal and shell cleanup.

### Fixed
- Fixed inverted NULL check in `libzur.c` during archive teardown.
- Fixed `uru-codec` import path for `flate2::read::GzEncoder`.
- Replaced O(n) linear scans in VFS child indexing with O(1) `HashMap` lookups.
- Bound Zstd decompression memory limit to `MemoryGovernor` parameters.
- Replaced hardcoded uid/gid (1000) in FUSE inode attribute generation with real process credentials via `libc::getuid()`/`getgid()`.
- Dynamic semver version derivation in FFI from `CARGO_PKG_VERSION`.
