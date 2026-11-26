/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Plugin Development Kit (PDK)
 * Universal C-ABI Specification for Industrial, High-Performance & Hardware Plugins
 *
 * SPDX-License-Identifier: Apache-2.0
 * Licensed under the Apache License, Version 2.0 (see LICENSE-APACHE & NOTICE).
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
 * - Version 1: Basic stateless chunk processing (backward compatible)
 * - Version 2: Rich host context, multi-industry domain metadata, hardware DMA,
 *              and in-archive sub-second record indexing.
 */
#define URU_PLUGIN_ABI_VERSION_1 1
#define URU_PLUGIN_ABI_VERSION_2 2
#define URU_PLUGIN_ABI_VERSION   URU_PLUGIN_ABI_VERSION_2

/**
 * @brief Industry Domain Classification Codes.
 * Used by URU to optimize memory pipelines, thread scheduling, and hardware affinity.
 */
typedef enum UruPluginDomain {
    URU_DOMAIN_GENERAL       = 0,  /**< General-purpose compression / cryptographic filter */
    URU_DOMAIN_FINTECH       = 1,  /**< Financial: HFT L2/L3 order books, FIX/ITCH ticks, time-series */
    URU_DOMAIN_HEALTHCARE    = 2,  /**< Healthcare & Life Sciences: DICOM imaging, FASTQ genomics, PACS */
    URU_DOMAIN_GEOSPATIAL    = 3,  /**< GIS & Autonomous Driving: LiDAR LAS/LAZ, Point Clouds, GeoTIFF */
    URU_DOMAIN_AI_ML         = 4,  /**< AI & LLMs: Safetensors, GGUF weights, FP8/BF16 tensor planes */
    URU_DOMAIN_MEDIA_VFX     = 5,  /**< Media & VFX: OpenEXR deep raster, BC7/ASTC textures, game packages */
    URU_DOMAIN_SECURITY_HSM  = 6   /**< Defense & Banking: PKCS#11 HSM keys, PQC Kyber/Dilithium, DLP/PII */
} UruPluginDomain;

/**
 * @brief Standard return status codes for plugin functions.
 */
#define URU_PLUGIN_OK                     0   /**< Operation completed successfully */
#define URU_PLUGIN_ERR_INVALID_ARG       -1   /**< Invalid argument or null pointer */
#define URU_PLUGIN_ERR_HARDWARE_NA       -2   /**< Required hardware absent (triggers graceful Standby mode) */
#define URU_PLUGIN_ERR_BUFFER_TOO_SMALL  -3   /**< Provided output buffer is insufficient */
#define URU_PLUGIN_ERR_EXECUTION         -4   /**< Compute error or out-of-memory (triggers CPU vector fallback) */
#define URU_PLUGIN_ERR_UNSUPPORTED_DATA  -5   /**< Chunk format or magic header not supported by accelerator */
#define URU_PLUGIN_ERR_SECURITY_REJECT   -6   /**< Payload rejected by security / DLP policy */

/**
 * @brief Log levels for host-provided logging callback.
 */
#define URU_LOG_DEBUG 0
#define URU_LOG_INFO  1
#define URU_LOG_WARN  2
#define URU_LOG_ERROR 3

/**
 * @brief Host-provided services passed to plugins during initialization (ABI v2).
 * Enables plugins to allocate hardware-pinned memory, report progress, and log diagnostics.
 */
typedef struct UruHostApi {
    uint32_t host_abi_version;

    /**
     * @brief Allocates page-locked / pinned host memory (crucial for zero-copy GPU DMA / cuFile).
     */
    void* (*alloc_pinned)(size_t size);

    /**
     * @brief Frees pinned memory allocated via alloc_pinned.
     */
    void (*free_pinned)(void* ptr);

    /**
     * @brief Logs a message to the URU host logging subsystem.
     */
    void (*log_message)(int32_t level, const char* message);

    /**
     * @brief Reports streaming transformation progress back to host UI.
     */
    void (*report_progress)(uint64_t bytes_completed, uint64_t bytes_total);

    /**
     * @brief Reports a custom telemetry metric (e.g. "gpu_core_util_pct", "vram_used_mb").
     */
    void (*report_telemetry)(const char* metric_key, double metric_val);
} UruHostApi;

