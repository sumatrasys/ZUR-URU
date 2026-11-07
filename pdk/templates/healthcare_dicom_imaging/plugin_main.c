/*
 * URU Plugin Template: Healthcare DICOM Medical Imaging & Bitplane Splitter
 * Industry Domain: Healthcare / Medical Imaging / PACS
 */

#include "../../include/uru_plugin.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const UruHostApi* g_host = NULL;

static int32_t dicom_init_v2(const UruHostApi* host) {
    g_host = host;
    if (g_host && g_host->log_message) {
        g_host->log_message(URU_LOG_INFO, "uru-med-dicom: Initialized medical 16-bit imaging bitplane engine.");
    }
    return URU_PLUGIN_OK;
}

static int32_t dicom_shutdown(void) {
    g_host = NULL;
    return URU_PLUGIN_OK;
}

static int32_t dicom_process_chunk(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len + 8) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    // Check if even length (16-bit samples)
    if (input_len % 2 != 0) {
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t num_pixels = input_len / 2;
    output[0] = 'D'; output[1] = 'C'; output[2] = 'M'; output[3] = '1';
    *(uint32_t*)(output + 4) = (uint32_t)num_pixels;

    uint8_t* high_plane = output + 8;
    uint8_t* low_plane  = output + 8 + num_pixels;

    // Bitplane de-interleave: separate MSB and LSB
    for (size_t i = 0; i < num_pixels; ++i) {
        low_plane[i]  = input[2 * i];
        high_plane[i] = input[2 * i + 1];
    }

    *out_written = 8 + 2 * num_pixels;
    return URU_PLUGIN_OK;
}

static int32_t dicom_redact(
    const UruFileMeta* meta,
    uint8_t* data,
    size_t data_len,
    size_t* redacted_count
) {
    (void)meta;
    if (!data || !redacted_count) return URU_PLUGIN_ERR_INVALID_ARG;

    // Search and pseudonymize DICOM patient tag (0010,0010) Patient Name
    size_t count = 0;
    const uint8_t patient_tag[4] = { 0x10, 0x00, 0x10, 0x00 };
    for (size_t i = 0; i + 8 < data_len; ++i) {
        if (memcmp(data + i, patient_tag, 4) == 0) {
            uint16_t len = *(uint16_t*)(data + i + 6);
            if (i + 8 + len <= data_len && len > 0 && len < 64) {
                memset(data + i + 8, 'X', len);
                count++;
                i += 8 + len;
            }
        }
    }
    *redacted_count = count;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "uru-med-dicom",
    URU_DOMAIN_HEALTHCARE,
    NULL,
    dicom_shutdown,
    dicom_process_chunk,
    dicom_init_v2,
    NULL,
    NULL,
    NULL,
    dicom_redact
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}

