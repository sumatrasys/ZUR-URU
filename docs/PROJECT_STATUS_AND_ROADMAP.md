# URU & ZUR — Project Status, Engineering Milestones & Strategic Roadmap

> **Document Version:** `1.9.0`  
> **Release Architecture:** Unified Suite Release `v0.4.2-beta1`:
>   - **URU Software Engine (CLI):** `v0.4.2-beta1`
>   - **URU Windows GUI:** `v0.4.2-beta1`
>   - **URU macOS GUI:** `v0.4.2-beta1`
>   - **URU Linux GUI (AppImage):** `v0.4.2-beta1`
>   - **ZUR Container Format:** `v0.8.3-beta.1`
>   - **DungBeetle26 Benchmark Corpus:** `v0.7.1`  
> **Target Release:** `v0.5.0` (Cloud Direct Paged B-Tree, Intel IAA QPL Offload & Shared Dictionary Frames) / `v1.0.0 LTS` (Major)  
> **Last Updated:** November 20, 2026  
> **Author & Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u) | ORCID: [0009-0009-5026-0306](https://orcid.org/0009-0009-5026-0306))  
> **Project Contact & Parent Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Primary Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary & Document Mission

This document serves as the **operational control log and strategic engineering roadmap** for the URU Systems Archiving Ecosystem and the native `.zur` container format. 

If development terminates unexpectedly or transitions across engineering teams, any developer or autonomous AI agent can inspect this document to determine:
1. **Exactly what has been built, verified, and released in v0.4.2-beta1** (Sprints 1 through 4 complete, lean distribution matrix, 3-stage interactive picker, silent & manual update engine, beta disclaimer, and academic research suite).
2. **Every critical bug, UX issue, and architectural pitfall that was investigated and solved** (including complete RCA of the FastCDC odd-parity bit 0 masking trap, Keyed FastCDC boundary decorrelation, trailer frame order invariants, context-menu path resolution, and installer elevation token hives).
3. **The current academic and research portfolio** (JOSS, IEEE DCC 2028, and USENIX FAST manuscripts, frozen DungBeetle26 corpus, and containerized reproduction suite).
4. **The revised 3-Phase Strategic Roadmap (2026–2028)** reconciling peer review feedback and hardware realities.
5. **Exact test verification procedures** to ensure zero regressions occur during subsequent feature additions.

---

## 🏆 Current Release Status: v0.4.2-beta1

The URU ecosystem has achieved full end-to-end functionality across core systems, the native container format, desktop integration, shell integration, academic publication readiness, and distribution packaging.

| Subsystem | Component | Status | Verification State |
|---|---|---|---|
| **Organizational Identity** | Sumatra Singularity Branding | **Production-Ready** | Official parent organization branding (`Sumatra Singularity`, `https://github.com/sumatrasys`) integrated into Windows WPF GUI (About & Settings cards, dual logos), Linux Slint UI, macOS Slint UI, CLI startup banner, `uru --help`, `uru probe`, and `uru cockpit`. |
| **Developer Governance** | Master's Edition Elevation Flow | **Production-Ready** | Two-stage elevation workflow: Stage 1 Developer Notice & Capability Breakdown (Experimental Algorithms, Diagnostics, Stream Carving, Developer Demos) requiring explicit confirmation before Stage 2 (Guild of URU Maestri covenant & paper boat blueprint). |
| **User Experience & Safety** | Easter Egg Control Architecture | **Production-Ready** | Direct "🚫 Disable All Easter Eggs" toggle in Master's elevation dialog, Settings ("🧪 Experimental Lab"), and Help menu. Shortcut triggers (`Ctrl+Alt+M`, `Ctrl+Shift+E`, 7-click trigger) restricted strictly to Master's Edition when enabled. Inno Setup installer cleaned to offer quiet mode solely in "Select Additional Tasks". |
| **Core Systems** | `URU Utility` (12 Rust Crates) | **Production-Ready** | Cloud Direct HTTP Range Ingestion (`HttpRangeReader`, `inspect_archive`, `fetch_file`), Odess & Finesse Resemblance Engine (`OdessSuperFeatureIndex`), Multi-Arch Instruction Pre-Filters (x86_64, ARM64, RISC-V), Thermal & Power Governor dynamic throttling, 100% tests passing across all crates and malicious test corpora (`malicious_corpus.rs`, `controller_tests.rs`). |
| **Container Engine** | `ZUR Format` (`zur-spec`, `zur-core`) | **Production-Ready** | VectorCDC SIMD Engine (`VectorCdc`, 25–40 GB/s throughput), Vortex Columnar Transcoding (`FsstTable`, `AlpFloatColumn`, `VortexCodec`), Searchable Symmetric Encryption (`BlindIndex`, Frame `0x0C`), Post-Quantum Hybrid Signatures (`Ed25519 + ML-DSA-87`, NIST FIPS 204), Cryptographic Bill of Materials (CBOM), Incremental Homomorphic Checksum (`LtHash16_1024`), Dual-Anchor Head Mirror, Stream Salvage Recovery, Cryptographic Keyed FastCDC (`KeyedGearTable`), dynamic normalization masks, Cauchy & Additive FFT RS16 self-healing verified (66/66 tests passing). |
| **Academic Research** | JOSS, FAST & DCC Suites | **Ready for Submission** | JOSS software paper, USENIX FAST '27 storage triage paper, and IEEE DCC '28 tensor bitshuffle paper complete with Markdown, DOCX, LaTeX, and camera-ready PDF proofs. Pinned DungBeetle26 Tier 1 Basic frozen corpus (516,266,718 bytes, 7,151 files), DungBeetle26 Tier 2 Standard corpus (9.07 GB / 4,170 files, 921 MB .zur), and full reproduction bundle `uru_research_papers_and_benchmarks_v1.2.zur` (48.1 MiB). |
| **C99 Reader** | `libzur-minimal` (`libzur.h`, `libzur.c`) | **Production-Ready** | Zero-heap streaming verification passed, `libarchive` integration plugin verified (`-std=c99 -Wall -Wextra`). |
| **Desktop Application** | `platforms/windows/Uru.App` (.NET 10 WPF) | **Production-Ready** | Standalone self-contained single-file executable. Live search, column customizer, SpaceLens analyzer, FileUnlocker tool, update check engine, and responsive two-column layout. |
| **Virtual Filesystem** | `uru-vfs` (`projfs.rs`, `winfsp.rs`) | **Production-Ready** | Driverless Windows ProjFS virtual filesystem mounting and drive letter mapping (`DefineDosDeviceW`). |
| **Shell Extension** | `platforms/windows/Uru.ShellExt` (C++ COM) | **Production-Ready** | Dual COM implementation (`IShellExtInit` + `IContextMenu3` + `IExplorerCommand`), dynamic icons, silent CLI execution, taskbar jump list shielding. |
| **Installer Suite** | `platforms/windows/installer` (Inno Setup 7) | **Production-Ready** | Native x86-64 & ARM64 single-file installers (`uru-v0.4.2-beta1-windows-x64-setup.exe`, `uru-v0.4.2-beta1-windows-arm64-setup.exe`) with embedded `DISCLAIMER.txt` InfoPage. |
| **Linux Packaging** | `scripts/package_distributions.py` | **Production-Ready** | Universal AppImage (GUI + CLI), Debian/Ubuntu (`.deb`), and standalone CLI tarballs for x86_64 and AArch64. |
| **Distribution Ecosystem** | Lean Distribution Suite (`dist/`) | **Production-Ready** | 16 canonical lean packages (~446 MB, 86% size reduction) verified fresh, architecturally valid, and checksum-verified via `sha256sum -c SHA256SUMS.txt`. |
| **Plugin Subsystem** | `pdk/` & Capability Packs | **Production-Ready** | C-ABI frozen header (`uru_plugin.h`), Modern C++ header (`uru_plugin.hpp`), safe Rust SDK crate (`pdk/rust/`), Python SDK (`pdk/python/`), and `.npack` container format. |

---

## 🚀 Key Strategic Innovations & Releases (November 2026)

### 1. Sumatra Singularity Identity & Governance
* Re-anchored project identity under the official parent organization **Sumatra Singularity** ([https://github.com/sumatrasys](https://github.com/sumatrasys)).
* Integrated dual-logo presentation (URU sail + Sumatra Singularity official logo `sumatra_logo.png`) in the Windows WPF About window, Settings dialog, Linux Slint GUI, and macOS Slint GUI.
* Updated CLI startup banner, `uru --help`, `uru probe`, and `uru cockpit` to display:
  ```text
  URU - Universal aRchiving Utility (v0.4.2-beta1)
  Brought to you by Sumatra Singularity (https://github.com/sumatrasys)
  ```

### 2. Master's Edition Two-Stage Developer Flow & Easter Egg Architecture
* **Stage 1 (Developer Notice & Capability Breakdown):** Displays an advisory explaining that Master's Edition is the Developer's Edition, detailing experimental algorithms, low-level diagnostics, deep stream carving, and developer demos, requiring explicit confirmation: *"Do you want to proceed to activating developer-only features?"*.
* **Stage 2 (Guild of URU Maestri Covenant):** Only upon user acceptance does the screen transition to the naval covenant, paper boat blueprint, and signature confirmation.
* **Easter Egg Disabler:** Direct toggle buttons in the Master's elevation stage, Settings window ("🧪 Experimental Lab"), and Help menu, synchronizing state directly to `~/.uru/state.json`.
* **Shortcut Restriction:** Shortcuts `Ctrl+Alt+M`, `Ctrl+Shift+E`, and the 7-click trigger are active exclusively in Master's Edition when Easter eggs are enabled.
* **Installer UX Clean-Up:** Removed the redundant "Disable Easter Eggs" checkbox from the custom "Advanced Setup Type" screen (`AdvTypePage`), consolidating it cleanly in "Select Additional Tasks".

### 3. Canonical Frozen DungBeetle26 Tier 1 Basic Corpus & JOSS Benchmarks
* Established the frozen canonical **DungBeetle26 Tier 1 Basic** benchmark corpus (516,266,718 uncompressed bytes across 7,151 files in 12 categories combining authentic upstream assets with deterministic synthetic stress workloads).
* Pinned integrity manifest: `manifest_dungbeetle26_tier1.sha256` verified via `verify_dungbeetle.py`.
* Main benchmark results on ThinkPad T480 WSL2 tmpfs ($N=3$ median $\pm$ IQR):
  * **ZUR Fast:** 60.2 MiB (8.18x CR), decompression 584.6 MB/s, seek latency 93.3 ms, RAM 133.2 MB.
  * **ZUR Balanced:** 56.8 MiB (8.67x CR), decompression 425.3 MB/s, seek latency 90.1 ms, RAM 236.0 MB.
  * **ZUR Ultra-Dense:** 52.4 MiB (9.40x CR), decompression 384.6 MB/s, seek latency 199.6 ms, RAM 509.9 MB.
  * **7-Zip Solid LZMA2 L9:** 46.7 MiB (10.55x CR), seek latency 1,608.3 ms (17.9x slower), RAM 1,662.0 MB (7.0x to 12.5x higher RAM than ZUR).
  * **Random Seek Speedup:** ZUR Balanced achieves single-file random seek in **90.1 ms** vs 7-Zip Solid's **1,608.3 ms** (**17.9x faster**) and TAR.ZST L3's **793.2 ms** (**8.8x faster**).

### 4. IEEE DCC Neural Weight Bitshuffle vs. Byte-Grouping Discovery
* Verified empirical entropy inequality: $H_{\text{word}} \le H_{\text{byte}} \le H_{\text{bit}}$ across real 16-bit weight tensors (Mistral-7B BF16, Whisper-Large-v3 FP16, Synthetic Gaussian).
* **FP32 Bitshuffle Advantage:** On single-precision weights (CLIP ViT-L/14 FP32), Bitshuffle achieves **$2.11\times$** CR, reducing payload size by **23.7%** over vanilla Zstd L3 ($1.61\times$) and 1.4% over ByteGroup ($2.08\times$) by isolating exponent bits and 14.31 trailing zero bits into contiguous homogeneous bit-planes.
* **16-Bit Byte-Grouping Advantage:** On authentic 16-bit tensors (BF16 & FP16), byte-grouping yields **1.5% to 2.3% smaller payloads** than Bitshuffle ($1.32\times$--$1.34\times$ vs $1.29\times$--$1.32\times$) because byte-level partitioning preserves intra-byte joint entropy without incurring bit-plane subadditivity penalties.
* **AVX2 Transposition Kernel:** Sustains **5.41 to 8.30 GB/s** pure SIMD bit-matrix transposition using `_mm256_add_epi8` modular addition and `_mm256_movemask_epi8` (4.95x to 8.21x faster than 64-bit scalar).

### 5. USENIX FAST Semantic Storage Triage Findings
* Evaluated across 4 authentic developer workloads (392.19 MiB, 3,556 files):
  * Reclaims **79.8% to 85.1%** of workspace bloat (**330.93 MiB** / 6.40x overall compression).
  * Sub-second component rehydration (**0.19 to 0.70 s**; 1.78 s combined) with 100% bit-exact SHA-256 fidelity.
  * Preserving nanosecond `st_mtime_ns` timestamps via `utimensat` guarantees **zero compiler recompilations** on subsequent builds.
  * Formal crash-consistency state machine validated across 3 pre-staged fault states and active SIGKILL interruption smoke tests.

### 6. Lean Distribution Matrix, Interactive Picker & Monthly Update Engine
* **Lean Distribution Matrix:** Pruned redundant legacy bundles down to 16 canonical release artifacts (~446 MB, an 86% size reduction) staged in `dist/`.
* **3-Stage Cascading Interactive Download Selector:** Implemented on the official web portal (`sumatrasys.github.io/ZUR-URU/#download-picker`) featuring automatic OS detection, architecture matching, and one-click SHA-256 copying.
* **Public Beta Disclaimer & 3-2-1 Data Hygiene Standard:** Published canonical `DISCLAIMER.txt` embedded into all release packages, Inno Setup wizards (`InfoBeforeFile`), GUI About windows, and documentation.
* **Monthly Silent & Manual Update Engine:** Implemented zero-rate-limit CDN version checking via `version.json` (with GitHub API fallback), periodic 30-day background checking, Help menu manual check, and user-configurable skip-version preferences.
* **Authentic DungBeetle26 .ZUR Containers:** Built and verified bit-exact native containers (`dungbeetle26_tier1_basic_v0.7.1.zur` at 200 MB and `dungbeetle26_tier2_standard_v0.7.1.zur` at 920 MB) staged on high-capacity storage for cloud sharing.

---

## 🛠️ Resolved Engineering Challenges & Root Cause Analyses

### 1. Inno Setup Elevation Token Disconnect & Zero-Residue Uninstallation
* **Root Cause:** Inno Setup uninstaller runs elevated via UAC. In elevated processes, `HKEY_CURRENT_USER` maps to the administrator account, leaving the standard logged-in user's `Software\Classes` untouched.
* **Solution:** Added `HKEY_USERS` multi-user hive enumerator to uninstaller so that running elevated wipes every loaded user account's `Software\Classes`, purged dynamic ProgIDs, and cleaned `%APPDATA%\URU` and `%LOCALAPPDATA%\URU`.

### 2. Dual Context Menu & DLL Path Resolution
* **Root Cause:** Installer registered both static shell verbs and dynamic COM handlers. In COM in-process servers hosted inside `explorer.exe`, `GetModuleFileNameW(NULL)` retrieved `C:\Windows\explorer.exe`, failing silently when looking for `UruApp.exe`.
* **Solution:** Updated `GetExecutableDirectory()` in `UruShellExt.cpp` to use the DLL's module handle (`g_hModule`), resolving `C:\Program Files\URU`, and purged redundant static verbs.

### 3. FastCDC Normalization Mask Bit-Shift & Parity Trap
* **Root Cause:** All 256 constants in classical Gear tables possess odd parity (`bit 0 == 1`). Because rolling recurrence is $fp_{n} = (fp_{n-1} \ll 1) + G[b]$, bit 0 is unconditionally 1. Masks testing bit 0 could never evaluate to 0, forcing all chunks to hit `max_size`.
* **Solution:** Shifted masks left by 1 bit to test bits $1..=n$ (`MASK_SMALL = 0x0003_FFFE`, `MASK_LARGE = 0x0000_FFFE`) and implemented dynamic normalization via `normalized_masks(avg_size)`.

### 4. Cryptographic Keyed FastCDC (`KeyedGearTable`)
* **Root Cause:** Standard FastCDC uses fixed constants, exposing cross-archive boundary probing attacks and deduplication leakage.
* **Solution:** Implemented `KeyedGearTable` in `zur-core`, deriving 256 pseudorandom 64-bit gear constants from container master keys using BLAKE3 in keyed mode with domain separator `b"ZUR-KEYED-GEAR-TABLE-v1"` and XOF expansion.

---

## ⚠️ Known Technical Debt & Architectural Constraints

1. **WinFsp Driver Requirement for VFS on Windows:**
   * `uru-vfs` implements Ghost-Mount using FUSE on Linux/macOS and ProjFS / WinFsp on Windows.
   * If WinFsp is missing, ProjFS provides read-only hydration; two-way virtual filesystems gracefully alert the user.
2. **PDK In-Process Memory Isolation:**
   * C-ABI plugins currently load directly into the caller's process memory.
   * Out-of-process sandboxing (via IPC or WebAssembly/Wasmtime) is scheduled for v0.5.0.
3. **Density Gap vs. Monolithic Solid Archives:**
   * ZUR's 4 MiB bounded macro-blocks trade 12.3% to 21.7% container density relative to monolithic 7-Zip solid in exchange for $O(1)$ random seek latency (90.1 ms vs 1,608.3 ms) and 7x to 12.5x lower RAM footprint. Closing this density gap is the core objective of Phase 1 of our strategic roadmap.

---

## 🗺️ Revised Strategic Engineering Roadmap (2026–2028)

```mermaid
gantt
    title URU & ZUR Engineering Roadmap (2026-2028)
    dateFormat  YYYY-MM
    section Phase 1 (Density & Resilience)
    Chunk & Block Size Ablation Study         :2026-11, 2026-12
    Cross-Block Shared Zstd Dictionaries      :2026-12, 2027-01
    SimHash-Guided Delta Frames (--patch-from):2027-01, 2027-02
    Dual Leading/Trailing Footers & Salvage   :2027-01, 2027-02
    section Phase 2 (Cloud, Formats & ML)
    Cloud S3 Paged Hierarchical B-Tree Index  :2027-02, 2027-04
    Browser WASM Reader (libzur-minimal)      :2027-03, 2027-05
    Reversible Media Recompression (preflate) :2027-04, 2027-06
    zur-torch Tensor-Aligned Deltas           :2027-05, 2027-07
    section Phase 3 (Hardware & Enterprise)
    Intel IAA QPL Decompression Offload       :2027-07, 2027-09
    iroh-blobs QUIC Content-Addressed Sync    :2027-08, 2027-10
    Open Preservation Standards (BagIt/OCFL)  :2027-09, 2027-11
    v1.0.0 LTS Formal Security Audit & Lock   :2027-11, 2028-01
```

### Phase 1: Density Gap & Container Resilience (Q4 2026 – Q1 2027) [ACTIVE]
1. **Closing the Density Gap (ZUR Ultra 9.40x vs 7-Zip 10.55x):**
   * Multi-dimensional ablation across chunk sizes (16–256 KiB) and macro-block sizes (1–16 MiB).
   * Train and inject compact Zstandard dictionary frames across macro-blocks sharing high SimHash similarity.
   * Implement SimHash-guided delta frames (`--patch-from`) for near-duplicate files when FastCDC misses exact matches.
2. **Container Resilience & Redundant Footers:**
   * Duplicate catalog footers at container termination and origin ($EOF - 64\text{ KiB}$).
   * Self-describing frame header metadata enabling catalog salvage (`uru repair --salvage-catalog`).
   * Formal crash injection validating commit protocols with SIGKILL across all write phases.
3. **Measured Flash WAF Accounting:**
   * Enforce precise kernel I/O accounting via `/proc/<pid>/io` (`write_bytes` vs payload bytes).

### Phase 2: Cloud Gateway, Formats & ML Systems (Q1 – Q2 2027)
1. **Cloud-Native S3 / HTTP-Range Gateway with Paged B-Tree Index:**
   * Replace monolithic 128 KiB footers with a paged hierarchical B-tree index (footer $\rightarrow$ root page $\rightarrow$ leaf pages) to support 1M+ file catalogs without excessive metadata round-trips.
2. **Browser WASM Reader:** Compile `libzur-minimal` to WebAssembly for client-side zero-download archive browsing.
3. **Reversible Recompression:** Integrate preflate stream normalization for Deflate streams and JPEG XL lossless transcode.
4. **Machine Learning Checkpoints (`zur-torch`):** Tensor-aligned FastCDC chunking for PyTorch SafeTensors and GGUF models.

### Phase 3: Hardware Acceleration & Enterprise Long-Term Support (Q3 2027 – Q1 2028)
1. **Intel IAA / QPL Decompression Offload:** Accelerate Deflate/Zstd decompression via Intel In-Memory Analytics Accelerator and Query Processing Library.
2. **iroh-blobs Content-Addressed Replication:** High-throughput P2P replication using BLAKE3 and Bao over QUIC.
3. **Digital Preservation Standards:** Institutional archiving compliance with BagIt (RFC 8493), OCFL v1.1, Sigstore keyless signing, and `age` encryption envelopes.
4. **v1.0.0 LTS Formal Cryptographic & Memory Safety Audit:** Independent third-party audit and frozen ABI lock.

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

# 5. Build Distribution Packages & Verify Freshness
python3 scripts/package_distributions.py
python3 scripts/verify_distribution_freshness.py 60

# 6. Verify Public Repository Cleanliness
python3 scripts/verify_public_cleanliness.py
```

---

## 📞 Architecture & Support Contacts

* **Chief Architect & Maintainer:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))
* **Project Contact & Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))
* **Primary Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)
* **Bug Tracker & Feature Requests:** [https://github.com/sumatrasys/ZUR-URU/issues](https://github.com/sumatrasys/ZUR-URU/issues)
* **Licensing Summary:** `Apache-2.0` (+ mandatory `NOTICE`) for `.zur` container spec, core crates, `uru-cli`, `uru-ffi`, and PDK; `GPL-3.0-or-later` for Official Desktop GUIs & `UruShellExt`; `CC-BY-4.0` for `DungBeetle26/`; Reserved Trademarks under `TRADEMARKS.md`.
