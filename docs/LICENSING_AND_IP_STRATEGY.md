# URU & .ZUR: Strategic Licensing & Intellectual Property Plan
## The Decoupled 3-Tier Open-Source, Academic Priority & Commercial Asset Strategy

**Document Standard:** Production Release Specification  
**Version:** 2.0.0 (Unified Decoupled Architecture)  
**Effective Date:** November 2026  
**Scope:** URU Archiving Utility (`URU Utility/`), ZUR Container Specification (`ZUR Format/`), and Associated Intellectual Property  
**Project Architect & Author:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Project Contact & Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
**Copyright:** (C) 2026 Saleesh. All rights reserved.

---

## 1. Executive Strategy: The Tripartite Balance

The central objective of the URU/ZUR project is to introduce revolutionary algorithms in data compression, deduplication, flash memory preservation, and self-healing storage, while securing:
1. **Universal Ecosystem Adoption:** Establishing `.zur` as a globally recognized, zero-friction container standard in host kernels, operating systems, and archive utilities.
2. **Ironclad Protection Against Corporate Exploitation:** Preventing cloud hyperscalers or commercial vendors from weaponizing the core deduplication and compression engine inside closed-source proprietary systems without contribution or compensation.
3. **Academic Priority & Sustainable Funding:** Establishing undeniable chronological priority for peer-reviewed papers and the upcoming technical book, while enabling grant funding (NLnet NGI Zero, FLOSS/fund) and corporate dual-licensing exceptions.

To resolve the inherent tension between universal adoption (which demands permissiveness) and IP protection (which demands copyleft), the project enforces a **Decoupled 3-Tier Licensing Architecture**:

