/*
 * Test harness for uru_audio_pcm plugin
 */

#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#include <math.h>

// Forward declarations from uru_audio_pcm.c
int32_t uru_audio_pcm_encode(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written);
int32_t uru_audio_pcm_decode(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written);

int main(void) {
    printf("Running Audio PCM Lossless Predictor Plugin Tests...\n");

    const size_t FRAMES = 16384;
    const size_t RAW_BYTES = FRAMES * 4; // 16-bit stereo

    int16_t* original_pcm = (int16_t*)malloc(RAW_BYTES);
    assert(original_pcm != NULL);

    // Synthesize a realistic stereo audio signal (harmonic sine wave with stereo panning)
    for (size_t i = 0; i < FRAMES; ++i) {
        double t = (double)i / 44100.0;
        double s1 = sin(2.0 * 3.14159265 * 440.0 * t); // 440 Hz
        double s2 = sin(2.0 * 3.14159265 * 880.0 * t) * 0.5; // 880 Hz harmonic
        int16_t sample_left = (int16_t)((s1 + s2) * 15000.0);
        int16_t sample_right = (int16_t)((s1 * 0.85 + s2 * 1.1) * 14000.0);

        original_pcm[i * 2] = sample_left;
        original_pcm[i * 2 + 1] = sample_right;
    }

    uint8_t* encoded_buf = (uint8_t*)malloc(RAW_BYTES + 1024);
    uint8_t* decoded_buf = (uint8_t*)malloc(RAW_BYTES + 1024);
    assert(encoded_buf && decoded_buf);

    size_t enc_written = 0;
    int32_t enc_status = uru_audio_pcm_encode((const uint8_t*)original_pcm, RAW_BYTES, encoded_buf, RAW_BYTES + 1024, &enc_written);
    assert(enc_status == 0);
    assert(enc_written > sizeof(int16_t) * 2 * FRAMES);

    printf("  ✔ Forward Mid-Side decorrelation & LPC prediction completed: %zu bytes\n", enc_written);

    size_t dec_written = 0;
    int32_t dec_status = uru_audio_pcm_decode(encoded_buf, enc_written, decoded_buf, RAW_BYTES + 1024, &dec_written);
    assert(dec_status == 0);
    assert(dec_written == RAW_BYTES);

    // Verify 100% bit-exact reconstruction
    int cmp = memcmp(original_pcm, decoded_buf, RAW_BYTES);
    assert(cmp == 0);
    printf("  ✔ Round-trip bit-exactness verified: 100%% identical match on %zu frames (%zu bytes)!\n", FRAMES, RAW_BYTES);

    free(original_pcm);
    free(encoded_buf);
    free(decoded_buf);

    printf("All Audio PCM tests passed successfully!\n");
    return 0;
}
