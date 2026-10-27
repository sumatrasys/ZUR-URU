/*
 * Test harness for uru_secret_scrub plugin
 */

#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>

// Forward declaration from uru_secret_scrub.c
int32_t uru_secret_scrub_process(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written);

int main(void) {
    printf("Running DevSecOps Secret Scrub & Sanitizer Plugin Tests...\n");

    const char* sample_log =
        "[2026-10-17 14:00:00] INFO Starting microservice worker node #4\n"
        "[2026-10-17 14:00:01] DEBUG Authenticating with AWS S3: aws_access_key=AKIAIOSFODNN7EXAMPLE region=us-east-1\n"
        "[2026-10-17 14:00:02] DEBUG GitHub sync token: ghp_1234567890abcdefghijklmnopqrstuvwxyz\n"
        "[2026-10-17 14:00:03] AUTH Header: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.e30.t-IDcSemACt8x4iTMCda8Yhe3iZaWbvV5XKSTbuAn0M\n"
        "[2026-10-17 14:00:04] DUMP Client SSL Certificate Key:\n"
        "-----BEGIN RSA PRIVATE KEY-----\n"
        "MIIEowIBAAKCAQEA0abcdefghijklmnopqrstuvwxyz1234567890ABCDEF==\n"
        "-----END RSA PRIVATE KEY-----\n"
        "[2026-10-17 14:00:05] INFO Processing complete. Clean shutdown.\n";

    size_t in_len = strlen(sample_log);
    uint8_t out_buf[4096];
    size_t out_written = 0;

    int32_t res = uru_secret_scrub_process((const uint8_t*)sample_log, in_len, out_buf, sizeof(out_buf), &out_written);
    assert(res == 0);
    out_buf[out_written] = '\0';

    printf("Sanitized Output:\n---\n%s---\n", (char*)out_buf);

    // Verify all secrets are completely scrubbed from output
    assert(strstr((char*)out_buf, "AKIAIOSFODNN7EXAMPLE") == NULL);
    assert(strstr((char*)out_buf, "ghp_1234567890abcdefghijklmnopqrstuvwxyz") == NULL);
    assert(strstr((char*)out_buf, "t-IDcSemACt8x4iTMCda8Yhe3iZaWbvV5XKSTbuAn0M") == NULL);
    assert(strstr((char*)out_buf, "MIIEowIBAAKCAQEA0") == NULL);

    // Verify redaction tags are present
    assert(strstr((char*)out_buf, "[REDACTED_AWS:") != NULL);
    assert(strstr((char*)out_buf, "[REDACTED_GHP:") != NULL);
    assert(strstr((char*)out_buf, "[REDACTED_TOKEN:") != NULL);
    assert(strstr((char*)out_buf, "[REDACTED_PRIVATE_KEY:") != NULL);

    // Verify non-secret log messages are fully preserved
    assert(strstr((char*)out_buf, "Starting microservice worker node #4") != NULL);
    assert(strstr((char*)out_buf, "Processing complete. Clean shutdown.") != NULL);

    printf("  ✔ All AWS, GitHub, Bearer tokens, and RSA keys scrubbed!\n");
    printf("  ✔ Non-secret log messages preserved!\n");
    printf("All Secret Scrub tests passed successfully!\n");
    return 0;
}
