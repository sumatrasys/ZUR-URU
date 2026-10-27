# URU Plugin Development Kit (PDK) & Capability Packs Architecture

> **Document Version:** `1.0.0`  
> **PDK ABI Version:** `1` (Frozen)  
> **Status:** Production Standard  
> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **PDK Root Directory:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU/pdk`  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary

The **URU Plugin Development Kit (PDK)** provides an enterprise-grade, frozen C-ABI architecture enabling third-party developers, hardware OEMs (such as NVIDIA, Intel, and AMD), and domain specialists to extend the URU compression and data processing pipeline.

Key architectural highlights:
1. **Language-Agnostic Frozen C-ABI:** Compatible with C, C++, Rust, Zig, CUDA, and Fortran. Compilers and toolchains can be freely mixed without Rust standard library version lock-in.
2. **Caller-Owned Memory Model:** Host processes allocate all input and output buffers. Plugins never allocate, reallocate, or free caller memory pointers, eliminating memory leaks and double-free vulnerabilities.
3. **Transparent Hardware Fallback:** If dedicated hardware (such as an NVIDIA GPU or Intel QAT accelerator) is absent or runs out of memory, plugins return standardized status codes that automatically trigger zero-interruption CPU vector fallbacks.
4. **Signed `.npack` Container Distribution:** Plugins are packaged as self-contained `.npack` bundles featuring comprehensive manifests, documentation, and optional Ed25519 cryptographic signatures.

---

## 🏛️ PDK Directory Topography

```
pdk/
├── include/
│   └── uru_plugin.h              # Frozen C-ABI header definition (ABI Version 1)
│
├── packages/                     # Pre-compiled, signed .npack distribution bundles
│   ├── uru_audio_pcm.npack       # Audio PCM 16/24-bit delta pre-filter
│   ├── uru_dna_compact.npack     # Genomic 2-bit FASTA/FASTQ nucleotide packer
│   ├── uru_fin_tick.npack        # Financial L3 tick-level delta engine
│   ├── uru_lidar_spatial.npack   # 3D Point Cloud Morton octree spatial sorter
│   ├── uru_secret_scrub.npack    # In-flight memory scrubber for credentials
│   └── uru_tensor_shuffler.npack # Neural network FP16/BF16 tensor shuffler
│
├── plugins/                      # Source implementations of official capability packs
│   ├── uru_audio_pcm/
│   ├── uru_dna_compact/
│   ├── uru_fin_tick/
│   ├── uru_lidar_spatial/
│   ├── uru_secret_scrub/
│   └── uru_tensor_shuffler/
│
└── examples/                     # Starter templates for plugin authors
    ├── c_starter/                # Pure C99 starter template
    ├── rust_starter/             # Pure Rust starter template (cdylib)
    └── cuda_starter/             # NVIDIA CUDA NVCC starter template
```

---

## 🔌 The Frozen C-ABI Specification (`uru_plugin.h`)

The core interface is defined in `pdk/include/uru_plugin.h` and is frozen at **ABI Version 1**:

### 1. Interface Struct Definition

```c
#define URU_PLUGIN_ABI_VERSION 1

