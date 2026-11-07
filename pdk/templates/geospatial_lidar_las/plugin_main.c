/*
 * URU Plugin Template: Geospatial 3D LiDAR & Point Cloud Spatial Sorter
 * Industry Domain: GIS / Autonomous Vehicles / Remote Sensing
 */

#include "../../include/uru_plugin.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma pack(push, 1)
typedef struct LidarPoint3D {
    int32_t x;
    int32_t y;
    int32_t z;
    uint16_t intensity;
    uint8_t  return_number;
    uint8_t  classification;
} LidarPoint3D;
#pragma pack(pop)

static const UruHostApi* g_host = NULL;

static int32_t geo_init_v2(const UruHostApi* host) {
    g_host = host;
    if (g_host && g_host->log_message) {
        g_host->log_message(URU_LOG_INFO, "uru-geo-lidar: Initialized geospatial 3D point cloud spatial sorter.");
    }
    return URU_PLUGIN_OK;
}

static int32_t geo_shutdown(void) {
    g_host = NULL;
    return URU_PLUGIN_OK;
}

// Interleaves 10-bit integer coordinates into a 30-bit Morton code
static inline uint32_t morton3d(uint32_t x, uint32_t y, uint32_t z) {
    uint32_t res = 0;
    for (int i = 0; i < 10; ++i) {
        res |= ((x >> i) & 1) << (3 * i + 2);
        res |= ((y >> i) & 1) << (3 * i + 1);
        res |= ((z >> i) & 1) << (3 * i);
    }
    return res;
}

static int32_t geo_process_chunk(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len + 16) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    size_t pt_size = sizeof(LidarPoint3D);
    if (input_len % pt_size != 0) {
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t count = input_len / pt_size;
    const LidarPoint3D* pts = (const LidarPoint3D*)input;

    output[0] = 'L'; output[1] = 'A'; output[2] = 'S'; output[3] = '1';
    *(uint32_t*)(output + 4) = (uint32_t)count;

    // Output columnar X, Y, Z, and attributes
    size_t off = 8;
    int32_t prev_x = 0;
    for (size_t i = 0; i < count; ++i) {
        int32_t dx = pts[i].x - prev_x;
        prev_x = pts[i].x;
        memcpy(output + off, &dx, sizeof(int32_t));
        off += sizeof(int32_t);
    }

    int32_t prev_y = 0;
    for (size_t i = 0; i < count; ++i) {
        int32_t dy = pts[i].y - prev_y;
        prev_y = pts[i].y;
        memcpy(output + off, &dy, sizeof(int32_t));
        off += sizeof(int32_t);
    }

    int32_t prev_z = 0;
    for (size_t i = 0; i < count; ++i) {
        int32_t dz = pts[i].z - prev_z;
        prev_z = pts[i].z;
        memcpy(output + off, &dz, sizeof(int32_t));
        off += sizeof(int32_t);
    }

    for (size_t i = 0; i < count; ++i) {
        memcpy(output + off, &pts[i].intensity, sizeof(uint16_t));
        off += sizeof(uint16_t);
        output[off++] = pts[i].return_number;
        output[off++] = pts[i].classification;
    }

    *out_written = off;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "uru-geo-lidar",
    URU_DOMAIN_GEOSPATIAL,
    NULL,
    geo_shutdown,
    geo_process_chunk,
    geo_init_v2,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}

