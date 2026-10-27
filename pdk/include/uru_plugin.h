/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Plugin Development Kit (PDK)
 * Standalone Universal C-ABI Header for Third-Party & OEM Hardware Plugins
 *
 * Licensed under the Apache License, Version 2.0 or the MIT License.
 */

#ifndef URU_PLUGIN_H
#define URU_PLUGIN_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Current stable frozen Plugin ABI version.
 * Plugins must declare this exact ABI version in their UruPluginInterface structure.
 */
#define URU_PLUGIN_ABI_VERSION 1

/**
 * @brief URU Plugin Manifest Metadata Specification (manifest.json).
 *
 * Every plugin packaged as an .npack capability pack MUST provide a manifest.json
 * describing what it does and how to use it for display in the URU Plugin Manager UI.
 *
 * Supported Fields:
 * - "name": Alphanumeric identifier (e.g. "uru-lidar-spatial") [Required]
 * - "version": Semantic version string (e.g. "1.0.0") [Required]
 * - "author": Author / Organization name and contact link [Recommended]
 * - "license": SPDX license identifier (e.g. "MIT OR Apache-2.0") [Recommended]
 * - "homepage": Project website or repository URL [Optional]
 * - "target_os": "windows" | "linux" | "macos" | "any" [Required]
 * - "target_arch": "x86_64" | "aarch64" | "any" [Required]
 * - "capabilities": Array of capability tags (e.g. ["CUDA", "CHUNK_TRANSFORM"]) [Required]
 * - "supported_extensions": Array of file extensions (e.g. [".las", ".laz", ".pcd"]) [Recommended]
 * - "description": 1-line concise summary for list views [Required]
 * - "detailed_description": Comprehensive explanation of what the plugin does, why it exists,
 *                          technical algorithms, and compression/throughput impact [Required for PDK]
 * - "how_to_use": Step-by-step instructions for end users on how to use it in the GUI/CLI [Required for PDK]
 */

/**
 * @brief Standard return status codes for plugin functions.
 */
#define URU_PLUGIN_OK                    0   /**< Operation completed successfully */
#define URU_PLUGIN_ERR_INVALID_ARG      -1   /**< Invalid argument or null pointer */
#define URU_PLUGIN_ERR_HARDWARE_NA      -2   /**< Required hardware absent or unsupported (triggers Standby mode) */
#define URU_PLUGIN_ERR_BUFFER_TOO_SMALL -3   /**< Provided output buffer is insufficient for transformed chunk */
#define URU_PLUGIN_ERR_EXECUTION        -4   /**< Compute error or out-of-memory (triggers automatic CPU fallback) */
#define URU_PLUGIN_ERR_UNSUPPORTED_DATA -5   /**< Chunk format or size not supported by accelerator */

/**
 * @brief Frozen Stable C-ABI Plugin Boundary interface definition.
 *
 * Memory ownership and concurrency rules:
 * 1. Caller (URU Host) owns all input and output host memory buffers.
 * 2. Plugins must NEVER free or reallocate input or output pointers.
 * 3. Plugins MUST be thread-safe: process_chunk() can be invoked concurrently
 *    across multiple threads for different chunks simultaneously.
 * 4. In case of GPU VRAM exhaustion or temporary hardware error, return
 *    URU_PLUGIN_ERR_EXECUTION to trigger transparent CPU vector fallback.
 */
typedef struct UruPluginInterface {
    /**
     * @brief Must be set to URU_PLUGIN_ABI_VERSION (1).
     */
    uint32_t abi_version;

    /**
     * @brief Human-readable name of the plugin (null-terminated UTF-8 string).
     */
    const char* plugin_name;

    /**
     * @brief Called once when the plugin dynamic library is loaded.
     * Use this function to probe hardware (e.g. cudaGetDeviceCount), allocate
     * device pools, or compile runtime kernels.
     *
     * @return URU_PLUGIN_OK on success, or negative error code on failure.
     *         If the physical hardware is not present, return URU_PLUGIN_ERR_HARDWARE_NA
     *         so URU smoothly marks the plugin as 'Standby' without failing.
     */
    int32_t (*init)(void);

    /**
     * @brief Called when the plugin is unloaded or when URU terminates.
     * Free all device contexts, streams, and allocated accelerator memory here.
     *
     * @return URU_PLUGIN_OK (0).
     */
    int32_t (*shutdown)(void);

    /**
     * @brief Processes a single contiguous block of data.
     *
     * @param input Pointer to contiguous input bytes.
     * @param input_len Length of input data in bytes.
     * @param output Pointer to caller-allocated buffer where output should be written.
     * @param output_capacity Capacity of output buffer in bytes.
     * @param out_written Pointer to receive the actual number of bytes written.
     *
     * @return URU_PLUGIN_OK on success, or a negative error code.
     */
    int32_t (*process_chunk)(
        const uint8_t* input,
        size_t input_len,
        uint8_t* output,
        size_t output_capacity,
        size_t* out_written
    );
} UruPluginInterface;

/**
 * @brief Cross-platform export macro for the plugin entry point.
 */
#if defined(_WIN32) || defined(__CYGWIN__)
  #define URU_PLUGIN_EXPORT __declspec(dllexport)
#elif defined(__GNUC__) || defined(__clang__)
  #define URU_PLUGIN_EXPORT __attribute__((visibility("default")))
#else
  #define URU_PLUGIN_EXPORT
#endif

/**
 * @brief Standard entry point function name that must be exported by dynamic libraries.
 *
 * Example implementation:
 * @code
 * static const UruPluginInterface g_my_plugin = {
 *     URU_PLUGIN_ABI_VERSION,
 *     "my-cuda-plugin",
 *     my_init,
 *     my_shutdown,
 *     my_process_chunk
 * };
 *
 * URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
 *     return &g_my_plugin;
 * }
 * @endcode
 */
URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void);

#ifdef __cplusplus
}
#endif

#endif /* URU_PLUGIN_H */
