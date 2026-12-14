/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU DevSecOps Secret Scrub & Sanitizer Plugin
 * In-place redaction of API keys, AWS credentials, and private keys
 *
 * SPDX-License-Identifier: Apache-2.0 — Licensed under the Apache License, Version 2.0.
 */

#include "uru_plugin.h"
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdio.h>

static const char PLUGIN_NAME[] = "uru-secret-scrub-sanitizer";

static int32_t scrub_init(void) {
    return URU_PLUGIN_OK;
}

static int32_t scrub_shutdown(void) {
    return URU_PLUGIN_OK;
}

static inline bool is_alnum(uint8_t c) {
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9');
}

static inline bool is_upper_alnum(uint8_t c) {
    return (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9');
}

static const uint8_t* find_bytes(const uint8_t* haystack, size_t haystack_len, const char* needle, size_t needle_len) {
    if (needle_len == 0 || haystack_len < needle_len) return NULL;
    for (size_t i = 0; i <= haystack_len - needle_len; ++i) {
        if (haystack[i] == (uint8_t)needle[0] && memcmp(&haystack[i], needle, needle_len) == 0) {
            return &haystack[i];
        }
    }
    return NULL;
}

/**
 * FNV-1a 32-bit hash for reproducible masked audit tokens
 */
static uint32_t fnv1a_32(const uint8_t* data, size_t len) {
    uint32_t hash = 2166136261u;
    for (size_t i = 0; i < len; ++i) {
        hash ^= data[i];
        hash *= 16777619u;
    }
    return hash;
}

/**
 * In-place secret scanner and sanitizer
 */
int32_t uru_secret_scrub_process(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len + 1024) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    size_t in_idx = 0;
    size_t out_idx = 0;

    static const char AWS_PREFIX[] = "AKIA";
    static const char GHP_PREFIX[] = "ghp_";
    static const char BEARER_PREFIX[] = "Bearer ";
    static const char PRIVKEY_PREFIX[] = "-----BEGIN ";

    while (in_idx < input_len) {
        size_t remaining = input_len - in_idx;

        // 1. AWS Access Key (AKIA + 16 uppercase alphanumeric chars = 20 chars)
        if (remaining >= 20 && memcmp(&input[in_idx], AWS_PREFIX, 4) == 0) {
            bool valid = true;
            for (size_t k = 4; k < 20; ++k) {
                if (!is_upper_alnum(input[in_idx + k])) {
                    valid = false;
                    break;
                }
            }
            if (valid) {
                uint32_t h = fnv1a_32(&input[in_idx], 20);
                char mask[32];
                int n = snprintf(mask, sizeof(mask), "[REDACTED_AWS:%08x]", h);
                memcpy(&output[out_idx], mask, n);
                out_idx += n;
                in_idx += 20;
                continue;
            }
        }

        // 2. GitHub Personal Access Token (ghp_ + 36 alphanumeric chars = 40 chars)
        if (remaining >= 40 && memcmp(&input[in_idx], GHP_PREFIX, 4) == 0) {
            bool valid = true;
            for (size_t k = 4; k < 40; ++k) {
                if (!is_alnum(input[in_idx + k])) {
                    valid = false;
                    break;
                }
            }
            if (valid) {
                uint32_t h = fnv1a_32(&input[in_idx], 40);
                char mask[32];
                int n = snprintf(mask, sizeof(mask), "[REDACTED_GHP:%08x]", h);
                memcpy(&output[out_idx], mask, n);
                out_idx += n;
                in_idx += 40;
                continue;
            }
        }

        // 3. Bearer Token (Bearer + >= 24 token chars)
        if (remaining >= 32 && memcmp(&input[in_idx], BEARER_PREFIX, 7) == 0) {
            size_t token_len = 0;
            while (in_idx + 7 + token_len < input_len) {
                uint8_t c = input[in_idx + 7 + token_len];
                if (is_alnum(c) || c == '_' || c == '-' || c == '.') {
                    token_len++;
                } else {
                    break;
                }
            }
            if (token_len >= 24) {
                uint32_t h = fnv1a_32(&input[in_idx + 7], token_len);
                char mask[48];
                int n = snprintf(mask, sizeof(mask), "Bearer [REDACTED_TOKEN:%08x]", h);
                memcpy(&output[out_idx], mask, n);
                out_idx += n;
                in_idx += (7 + token_len);
                continue;
            }
        }

        // 4. PEM Private Key Blocks
        if (remaining >= 30 && memcmp(&input[in_idx], PRIVKEY_PREFIX, 11) == 0) {
            // Find end of line or end of header
            const char* end_hdr = "-----";
            const uint8_t* p = find_bytes(&input[in_idx + 11], remaining - 11, end_hdr, 5);
            if (p) {
                size_t hdr_span = (p - &input[in_idx]) + 5;
                // Check if it contains "PRIVATE KEY"
                if (find_bytes(&input[in_idx], hdr_span, "PRIVATE KEY", 11) != NULL) {
                    // Find END header
                    static const char END_MARK[] = "-----END ";
                    const uint8_t* pend = find_bytes(p + 5, input_len - (p + 5 - input), END_MARK, 9);
                    if (pend) {
                        const uint8_t* pend_close = find_bytes(pend + 9, input_len - (pend + 9 - input), "-----", 5);
                        if (pend_close) {
                            size_t total_key_len = (pend_close + 5) - &input[in_idx];
                            uint32_t h = fnv1a_32(&input[in_idx], total_key_len);
                            char mask[48];
                            int n = snprintf(mask, sizeof(mask), "[REDACTED_PRIVATE_KEY:%08x]", h);
                            memcpy(&output[out_idx], mask, n);
                            out_idx += n;
                            in_idx += total_key_len;
                            continue;
                        }
                    }
                }
            }
        }

        // Default byte copy
        output[out_idx++] = input[in_idx++];
    }

    *out_written = out_idx;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    .abi_version = URU_PLUGIN_ABI_VERSION,
    .plugin_name = PLUGIN_NAME,
    .domain_id = URU_DOMAIN_SECURITY_HSM,
    .init = scrub_init,
    .shutdown = scrub_shutdown,
    .process_chunk = uru_secret_scrub_process,
    .init_v2 = NULL,
    .invert_chunk = NULL,
    .build_domain_index = NULL,
    .query_domain_index = NULL,
    .security_redact = NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