typedef struct UruPluginInterface {
    uint32_t abi_version;
    const char* plugin_name;

    int32_t (*init)(void);
    int32_t (*shutdown)(void);

    int32_t (*process_chunk)(
        const uint8_t* input,
        size_t input_len,
        uint8_t* output,
        size_t output_capacity,
        size_t* out_written
    );
} UruPluginInterface;
```

### 2. Standard Return & Status Codes

| Code | Constant | Meaning & Behavior |
|---|---|---|
| `0` | `URU_PLUGIN_OK` | Chunk processed successfully. |
| `-1` | `URU_PLUGIN_ERR_INVALID_ARG` | Null pointer or invalid length passed by caller. |
| `-2` | `URU_PLUGIN_ERR_HARDWARE_NA` | Hardware device not present (e.g. no CUDA GPU). Puts plugin in **Standby Mode**; URU continues without error. |
| `-3` | `URU_PLUGIN_ERR_BUFFER_TOO_SMALL` | Provided output buffer is insufficient for transformed chunk. Caller will reallocate. |
| `-4` | `URU_PLUGIN_ERR_EXECUTION` | Hardware execution failure or VRAM exhausted. Triggers **automatic CPU fallback**. |
| `-5` | `URU_PLUGIN_ERR_UNSUPPORTED_DATA` | Input payload format or magic not supported by accelerator. Host skips transformation. |

### 3. Concurrency & Memory Safety Rules

1. **Host Memory Ownership:** The host (`uru.dll` or `uru.exe`) owns both the `input` and `output` memory regions. Plugins must **never** call `free()` on `input` or `output`.
2. **Reentrancy & Thread Safety:** The `process_chunk` function pointer **must be fully thread-safe**. URU will invoke `process_chunk` concurrently across multiple Rayon worker threads operating on different chunks simultaneously.
3. **Internal State Isolation:** Global mutable state must be protected by thread-safe primitives (such as mutexes or atomics). Device streams should be pooled per thread or dynamically acquired.

---

## 📦 The `.npack` Container Package Format

An `.npack` file is a compressed distribution bundle containing everything required for the URU host to discover, authenticate, and execute the capability pack:

```
my_plugin.npack (Tar/Zstandard archive)
├── manifest.json                 # Metadata, capabilities, and descriptions
├── my_plugin.dll                 # Compiled native shared library (Windows x64)
├── libmy_plugin.so               # Compiled native shared library (Linux x64)
├── libmy_plugin.dylib            # Compiled native shared library (macOS)
└── README.md                     # Documentation and benchmark reports
```

### 1. `manifest.json` Specification

Every `.npack` archive must include a valid UTF-8 `manifest.json` at its root:

```json
{
  "name": "uru-dna-compact",
  "version": "1.0.0",
  "author": "Saleesh <https://github.com/saleesh4u>",
  "license": "MIT OR Apache-2.0",
  "homepage": "https://github.com/saleesh4u/URU",
  "target_os": "any",
  "target_arch": "any",
  "capabilities": ["DNA_2BIT_PACKER", "GENOMIC_FASTA_FASTQ_ACCEL", "BIOINFORMATICS"],
  "supported_extensions": [".fasta", ".fa", ".fna", ".fastq", ".fq", ".dna", ".seq"],
  "description": "2-bit nucleotide packer and ambiguous base mask channel for genomic FASTA and FASTQ sequencing archives.",
  "detailed_description": "Specialized lossless compressor for bioinformatics... achieving instant 75% size reduction.",
  "how_to_use": "Automatic Activation: Compressing .fasta files routes data through this packer automatically.",
  "payload_hash_blake3": "4f9b8c..."
}
```

### 2. Installation Directories

When installed, plugins are staged into the user's application configuration directory:
* **Windows:** `%APPDATA%\URU\plugins\<plugin_name>\`
* **Linux:** `~/.local/share/uru/plugins/<plugin_name>/`
* **macOS:** `~/Library/Application Support/URU/plugins/<plugin_name>/`

The persistence state (enabled/disabled) is maintained in `plugins_config.json`.

---

## 🔬 Official Capability Packs Deep Dive

URU ships with 6 official production-ready capability packs:

```mermaid
graph TD
    Data[Raw Data Ingestion] --> Router{File Type Router}
    Router -->|Genomic .fasta / .fastq| DNA[uru_dna_compact: 2-bit Bitfield Packer]
    Router -->|Financial .csv / .dat| FIN[uru_fin_tick: Delta + XOR Timestamp]
    Router -->|3D Point Cloud .las / .laz| LIDAR[uru_lidar_spatial: Morton Octree Sort]
    Router -->|Neural Weights .safetensors| TENSOR[uru_tensor_shuffler: FP16 Exponent Split]
    Router -->|Raw Audio .wav / .pcm| AUDIO[uru_audio_pcm: LPC Predictor Filter]
    Router -->|All Files / Streams| SCRUB[uru_secret_scrub: In-Flight Redaction]
    DNA --> ZSTD[Native ZUR Zstd/FastCDC Engine]
    FIN --> ZSTD
    LIDAR --> ZSTD
    TENSOR --> ZSTD
    AUDIO --> ZSTD
    SCRUB --> ZSTD
