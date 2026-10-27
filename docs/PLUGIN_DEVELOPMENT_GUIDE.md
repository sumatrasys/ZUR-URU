# URU Plugin Development Guide & Specification (PDK)

> **Document Version:** 1.0.0  
> **Target ABI Version:** 1 (`URU_PLUGIN_ABI_VERSION = 1`)  
> **Status:** Standard & Frozen C-ABI Specification  
> **Dual-Licensed:** MIT or Apache-2.0  

---

## 1. Executive Summary

URU is an ultra-high-throughput systems archiver and compression engine designed for hardware saturation. While URU ships with native CPU vector extensions (AVX-512, AVX2, ARM NEON), it provides a **frozen C-ABI plugin architecture** allowing original equipment manufacturers (OEMs like NVIDIA, AMD, Intel, Qualcomm) and third-party developers to contribute hardware accelerators.

Any plugin adhering to the **`UruPluginInterface`** contract integrates into URU as a first-class peer. Users simply drop a compiled dynamic library (`.dll`, `.so`, `.dylib`) or signed `.npack` container into the local `plugins/` directory.

```
┌────────────────────────────────────────────────────────────────────────┐
│                        URU Application / Engine                        │
└────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
       ┌─────────────────────────────────────────────────────────┐
       │   Local Directory Discovery:  <AppDir>/plugins/         │
       │   • Reads genuine .npack or .dll plugins                 │
       │   • Hardware Probe verifies GPU / NPU hardware presence │
       └─────────────────────────────────────────────────────────┘
                                    │
               ┌────────────────────┴────────────────────┐
               │                                         │
               ▼                                         ▼
   [Plugin Present & Active]                 [No Hardware / Plugin Absent]
   • Dynamic C-ABI Hook                      • Zero Overhead Fallback
   • Direct GPU Pipeline Dispatch            • Native AVX-512 / NEON CPU
   • Native Speed (CUDA / ROCm)              • Bit-identical Output
```

---

## 2. Frozen C-ABI Boundary (`uru_plugin.h`)

To avoid compiler incompatibilities, C++ name mangling divergence, or runtime crashes, the boundary is strictly standard C99/C++11:

```c
#include "uru_plugin.h"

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

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void);
```

### Standard Status Codes
| Code | Constant | Meaning |
| :--- | :--- | :--- |
| `0` | `URU_PLUGIN_OK` | Success. Chunk transformed. |
| `-1` | `URU_PLUGIN_ERR_INVALID_ARG` | Null pointer or invalid chunk parameters passed. |
| `-2` | `URU_PLUGIN_ERR_HARDWARE_NA` | Hardware not detected or driver missing. URU flags plugin as **Standby**. |
| `-3` | `URU_PLUGIN_ERR_BUFFER_TOO_SMALL`| Caller output buffer capacity is insufficient. |
| `-4` | `URU_PLUGIN_ERR_EXECUTION` | GPU out-of-memory or compute failure. **Triggers automatic CPU fallback**. |
| `-5` | `URU_PLUGIN_ERR_UNSUPPORTED_DATA`| Chunk format or payload size not supported by this accelerator. |

---

## 3. Memory Ownership & Zero-Copy Guarantees

1. **Host Memory Ownership**: URU owns and allocates all `input` and `output` host memory buffers. Plugins must **never** `free()`, `realloc()`, or retain pointers to host buffers after `process_chunk()` returns.
2. **Buffer Sizing**: The caller ensures `output_capacity` is at least equal to `input_len` (or greater if expanding).
3. **Internal Device Buffers**: Plugins manage their own GPU VRAM allocations or stream pools.

---

## 4. Concurrency & Thread-Safety

> [!IMPORTANT]
> URU executes multi-threaded pipelines across all available CPU cores. `process_chunk()` can and **will be invoked concurrently by multiple threads** simultaneously for different chunks.

- Do **not** use unprotected global state inside `process_chunk()`.
- Use thread-local CUDA streams, OpenCL command queues, or pre-allocated per-thread scratch buffers.