/**
 * @brief Metadata for a file entry within an archive stream.
 */
typedef struct UruFileMeta {
    const char* filename;         /**< Original filename (e.g. "market_feed_20261107.itch") */
    const char* extension;        /**< Extension including dot (e.g. ".las", ".dcm") */
    const char* mime_type;        /**< MIME type string if detected (e.g. "application/dicom") */
    uint64_t uncompressed_size;   /**< Total file size in bytes */
    uint64_t stream_offset;       /**< Byte offset within stream */
} UruFileMeta;

/**
 * @brief Frozen Stable C-ABI Plugin Boundary interface definition.
 * Backward compatible with ABI v1 while extending capabilities for industrial v2 plugins.
 */
typedef struct UruPluginInterface {
    /**
     * @brief Set to URU_PLUGIN_ABI_VERSION (1 or 2).
     */
    uint32_t abi_version;

    /**
     * @brief Unique alphanumeric plugin identifier (e.g. "uru-fin-tick").
     */
    const char* plugin_name;

    /**
     * @brief Target industry domain (see UruPluginDomain enum).
     */
    uint32_t domain_id;

    /**
     * @brief ABI v1 Initialization (deprecated, use init_v2 if abi_version == 2).
     */
    int32_t (*init)(void);

    /**
     * @brief Called when plugin is unloaded. Free all contexts, streams, and allocated VRAM here.
     */
    int32_t (*shutdown)(void);

    /**
     * @brief Stateless chunk transformation function (Supported across ABI v1 and v2).
     *
     * @param input Pointer to contiguous input bytes.
     * @param input_len Length of input data in bytes.
     * @param output Pointer to caller-allocated buffer where output should be written.
     * @param output_capacity Capacity of output buffer in bytes.
     * @param out_written Pointer to receive the actual number of bytes written.
     */
    int32_t (*process_chunk)(
        const uint8_t* input,
        size_t input_len,
        uint8_t* output,
        size_t output_capacity,
        size_t* out_written
    );

    /* ========================================================================= */
    /* EXTENDED ABI v2 FUNCTIONS (Optional - set to NULL if unsupported)         */
    /* ========================================================================= */

    /**
     * @brief ABI v2 Rich Initialization with Host API services.
     */
    int32_t (*init_v2)(const UruHostApi* host);

    /**
     * @brief Inverse chunk transformation (decompression / re-interleaving).
     */
    int32_t (*invert_chunk)(
        const uint8_t* input,
        size_t input_len,
        uint8_t* output,
        size_t output_capacity,
        size_t* out_written
    );

    /**
     * @brief Builds a lightweight in-archive sub-second query index.
     * Enables applications to query records (e.g. stock symbol, patient ID, 3D spatial bbox)
     * in O(1) time without decompressing the full archive.
     */
    int32_t (*build_domain_index)(
        const UruFileMeta* meta,
        const uint8_t* data,
        size_t data_len,
        uint8_t* index_out,
        size_t index_capacity,
        size_t* index_written
    );

    /**
     * @brief Queries an embedded domain index.
     *
     * @param query_string User/API query (e.g. "SYMBOL=AAPL AND TIME >= 09:30:00")
     * @param index_data Pointer to index built by build_domain_index
     * @param index_len Length of index in bytes
     * @param match_offsets Output array of byte offsets matching query
     * @param max_matches Capacity of match_offsets array
     * @param num_matches Actual number of matches found
     */
    int32_t (*query_domain_index)(
        const char* query_string,
        const uint8_t* index_data,
        size_t index_len,
        uint64_t* match_offsets,
        size_t max_matches,
        size_t* num_matches
    );

    /**
     * @brief Content redaction / security pre-flight hook (DLP / HIPAA / GDPR).
     * Invoked prior to archiving to mask sensitive data, strip API keys, or pseudonymize PII.
     */
    int32_t (*security_redact)(
        const UruFileMeta* meta,
        uint8_t* data,
        size_t data_len,
        size_t* redacted_count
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
 * @brief Standard exported entry point function that every plugin dynamic library must export.
 */
URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void);

#ifdef __cplusplus
}
#endif

#endif /* URU_PLUGIN_H */