```

### 1. `uru_dna_compact` (Genomic 2-Bit Nucleotide Packer)
* **Target Files:** `.fasta`, `.fastq`, `.fna`, `.fa`, `.dna`
* **Algorithm:** Standard DNA files store bases as 8-bit ASCII characters (`'A'`, `'C'`, `'G'`, `'T'`). This plugin packs 4 consecutive bases into a single byte (`A=00`, `C=01`, `G=10`, `T=11`), achieving an immediate 75% reduction in size.
* **Preservation:** Unknown bases (`'N'`), headers (`>...`), and quality scores are preserved bit-for-bit in an indexed sidecar stream.

### 2. `uru_fin_tick` (Financial L3 Market Data Compressor)
* **Target Files:** Financial order book feeds, trade logs, fix messages (`.csv`, `.tick`, `.dat`)
* **Algorithm:** Implements double-delta timestamp compression combined with IEEE-754 XOR floating-point price differentials. Consecutive ticks are transformed into near-zero byte streams that compress exceptionally well under Zstandard.

### 3. `uru_lidar_spatial` (3D Point Cloud Morton Spatial Sorter)
* **Target Files:** Aerial LiDAR, autonomous driving sensor captures (`.las`, `.laz`, `.pcd`)
* **Algorithm:** Re-indexes unorganized 3D $(X, Y, Z)$ spatial coordinate points along a Morton Z-order space-filling curve. This maximizes data locality before chunking, increasing compression ratios by 40–60%.

### 4. `uru_tensor_shuffler` (Deep Learning Weight Shuffler)
* **Target Files:** Machine learning models (`.safetensors`, `.bin`, `.ckpt`, `.onnx`, `.pt`)
* **Algorithm:** Shuffles 16-bit floating point weights (`FP16`, `BF16`) and 8-bit weights (`FP8`) by grouping sign/exponent bits into contiguous runs, separated from noisy mantissa bits. Transforms high-entropy neural matrices into compressible runs.

### 5. `uru_audio_pcm` (Linear Predictive Coding Pre-Filter)
* **Target Files:** Uncompressed raw multi-channel audio (`.wav`, `.pcm`, `.aiff`)
* **Algorithm:** Evaluates polynomial auto-correlation coefficients to predict audio sample trajectories. It emits delta prediction errors rather than raw waveforms, flattening audio signal variance.

### 6. `uru_secret_scrub` (In-Flight Memory Credential Sanitizer)
* **Target Files:** All text, source code, and configuration files
* **Algorithm:** High-speed SIMD pattern matcher that redacts AWS secrets, GitHub personal access tokens, private keys, and API tokens *in RAM* before writing to disk, ensuring corporate archives never leak sensitive credentials.

---

## 🛠️ Step-by-Step Plugin Authoring Guide

### Example: Pure C99 Plugin (`pdk/examples/c_starter`)

#### 1. Implement `plugin.c`
```c
#include "uru_plugin.h"
#include <string.h>

static int32_t my_init(void) {
    // Hardware detection or table generation
    return URU_PLUGIN_OK;
}

static int32_t my_shutdown(void) {
    // Cleanup resources
    return URU_PLUGIN_OK;
}

static int32_t my_process_chunk(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) {
        return URU_PLUGIN_ERR_INVALID_ARG;
    }

    if (output_capacity < input_len) {
        return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
    }

    // Example: Byte-inversion transform
    for (size_t i = 0; i < input_len; ++i) {
        output[i] = input[i] ^ 0xAA;
    }

    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "my-c-plugin",
    my_init,
    my_shutdown,
    my_process_chunk
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
```

#### 2. Compile Native Dynamic Library
```bash
# Linux x86_64
gcc -O3 -fPIC -shared -I../../include plugin.c -o libmy_plugin.so

# Windows x64 (using clang-cl or MSVC)
clang-cl /O2 /LD -I../../include plugin.c /Fe:my_plugin.dll
```

#### 3. Create Package Manifest (`manifest.json`)
```json
{
  "name": "my-c-plugin",
  "version": "1.0.0",
  "author": "Your Name <author@example.com>",
  "license": "MIT",
  "target_os": "any",
  "target_arch": "any",
  "capabilities": ["CUSTOM_TRANSFORM"],
  "description": "Demonstration custom transformation plugin.",
  "detailed_description": "Demonstration plugin showing how to implement the C-ABI.",
  "how_to_use": "Activate in URU Options -> Plugins dialog."
}
```

#### 4. Bundle into `.npack` Distribution File
```bash
# Package using URU CLI
uru plugin pack ./my_plugin_folder --out my_c_plugin.npack

# Verify Package
uru plugin verify my_c_plugin.npack
```

#### 5. Install & Test
```bash
# Install to user profile
uru plugin install my_c_plugin.npack

# List installed plugins
uru plugin list
```
