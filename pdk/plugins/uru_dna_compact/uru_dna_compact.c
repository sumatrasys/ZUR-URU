/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Genomic DNA 2-Bit Compact Packer Plugin
 * 4:1 Lossless compaction for FASTA/FASTQ nucleotide datasets
 *
 * SPDX-License-Identifier: Apache-2.0 — Licensed under the Apache License, Version 2.0.
 */

#include "uru_plugin.h"
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdbool.h>

static const char PLUGIN_NAME[] = "uru-dna-compact-packer";
#define UDNA_MAGIC 0x414E4455 /* "UDNA" in Little Endian */

#pragma pack(push, 1)
typedef struct {
    uint32_t magic;          /* "UDNA" */
    uint32_t original_len;   /* Original ASCII length */
    uint32_t packed_len;     /* 2-bit packed bytes */
    uint32_t escape_count;   /* Number of non-standard/case/newline escapes */
} UdnaHeader;

typedef struct {
    uint32_t offset;
    uint8_t character;
} UdnaEscape;
#pragma pack(pop)

static int32_t dna_init(void) {
    return URU_PLUGIN_OK;
}

static int32_t dna_shutdown(void) {
    return URU_PLUGIN_OK;
}

static inline uint8_t base_to_2bit(uint8_t c) {
    switch (c) {
        case 'A': case 'a': return 0x00;
        case 'C': case 'c': return 0x01;
        case 'G': case 'g': return 0x02;
        case 'T': case 't': case 'U': case 'u': return 0x03;
        default: return 0x00; // Will be recorded in escape table
    }
}

static inline uint8_t twobit_to_base(uint8_t b) {
    static const uint8_t BASES[4] = {'A', 'C', 'G', 'T'};
    return BASES[b & 0x03];
}

static inline bool is_standard_upper_base(uint8_t c) {
    return (c == 'A' || c == 'C' || c == 'G' || c == 'T');
}

/**
 * Encodes ASCII nucleotide chunk into 2-bit packed UDNA format
 */
int32_t uru_dna_encode(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (input_len < 16) {
        if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    // Heuristic: check if chunk looks like DNA / FASTA data (at least 60% A, C, G, T, N, or newline)
    size_t dna_chars = 0;
    for (size_t i = 0; i < input_len && i < 1024; ++i) {
        uint8_t c = input[i];
        if (c == 'A' || c == 'C' || c == 'G' || c == 'T' ||
            c == 'a' || c == 'c' || c == 'g' || c == 't' ||
            c == 'N' || c == 'n' || c == '\n' || c == '\r' || c == '>') {
            dna_chars++;
        }
    }
    size_t sample_len = input_len < 1024 ? input_len : 1024;
    if (dna_chars * 100 / sample_len < 60) {
        // Not genomic data, pass-through cleanly
        if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t packed_bytes = (input_len + 3) / 4;
    uint8_t* packed_data = (uint8_t*)calloc(packed_bytes, 1);
    UdnaEscape* escapes = (UdnaEscape*)malloc(input_len * sizeof(UdnaEscape));

    if (!packed_data || !escapes) {
        free(packed_data); free(escapes);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    size_t esc_count = 0;

    for (size_t i = 0; i < input_len; ++i) {
        uint8_t c = input[i];
        uint8_t val = base_to_2bit(c);

        size_t byte_idx = i / 4;
        size_t bit_shift = (i % 4) * 2;
        packed_data[byte_idx] |= (val << bit_shift);

        // Record escape if character is not a standard uppercase A, C, G, T
        if (!is_standard_upper_base(c)) {
            escapes[esc_count].offset = (uint32_t)i;
            escapes[esc_count].character = c;
            esc_count++;
        }
    }

    size_t total_out = sizeof(UdnaHeader) + packed_bytes + (esc_count * sizeof(UdnaEscape));
    if (output_capacity < total_out) {
        free(packed_data); free(escapes);
        return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
    }

    UdnaHeader* hdr = (UdnaHeader*)output;
    hdr->magic = UDNA_MAGIC;
    hdr->original_len = (uint32_t)input_len;
    hdr->packed_len = (uint32_t)packed_bytes;
    hdr->escape_count = (uint32_t)esc_count;

    uint8_t* out_ptr = output + sizeof(UdnaHeader);
    memcpy(out_ptr, packed_data, packed_bytes);
    out_ptr += packed_bytes;

    if (esc_count > 0) {
        memcpy(out_ptr, escapes, esc_count * sizeof(UdnaEscape));
    }

    free(packed_data);
    free(escapes);

    *out_written = total_out;
    return URU_PLUGIN_OK;
}

/**
 * Decodes UDNA packed format back to exact original ASCII nucleotide sequence
 */
int32_t uru_dna_decode(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (input_len < sizeof(UdnaHeader)) return URU_PLUGIN_ERR_INVALID_ARG;

    const UdnaHeader* hdr = (const UdnaHeader*)input;
    if (hdr->magic != UDNA_MAGIC) {
        if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    uint32_t orig_len = hdr->original_len;
    uint32_t packed_len = hdr->packed_len;
    uint32_t esc_count = hdr->escape_count;

    if (output_capacity < orig_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    const uint8_t* packed_ptr = input + sizeof(UdnaHeader);
    const UdnaEscape* esc_ptr = (const UdnaEscape*)(packed_ptr + packed_len);

    // Step 1: Unpack 2-bit standard bases
    for (size_t i = 0; i < orig_len; ++i) {
        size_t byte_idx = i / 4;
        size_t bit_shift = (i % 4) * 2;
        uint8_t val = (packed_ptr[byte_idx] >> bit_shift) & 0x03;
        output[i] = twobit_to_base(val);
    }

    // Step 2: Restore exact escapes (case, Ns, headers, newlines)
    for (size_t e = 0; e < esc_count; ++e) {
        uint32_t off = esc_ptr[e].offset;
        if (off < orig_len) {
            output[off] = esc_ptr[e].character;
        }
    }

    *out_written = orig_len;
    return URU_PLUGIN_OK;
}

static int32_t process_chunk_entry(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (input_len >= sizeof(UdnaHeader)) {
        const UdnaHeader* hdr = (const UdnaHeader*)input;
        if (hdr->magic == UDNA_MAGIC) {
            return uru_dna_decode(input, input_len, output, output_capacity, out_written);
        }
    }
    return uru_dna_encode(input, input_len, output, output_capacity, out_written);
}

static const UruPluginInterface g_plugin = {
    .abi_version = URU_PLUGIN_ABI_VERSION,
    .plugin_name = PLUGIN_NAME,
    .domain_id = URU_DOMAIN_HEALTHCARE,
    .init = dna_init,
    .shutdown = dna_shutdown,
    .process_chunk = process_chunk_entry,
    .init_v2 = NULL,
    .invert_chunk = uru_dna_decode,
    .build_domain_index = NULL,
    .query_domain_index = NULL,
    .security_redact = NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
