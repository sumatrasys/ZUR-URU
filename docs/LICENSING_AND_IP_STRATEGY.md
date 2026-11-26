# URU & .ZUR: Licensing, Attribution & Trademark Architecture

**Document Standard:** Production Release Specification  
**Version:** 3.0.0 (Open Platform + Trademark Shield)  
**Effective Date:** November 2026  
**Scope:** URU Archiving Utility (`URU Utility/`), ZUR Container Specification (`ZUR Format/`), Plugin SDK (`pdk/`), Desktop GUIs (`platforms/`), and Benchmarks (`DungBeetle26/`)  
**Project Architect & Author:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Project Contact & Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
**Copyright:** © 2026 Saleesh — Sumatra Singularity.

---

## 1. Strategic Design: Simple, Adoptable, Credited & Protected

The URU/ZUR ecosystem is structured to satisfy three core goals with minimal legal overhead and zero contributor friction:

1. **Maximum Global Adoption (`Apache-2.0`):** Every foundational component—`.zur` container specification, `zur-core`, `libzur-minimal` (C99 reader), core Rust engine crates, `uru-cli`, `uru-ffi` C-ABI, Python bindings, and `pdk/`—is licensed under **`Apache-2.0`**. Enterprises, OS vendors, `crates.io` consumers, and commercial or open-source GUI builders can integrate them without copyleft barriers or commercial negotiations.
2. **Guaranteed Attribution (`Apache-2.0` + `NOTICE`):** Unlike MIT, `Apache-2.0` cannot be stripped of attribution: Section 4(d) legally obligates every distributor (including closed-source commercial vendors) to preserve [`NOTICE`](../NOTICE) crediting **Saleesh** and **Sumatra Singularity**, while Section 4(b) requires modified files to carry prominent notices of change, and Section 3 provides an express patent grant with retaliation protection.
3. **Anti-Clone & Reputation Shield (`GPL-3.0-or-later` GUIs + `TRADEMARKS.md`):**
   - **Official GUIs (`GPL-3.0-or-later`):** Official desktop frontends (`uru-gui-linux`, `uru-gui-macos`, `platforms/windows/Uru.App`) and `platforms/windows/Uru.ShellExt` are licensed under **GPL-3.0-or-later** (effectively `GPL-3.0-only` when compiled with Slint), preventing proprietary rebranded UI clones while linking cleanly over `Apache-2.0` core crates.
   - **Reserved Brand Identity ([`TRADEMARKS.md`](../TRADEMARKS.md)):** Modified or unverified forks must rename their product and binaries and remove official **URU / Sumatra Singularity** logos so substandard replicas never tarnish our reputation.

```
┌────────────────────────────────────────────────────────────────────────┐
│            LAYER 1: OPEN PLATFORM, FORMAT, CORE, CLI & PDK             │
│   ZUR Format (spec/zur-core/libzur-minimal) • uru-core • uru-cli •     │
│        uru-ffi • uru-app-state • pdk/ • Python bindings • scripts/     │
│                  License: Apache-2.0 (+ NOTICE §4(d))                  │
│                                                                        │
│ • Zero-friction OS, crates.io, commercial & open-source adoption.      │
│ • Mandatory NOTICE attribution retained in all binary & source dists.  │
│ • Express contributor patent grant & retaliation shield (§3).          │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
                  Compiles / Links Cleanly Into (1-Way Compatible)
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│         LAYER 2: OFFICIAL DESKTOP GUIs & WINDOWS SHELL EXTENSION       │
│        uru-gui-linux • uru-gui-macos • Uru.App • UruShellExt           │
│       License: GPL-3.0-or-later (Slint binaries: GPL-3.0-only)         │
│                                                                        │
│ • Aligns natively with Slint 1.18 GPL-3.0-only open-source terms.      │
│ • Blocks proprietary logo-swapped clones of the flagship desktop UI.   │
└────────────────────────────────────────────────────────────────────────┘
         ▲                                                   ▲
         │                                                   │
┌────────┴───────────────────────────┐   ┌───────────────────┴───────────┐
│   BENCHMARK CORPUS (DungBeetle26)  │   │  TRADEMARK & QUALITY SHIELD   │
│         License: CC-BY-4.0         │   │     Policy: TRADEMARKS.md     │
│ • Mandatory academic citation and  │   │ • "URU", "ZUR" (brand), &     │
│   verified open-data provenance.   │   │   logos reserved cleanly.     │
└────────────────────────────────────┘   └───────────────────────────────┘
```

