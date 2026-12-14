/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Audio PCM Lossless Predictor Plugin
 * High-performance 16-bit Stereo PCM decorrelation & 2nd-order LPC filter
 *
 * SPDX-License-Identifier: Apache-2.0 — Licensed under the Apache License, Version 2.0.
 */

#include "uru_plugin.h"
#include <string.h>
#include <stdint.h>
#include <stdlib.h>

static const char PLUGIN_NAME[] = "uru-audio-pcm-filter";
#define APCM_MAGIC 0x4D435041 /* "APCM" in Little Endian */

#pragma pack(push, 1)
typedef struct {
    uint32_t magic;         /* "APCM" */
    uint16_t channels;      /* 2 = Stereo */
    uint16_t bits_per_sample; /* 16 */
    uint32_t sample_count;  /* Total stereo sample frames */
} ApcmHeader;
#pragma pack(pop)

static int32_t audio_init(void) {
    return URU_PLUGIN_OK;
}

static int32_t audio_shutdown(void) {
    return URU_PLUGIN_OK;
}

/**
 * Lossless Mid-Side Integer Transform (Ladder Wavelet)
 * Guaranteed exact integer reversibility without loss:
 *   Side = L - R
 *   Mid  = (L + R) >> 1
 * Reverse:
 *   R = Mid - (Side >> 1)
 *   L = R + Side
 */
static void decorrelate_stereo(
    const int16_t* interleaved,
    size_t frames,
    int16_t* mid,
    int16_t* side
) {
    for (size_t i = 0; i < frames; ++i) {
        int32_t l = interleaved[i * 2];
        int32_t r = interleaved[i * 2 + 1];

        int32_t s = l - r;
        int32_t m = (l + r) >> 1;

        side[i] = (int16_t)s;
        mid[i] = (int16_t)m;
    }
}

static void correlate_stereo(
    const int16_t* mid,
    const int16_t* side,
    size_t frames,
    int16_t* interleaved
) {
    for (size_t i = 0; i < frames; ++i) {
        int32_t m = mid[i];
        int32_t s = side[i];

        int32_t r = m - (s >> 1);
        int32_t l = r + s;

        interleaved[i * 2] = (int16_t)l;
        interleaved[i * 2 + 1] = (int16_t)r;
    }
}

/**
 * 2nd-order Linear Prediction Residual Filter
 *   Pred_i = 2 * X_{i-1} - X_{i-2}
 *   Residual_i = X_i - Pred_i
 */
static void lpc2_forward(const int16_t* in, size_t n, int16_t* out) {
    if (n == 0) return;
    out[0] = in[0];
    if (n == 1) return;
    out[1] = in[1] - in[0];

    for (size_t i = 2; i < n; ++i) {
        int32_t pred = (2 * (int32_t)in[i - 1]) - (int32_t)in[i - 2];
        out[i] = (int16_t)((int32_t)in[i] - pred);
    }
}

static void lpc2_inverse(const int16_t* in, size_t n, int16_t* out) {
    if (n == 0) return;
    out[0] = in[0];
    if (n == 1) return;
    out[1] = in[1] + in[0];

    for (size_t i = 2; i < n; ++i) {
        int32_t pred = (2 * (int32_t)out[i - 1]) - (int32_t)out[i - 2];
        out[i] = (int16_t)((int32_t)in[i] + pred);
    }
}

/**
 * Encodes raw 16-bit stereo PCM chunk into APCM decorrelated format
 */
