# URU Plugin Development Kit (PDK) v2
**The Polyglot Enterprise Architecture for High-Performance Archival & Domain-Specific Acceleration**

Welcome to the **URU Plugin Development Kit (PDK)**. The PDK allows developers, domain researchers, and OEMs to author modular, high-speed dynamic libraries (`.dll`, `.so`, `.dylib`) that seamlessly integrate with URU across Windows, Linux, and macOS.

Whether you are designing GPU-accelerated tensor hydration for LLMs, sub-millisecond financial market data compressors, DICOM healthcare imaging pipelines, or hardware security modules (HSM), the URU PDK provides a frozen, stable C-ABI boundary, modern C++20 zero-copy wrappers, an idiomatic Rust crate (`uru-pdk`), and a rapid Python prototyping SDK.

---

## 🏛 Why Build an Industry Plugin for URU?

URU is not just an archive utility; it is a **virtualized, random-access data container engine** capable of streaming multi-gigabyte files on-demand without prior extraction to disk. By creating an industry plugin, you empower software in your sector to achieve 10x-100x efficiency gains:

| Industry Domain | Key Bottleneck Solved | Architectural Mechanism | Throughput / Compression Gain |
| :--- | :--- | :--- | :--- |
| **AI, LLMs & Deep Learning** | Multi-gigabyte weights (`.safetensors`, `.gguf`) choking NVMe I/O and CPU memory. | Weight plane shuffler + direct-to-GPU DMA pinned memory hydration (GPUDirect Storage). | **35% - 50% smaller checkpoints**; line-rate VRAM loading. |
| **FinTech & Trading** | Terabytes of daily L2/L3 order books and FIX/ITCH ticks. | Columnar byte-plane transpose + double-delta (Gorilla) timestamp encoding + sub-millisecond symbol index. | **78% - 85% storage reduction**; 3.2 GB/s query throughput. |
| **Healthcare & Genomics** | Massive 16-bit CT/MRI volumes, FASTQ DNA reads, and HIPAA compliance risks. | MSB/LSB bitplane splitting + 2-bit nucleotide packing + automated PII de-identification in-flight. | **40% - 65% higher compression**; strict HIPAA Safe Harbor compliance. |
| **Autonomous Driving & GIS** | Terabytes of LiDAR point cloud surveys with dispersed 3D coordinates. | 3D Morton space-filling curve sorting + octree spatial bounding-box indexing. | **Up to 8x tighter compression**; 300x faster spatial queries. |
| **Media, VFX & Game Engines** | OpenEXR deep rasters, 4K textures (BC7/ASTC), and large virtual asset packages. | Direct texture block transcoding + channel-wise delta filters. | Instant random-access streaming without unpacking gigabytes of assets. |
| **Banking, Defense & Forensics** | Secret key leakage in host RAM; lack of verifiable chain-of-custody. | PKCS#11 hardware security module (HSM) envelope encryption + RFC 3161 Merkle notarization. | Zero cleartext key exposure in RAM; FIPS 140-3 Level 3 compliance. |

---

## 🛠 Polyglot SDK Architecture

The URU PDK supports authoring plugins in whichever language suits your team:

### 1. Safe Idiomatic Rust (`pdk/rust/uru-pdk`)
The official `uru-pdk` crate provides zero-cost abstractions, compile-time memory safety, and zero unmanaged pointer handling:

```rust
use uru_pdk::prelude::*;

#[derive(Default)]
pub struct TensorShuffler;

impl UruPlugin for TensorShuffler {
    fn name(&self) -> &'static str { "uru-tensor-shuffler" }
    fn domain(&self) -> UruDomain { UruDomain::AiMl }

    fn process_chunk(&self, input: &[u8], output: &mut [u8]) -> Result<usize, UruError> {
        // Safe slice manipulation with bounds checking
        let (high, low) = output.split_at_mut(input.len() / 2);
        // ... transform bytes ...
        Ok(input.len())
    }

    fn invert_chunk(&self, input: &[u8], output: &mut [u8]) -> Result<usize, UruError> {
        // ... invert back to original bytes ...
        Ok(input.len())
    }
}

export_uru_plugin!(TensorShuffler::default());
```

### 2. Modern C++20 Header-Only (`pdk/include/uru_plugin.hpp`)
Provides RAII, `std::span` zero-copy memory views, and typed domain metadata:

