# URU & .ZUR: Strategic Licensing & Intellectual Property Plan
## Dual-Track Open-Source & Commercial Asset Monetization Architecture

**Document Version:** 1.0.0  
**Effective Date:** 2026-10-14  
**Scope:** URU Utility (`URU Utility/`) & .zur Format (`ZUR Format/`)  
**Status:** Canonical IP & Licensing Policy  
**Project Architect & Contact:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  

---

## 1. Executive Strategy: The Dual-Track Framework

This licensing architecture is engineered to achieve **maximum developer and ecosystem adoption today as open source**, while preserving **100% legal authority to execute a future commercial acquisition, asset sale, or enterprise dual-licensing transition**.

```
                           PROJECT INITIATION
                                   │
                                   ▼
             ┌───────────────────────────────────────────┐
             │       Open Source with Unified IP         │
             │   • Dual MIT / Apache-2.0 Core            │
             │   • Mandatory CLA for all PRs             │
             │   • Zero Copyleft Dependencies            │
             │   • Strict Modular Crate Boundaries       │
             └─────────────────────┬─────────────────────┘
                                   │
                 ┌─────────────────┴─────────────────┐
                 ▼                                   ▼
         [POSSIBILITY 1]                     [POSSIBILITY 2]
     Permanent Open Source               Asset Sale / Acquisition
  • Foundation governance              • Whole project acquisition
  • Open-core monetization             • Component IP carve-outs
  • Commercial support & SaaS          • Proprietary re-licensing
```

### 1.1 The M&A "Open Source Trap" and How We Avoid It
In typical open-source projects, every contributor retains copyright over their pull requests. After receiving code from 50+ contributors, **the founders no longer own the codebase**. If an acquirer arrives to buy the project or its components, the deal collapses during M&A technical due diligence because:
1. The company cannot legally relicense past code without unanimous written consent from every contributor.
2. Unvetted third-party code introduces unknown patent or copyleft exposure.

**Our Core Defense:** URU and .zur will be released as open source, but with **Unified Copyright Ownership** secured through a binding **Contributor License Agreement (CLA)** and modular architectural decoupling.

---

## 2. Component-by-Component Licensing Matrix

To maximize adoption while protecting commercial value, the codebase is partitioned into three distinct legal tiers:

```
┌────────────────────────────────────────────────────────────────────────┐
│ TIER 1: THE OPEN STANDARD (.zur Specification & libzur-minimal)       │
│ License: CC0 1.0 (Public Domain) / Apache-2.0 / MIT Dual               │
│ Goal: Zero adoption friction; upstreamed into libarchive & OS kernels   │
├────────────────────────────────────────────────────────────────────────┤
│ TIER 2: THE HIGH-PERFORMANCE CORE (uru-core, uru-codec, uru-crypto)   │
│ License: Apache-2.0 / MIT Dual with Mandatory CLA                      │
│ Goal: Maximum developer reach, reproducible builds, full IP ownership │
├────────────────────────────────────────────────────────────────────────┤
│ TIER 3: ENTERPRISE & SILICON MODULES (Ghost-Mount VFS, CUDA, AI)      │
│ License: Commercial Dual-License / Modular Capability Packs (.npack)   │
│ Goal: Clean carve-outs for high-margin acquisition or sale            │
└────────────────────────────────────────────────────────────────────────┘
```

### Detailed Crate Breakdown

