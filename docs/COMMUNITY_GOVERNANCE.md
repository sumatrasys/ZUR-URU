# URU / ZUR: Community Governance & Open Ecosystem Standard
**Sumatra Singularity • Keralam, India**  
*Project Architect: Saleesh (https://github.com/saleesh4u)*  
*Repository: https://github.com/sumatrasys/ZUR-URU*  

---

## 1. Principles of Community Governance

The URU archiving ecosystem operates on a model of **open community development and peer verification**:

1. **Focus on Open Innovation**: Sumatra Singularity concentrates 100% of its resources on algorithmic research, core engine performance, and container specification resilience.
2. **Freedom of Presentation**: Anyone is free to develop, brand, and distribute alternative frontends, GUIs, mobile applications, or cloud connectors for the URU engine without bureaucratic approval.
3. **No Centralized Certification Bureaucracy**: Sumatra Singularity does not act as a commercial certifying authority. Issuing formal certifications creates unnecessary legal liabilities, warranty entanglements, and administrative drag.
4. **Transparent Peer Verification**: Software quality, compliance, and user safety are validated collaboratively by the community through open automated test harnesses, public GitHub Actions CI/CD workflows, and community peer review.

---

## 2. Roles & Boundaries

| Domain | Sumatra Singularity Responsibility | Community & Third-Party Responsibility |
|---|---|---|
| **Core Algorithms & Formats** | 100% Owned & Maintained (Rust, C-ABI, SIMD, .ZUR specification). | Bug reporting, feature proposals, and academic benchmarks. |
| **Graphical User Interfaces** | Provides official **Reference Implementations** (Community Editions). | Builds, packages, maintains, and supports alternative GUIs. |
| **Compatibility Auditing** | Provides open-source automated test suites (`test_compatibility_harness.py`). | Runs test suites in their own CI pipelines to demonstrate compatibility. |
| **Support & Warranties** | Engine provided "AS IS" with standard open-source disclaimers. | Third-party vendors support their own users and bundled solutions. |

---

## 3. The Automated Compatibility Standard

Any developer building a GUI or application wrapping the URU engine can independently demonstrate compliance:

### Automated Test Harness
Run the official test suite against your distribution:
```bash
python3 scripts/verify_compatibility_harness.py --engine-path /path/to/uru.dll
```

### The 4 Pillars of Compliance:
1. **Container Integrity**: Creates standard `.ZUR` archives that decompress identically across all platforms (Windows, Linux, macOS) with matching BLAKE3 checksums.
2. **Metadata Fidelity**: Correctly preserves timestamps (mtime, atime, ctime), file permissions, symlinks, and directory structures.
3. **Error Recovery**: Transparently alerts users if an archive contains bitrot and activates Reed-Solomon RS-FEC self-healing.
4. **C-ABI Cleanliness**: Respects session allocations, error returns, and cooperative cancellation without process memory leaks.

---

## 4. Legal Disclaimers & Zero-Liability Covenant

To protect the ongoing open-source research and development of Sumatra Singularity:

- **Disclaimer of Warranty**:  
  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
- **Limitation of Liability**:  
  IN NO EVENT SHALL SUMATRA SINGULARITY, SALEESH, OR ANY CONTRIBUTORS BE LIABLE FOR ANY CLAIM, DAMAGES, LOSS OF DATA, OR OTHER LIABILITY ARISING FROM THE USE OF THIRD-PARTY GUIS, PLUGINS, OR BUNDLED PRODUCTS.
- **Independent Branding**:  
  Third-party products must not present themselves as "Official Sumatra Singularity Products" unless authorized. They must clearly state that they are an independent application powered by the URU engine.

---

*Copyright © 2026 Saleesh & Sumatra Singularity, Keralam, India. All rights reserved.*
