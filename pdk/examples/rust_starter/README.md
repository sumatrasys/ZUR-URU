# URU Rust Plugin Starter

This starter demonstrates how to write a zero-dependency native dynamic library plugin (`.dll` on Windows, `.so` on Linux) in Rust conforming to URU's frozen C-ABI contract.

## Building

```bash
cargo build --release
```

The output dynamic library will be located in `target/release/liburu_sample_rust_plugin.so` (Linux) or `target/release/uru_sample_rust_plugin.dll` (Windows).
Copy this file into `<uru_install_dir>/plugins/`.