| Component / Crate | Directory | Target License | Commercial / Acquisition Significance |
| :--- | :--- | :--- | :--- |
| **`.zur` Binary Spec** | `ZUR Format/spec` | **CC0 1.0 / Apache-2.0** | Non-negotiable open standard. Irrevocably patent-free to drive IETF RFC standardization. |
| **`libzur-minimal`** | `ZUR Format/libzur-minimal` | **BSD-2-Clause / MIT** | Ultra-permissive C99 stub for inclusion in `libarchive` and host OS kernels. |
| **`uru-core` & CLI** | `crates/uru-core`, `uru-cli`| **Apache-2.0 / MIT (w/ CLA)** | High-throughput systems archiver. 100% owned by project entity. |
| **`uru-codec`** | `crates/uru-codec` | **Apache-2.0 / MIT (w/ CLA)** | Codec trait abstraction engine. |
| **`uru-vfs` (Ghost-Mount)** | `crates/uru-vfs` | **Commercial Dual-License** | High-value virtual filesystem mounting (FUSE/WinFsp). Prime target for cloud/enterprise acquisition. |
| **`pack-accel-cuda`** | `plugins/pack-accel-cuda` | **Proprietary / Dual** | GPU deduplication and password recovery. Carve-out candidate for storage vendors. |
| **`pack-accel-qat`** | `plugins/pack-accel-qat` | **Proprietary / Dual** | Enterprise datacenter PCIe offloading. |
| **`pack-ai-neural`** | `plugins/pack-ai-neural` | **Proprietary / Dual** | Quantized INT8 neural inpainting and semantic vector search models. |

---

## 3. Contributor License Agreement (CLA) Architecture

### 3.1 The Rule of Contributions
Any external contribution (code, documentation, or optimizations) submitted via GitHub Pull Requests requires the contributor to digitally sign the **URU Project Contributor License Agreement (URU-CLA)** before the PR can be merged.

### 3.2 What the CLA Secures
The CLA grants the Project Entity (the Founder / Operating Entity):
1. **Perpetual, Worldwide, Irrevocable Rights:** An unrestricted license to use, modify, distribute, and sublicense the contribution.
2. **Relicensing & Commercial Assignment Authority:** The explicit right to relicense, dual-license, or assign the contribution as part of a proprietary software product, commercial asset sale, or company acquisition without requiring future consent or paying royalties.
3. **Patent Grant & Non-Assertion:** The contributor explicitly grants a royalty-free patent license for any patent claims embodied in their contribution and covenants not to assert patent claims against the project or its successors.

### 3.3 Automated CI Enforcement
* Integrated via a GitHub Actions bot (e.g., `cla-assistant` or a custom GitHub App).
* Merges are blocked unless all commit authors have a verified cryptographic or authenticated CLA signature on file.

---

## 4. Anti-Contamination & Dependency Hygiene

To ensure clean-room intellectual property that passes any M&A due diligence audit:

### 4.1 Strict Dependency Whitelist
Every third-party crate in `Cargo.toml` must be strictly vetted. Only the following permissive licenses are permitted in the build tree:
* **Allowed:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `Zlib`, `ISC`.
* **Strictly Prohibited:** `GPL-2.0`, `GPL-3.0`, `AGPL-3.0`, `LGPL-2.1`, `LGPL-3.0`, `SSPL`, `EUPL`, `CPAL`.

### 4.2 Automated Licensing Gatekeeper (`cargo-deny`)
The CI matrix includes an automated license auditing step that fails the build if an unapproved license enters the dependency tree:
```toml
# .deny.toml
[licenses]
allow = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "CC0-1.0",
    "Zlib",
]
confidence-threshold = 0.92
copyleft = "deny"
```

### 4.3 Clean-Room Implementation Rules
* **No Direct Copying:** Code must never be copied from 7-Zip, WinRAR, UnRAR, or GNU tar. All parsers and format logic are written clean-room in safe Rust.
* **The RAR Boundary:** The core binary contains zero lines of RAR extraction code. RAR support exists solely as an optional, isolated dynamic plugin (`pack-rar`) loaded via C-ABI, completely insulating the main product from UnRAR source restrictions.

---

## 5. Future Monetization & Acquisition Execution Playbook

### 5.1 Scenario A: Project Continues 100% Open Source
If the project remains open-source indefinitely:
* **Community Growth:** The project gains massive trust due to its open governance, becoming the default systems archiver on Linux, macOS, and Windows.
* **Commercial Support & Dual Licensing:** Revenue is generated through enterprise support contracts, managed cloud hydration endpoints, and dual-licensing the high-performance modules to proprietary storage appliances (NetApp, Pure Storage, AWS).
* **Foundation Endowment:** Governance can transition to the Linux Foundation or Apache Software Foundation while retaining trademark ownership.

