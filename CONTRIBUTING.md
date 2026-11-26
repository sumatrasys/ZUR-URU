# Contributing to URU & ZUR

Thank you for your interest in contributing to **URU** and the **ZUR container ecosystem**! 

URU is an open-source, high-throughput systems archiving and storage project engineered in Rust, modern C99, C++, and .NET 10. We welcome contributions from systems programmers, security researchers, UI designers, and technical writers.

---

## 📜 Code of Conduct

We are committed to providing a welcoming, inclusive, and harassment-free environment for everyone. Please be respectful, constructive, and professional in all communications across GitHub issues, discussions, and pull requests.

---

## ⚖️ Licensing & Contribution Policy (Inbound = Outbound)

We require **no Contributor License Agreement (CLA)**. Contributions follow GitHub's **Inbound = Outbound** model:
- Contributions to the `.zur` specification, `ZUR Format/`, core `URU Utility/` crates (`uru-core`, `uru-cli`, `uru-ffi`, etc.), `pdk/`, and scripts are submitted under **Apache License 2.0** (with [`NOTICE`](NOTICE) attribution).
- Contributions to official Desktop GUIs (`uru-gui-linux`, `uru-gui-macos`, `platforms/windows/Uru.App`) and `platforms/windows/Uru.ShellExt` are submitted under **GNU GPL-3.0-or-later**.
- Contributions to `DungBeetle26/` benchmark datasets are submitted under **CC-BY-4.0**.
- All branding and product names remain governed by [`TRADEMARKS.md`](TRADEMARKS.md).

---

## 🛠️ Development Environment & Toolchain Prerequisites

Before working on the codebase, ensure you have the following tools installed:

### 1. Rust Toolchain (Core Systems & ZUR Format)
* **Rust:** Version `1.80.0` or newer (stable channel).
* **Components:** `rustfmt`, `clippy`.
* **Cross-Compilation:** `cargo-xwin` (for compiling Windows MSVC binaries from Linux/WSL).
  ```bash
  rustup default stable
  rustup component add rustfmt clippy
  rustup target add x86_64-pc-windows-msvc x86_64-unknown-linux-gnu
  cargo install cargo-xwin
  ```

### 2. .NET 10 SDK (Windows Desktop Application)
* **SDK:** .NET 10 SDK (or .NET 9 LTS).
* **Workload:** `dotnet workload install wpf` (on Windows).

### 3. C/C++ Toolchain (Shell Extension & C99 Minimal Reader)
* **Linux:** `gcc`, `clang`, `make`, `libarchive-dev`.
* **Windows / WSL:** `clang-cl`, `lld-link`, with MSVC runtime libraries (automatically mirrored via `xwin`).

### 4. Packaging & Installer Suite
* **Inno Setup:** Inno Setup 7.0+ (Installed at `/mnt/c/Program Files/Inno Setup 7/ISCC.exe` on Windows/WSL).
* **PowerShell:** Windows PowerShell 5.1+ or PowerShell Core 7+ (for Authenticode code signing).

---

## 🌿 Git Branching Strategy & Workflow

We adhere to a standard GitHub Flow model:

1. **`main` Branch:** Always production-ready, passing all CI checks, and deployable. Direct pushes to `main` are restricted.
2. **Feature & Bugfix Branches:** Branch off `main` with descriptive prefixes:
   * `feat/fastcdc-sparse-indexing`
   * `fix/shellext-dpi-bitmap`
   * `perf/simd-blake3-avx512`
   * `docs/update-handbook`

### Commit Message Guidelines (Conventional Commits)
All commit messages must follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <short summary>

[optional body explaining rationale]

