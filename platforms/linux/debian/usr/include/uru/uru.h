/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Project Contact: Sumatra Singularity (https://github.com/sumatrasys)
 * Target Repository: https://github.com/sumatrasys/ZUR-URU
 */

/**
 * @file uru.h
 * @brief High-Throughput URU Compression & Archive Universal C-ABI Header
 * @copyright (c) 2026 Saleesh (https://github.com/saleesh4u) — Sumatra Singularity (https://github.com/sumatrasys). Licensed under Apache-2.0 (see LICENSE-APACHE & NOTICE).
 */

#ifndef URU_H
#define URU_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

#define URU_OK                    0
#define URU_ERR_INVALID_ARG      -1
#define URU_ERR_EXECUTION        -2
#define URU_ERR_VERIFICATION     -3
#define URU_ERR_BUFFER_TOO_SMALL -4
#define URU_ERR_PANIC            -5

/**
 * @brief Returns the semver version string of the compiled URU library.
 */
const char* uru_version(void);

/**
 * @brief Probes host hardware topology and returns JSON string.
 *
 * @param out_buf Pre-allocated buffer for JSON output.
 * @param out_buf_len Size in bytes of out_buf.
 * @return URU_OK on success, negative error code on failure.
 */
int32_t uru_probe_hardware_json(char* out_buf, size_t out_buf_len);

/**
 * @brief Extracts an archive (.zur, .tar, .tar.zst, .zip, etc.) safely.
 *
 * @param archive_path Path to the archive file on disk.
 * @param out_dir Destination directory for extracted contents.
 * @param max_memory Optional human-readable memory limit (e.g. "512MB", "4GB", or NULL).
 * @param err_buf Pre-allocated buffer for error message string on failure (nullable).
 * @param err_buf_len Size of err_buf.
 * @return URU_OK on success, negative error code on failure.
 */
int32_t uru_extract(
    const char* archive_path,
    const char* out_dir,
    const char* max_memory,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Creates an archive from a list of input files or directories.
 *
 * @param archive_path Path of the target archive to generate.
 * @param input_paths Array of null-terminated paths to include.
 * @param input_count Number of elements in input_paths.
 * @param codec Codec name ("zstd", "store", etc., or NULL for default).
 * @param level Compression level (1 to 22, or 0 for default).
 * @param sign_key_path Path to Ed25519 private key for signing (nullable).
 * @param err_buf Pre-allocated buffer for error message string (nullable).
 * @param err_buf_len Size of err_buf.
 * @return URU_OK on success, negative error code on failure.
 */
int32_t uru_create(
    const char* archive_path,
    const char* const* input_paths,
    size_t input_count,
    const char* codec,
    int32_t level,
    const char* sign_key_path,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Verifies cryptographic and structural integrity of an archive.
 *
 * @param archive_path Path to archive to inspect.
 * @param pubkey_hex Hex-encoded 32-byte Ed25519 public key (nullable).
 * @param out_root_hash Output buffer to receive 64-char hex root hash (nullable).
 * @param out_root_hash_len Size of out_root_hash buffer (at least 65 bytes).
 * @param err_buf Pre-allocated buffer for error messages (nullable).
 * @param err_buf_len Size of err_buf.
 * @return URU_OK on success, negative error code on failure.
 */
int32_t uru_verify(
    const char* archive_path,
    const char* pubkey_hex,
    char* out_root_hash,
    size_t out_root_hash_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Calculates Shannon entropy and generates bucket distribution across archive chunks.
 *
 * @param archive_path Path to archive file.
 * @param out_entropy Pointer to receive overall Shannon entropy (0.0 to 8.0).
 * @param out_buckets Array to receive bucketed normalized entropy (0-100 scale).
 * @param bucket_count Number of buckets in out_buckets.
 * @param err_buf Pre-allocated buffer for error messages (nullable).
 * @param err_buf_len Size of err_buf.
 * @return URU_OK on success, negative error code on failure.
 */
int32_t uru_entropy_analysis(
    const char* archive_path,
    double* out_entropy,
    uint32_t* out_buckets,
    size_t bucket_count,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Lists entries in an archive and returns JSON array of entry metadata.
 *
 * @param archive_path Path to the archive file on disk.
 * @param out_buf Pre-allocated buffer for JSON output. If NULL, required length is returned.
 * @param out_buf_len Size in bytes of out_buf.
 * @param err_buf Pre-allocated buffer for error message string on failure (nullable).
 * @param err_buf_len Size of err_buf.
 * @return URU_OK (0) or required byte length on query, negative error code on failure.
 */
int32_t uru_list_json(
    const char* archive_path,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Identifies file format using the compiled PRONOM technical signature registry.
 */
int32_t uru_pronom_identify_file(
    const char* file_path,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Audits archive preservation health score and regulatory compliance.
 */
int32_t uru_archive_intelligence_audit(
    const char* archive_path,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Salvages recognized files from damaged or unindexed archives using PRONOM file carving.
 */
int32_t uru_archive_forensic_carve(
    const char* damaged_archive_path,
    const char* salvage_dest_dir,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Generates in-archive preview, decoded text, and base64 image thumbnail.
 */
int32_t uru_archive_get_entry_preview(
    const char* archive_path,
    const char* entry_name,
    size_t max_bytes,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Compares two archives and generates semantic diff report with delta metrics.
 */
int32_t uru_archive_semantic_diff(
    const char* archive_a,
    const char* archive_b,
    char* out_buf,
    size_t out_buf_len,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Converts an existing archive into a standalone self-extracting executable (.exe).
 */
int32_t uru_archive_create_sfx(
    const char* archive_path,
    const char* sfx_output_path,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Mounts an archive as a virtual user-mode drive.
 */
int32_t uru_vfs_mount_archive(
    const char* archive_path,
    const char* mount_point,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Mounts a remote cloud archive (HTTP/HTTPS/S3 Range Request) as a virtual user-mode drive.
 */
int32_t uru_vfs_mount_cloud_url(
    const char* url,
    const char* mount_point,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Unmounts a previously mounted virtual user-mode drive.
 */
/**
 * @brief Checks if Windows Projected File System (ProjFS) is supported and available on this OS.
 * @return 1 if supported, 0 otherwise.
 */
int32_t uru_vfs_is_projfs_supported(void);

/**
 * @brief Mounts an archive directly into a target folder using Windows Projected File System (ProjFS) without kernel drivers.
 */
int32_t uru_vfs_mount_projfs(
    const char* archive_path,
    const char* mount_dir,
    char* err_buf,
    size_t err_buf_len
);

/**
 * @brief Unmounts a ProjFS virtual projected directory.
 */
int32_t uru_vfs_unmount_projfs(
    const char* mount_dir,
    char* err_buf,
    size_t err_buf_len
);

#ifdef __cplusplus
}
#endif

#endif /* URU_H */