### 5.2 Scenario B: Sale of the Entire Project (Full M&A)
If a tech giant (e.g., Microsoft, Apple, Cloudflare, Datadog, Google) offers to acquire URU and .zur:
* **Clean Chain-of-Title:** Because 100% of the codebase was written by the founders or covered by the URU-CLA, the acquirer acquires **100% unencumbered intellectual property**.
* **Proprietary Transition:** The acquirer has the full legal right to close future releases, bundle URU directly into proprietary operating systems (e.g., Windows 12 Explorer or macOS Finder), or integrate it into proprietary cloud pipelines without legal challenge.
* **Complete Asset Package:** The asset sale encompasses:
  1. All source code repositories and commit histories.
  2. The registered trademarks: **"URU"**, **".zur"**, and associated logos.
  3. Domain names (`uru.dev`, `zur.format`, etc.).
  4. The patent portfolio and defensive publications.

### 5.3 Scenario C: Sale of Specific Components (Asset Carve-Out)
If an interested buyer wants only a specific breakthrough subsystem:
* **The Ghost-Mount Engine (`uru-vfs`):** Can be carved out and sold exclusively to a cloud storage provider (e.g., AWS S3 or Dropbox) for instantaneous remote archive browsing.
* **The Tensor Codec (`FLOAT_SPLIT`):** Can be licensed or sold to an AI infrastructure company (e.g., NVIDIA or Hugging Face) for accelerating model weight transfers.
* **Clean Decoupling:** Because URU is structured into isolated crates behind the `CompressionEngine` and `UruPluginInterface` C-ABI, individual sub-crates can be surgically assigned to an acquirer while the rest of the project continues operating.

---

## 6. Official Contributor License Agreement (Template)

```text
URU PROJECT INDIVIDUAL CONTRIBUTOR LICENSE AGREEMENT (URU-CLA)

Thank you for your interest in contributing to the URU Utility and .zur Format 
projects ("The Project").

In order to clarify the intellectual property license granted with contributions,
the Project Entity requires that you accept this Contributor License Agreement 
("Agreement") before your contributions can be merged into Project repositories.

1. Definitions:
   "Contribution" means any original work of authorship, including code, 
   documentation, or bug fixes, submitted by You to the Project.
   "You" means the individual or legal entity entering into this Agreement.

2. Grant of Copyright License:
   You hereby grant to the Project Entity and its successors and assigns a 
   perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable, 
   sublicensable and transferable copyright license to reproduce, prepare derivative 
   works of, publicly display, publicly perform, sublicense, distribute, and sell 
   Your Contributions and such derivative works.

3. Grant of Patent License:
   You hereby grant to the Project Entity and its successors and assigns a 
   perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable 
   patent license to make, have made, use, offer to sell, sell, import, and 
   otherwise transfer the Work, where such license applies only to those patent 
   claims licensable by You that are necessarily infringed by Your Contribution(s).

4. Commercial & Relicensing Rights:
   You acknowledge and agree that the Project Entity has the explicit right to 
   relicense, dual-license, or assign the Project (including Your Contributions) 
   under any terms, including proprietary or closed-source commercial licenses, 
   as part of a company asset sale, merger, or commercial offering, without any 
   obligation to notify You or provide compensation.

5. Original Authorship & Representation:
   You represent that each of Your Contributions is entirely Your original 
   creation and that You are legally entitled to grant the above licenses.
```

---

## 7. Action Items for Immediate Implementation

1. **Commit this IP Plan:** Save as canonical reference in [`docs/LICENSING_AND_IP_STRATEGY.md`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/LICENSING_AND_IP_STRATEGY.md).
2. **Add License Files:**
   * Place `LICENSE-MIT` and `LICENSE-APACHE` in `URU Utility/` and `ZUR Format/`.
   * Add `COPYRIGHT` file declaring ownership by the Project Founders / Entity.
3. **Configure CI License Auditing:** Add `cargo-deny` with copyleft rejection to the Phase 0 GitHub Actions CI workflow.
4. **Deploy Automated CLA Bot:** Activate the CLA bot on the GitHub repository prior to opening public pull requests.
