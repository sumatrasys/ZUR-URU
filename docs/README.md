# URU & ZUR Knowledge Center & Documentation Index

> **Universal aRchiving Utility (URU) & `.zur` High-Density Container Ecosystem**  
> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Canonical Portal:** [https://zur-uru.com](https://zur-uru.com)  

---

## 1. Overview & Single Source of Truth

This directory (`docs/`) serves as the **sole, canonical documentation center** for the entire URU and ZUR ecosystem. All architectural specifications, protocol designs, cryptographic proofs, developer manuals, web assets, and historical research dossiers reside exclusively in this directory.

```
docs/
├── README.md                              # This master documentation index
├── SYSTEMS_ARCHITECTURE.md               # Core multi-tiered systems architecture
├── ZUR_CONTAINER_SPECIFICATION.md         # .zur binary container format specification
├── CRYPTOGRAPHIC_SPECIFICATION.md         # BLAKE3, ML-KEM-1024, ChaCha20-Poly1305, Argon2id
├── DISTRIBUTED_COMPUTING_SPEC.md          # P2P mesh distribution, DHT & gossip protocol
├── DEVELOPER_HANDBOOK.md                  # Comprehensive developer & contributor manual
├── ECOSYSTEM_AND_INTEGRATION.md           # Ecosystem integrations & tooling interoperability
├── COMMUNITY_GOVERNANCE.md                # Open community governance & peer verification standard
├── RESEARCH_AND_DEVELOPMENT.md            # R&D endeavors, scientific pillars & sponsorship program
├── PLUGIN_DEVELOPMENT_GUIDE.md            # PDK v2 C-ABI and acceleration guide
├── INDUSTRY_PLUGIN_GUIDE.md               # Domain-specific vertical plugins (FinTech, DICOM, AI)
├── WINDOWS_INTEGRATION_AND_INSTALLER.md   # ShellExt, Sparse Package & Inno Setup
├── PROJECT_STATUS_AND_ROADMAP.md          # Development milestones & release timeline
├── LICENSING_AND_IP_STRATEGY.md           # Open platform (Apache-2.0 + NOTICE), GPL-3.0 GUIs & trademarks
├── PROJECT_CONTINUITY_AND_IP_DOSSIER.md   # Architectural continuity & IP ledger (git-ignored)
├── PATENT_AND_RESEARCH_SPECIFICATION.md   # Mathematical formulations & patent claims (git-ignored)
│
├── packaging/                             # UNIX / Linux distribution packaging templates
│   ├── liburu.pc                          # pkg-config definition for liburu C FFI engine
│   └── libzur.pc                          # pkg-config definition for standalone libzur reader
│
├── research_papers_and_benchmarks/        # Public reproducibility & container harness scripts
│   ├── REPRODUCIBILITY.md                 # Peer-review reproduction instructions
│   └── benchmarks/                        # Benchmark scripts, CSV/JSON results & Dockerfile.reproduce
│
├── archive/                               # Preserved historical research, manuals & reviews
│   ├── feedback/                          # Technical feedback, reviews & brainstorm notes
│   │   ├── Storage media life feedback.pdf
│   │   ├── URU Feedback.docx
│   │   ├── URU Feedback 2.docx
│   │   └── brainstorm_new_topics.md
│   ├── presentations/                     # Slide decks & executive showcases
│   │   └── URU_Executive_Showcase.pptx
│   ├── manuals/                           # Master historical reference bibles
│   │   ├── THE_URU_BIBLE.docx
│   │   └── RECENT_UPDATES.docx
│   └── historical_papers/                 # Early whitepapers & foundational drafts
│       ├── Academic Benchmarking And Reproducibility Plan.pdf
│       ├── Data Compression Corpus.pdf
│       ├── JOSS.pdf
│       ├── Research Paper.pdf
│       ├── Storage media life.pdf
│       ├── URU patent and Paper.pdf
│       └── URU_ZUR — Patent & Academic.md
│
└── [Web Portal & GitHub Pages Assets]
    ├── index.html                         # Offline/online landing page & visual feature showcase
    ├── CNAME                              # Custom domain mapping (zur-uru.com)
    ├── robots.txt                         # Search crawler directives
    ├── sitemap.xml                        # Search index sitemap
    ├── logo.png                           # Main URU high-resolution vector branding
    ├── sumatra_logo.png                   # Sumatra Singularity emblem
    ├── sumatra_banner.jpg                 # Documentation hero banner
    ├── version.json                       # Zero-rate-limit CDN version manifest for update checks
    └── GITHUB_PAGES_SETUP.md              # Deployment guide for GitHub Pages
```

---

## 2. Core Technical Specifications

| Document | Description | Target Audience |
| :--- | :--- | :--- |
| [**SYSTEMS_ARCHITECTURE.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/SYSTEMS_ARCHITECTURE.md) | In-depth breakdown of the decoupled two-tier container layout, FastCDC variable-length deduplication boundary, and discrete 4 MiB compression macro-blocks. | Systems Engineers, Core Developers |
| [**ZUR_CONTAINER_SPECIFICATION.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/ZUR_CONTAINER_SPECIFICATION.md) | Byte-level wire format specification for `.zur` archives, index headers, chunk descriptor tables, and Reed-Solomon parity stripes. | Implementers, File Format Auditors |
| [**CRYPTOGRAPHIC_SPECIFICATION.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/CRYPTOGRAPHIC_SPECIFICATION.md) | Cryptographic security design: Post-Quantum Kyber-1024 (ML-KEM), BLAKE3 tree-hashing, ChaCha20-Poly1305 AEAD, Argon2id key derivation, and blind deduplication. | Cryptographers, Security Auditors |
| [**DISTRIBUTED_COMPUTING_SPEC.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/DISTRIBUTED_COMPUTING_SPEC.md) | Peer-to-peer distribution protocol, consistent hashing DHT ring, epidemic gossip replication, and split-brain resolution. | Network & Cloud Architects |
| [**DEVELOPER_HANDBOOK.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/DEVELOPER_HANDBOOK.md) | End-to-end development guide: workspace structure, Cargo configurations, C-ABI bindings, CI/CD pipeline, and contributing rules. | Contributors, Maintainers |
| [**PLUGIN_DEVELOPMENT_GUIDE.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/PLUGIN_DEVELOPMENT_GUIDE.md) | Frozen C-ABI specification (`uru_plugin.h`), dynamic library discovery, and hardware acceleration integration (NVIDIA/AMD/Intel). | Plugin Authors, OEM Engineers |
| [**INDUSTRY_PLUGIN_GUIDE.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/INDUSTRY_PLUGIN_GUIDE.md) | Vertical industry application guide: quantitative finance tick compression, medical DICOM stream isolation, and AI checkpoint packing. | Enterprise Architects |
| [**WINDOWS_INTEGRATION_AND_INSTALLER.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/WINDOWS_INTEGRATION_AND_INSTALLER.md) | Windows Shell Extension (`IExplorerCommand`), MSIX/Appx sparse packages, Inno Setup modern installer, and .NET 10 WPF GUI integration. | Windows Engineers, Packagers |
| [**PROJECT_STATUS_AND_ROADMAP.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/PROJECT_STATUS_AND_ROADMAP.md) | Project status matrix, release milestones, beta test records, and future roadmap items. | All Stakeholders |
| [**LICENSING_AND_IP_STRATEGY.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/LICENSING_AND_IP_STRATEGY.md) | 2-layer licensing framework (`Apache-2.0` + `NOTICE` for Format/Core/CLI/PDK, `GPL-3.0-or-later` for Official GUIs, `CC-BY-4.0` benchmarks, `TRADEMARKS.md`). | Legal Counsel, Enterprise & OSS Users |
| [**PROJECT_CONTINUITY_AND_IP_DOSSIER.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/PROJECT_CONTINUITY_AND_IP_DOSSIER.md) | Master continuity dossier guaranteeing 100% intellectual continuity across AI contexts, developer transitions, and project milestones. | Leadership, Core Architects |
| [**PATENT_AND_RESEARCH_SPECIFICATION.md**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/PATENT_AND_RESEARCH_SPECIFICATION.md) | Comprehensive patent claims, mathematical formulations, algorithmic innovation ledger, and prior-art differentiation. | Patent Attorneys, Researchers |

---

## 3. Archival Dossiers & Historical Collections

The [`archive/`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/archive) folder houses internal and historical reference material preserved for continuity:
- **`archive/feedback/`**: Reviewer feedback dossiers (`Storage media life feedback.pdf`, `URU Feedback.docx`, `URU Feedback 2.docx`) and future technology brainstorms (`brainstorm_new_topics.md`).
- **`archive/presentations/`**: High-impact executive slide decks (`URU_Executive_Showcase.pptx`).
- **`archive/manuals/`**: Comprehensive foundational reference works (`THE_URU_BIBLE.docx`, `RECENT_UPDATES.docx`).
- **`archive/historical_papers/`**: Foundational whitepapers, early drafts, and patent brainstorming documents (`Data Compression Corpus.pdf`, `JOSS.pdf`, `Research Paper.pdf`, `Storage media life.pdf`, `URU patent and Paper.pdf`).

---

## 4. Academic Research Synergy

For peer-reviewed scientific manuscripts, empirical benchmark datasets, Pareto frontier analysis, and the containerized reproduction harness, refer directly to:
👉 [**Academic Research Repository**](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/Academic%20Research/README.md)
- **JOSS Software Paper:** `Academic Research/Papers/JOSS_URU_Software_Paper.md` (and DOCX/PDF)
- **USENIX FAST '27 Storage Triage Paper:** `Academic Research/Papers/FAST_Storage_Triage_Paper.md` (and DOCX/PDF)
- **IEEE DCC '27 AI Tensor Paper:** `Academic Research/Papers/DCC_AI_Tensor_Bitshuffle_Paper.md` (and DOCX/PDF)
- **Empirical Datasets & Telemetry:** `Academic Research/Benchmarks_And_Data/`
- **One-Click Research Bundle:** `Academic Research/uru_research_papers_and_benchmarks_v1.2.zur`