int32_t uru_audio_pcm_encode(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;

    // Check if input can be 16-bit stereo PCM (must be multiple of 4 bytes)
    size_t frame_bytes = 4;
    size_t frames = input_len / frame_bytes;

    if (frames < 4) {
        // Too small for audio prediction, pass-through
        if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t header_len = sizeof(ApcmHeader);
    size_t payload_len = frames * frame_bytes;
    size_t total_out = header_len + payload_len;

    if (output_capacity < total_out) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    // Allocate scratch buffers for mid and side channels
    int16_t* mid_raw = (int16_t*)malloc(frames * sizeof(int16_t));
    int16_t* side_raw = (int16_t*)malloc(frames * sizeof(int16_t));
    int16_t* mid_res = (int16_t*)malloc(frames * sizeof(int16_t));
    int16_t* side_res = (int16_t*)malloc(frames * sizeof(int16_t));

    if (!mid_raw || !side_raw || !mid_res || !side_res) {
        free(mid_raw); free(side_raw); free(mid_res); free(side_res);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    // Step 1: Mid-Side Decorrelation
    decorrelate_stereo((const int16_t*)input, frames, mid_raw, side_raw);

    // Step 2: Linear Prediction Residual Filter
    lpc2_forward(mid_raw, frames, mid_res);
    lpc2_forward(side_raw, frames, side_res);

    // Step 3: Write APCM Header
    ApcmHeader* hdr = (ApcmHeader*)output;
    hdr->magic = APCM_MAGIC;
    hdr->channels = 2;
    hdr->bits_per_sample = 16;
    hdr->sample_count = (uint32_t)frames;

    // Step 4: Write Mid channel residuals followed by Side channel residuals (planar separation)
    uint8_t* payload = output + header_len;
    memcpy(payload, mid_res, frames * sizeof(int16_t));
    memcpy(payload + frames * sizeof(int16_t), side_res, frames * sizeof(int16_t));

    free(mid_raw);
    free(side_raw);
    free(mid_res);
    free(side_res);

    *out_written = total_out;
    return URU_PLUGIN_OK;
}

/**
 * Decodes APCM chunk back to original 16-bit interleaved stereo PCM
 */
int32_t uru_audio_pcm_decode(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (input_len < sizeof(ApcmHeader)) return URU_PLUGIN_ERR_INVALID_ARG;

    const ApcmHeader* hdr = (const ApcmHeader*)input;
    if (hdr->magic != APCM_MAGIC) {
        // Not an APCM header, raw pass-through
        if (output_capacity < input_len) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t frames = hdr->sample_count;
    size_t raw_pcm_bytes = frames * 4;

    if (output_capacity < raw_pcm_bytes) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    const uint8_t* payload = input + sizeof(ApcmHeader);
    const int16_t* mid_res = (const int16_t*)payload;
    const int16_t* side_res = (const int16_t*)(payload + frames * sizeof(int16_t));

    int16_t* mid_raw = (int16_t*)malloc(frames * sizeof(int16_t));
    int16_t* side_raw = (int16_t*)malloc(frames * sizeof(int16_t));
    if (!mid_raw || !side_raw) {
        free(mid_raw); free(side_raw);
        return URU_PLUGIN_ERR_EXECUTION;
    }

    // Step 1: Inverse LPC prediction
    lpc2_inverse(mid_res, frames, mid_raw);
    lpc2_inverse(side_res, frames, side_raw);

    // Step 2: Inverse Mid-Side correlation into output interleaved buffer
    correlate_stereo(mid_raw, side_raw, frames, (int16_t*)output);

    free(mid_raw);
    free(side_raw);

    *out_written = raw_pcm_bytes;
    return URU_PLUGIN_OK;
}

static int32_t process_chunk_entry(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    // If chunk already has APCM magic, decode it; otherwise encode it!
    if (input_len >= sizeof(ApcmHeader)) {
        const ApcmHeader* hdr = (const ApcmHeader*)input;
        if (hdr->magic == APCM_MAGIC) {
            return uru_audio_pcm_decode(input, input_len, output, output_capacity, out_written);
        }
    }
    return uru_audio_pcm_encode(input, input_len, output, output_capacity, out_written);
}

static const UruPluginInterface g_plugin = {
    .abi_version = URU_PLUGIN_ABI_VERSION,
    .plugin_name = PLUGIN_NAME,
    .domain_id = URU_DOMAIN_MEDIA_VFX,
    .init = audio_init,
    .shutdown = audio_shutdown,
    .process_chunk = process_chunk_entry,
    .init_v2 = NULL,
    .invert_chunk = uru_audio_pcm_decode,
    .build_domain_index = NULL,
    .query_domain_index = NULL,
    .security_redact = NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}
