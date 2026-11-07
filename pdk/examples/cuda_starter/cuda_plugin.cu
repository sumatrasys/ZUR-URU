/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Reference NVIDIA CUDA Hardware Acceleration Plugin Starter
 */

#include "uru_plugin.h"
#include <cuda_runtime.h>
#include <stdio.h>

static const char PLUGIN_NAME[] = "uru-cuda-starter-accelerator";

// Example CUDA Kernel: parallel block transformation / bit manipulation
__global__ void transform_chunk_kernel(const uint8_t* in, uint8_t* out, size_t n) {
    size_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx < n) {
        // Parallel transform (e.g. byte inversion / XOR vector stream)
        out[idx] = in[idx] ^ 0xA5;
    }
}

static int32_t cuda_sample_init(void) {
    int device_count = 0;
    cudaError_t err = cudaGetDeviceCount(&device_count);

    // If no NVIDIA GPU or CUDA runtime driver is absent, return HARDWARE_NA
    // This allows URU to gracefully place the plugin in 'Standby' mode
    // instead of crashing or terminating the host application.
    if (err != cudaSuccess || device_count == 0) {
        return URU_PLUGIN_ERR_HARDWARE_NA;
    }

    // Initialize device 0
    err = cudaSetDevice(0);
    if (err != cudaSuccess) {
        return URU_PLUGIN_ERR_HARDWARE_NA;
    }

    return URU_PLUGIN_OK;
}

static int32_t cuda_sample_shutdown(void) {
    cudaDeviceReset();
    return URU_PLUGIN_OK;
}

static int32_t cuda_sample_process_chunk(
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

    // Allocate GPU device memory for chunk processing
    uint8_t* d_in = NULL;
    uint8_t* d_out = NULL;

    cudaError_t err = cudaMalloc((void**)&d_in, input_len);
    if (err != cudaSuccess) {
        // On GPU memory exhaustion, return EXECUTION error so URU
        // automatically and transparently falls back to CPU SIMD.
        return URU_PLUGIN_ERR_EXECUTION;
    }

    err = cudaMalloc((void**)&d_out, input_len);
    if (err != cudaSuccess) {
        cudaFree(d_in);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    // Copy host chunk to device
    err = cudaMemcpy(d_in, input, input_len, cudaMemcpyHostToDevice);
    if (err != cudaSuccess) {
        cudaFree(d_in);
        cudaFree(d_out);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    // Launch parallel kernel
    int threads_per_block = 256;
    int blocks_per_grid = (input_len + threads_per_block - 1) / threads_per_block;
    transform_chunk_kernel<<<blocks_per_grid, threads_per_block>>>(d_in, d_out, input_len);

    err = cudaGetLastError();
    if (err != cudaSuccess) {
        cudaFree(d_in);
        cudaFree(d_out);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    // Copy transformed chunk back to host output buffer
    err = cudaMemcpy(output, d_out, input_len, cudaMemcpyDeviceToHost);
    cudaFree(d_in);
    cudaFree(d_out);

    if (err != cudaSuccess) {
        return URU_PLUGIN_ERR_EXECUTION;
    }

    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_cuda_plugin = {
    URU_PLUGIN_ABI_VERSION,
    PLUGIN_NAME,
    URU_DOMAIN_GENERAL,
    cuda_sample_init,
    cuda_sample_shutdown,
    cuda_sample_process_chunk,
    NULL,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_cuda_plugin;
}