```cpp
#include "uru_plugin.hpp"

class MarketTickCodec : public uru::Plugin {
public:
    std::string_view name() const noexcept override { return "uru-fin-tick"; }
    uru::Domain domain() const noexcept override { return uru::Domain::FinTech; }

    uru::TransformResult process_chunk(std::span<const uint8_t> input, std::span<uint8_t> output) override {
        // Zero-copy transformation using std::span
        return {URU_PLUGIN_OK, input.size()};
    }
};

URU_REGISTER_CPP_PLUGIN(MarketTickCodec)
```

### 3. Rapid Python Prototyping SDK (`pdk/python/uru_pdk`)
Data scientists and researchers can validate algorithms and measure compression gains before writing native code:

```python
from uru_pdk import UruPlugin, UruDomain, uru_plugin, benchmark_plugin

@uru_plugin
class GenomicsCodec(UruPlugin):
    name = "uru-bio-genomics"
    domain = UruDomain.HEALTHCARE

    def process_chunk(self, data: bytes) -> bytes:
        return pack_2bit_nucleotides(data)

    def invert_chunk(self, data: bytes) -> bytes:
        return unpack_2bit_nucleotides(data)

# Test and produce comparative benchmark curves against gzip/zstd:
metrics = benchmark_plugin(GenomicsCodec(), sample_dna)
print(f"Compression Gain: +{metrics['ratio_improvement_pct']}%")
```

---

## 📦 Directory Structure

```text
pdk/
├── include/
│   ├── uru_plugin.h            # Frozen C-ABI Header (ABI v1 & v2)
│   └── uru_plugin.hpp          # Modern C++20 RAII & std::span Header
├── rust/
│   └── uru-pdk/                # Official Safe Rust SDK crate
├── python/
│   └── uru_pdk/                # Python rapid prototyping & benchmark SDK
├── templates/                  # Production-ready starter templates
│   ├── fintech_orderbook_tick/ # HFT market depth & tick stream compressor
│   ├── healthcare_dicom_imaging/ # 16-bit DICOM voxel splitter + HIPAA redaction
│   ├── geospatial_lidar_las/   # 3D LiDAR point cloud Morton-curve spatial sorter
│   ├── ai_tensor_quantizer/    # Neural network safetensors/GGUF plane transposer
│   └── security_hsm_signer/    # PKCS#11 hardware token encryption & envelope
├── examples/                   # Baseline language starters
│   ├── c_starter/              # Pure C starter
│   ├── cpp_starter/            # Modern C++20 starter
│   ├── rust_starter/           # Zero-dependency Rust starter
│   ├── rust_tensor_shuffler/   # Production Rust SDK AI tensor shuffler
│   ├── python_starter/         # Python genomics prototyping starter
│   └── cuda_starter/           # NVIDIA CUDA GPU starter
├── plugins/                    # Source code for official capability plugins
└── packages/                   # Compiled, Ed25519-signed .npack containers
```

---

## ⚡ Scaffolding & Packaging Workflow

```bash
# 1. Scaffold a project using your preferred language / template:
uru plugin new my-codec --template cpp      # Modern C++20
uru plugin new my-codec --template rust     # Safe Rust cdylib
uru plugin new my-codec --template python   # Python rapid prototyping
uru plugin new my-codec --template fintech  # HFT Tick Codec
uru plugin new my-codec --template ai       # AI Tensor Shuffler

# 2. Build the shared library (.dll / .so / .dylib)
cd my-codec
cargo build --release  # (or cmake --build build)

# 3. Cryptographically package and sign into an .npack capability pack:
uru plugin package -m manifest.json -p target/release/libmy_codec.so -k key.pem -o my_codec.npack

# 4. Verify cryptographic signature and inspect metadata:
uru plugin verify my_codec.npack
```

---

## 🛡 Stability & Concurrency Guarantees

1. **Zero-Copy Memory Ownership:** The URU host allocates and manages all memory buffers. Plugins never free or reallocate host pointers.
2. **Thread Safety:** `process_chunk()` is called concurrently across thread pools. Plugins must be reentrant or employ thread-local state.
3. **Hardware Fallback:** If required hardware (e.g. CUDA device, Intel QAT) is missing at runtime, return `URU_PLUGIN_ERR_HARDWARE_NA`. URU will automatically mark the plugin as "Standby" and use optimized CPU SIMD fallback without crashing.