```
┌────────────────────────────────────────────────────────────────────────┐
│                      TIER 1: THE FORMAT & READER                       │
│             .ZUR Container Specification & libzur-minimal              │
│                License: Apache License 2.0 / MIT Dual                  │
│                                                                        │
│ • Unrestricted integration for libarchive, tar, Linux/BSD kernels.     │
│ • Zero adoption barrier: any tool may freely read and inspect .zur.    │
│ • Express patent grant (Apache-2.0 §3) prevents patent land grabs.     │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
                                    │ Reads .zur Archives
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│                   TIER 2: THE HIGH-PERFORMANCE ENGINE                  │
│       URU Utility (VectorCDC, Cauchy RS Scrubbing, Codecs, GUI)        │
│             License: GNU General Public License v3.0 or later          │
│                    With Commercial Exception Retained                  │
│                                                                        │
│ • Strong copyleft: proprietary tools embedding uru must open-source    │
│   their own codebase under GPL-3.0.                                    │
│ • Revenue Trigger: Commercial entities pay licensing fees to buy out   │
│   of copyleft restrictions (Dual-Licensing model like MySQL & Qt).     │
│ • 100% compliant with NLnet NGI Zero Commons Fund & FLOSS/fund grants. │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
                                    │ Authored by Project Creator
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│                  TIER 3: BRAND, BOOK & KNOWLEDGE ASSETS                │
│             Trademarks ("URU", "ZUR") + Definitive Textbook            │
│                 License: Proprietary / All Rights Reserved             │
│                                                                        │
│ • Conformance and trademark policy prevents deceptive or diluted forks.│
│ • Monetization via academic textbooks, video masterclasses, and        │
│   specialized corporate R&D consulting ($150–$300+/hr).                │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Why Single-License Models Fail

### 2.1 The Permissive Failure Mode (Pure MIT / Apache-2.0 Everywhere)
Releasing the entire suite under a permissive license (MIT or Apache-2.0) is fatal for an independent inventor:
- **Corporate Enclosure:** Hyperscalers (e.g., AWS, Azure, Google Cloud) and proprietary backup vendors can ingest the SIMD VectorCDC deduplication and Reed-Solomon Cauchy scrubbing algorithms directly into closed-source enterprise appliances.
- **Zero Reciprocity:** They have no legal obligation to publish algorithmic improvements, bug fixes, or performance optimizations.
- **Economic Disintermediation:** The corporation monetizes the technology via high-margin SaaS subscriptions while the creator receives zero revenue, zero sponsorship, and negligible public attribution.

### 2.2 The Copyleft Failure Mode (Pure GPL-3.0 Everywhere)
Conversely, releasing the container specification and minimal reader under GPL-3.0 destroys adoption:
- **The Archive Paradox:** An archive format succeeds only if third-party software can unpack it without legal hazard. Operating system package managers, embedded firmware builders, and enterprise tools (e.g., Docker, `libarchive`, `7-Zip`, `WinRAR`) strictly forbid linking against GPL components in their core reading pipelines.
- **Extinction of the Format:** If extracting a `.zur` file contaminates an application with viral copyleft, developers will simply ignore `.zur` and remain on `.tar.zst` or `.7z`.

### 2.3 The Solution: Decoupled Licensing
By applying **Apache-2.0** to the reader and format specification, and **GPL-3.0** to the compression and deduplication engine, URU achieves the proven equilibrium popularized by **Zstandard** (BSD reader + GPL tools) and **Git** (permissive format + GPL engine).

---

## 3. Component-by-Component Legal Matrix

| Tier | Component / Subsystem | Repository Path | Target License | Legal & Strategic Function |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1** | **`.zur` Binary Container Specification** | `ZUR Format/crates/zur-spec`, `docs/ZUR_CONTAINER_SPECIFICATION.md` | **Apache-2.0 / MIT** | Public standard. Apache §3 patent grant prevents third-party patent ambushes. |
| **Tier 1** | **`libzur-minimal` (C99 Reader)** | `ZUR Format/libzur-minimal/` | **Apache-2.0 / MIT** | Zero-allocation standalone reader for `libarchive`, host OS kernels, and embedded platforms. |
| **Tier 2** | **`uru-cli` & Core Archiver** | `URU Utility/crates/uru-cli`, `crates/uru-core` | **GPL-3.0-or-later** | Full copyleft protection over multi-threaded archive generation and chunk indexing. |
| **Tier 2** | **`uru-codec` (VectorCDC & Compression)** | `URU Utility/crates/uru-codec` | **GPL-3.0-or-later** | Proprietary chunking and SIMD-accelerated deduplication algorithms. |
| **Tier 2** | **`uru-crypto` (PQ & AES-GCM)** | `URU Utility/crates/uru-crypto` | **GPL-3.0-or-later** | Post-quantum hybrid envelope encryption and key management. |
| **Tier 2** | **`uru-hardware` & Power Management** | `URU Utility/crates/uru-hardware` | **GPL-3.0-or-later** | Dynamic battery/AC CPU profiling and Flash-preservation DAG dispatch. |
| **Tier 2** | **`uru-vfs` (Ghost-Mount VFS)** | `URU Utility/crates/uru-vfs` | **GPL-3.0-or-later** | Virtual filesystem FUSE engine with selective demand-paging. |
| **Tier 2** | **Native Desktop GUIs (Linux/Win/Mac)** | `crates/uru-gui-linux`, `platforms/windows/Uru.App`, `crates/uru-gui-macos` | **GPL-3.0-or-later** | Advanced diagnostic visualization (Shannon entropy, forensic carving, scrubbing HUD). |
| **Tier 3** | **Brand Marks ("URU"™, "ZUR"™)** | Entire Project | **Proprietary** | Conformance and certification lever. Forbids deceptive modified distributions. |
| **Tier 3** | **Definitive Textbook & Monographs** | External Publications | **All Rights Reserved** | Academic and commercial textbook publishing (Leanpub / Amazon KDP / Academic Press). |

---

## 4. Legal Realities: AI Assistance, Provenance & Copyright Office Compliance

Recent guidance from the **United States Copyright Office (USCO)** and global IP jurisdictions directly impacts AI-assisted software engineering:

### 4.1 What Is and Is Not Copyrightable
1. **Raw AI Output:** Prompts provided to large language models do not constitute sufficient human control to vest copyright in raw generated output. An author cannot claim exclusive copyright over raw text or code produced solely by an AI model.
2. **Human Author Contributions:** Copyright law strictly protects:
   - The **architectural design and system specifications** authored by the human engineer.
   - The **creative selection, arrangement, coordination, and synthesis** of modules.
   - Hand-authored algorithms, custom test suites, mathematical formulations, and novel heuristic logic.
   - Comprehensive benchmark methodologies and empirical datasets.

### 4.2 The "Clean-Room" Fallacy
Prior drafts of the licensing dossier claimed "100% unencumbered, clean-room" status. Under legal scrutiny, this claim is indefensible without:
- An automated Software Bill of Materials (SBOM) and software provenance audit.
- Full verification of all third-party transitive dependencies (crates.io licenses).
- Retention of prompt interaction logs and commit histories demonstrating human architectural guidance.

### 4.3 Actionable IP Protection Protocol
1. **Retain Commit & Prompt Logs:** All git histories and architectural conversation transcripts must be archived to document human direction and system design decisions.
2. **Explicit Copyright Notice:** Every source file must contain:
   ```rust
   // Copyright (C) 2026 Saleesh. All rights reserved.
   // Licensed under the GNU General Public License v3.0 or later (GPL-3.0-or-later).
   ```
3. **Strict Contributor License Agreement (CLA):** If outside contributions are ever accepted, a binding CLA must assign full commercial licensing rights to the project author to preserve the commercial dual-licensing exception.

---

## 5. Non-Dilutive Funding & Monetization Pathways

The Decoupled 3-Tier model unlocks four distinct financial levers without surrendering project autonomy:

### 5.1 Non-Dilutive Grants (Zero Equity, 100% Open Source)
1. **NLnet NGI Zero Commons Fund:**
   - Provides initial grants up to **€50,000** for independent technologists developing open-source commons infrastructure.
   - Requires recognized OSI open-source licenses (GPL-3.0 and Apache-2.0 satisfy all eligibility criteria).
   - Application cycles run periodically throughout 2026.
2. **FLOSS/fund (Zerodha):**
   - Grants ranging from **$10,000 to $100,000** for impactful open-source foundational software.
   - Requires publishing a standard `funding.json` manifest in the repository root once public.

### 5.2 The Commercial Dual-Licensing Exception
Because the project author owns 100% of the copyright (with no unassigned outside contributors), the author holds the legal prerogative to license the engine under two parallel tracks:
- **Public Track (GPL-3.0):** Free for open-source projects, researchers, and individual developers.
- **Enterprise Track (Commercial License):** Corporations wishing to bundle `uru` inside closed-source backup appliances, proprietary cloud microservices, or commercial operating system tools purchase an **Enterprise Commercial License Exception**, granting them the legal right to bypass GPL-3.0 reciprocal copyleft obligations.

### 5.3 High-Yield Sponsorship Tiers
Generic donation buttons ("Buy Me a Coffee") yield negligible returns. When going public, GitHub Sponsors should be configured with concrete value-add tiers:
- **Individual / Student Tier ($10/month):** Academic backer badge, access to private development discussions.
- **Corporate Prioritization Tier ($250–$500/month):** Expedited bug resolution, direct quarterly technical advisory check-in.
- **Foundational Backer ($1,000+/month):** Prominent corporate logo placement on the README, official documentation portal, and website.

### 5.4 Content & Knowledge Monetization
- **The Definitive URU/ZUR Textbook:** Deep-dive theoretical and implementation manual covering modern content-defined chunking, $GF(2^8)$ Galois field erasure coding, and flash memory life extension. Distributed commercially via Leanpub and Amazon KDP ($40–$80).
- **Specialized Consulting:** Advisory services for enterprise storage engineering, data deduplication tuning, and custom container format integrations ($150–$300+/hr).

---

## 6. Academic Staging & Publication Roadmap

### 6.1 The JOSS Reality Check
Earlier roadmaps targeted the *Journal of Open Source Software (JOSS)*. Recent JOSS editorial governance updates specify:
- Projects developed in private are **not eligible** until they have accumulated at least **six months of public history**, including active releases, issues, and pull requests.
- Repositories made public immediately prior to submission are disqualified.
- Formal AI usage disclosures are mandatory.

### 6.2 Recommended Two-Phase Academic Strategy
```
PHASE 0: PRE-PUBLICATION RIGOR (CURRENT)
├── Freeze feature development; eliminate technical contradictions.
├── Consolidate empirical benchmarks (N >= 5 trials, real hardware counters).
├── Run dependency license and secrets audit.
└── Deposit reproducible benchmark corpus scripts on Zenodo.

