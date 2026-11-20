# GitHub Pages Deployment & Domain Setup Guide

**Project:** ZUR-URU Ecosystem  
**Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)  
**Live Showcase URL:** [https://sumatrasys.github.io/ZUR-URU/](https://sumatrasys.github.io/ZUR-URU/)

---

## 1. Quick-Start GitHub Pages Activation (Recommended)

When you publish the repository to GitHub, follow these quick steps to activate the interactive project landing page:

1. Navigate to your repository on GitHub:  
   `https://github.com/sumatrasys/ZUR-URU`
2. Click **Settings** (top navigation tab) ➔ **Pages** (in the left sidebar under *Code and automation*).
3. Under **Build and deployment**:
   - **Source**: Select `Deploy from a branch`.
   - **Branch**: Select `main`.
   - **Folder**: Select `/docs` (not `/root`).
   - Click **Save**.
4. Check **Enforce HTTPS** (recommended; GitHub automatically provisions a free Let's Encrypt TLS certificate).
5. Within 1 to 2 minutes, GitHub Actions will build and deploy the landing page. Your live interactive showcase will be accessible worldwide at:
   ```text
   https://sumatrasys.github.io/ZUR-URU/
   ```

---

## 2. Directory Architecture for GitHub Pages

The repository uses the standard GitHub Pages `/docs` directory layout:

| Path | Purpose |
| :--- | :--- |
| `docs/index.html` | High-fidelity, standalone, dark-mode interactive showcase with live in-browser terminal cockpit, benchmark comparison visualizers, interactive OS architecture detector, 3-stage cascading download picker, and direct download links. |
| `docs/version.json` | High-availability CDN endpoint serving latest suite release version, changelog, and download URLs for the URU update checking engine without rate limits. |
| `docs/logo.png` | OpenGraph, Twitter card, and favicon branding asset. |
| `docs/robots.txt` | Search engine indexing rules permitting full crawling. |
| `docs/sitemap.xml` | XML sitemap configured for Google and Bing search indexation. |
| `docs/CNAME.custom-domain.example` | Template file for configuring a custom domain when purchased. |

---

## 3. Future Custom Domain Setup (`zur-uru.com`)

Once you register your custom domain (e.g. `zur-uru.com`), you can bind it to GitHub Pages in 3 steps:

### Step 3.1: Configure DNS Records at Domain Registrar
At your DNS registrar (Cloudflare, Namecheap, Google Domains / Squarespace, GoDaddy, etc.), create:

- **Apex Domain (`zur-uru.com`)** — 4 A Records pointing to GitHub Pages IP addresses:
  ```text
  185.199.108.153
  185.199.109.153
  185.199.110.153
  185.199.111.153
  ```
- **Subdomain (`www.zur-uru.com`)** — 1 CNAME Record:
  ```text
  CNAME   www   sumatrasys.github.io.
  ```

### Step 3.2: Activate CNAME in Repository
Rename the template to `CNAME`:
```bash
mv docs/CNAME.custom-domain.example docs/CNAME
git add docs/CNAME
git commit -m "chore(pages): enable custom domain CNAME"
```

### Step 3.3: Verify in GitHub Repository Settings
1. Go to **Settings** ➔ **Pages**.
2. Under **Custom domain**, enter: `zur-uru.com` and click **Save**.
3. Check **Enforce HTTPS**. GitHub will automatically verify DNS resolution and issue an SSL/TLS certificate.

