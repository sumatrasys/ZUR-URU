# Changelog

All notable changes to the URU Project and ZUR Format are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**Project Architect & Contact:** [https://github.com/saleesh4u](https://github.com/saleesh4u)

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
