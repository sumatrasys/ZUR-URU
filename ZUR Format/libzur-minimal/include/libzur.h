/*
 * SPDX-License-Identifier: Apache-2.0
 * Copyright (c) 2026 Saleesh (https://github.com/saleesh4u) — Sumatra Singularity (https://github.com/sumatrasys)
 * Licensed under the Apache License, Version 2.0 (the "License"); see LICENSE-APACHE and NOTICE.
 */

#ifndef LIBZUR_H
#define LIBZUR_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Specification & Library Versioning */
#define LIBZUR_VERSION_MAJOR      0
#define LIBZUR_VERSION_MINOR      8
#define LIBZUR_VERSION_PATCH      3
#define LIBZUR_VERSION_STRING     "0.8.3-beta.1"
#define ZUR_SPEC_DRAFT            4
#define ZUR_WIRE_MAJOR            0
#define ZUR_WIRE_MINOR            8

/* Return and Error Codes */
#define ZUR_OK                    0
#define ZUR_ERR_INVALID_ARG      -1
#define ZUR_ERR_INVALID_MAGIC    -2
#define ZUR_ERR_CHECKSUM_MISMATCH -3
#define ZUR_ERR_CORRUPT_FRAME    -4
#define ZUR_ERR_IO               -5
#define ZUR_ERR_NOT_FOUND        -6
#define ZUR_ERR_UNSUPPORTED_VER  -7

/* Frame and Codec Constants */
#define ZUR_FRAME_BLOCK       0x01
#define ZUR_FRAME_ZERO        0x02
#define ZUR_FRAME_ENTRY       0x03
#define ZUR_FRAME_PARITY      0x04
#define ZUR_FRAME_INDEX_PAGE  0x05
#define ZUR_FRAME_PAGE_TABLE  0x06
#define ZUR_FRAME_SIGNATURE   0x07
#define ZUR_FRAME_KEYSLOTS    0x08
#define ZUR_FRAME_APP_ID      0x09
#define ZUR_FRAME_CHECKPOINT  0x0A
#define ZUR_FRAME_METADATA    0x0B
#define ZUR_FRAME_BLIND_IDX   0x0C
#define ZUR_FRAME_VORTEX      0x0D
#define ZUR_FRAME_SPATIAL     0x0E
#define ZUR_FRAME_FLIGHT_PLAN 0x0F

#define ZUR_CODEC_STORE       0x00
#define ZUR_CODEC_ZSTD        0x01

#define ZUR_ENTRY_FILE        0
#define ZUR_ENTRY_DIRECTORY   1
#define ZUR_ENTRY_SYMLINK     2
#define ZUR_ENTRY_HARDLINK    3

/* Wire Magic Constants */
extern const uint8_t ZUR_MAGIC[8];
extern const uint8_t ZUR_FRAME_MAGIC[4];
extern const uint8_t ZUR_FOOTER_MAGIC[8];

/* 64-byte Header */
#pragma pack(push, 1)
typedef struct {
    uint8_t  magic[8];
    uint16_t version_major;
    uint16_t version_minor;
    uint32_t header_len;
    uint64_t critical_features;
    uint64_t optional_features;
    uint8_t  container_uuid[16];
    uint8_t  profile;
    uint8_t  hash_alg;
    uint8_t  cdc_params;
    uint8_t  enc_suite;
    uint32_t max_block_raw;
    uint32_t reserved;
    uint32_t header_crc32c;
} zur_header_t;

/* 24-byte Outer Frame Header */
typedef struct {
    uint8_t  frame_magic[4];
    uint32_t stored_len;
    uint64_t seq;
    uint32_t reserved;
    uint32_t crc32c;
} zur_frame_outer_t;

/* 16-byte Inner Frame Header */
typedef struct {
    uint8_t  frame_type;
    uint8_t  flags;
    uint16_t codec;
    uint32_t raw_len;
    uint32_t aux;
    uint32_t reserved;
} zur_frame_inner_t;

/* 128-byte Footer */
typedef struct {
    uint8_t  footer_magic[8];
    uint64_t generation;
    uint64_t index_offset;
    uint64_t index_length;
    uint8_t  index_hash[32];
    uint8_t  root_hash[32];
    uint64_t prev_footer_offset;
    uint64_t total_raw_bytes;
    uint64_t entry_count;
    uint32_t reserved;
    uint32_t footer_crc32c;
} zur_footer_t;
#pragma pack(pop)

typedef struct {
    uint8_t  chunk_id[32];
    uint64_t block_frame_offset;
    uint32_t offset_in_raw_block;
    uint32_t chunk_len;
} zur_chunk_desc_t;

typedef struct {
    uint8_t tag; // 0 = Chunk, 1 = Hole
    zur_chunk_desc_t chunk;
    uint64_t hole_len;
} zur_extent_t;

typedef struct {
    uint64_t entry_id;
    uint64_t parent_id;
    uint8_t  entry_type;
    char     name[256];
    char     full_path[1024];
    uint32_t mode;
    int64_t  mtime_nanos;
    uint64_t file_size;
    uint8_t  file_blake3[32];
    size_t   extents_count;
    zur_extent_t* extents;
} zur_entry_t;

typedef struct zur_archive zur_archive_t;

/* Archive Lifecycle Operations */
zur_archive_t* zur_open_memory(const uint8_t* buffer, size_t len, int* err);
zur_archive_t* zur_open_file(const char* path, int* err);
void           zur_close(zur_archive_t* arc);

/* Traversal and Index Querying */
size_t             zur_entry_count(const zur_archive_t* arc);
const zur_entry_t* zur_entry_by_index(const zur_archive_t* arc, size_t index);
const zur_entry_t* zur_entry_by_path(const zur_archive_t* arc, const char* path);
const zur_header_t* zur_get_header(const zur_archive_t* arc);
const zur_footer_t* zur_get_footer(const zur_archive_t* arc);
const char*         zur_get_brand(const zur_archive_t* arc);
const char*         zur_get_preferred_extension(const zur_archive_t* arc);

/* Integrity Verification */
int zur_verify_archive_integrity(const zur_archive_t* arc);

/* Fast Checksums & Data Streaming */
uint32_t zur_crc32c(const uint8_t* data, size_t len);
int      zur_read_entry_chunk(zur_archive_t* arc, const zur_entry_t* entry, uint64_t offset, uint8_t* out_buf, size_t out_buf_len, size_t* out_len);

#ifdef __cplusplus
}
#endif

#endif /* LIBZUR_H */