---

## 5. Hardware Probing & Graceful Standby Handling

If a user installs an NVIDIA CUDA or AMD ROCm plugin on a system that lacks an NVIDIA/AMD GPU or lacks the necessary display drivers, **the application must not crash**:

```c
static int32_t my_init(void) {
    int count = 0;
    cudaError_t err = cudaGetDeviceCount(&count);
    
    // If no CUDA GPU or driver missing: return HARDWARE_NA
    if (err != cudaSuccess || count == 0) {
        return URU_PLUGIN_ERR_HARDWARE_NA;
    }
    return URU_PLUGIN_OK;
}
```
When URU receives `URU_PLUGIN_ERR_HARDWARE_NA`, it marks the plugin as **"Standby (Hardware Not Detected)"** in the UI, keeping the application fast, stable, and responsive.

---

## 6. Transparent CPU Fallback

If during active compression the GPU experiences VRAM exhaustion or a driver timeout:
1. The plugin immediately returns `URU_PLUGIN_ERR_EXECUTION`.
2. URU catches this error, intercepts the unprocessed chunk, and immediately routes it through the native CPU SIMD pipeline (AVX-512 / NEON).
3. The archive job completes smoothly with zero data corruption and zero user interruption.

---

## 7. Step-by-Step: Writing an NVIDIA CUDA Plugin

See [`pdk/examples/cuda_starter/`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/pdk/examples/cuda_starter/) for the full template.

### 1. Include the Header
```c
#include "uru_plugin.h"
#include <cuda_runtime.h>
```

### 2. Implement the Kernel and Entry Point
```c
__global__ void my_transform_kernel(const uint8_t* in, uint8_t* out, size_t n) {
    size_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx < n) {
        out[idx] = in[idx] ^ 0xA5;
    }
}

static int32_t my_process_chunk(
    const uint8_t* input, size_t input_len,
    uint8_t* output, size_t output_capacity,
    size_t* out_written
) {
    if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    uint8_t *d_in = NULL, *d_out = NULL;
    if (cudaMalloc(&d_in, input_len) != cudaSuccess) return URU_PLUGIN_ERR_EXECUTION;
    if (cudaMalloc(&d_out, input_len) != cudaSuccess) { cudaFree(d_in); return URU_PLUGIN_ERR_EXECUTION; }

    cudaMemcpy(d_in, input, input_len, cudaMemcpyHostToDevice);
    my_transform_kernel<<<(input_len + 255) / 256, 256>>>(d_in, d_out, input_len);
    cudaMemcpy(output, d_out, input_len, cudaMemcpyDeviceToHost);

    cudaFree(d_in);
    cudaFree(d_out);
    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "nvidia-cuda-accelerator",
    my_init,
    my_shutdown,
    my_process_chunk
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
```

---

## 8. Packaging & Cryptographic Signing (`.npack`)

To protect users against supply chain attacks, tamper attempts, or corrupted downloads, URU uses the signed `.npack` container format. Each package contains an embedded, structured JSON manifest and an Ed25519 cryptographic signature.

### 1. The Manifest Specification (`manifest.json`)

The URU Plugin Manager UI and CLI inspect the manifest to show users **detailed information on what the plugin does and how to use it**. Every plugin author MUST provide comprehensive documentation in the manifest:

```json
{
  "name": "nvidia-cuda-accelerator",
  "version": "1.0.0",
  "author": "NVIDIA Corporation <support@nvidia.com>",
  "license": "Apache-2.0",
  "homepage": "https://developer.nvidia.com",
  "target_os": "windows",
  "target_arch": "x86_64",
  "capabilities": ["CUDA", "GPU_ACCELERATION", "CHUNK_TRANSFORM"],
  "supported_extensions": [".bin", ".dat", ".raw", ".pt"],
  "description": "High-throughput NVIDIA CUDA tensor acceleration plugin for URU.",
  "detailed_description": "Offloads data transforms, matrix entropy reductions, and heavy dictionary matching to NVIDIA CUDA GPU Tensor and Streaming Multiprocessors, achieving multi-gigabyte-per-second pipeline saturation.\n\nAutomatically manages asynchronous CUDA streams, page-locked pinned memory transfers, and GPU kernel launches.\n\nIf the system lacks an NVIDIA GPU or the CUDA driver is absent, it returns URU_PLUGIN_ERR_HARDWARE_NA to gracefully enter Standby mode without interrupting the application.",
  "how_to_use": "Automatic Activation:\nWhen archiving supported files (.bin, .dat, .raw), URU routes data chunks through the CUDA stream pipeline automatically.\n\nGUI Usage:\n1. Open URU -> Options -> Plugins & Hardware Acceleration Packs.\n2. Ensure 'nvidia-cuda-accelerator' is toggled ON (Active).\n3. Any archive creation or extraction job will now leverage your NVIDIA GPU.\n\nCLI Usage:\n- Inspect and verify package:\n  uru plugin verify nvidia_cuda_accelerator.npack\n- Force acceleration on a specific job:\n  uru a archive.zur large_dataset.bin --plugin nvidia-cuda-accelerator",
  "payload_hash_blake3": ""
}
```

#### Manifest Fields Reference

| Field | Type | Mandatory? | Description |
| :--- | :--- | :--- | :--- |
| `name` | string | **Yes** | Unique alphanumeric plugin identifier (e.g. `uru-lidar-spatial`). |
| `version` | string | **Yes** | Semantic versioning string (e.g. `1.0.0`). |
| `author` | string | Recommended | Author or organization name and contact link. |
| `license` | string | Recommended | SPDX license identifier (e.g. `MIT OR Apache-2.0`). |
| `homepage` | string | Optional | Repository or documentation URL. |
| `capabilities` | string[] | **Yes** | Exported capability tags (e.g. `CHUNK_TRANSFORM`, `CUDA`). |
| `supported_extensions`| string[] | Recommended | File extensions targeted by this plugin (e.g. `[".las", ".laz"]`). Displayed as badge chips in the UI. |
| `description` | string | **Yes** | 1-line concise summary displayed in list views. |
| `detailed_description`| string | **Required for PDK** | Detailed multi-paragraph explanation of what the plugin does, why it exists, underlying algorithms, and advantages. |
| `how_to_use` | string | **Required for PDK** | Practical, step-by-step instructions for end users on how to install, configure, and invoke the plugin in the GUI and CLI. |
| `payload_hash_blake3` | string | Auto | Blake3 hash of the uncompressed library; automatically computed by `uru plugin package`. |

---

### 2. Packaging with the URU CLI

```bash
# 1. Generate keypair if not already created
uru keygen --out-priv signing_key.pem --out-pub public_key.pem

# 2. Package and cryptographically sign
uru plugin package \
    --manifest manifest.json \
    --payload build/nvidia_cuda_plugin.dll \
    --key signing_key.pem \
    --out nvidia_cuda_plugin.npack
```

---

### 3. Verification & Inspection

Before installation, verify the package signature and inspect what it does and how to use it:

```bash
uru plugin verify nvidia_cuda_plugin.npack
```

The CLI outputs:
- Cryptographic hash verification status
- Author, license, and homepage
- Supported file extensions
- **What It Does**: The full detailed explanation
- **How To Use**: Practical step-by-step instructions

---

## 9. Distribution and Installation

Once your plugin (`.npack` or `.dll` / `.so`) is built:
- **On-Demand Distribution**: Store the package in your repository releases or PDK catalog (`pdk/packages/`). Plugins should **not** be forced onto all users; power users choose and install them as needed.
- **GUI Installation**: Open URU Desktop App $\to$ **Options** $\to$ **Plugins & Hardware Acceleration Packs** $\to$ Click **"Install .npack Plugin..."**.
- **User Experience**: When the user selects your plugin in the Plugin Manager, the inspector immediately displays your rich **"What this plugin does"** overview and **"How to use it"** guide.