---

## 2. Component-by-Component License Matrix

| Component / Path | License | Strategic & Technical Role |
| :--- | :--- | :--- |
| **`ZUR Format/`** (`zur-spec`, `zur-core`, `libzur-minimal`, `docs/ZUR_CONTAINER_SPECIFICATION.md`) | **Apache-2.0** + `NOTICE` | Open format specification, C99 streaming reader, and Rust serializer with §3 patent grant. |
| **`URU Utility/` Core, CLI & Libraries** (`uru-core`, `uru-codec`, `uru-crypto`, `uru-hardware`, `uru-policy`, `uru-pronom`, `uru-manifest`, `uru-vfs`, `uru-plugin-abi`, `uru-ffi`, `uru-sfx`, `uru-cli`, `uru-app-state`) | **Apache-2.0** + `NOTICE` | High-throughput engine, C-ABI shared libraries (`uru.dll` / `liburu.so`), CLI binary, and bindings ready for unrestricted adoption. |
| **`pdk/` & Bindings** (`include/uru_plugin.h`, `uru-pdk`, plugins, templates, `bindings/python/`) | **Apache-2.0** + `NOTICE` | Permits both open-source and proprietary hardware-accelerator / vertical-codec plugins. |
| **Desktop GUIs & Shell Extension** (`uru-gui-linux`, `uru-gui-macos`, `platforms/windows/Uru.App`, `platforms/windows/Uru.ShellExt`) | **GPL-3.0-or-later** | Native Slint (`GPL-3.0-only` compatible) & Windows WPF flagship frontends; blocks closed-source UI rebranding. |
| **`DungBeetle26/` Benchmark Corpus** | **CC-BY-4.0** (data) / **Apache-2.0** (scripts) | Standardized compression & telemetry corpus ensuring academic citation and open reproducibility. |
| **Brand Marks & Names** (`"URU"`, `"ZUR"`, `"Sumatra Singularity"`, official icons/logos) | **Reserved Trademarks** ([`TRADEMARKS.md`](../TRADEMARKS.md)) | Prevents misleading or substandard modified builds from posing as official URU software. |

---

## 3. Dependency & Contribution Hygiene

1. **Zero-Friction Contributions (Inbound = Outbound):** External pull requests require no Contributor License Agreement (CLA)—contributions naturally enter under each component's target license (`Apache-2.0` for format/core/CLI/PDK, `GPL-3.0-or-later` for GUIs, `CC-BY-4.0` for benchmarks).
2. **Dependency Hygiene (`deny.toml`):** `URU Utility/Cargo.lock` core dependencies remain strictly permissive (`MIT`, `Apache-2.0`, `BSD-2/3-Clause`, `Zlib`, `Unicode-3.0`, `CC0-1.0`). Copyleft GUI dependencies are isolated strictly to `uru-gui-linux` and `uru-gui-macos` (`slint 1.18`).
3. **Human Architectural Provenance & AI Transparency:** System architecture, specifications, empirical evaluation harnesses, and curated datasets are human-directed and audited by Saleesh (`Sumatra Singularity`), with explicit Generative AI disclosures included in academic manuscripts.
4. **Funding Eligibility:** `Apache-2.0`, `GPL-3.0-or-later`, and `CC-BY-4.0` are 100% OSI / FSF / CC approved and satisfy open-source grant frameworks (NLnet NGI Zero, FLOSS/fund, JOSS).
