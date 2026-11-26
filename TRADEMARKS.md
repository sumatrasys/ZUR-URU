# URU & ZUR Trademark & Brand Policy

**Owner / Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
**Canonical Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)

---

## 1. Purpose: Protecting Quality & Creator Reputation

URU and the `.ZUR` container format are open-source and open-standard so that anyone worldwide can adopt and build upon them. However, **open-source software licenses grant rights to code, not trademarks**.

This policy ensures that end users always know when they are running authentic, verified software released by **Saleesh / Sumatra Singularity**, and prevents modified, substandard, or malicious replicas from spoiling our reputation.

---

## 2. Reserved Marks

The following names, logos, and visual assets are reserved brand marks:
- The product name **"URU"** and **"Universal aRchiving Utility"** when used as an archiver application, CLI tool, or package name representing modified code.
- The organization name **"Sumatra Singularity"** and official emblems (`sumatra_logo.png`, `sumatra_banner.jpg`).
- Official URU icons and brand artwork (`logo.png`, `app.ico`, `uru.ico`, `zur.ico`, `uru_sfx.ico`).
- Claims such as *"Official URU Release"*, *"Certified by Sumatra Singularity"*, or *"Endorsed by Saleesh"*.

---

## 3. What You MAY Freely Do Without Asking

1. **Redistribute Unmodified Official Builds:** You may mirror or package unmodified official binaries whose SHA-256 checksums match the official releases at `https://github.com/sumatrasys/ZUR-URU/releases`.
2. **Adopt `.zur` Interoperability:** Any software may read, write, and describe itself as **"ZUR (`.zur`) format compatible"**—provided it accurately implements the [ZUR Container Specification](docs/ZUR_CONTAINER_SPECIFICATION.md) and passes [verify_compatibility_harness.py](scripts/verify_compatibility_harness.py).
3. **Truthful Technical Attribution ("Powered by"):** Third-party applications, plugins, and forks may faithfully state origin as required by `NOTICE`, e.g.:
   - *"Based on the URU Archiving Engine by Saleesh (Sumatra Singularity)"*
   - *"[Your App Name] — .zur compatible, powered by URU"*

---

## 4. What Forks & Modified Builds MUST Do

If you distribute a modified version, custom repackaging, or unofficial build of URU software:
1. **Rename the Product & Binaries:** Choose a distinct product name and executable name (e.g., *ExampleZip* instead of *URU*). Do not distribute modified builds named `uru`, `UruApp`, `UruSetup`, or `URU Suite`.
2. **Replace Official Logos & Icons:** Remove official URU and Sumatra Singularity logos, icons, and banners from your UI, installers, and store listings.
3. **Mark Modified Source Files:** Comply with Apache-2.0 Section 4(b) (or GPL-3.0 Section 5(a) for GUI code) by clearly noting your modifications and never implying official endorsement or warranty from Saleesh or Sumatra Singularity.

---

*For trademark permissions or ecosystem partnership inquiries, open an issue or contact via [https://github.com/sumatrasys](https://github.com/sumatrasys).*
