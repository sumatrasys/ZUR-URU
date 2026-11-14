/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

/*
 * Copyright (c) 2026 Saleesh (https://github.com/saleesh4u) and Sumatra Singularity (https://github.com/sumatrasys)
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 */

#include "libzur.h"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

/*
 * libarchive internal definitions stub for upstream compatibility.
 * When compiled inside libarchive, these are supplied by archive_read_private.h
 */
#ifndef ARCHIVE_OK
#define ARCHIVE_OK          0
#define ARCHIVE_EOF         1
#define ARCHIVE_RETRY      (-10)
#define ARCHIVE_WARN       (-20)
#define ARCHIVE_FAILED     (-25)
#define ARCHIVE_FATAL      (-30)
#endif

#ifndef ARCHIVE_READ_FORMAT_ENCRYPTION_UNSUPPORTED
#define ARCHIVE_READ_FORMAT_ENCRYPTION_UNSUPPORTED -2
#define ARCHIVE_READ_FORMAT_ENCRYPTION_DONT_KNOW   -1
#endif

struct zur_archive_reader {
    zur_archive_t *arc;
    size_t current_entry_idx;
    uint64_t entry_bytes_read;
    uint8_t *decomp_buffer;
    size_t decomp_buffer_cap;
};

/*
 * Bidder: inspects the initial byte stream to determine format probability.
 * Returns bid strength (0 to 80 points).
 */
int
archive_read_format_zur_bid(const uint8_t *buffer, size_t len, int best_bid)
{
    if (best_bid >= 80) {
        return (-1);
    }

    if (len < 64) {
        return (0);
    }

    /* Verify 8-byte ZUR Magic */
    if (memcmp(buffer, ZUR_MAGIC, 8) != 0) {
        return (0);
    }

    /* Verify header CRC32C */
    uint32_t expected_crc = *(const uint32_t *)(buffer + 60);
    uint32_t calc_crc = zur_crc32c(buffer, 60);
    if (expected_crc != calc_crc) {
        return (0);
    }

    /* Confirmed .zur container */
    return (80);
}

/*
 * Parses the next header entry and populates metadata.
 */
int
archive_read_format_zur_read_header(struct zur_archive_reader *zur, const zur_entry_t **out_entry)
{
    if (!zur || !out_entry || !zur->arc) {
        return ARCHIVE_FATAL;
    }

    size_t total = zur_entry_count(zur->arc);
    if (zur->current_entry_idx >= total) {
        return ARCHIVE_EOF;
    }

    *out_entry = zur_entry_by_index(zur->arc, zur->current_entry_idx);
    zur->current_entry_idx++;
    zur->entry_bytes_read = 0;

    return ARCHIVE_OK;
}

/*
 * Streams uncompressed data blocks for the current entry to libarchive.
 */
int
archive_read_format_zur_read_data(
    struct zur_archive_reader *zur,
    const void **buff,
    size_t *size,
    int64_t *offset
)
{
    if (!zur || !buff || !size || !offset || !zur->arc) {
        return ARCHIVE_FATAL;
    }

    if (zur->current_entry_idx == 0) {
        return ARCHIVE_FAILED;
    }

    const zur_entry_t *entry = zur_entry_by_index(zur->arc, zur->current_entry_idx - 1);
    if (!entry) {
        return ARCHIVE_FATAL;
    }

    if (zur->entry_bytes_read >= entry->file_size) {
        *size = 0;
        return ARCHIVE_EOF;
    }

    size_t bytes_read = 0;
    int rc = zur_read_entry_chunk(
        zur->arc,
        entry,
        zur->entry_bytes_read,
        zur->decomp_buffer,
        zur->decomp_buffer_cap,
        &bytes_read
    );

    if (rc != ZUR_OK || bytes_read == 0) {
        *size = 0;
        return (zur->entry_bytes_read >= entry->file_size) ? ARCHIVE_EOF : ARCHIVE_FAILED;
    }

    *buff = zur->decomp_buffer;
    *size = bytes_read;
    *offset = (int64_t)zur->entry_bytes_read;
    zur->entry_bytes_read += bytes_read;

    return ARCHIVE_OK;
}

/*
 * Allocates and initializes the ZUR format reader state from memory.
 */
int
archive_read_support_format_zur_mem(const uint8_t *data, size_t size, struct zur_archive_reader **out_reader)
{
    if (!data || size < 64 + 128 || !out_reader) {
        return ARCHIVE_FATAL;
    }

    if (archive_read_format_zur_bid(data, size, 0) == 0) {
        return ARCHIVE_FATAL;
    }

    int err = 0;
    zur_archive_t *arc = zur_open_memory(data, size, &err);
    if (!arc || err != ZUR_OK) {
        return ARCHIVE_FAILED;
    }

    struct zur_archive_reader *zur = (struct zur_archive_reader *)calloc(1, sizeof(struct zur_archive_reader));
    if (!zur) {
        zur_close(arc);
        return ARCHIVE_FATAL;
    }

    zur->arc = arc;
    zur->current_entry_idx = 0;
    const zur_header_t *hdr = zur_get_header(arc);
    zur->decomp_buffer_cap = (hdr && hdr->max_block_raw > 0) ? hdr->max_block_raw : (4 * 1024 * 1024);
    zur->decomp_buffer = (uint8_t *)malloc(zur->decomp_buffer_cap);

    if (!zur->decomp_buffer) {
        zur_close(arc);
        free(zur);
        return ARCHIVE_FATAL;
    }

    *out_reader = zur;
    return ARCHIVE_OK;
}

/*
 * Cleans up allocated reader memory.
 */
void
archive_read_format_zur_cleanup(struct zur_archive_reader *zur)
{
    if (!zur) {
        return;
    }

    if (zur->decomp_buffer) {
        free(zur->decomp_buffer);
        zur->decomp_buffer = NULL;
    }

    if (zur->arc) {
        zur_close(zur->arc);
        zur->arc = NULL;
    }

    free(zur);
}
