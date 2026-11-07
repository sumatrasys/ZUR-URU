/*
 * URU macOS Virtual File System & Ghost-Mount Plugin
 * macFUSE & Apple FileProvider Integration
 */

#include "../../include/uru_plugin.h"
#include <stdio.h>
#include <string.h>
#include <stdlib.h>

static int32_t macos_vfs_init(void) {
    return URU_PLUGIN_OK;
}

static int32_t macos_vfs_shutdown(void) {
    return URU_PLUGIN_OK;
}

static int32_t macos_vfs_process(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    // Passthrough buffer streaming for VFS hydration
    memcpy(output, input, input_len);
    *out_written = input_len;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_macos_vfs_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "uru-vfs-macos",
    URU_DOMAIN_GENERAL,
    macos_vfs_init,
    macos_vfs_shutdown,
    macos_vfs_process,
    NULL,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_macos_vfs_plugin;
}

