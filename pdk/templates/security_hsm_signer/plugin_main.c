/*
 * URU Plugin Template: Security HSM & PKCS#11 Hardware Signer
 * Industry Domain: Banking / Defense / Legal Compliance / Cybersecurity
 */

#include "../../include/uru_plugin.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const UruHostApi* g_host = NULL;

static int32_t hsm_init_v2(const UruHostApi* host) {
    g_host = host;
    if (g_host && g_host->log_message) {
        g_host->log_message(URU_LOG_INFO, "uru-sec-hsm: Initialized PKCS#11 hardware security module driver.");
    }
    return URU_PLUGIN_OK;
}

static int32_t hsm_shutdown(void) {
    g_host = NULL;
    return URU_PLUGIN_OK;
}

static int32_t hsm_process_chunk(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    // Passthrough buffer streaming for hardware envelope
    memcpy(output, input, input_len);
    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "uru-sec-hsm",
    URU_DOMAIN_SECURITY_HSM,
    NULL,
    hsm_shutdown,
    hsm_process_chunk,
    hsm_init_v2,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}

