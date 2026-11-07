/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Reference C Plugin Starter
 */

#include "uru_plugin.h"
#include <string.h>
#include <stdio.h>

static const char PLUGIN_NAME[] = "uru-c-starter-transform";

static int32_t sample_init(void) {
    // Perform any device initialization, CPU feature check, or memory pool setup
    return URU_PLUGIN_OK;
}

static int32_t sample_shutdown(void) {
    // Release any resources allocated in sample_init()
    return URU_PLUGIN_OK;
}

static int32_t sample_process_chunk(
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

    // Example fast transform: inverts bytes with constant mask 0x5A
    for (size_t i = 0; i < input_len; ++i) {
        output[i] = input[i] ^ 0x5A;
    }

    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    PLUGIN_NAME,
    URU_DOMAIN_GENERAL,
    sample_init,
    sample_shutdown,
    sample_process_chunk,
    NULL,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