[optional footer(s) like Closes #123]
```

**Allowed Types:**
* `feat`: A new user-facing feature or CLI subcommand.
* `fix`: A bug fix or crash resolution.
* `perf`: Code change that improves execution speed or memory footprint.
* `refactor`: Code change that neither fixes a bug nor adds a feature.
* `docs`: Documentation updates or additions.
* `test`: Adding missing tests or correcting existing tests.
* `chore`: Build scripts, CI workflow, or dependency bumps.

**Example:**
```
feat(zur-core): implement 17-bit mask for large FastCDC chunk boundaries

Increases deduplication sensitivity across sparse virtual machine images
by dynamically adjusting boundary detection above 48 KiB.

Closes #42
```

---

## 🎨 Code Style & Quality Standards

### 1. Rust (`URU Utility/`, `ZUR Format/`)
* **Formatting:** Format all code with `cargo fmt` before committing:
  ```bash
  cargo fmt --all -- --check
  ```
* **Lints:** Code must compile with zero warnings under Clippy:
  ```bash
  cargo clippy --workspace --all-targets -- -D warnings
  ```
* **Safety Invariants:** Avoid `unsafe` code unless strictly necessary for SIMD intrinsics or FFI bindings. Every `unsafe` block must include a `// SAFETY:` explanatory comment detailing pointer validity, alignment, and bounds guarantees.

### 2. C99 & C++ (`platforms/windows/Uru.ShellExt`, `libzur-minimal/`)
* **Standard:** Pure C99 for `libzur-minimal` (no C99 GNU extensions; must compile under `-std=c99 -pedantic -Wall -Wextra`).
* **C++:** C++17 for `Uru.ShellExt`.
* **Formatting:** Follow WebKit / LLVM style formatting. Indent with 4 spaces.

### 3. C# .NET 10 (`platforms/windows/Uru.App`)
* **Formatting:** Format via `dotnet format`:
  ```bash
  dotnet format platforms/windows/Uru.App/Uru.App.csproj
  ```
* **Architecture:** Adhere to MVVM separation. Do not place business logic or direct archive extraction inside XAML code-behind (`MainWindow.xaml.cs`); route through ViewModels or helper controllers.

---

## 🧪 Testing & Verification Requirements

Every pull request must pass the test suites across all affected crates:

```bash
# 1. Test URU Utility (10 Crates)
cd "URU Utility"
cargo test --workspace

# 2. Test ZUR Container Format Crates
cd "../ZUR Format"
cargo test --workspace

# 3. Verify C99 Zero-Heap Reader
cd "libzur-minimal"
gcc -std=c99 -Wall -Wextra -pedantic -Iinclude -c src/libzur.c -o /tmp/libzur.o

# 4. Verify Shell Extension Compilation
cd "../../platforms/windows/Uru.ShellExt"
# (Refer to build instructions in docs/WINDOWS_INTEGRATION_AND_INSTALLER.md)
```

### Writing New Tests
* **Security & Path Traversal:** When adding archive extraction logic, you **must** include a unit test verifying that malicious paths containing `../`, null bytes `\0`, or Windows Alternate Data Streams (`file:stream`) are blocked by `uru-policy`.
* **Erasure Coding & Bitrot:** When modifying `zur-core/erasure.rs`, include test cases simulating random multi-byte bit corruption to ensure Cauchy Reed-Solomon recovery succeeds.

---

## 🔒 Security Vulnerability Reporting

If you discover a security vulnerability (such as a path traversal exploit, memory corruption, or cryptographic flaw) in URU or the ZUR container, **please do not open a public GitHub issue**.

Direct security reports to the project maintainer via:
* **Contact:** [https://github.com/saleesh4u](https://github.com/saleesh4u)

Please provide detailed reproduction steps, sample malicious archive payloads if applicable, and system environment details. We will respond promptly, coordinate a patch, and credit your discovery in the security advisory.

---

## 🚀 Pull Request Checklist

Before submitting your PR, ensure:
- [ ] Code compiles cleanly without errors or warnings.
- [ ] `cargo fmt` and `cargo clippy` pass.
- [ ] New and existing tests pass (`cargo test --workspace`).
- [ ] Documentation has been updated (e.g., in `docs/DEVELOPER_HANDBOOK.md` or `docs/`).
- [ ] Commit messages follow the Conventional Commits specification.
- [ ] If changing the installer or shell extension, high-DPI scaling and silent execution have been verified.
