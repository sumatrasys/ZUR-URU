# URU NVIDIA CUDA Hardware Acceleration Plugin Starter

This starter template demonstrates how to implement GPU hardware acceleration for URU using NVIDIA CUDA.

## Key Features Demonstrated
1. **Hardware Detection**: Calls `cudaGetDeviceCount()` during `init()`. Returns `URU_PLUGIN_ERR_HARDWARE_NA` if no GPU or driver is available, which prompts URU to cleanly mark the plugin as `Standby` rather than crashing.
2. **Kernel Dispatch**: Launches parallel CUDA execution across chunks.
3. **Safe Memory & Error Recovery**: If GPU memory allocation fails, returns `URU_PLUGIN_ERR_EXECUTION` so URU immediately and transparently delegates the chunk to CPU vector instructions (AVX-512 / NEON) without aborting the archive operation.

## Building with CMake & NVCC

```bash
mkdir build && cd build
cmake ..
cmake --build . --config Release
```

Drop the output `uru_sample_cuda_plugin.dll` (or `.so`) into `<uru_install_dir>/plugins/`.