PHASE 1: ACADEMIC PRIORITY (WEEKS 3–6)
├── Publish preprint to arXiv (Computer Science: Data Structures / Operating Systems).
├── Register artifact DOI on Zenodo.
├── Publish fresh GitHub repository with unified v0.4.2-beta1 license history.
└── Submit to ACM/IEEE storage workshops (e.g., FAST Workshop or SYSTOR).
```

---

## 7. Pre-Public Checklist

Before the repository is published or submitted to academic venues, the following steps must be completed:

- [x] Adopt Decoupled 3-Tier Licensing architecture in canonical documentation.
- [x] Add full `LICENSE-GPL` (GPLv3) and `LICENSE-APACHE` (Apache-2.0) to repository root.
- [x] Update root `LICENSE` file explaining component breakdown and commercial exception.
- [x] Update `CITATION.cff` with accurate version (`0.4.2-beta1`) and dual-license descriptor.
- [ ] Re-run multi-trial benchmarks ($N \ge 5$) on dedicated physical hardware to replace single-trial telemetry.
- [ ] Remove local filesystem paths (`/home/saleeshwsl2/...`) from public documentation and benchmark logs.
- [ ] Confirm no private cryptographic keys, personal access tokens, or sensitive credentials exist in git history.
- [ ] Register `funding.json` pointing to GitHub Sponsors and grant profiles.

---

*This document constitutes the official intellectual property, licensing, and commercial strategy for the URU Archiving Utility and ZUR Container Suite.*
