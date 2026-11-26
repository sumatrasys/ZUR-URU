# URU / ZUR: Third-Party Ecosystem & GUI Integration Guide
**Sumatra Singularity**  
*Project Architect: Saleesh (https://github.com/saleesh4u)*  
*Repository: https://github.com/sumatrasys/ZUR-URU*  

---

## 1. Architectural Philosophy: The Decoupled Model

Sumatra Singularity is dedicated to core systems research: **algorithms, mathematical models, the `.ZUR` container specification, SIMD vectorization, and the native Rust engine**.

We intentionally separate the core archiving engine from presentation layers. We warmly welcome and actively encourage external developers, open-source projects, indie creators, and commercial software vendors to:
- Build modern, beautiful, and specialized graphical user interfaces (WinUI 3, Qt, SwiftUI, Electron, Flutter, Web).
- Build platform-specific shell extensions, context menus, and file manager plugins.
- Bundle the URU engine into backup appliances, game launchers, cloud storage clients, or enterprise pipelines.

```
┌────────────────────────────────────────────────────────────────────────┐
│                   THIRD-PARTY & COMMUNITY ECOSYSTEM                    │
├──────────────────┬──────────────────┬──────────────────────────────────┤
│ Modern WinUI GUI │ macOS Native App │ Enterprise Cloud Backup Suite    │
│ (Developer A)    │ (Developer B)    │ (Vendor C)                       │
└─────────┬────────┴─────────┬────────┴─────────────────┬────────────────┘
          │                  │                          │
          ▼                  ▼                          ▼
┌────────────────────────────────────────────────────────────────────────┐
│               STABLE C-ABI / NATIVE ENGINE INTEGRATION                 │
│                 (uru.dll • liburu.so • liburu.dylib)                   │
├────────────────────────────────────────────────────────────────────────┤
│ • Strict C-ABI: uru_api.h           • Zero GUI Dependencies            │
│ • Streaming Progress Callbacks      • Cancellation & Error Channels    │
│ • Thread-Safe Context Handles       • Hardware Accelerated Pipelines   │
└─────────────────────────────────┬──────────────────────────────────────┘
                                  │
                                  ▼
┌────────────────────────────────────────────────────────────────────────┐
│             SUMATRA SINGULARITY (Core Algorithms & R&D)                │
├────────────────────────────────────────────────────────────────────────┤
│ • .ZUR Container Specification      • FastCDC & Similarity Resemblance │
│ • BLAKE3 Merkle Tree Verification   • Reed-Solomon RS-FEC Self-Healing │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Licensing & Commercial Bundling Rights

The core archiving engine (`liburu` / `uru-core`), CLI (`uru`), PDK (`pdk/`), and `.ZUR` container specification & readers (`ZUR Format/`) are distributed under the **Apache License, Version 2.0 (`Apache-2.0`)**, with mandatory attribution under [`NOTICE`](../NOTICE).

### What Third Parties CAN Freely Do:
1. **Unrestricted Linking & Embedding**:  
   You may dynamically or statically link to `uru-core`, `zur-core`, `libzur-minimal`, `uru.dll`, `liburu.so`, or `liburu.dylib`, or invoke `uru` CLI directly from any language (C#, Swift, C++, Go, Python, Rust, Java). **Your application, GUI, plugins, or bundled solution remains 100% under your own license—including proprietary, commercial, or open-source licenses.**
2. **Commercial Distribution**:  
   You may sell your GUI, bundle URU libraries or CLI inside commercial enterprise software, or distribute it as part of a paid product suite—provided you retain the copyright notices and reproduce [`NOTICE`](../NOTICE) (Apache-2.0 §4(d)).
3. **Royalty-Free Usage & Patent Protection**:  
   Zero licensing fees or vendor contracts are required, and Apache-2.0 §3 provides an express contributor patent grant.

### What Third Parties CANNOT Do:
1. **Do Not Strip Attribution or Hide Modifications**:  
   You must keep the [`NOTICE`](../NOTICE) attribution file intact in distributions (Apache-2.0 §4(d)) and mark modified source files (§4(b)).
2. **Respect Reserved Trademarks (`TRADEMARKS.md`)**:  
   Modified or third-party builds must not use **"URU"**, **"Sumatra Singularity"**, or official URU logos as their product name/brand (see [`TRADEMARKS.md`](../TRADEMARKS.md)), nor break `.zur` wire-format semantics while claiming `.zur` compatibility.
3. **Official Desktop GUIs Are Separate (`GPL-3.0-or-later`)**:  
   Building your own GUI over `liburu`/`uru` uses `Apache-2.0`, whereas redistributing modified source/binaries of URU's official desktop UI (`uru-gui-linux`, `uru-gui-macos`, `Uru.App`, `UruShellExt`) is governed by **GPL-3.0-or-later**.

---

## 3. The "Due Credit" Attribution Covenant

To foster an open, collaborative ecosystem while respecting intellectual attribution, all third-party software bundling or wrapping the URU engine must adhere to the following simple Attribution Covenant:

### In Your Application's "About" Screen or Credits:
Display clear attribution honoring the architects of the core engine:
> *"Compression & Archiving Subsystem Powered by URU™ & .ZUR™ — A Product of Sumatra Singularity (Project Architect: Saleesh, https://github.com/sumatrasys/ZUR-URU)."*

### In Command-Line Tools or Technical Documentation:
Include the project repository link (`https://github.com/sumatrasys/ZUR-URU`) in your documentation or `--version` diagnostic output.

---

## 4. Technical Integration: The Native C-ABI

Third-party applications communicate with the engine through a clean, portable C-ABI:

### Headers and Libraries
- **Windows**: `uru.dll` + `uru.lib` (x86_64, ARM64)
- **Linux**: `liburu.so` (x86_64, aarch64)
- **macOS**: `liburu.dylib` (Apple Silicon, Intel)

### Core Interface Highlights (`uru_api.h`)
```c
// Initialize an archiving session
uru_session_t* uru_session_create(const uru_options_t* options);

// Register streaming progress and event callbacks
void uru_set_progress_callback(uru_session_t* session, uru_progress_fn callback, void* user_data);

// Execute container operations
uru_result_t uru_archive_create(uru_session_t* session, const char* archive_path, const char** files, size_t count);
uru_result_t uru_archive_extract(uru_session_t* session, const char* archive_path, const char* destination);
uru_result_t uru_archive_test(uru_session_t* session, const char* archive_path);

// Free session memory
void uru_session_free(uru_session_t* session);
```

### Event Streaming & UI Responsiveness
The engine handles disk I/O, SIMD vectorization, deduplication, and RS-FEC encoding on background worker threads. It continuously invokes the registered `uru_progress_fn` callback with:
- Current file being processed
- Bytes processed vs. total stream bytes
- Real-time compression ratio
- Active SIMD lane utilization and hardware metrics
- Non-blocking cooperative cancellation via `uru_cancel(session)`

---

## 5. Community Governance & Peer Verification (No Legal Certification Liabilities)

To maintain operational agility and avoid legal liability:
- **Sumatra Singularity DOES NOT provide paid, commercial, or official certifications.** We do not act as an audit agency, insurance provider, or legal warrantor for third-party software.
- All code and libraries are provided strictly on an **"AS IS"** basis, without warranties of any kind, as defined in our open-source licenses.
- **Community-Driven Verification**: Compatibility is verified openly by the community. Sumatra Singularity provides an open, automated test harness:
  - Third-party GUI authors run `scripts/verify_compatibility_harness.py` in their own continuous integration (GitHub Actions) pipelines.
  - Passing 100% of the test suite is transparent, public proof of compatibility.
  - The community independently curates and showcases verified frontends in the public community registry.

---

*Copyright © 2026 Saleesh & Sumatra Singularity. All rights reserved.*
