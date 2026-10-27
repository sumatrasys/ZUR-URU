/*
 * Test harness for uru_dna_compact plugin
 */

#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>

// Forward declarations from uru_dna_compact.c
int32_t uru_dna_encode(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written);
int32_t uru_dna_decode(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written);

int main(void) {
    printf("Running Genomic DNA 2-Bit Compact Packer Tests...\n");

    // 1. Test Pure Nucleotide sequence (4:1 compression test)
    const char* pure_dna = 
        "AGCTTTTCATTCTGACTGCAACGGGCAATATGTCTCTGTGTGGATTAAAAAAAGAGTGTCTGATAGCAGC"
        "TTCTGAACTGGTTACCTGCCGTGAGTAAATTAAAATTTTATTGACTTAGGTCACTAAATACTTTAACCAA"
        "TATAGGCATAGCGCACAGACAGATAAAAATTACAGAGTACACAACATCCATGAAACGCATTAGCACCACC"
        "ATTACCACCACCATCACCATTACCACAGGTAACGGTGCGGGCTGACGCGTACAGGAAACACAGAAAAAAG";

    size_t pure_len = strlen(pure_dna);
    uint8_t enc_buf[2048];
    uint8_t dec_buf[2048];
    size_t enc_written = 0;
    size_t dec_written = 0;

    int32_t res = uru_dna_encode((const uint8_t*)pure_dna, pure_len, enc_buf, sizeof(enc_buf), &enc_written);
    assert(res == 0);
    printf("  ✔ Pure DNA encoded: %zu ASCII bytes -> %zu bytes (Packed bases: %zu bytes)\n",
        pure_len, enc_written, (pure_len + 3) / 4);

    res = uru_dna_decode(enc_buf, enc_written, dec_buf, sizeof(dec_buf), &dec_written);
    assert(res == 0);
    assert(dec_written == pure_len);
    assert(memcmp(pure_dna, dec_buf, pure_len) == 0);
    printf("  ✔ Pure DNA 100%% bit-exact match verified!\n");

    // 2. Test Realistic FASTA buffer with headers, newlines, lowercase bases, and N markers
    const char* fasta_data =
        ">NC_000913.3 Escherichia coli str. K-12 substr. MG1655\n"
        "AGCTTTTCATTCTGACTGCAACGGGCAATATGTCTCTGTGTGGATTAAAAAAAGAGTGTCTGATAGCAGC\n"
        "ttctgaactggttacctgccgtgagtaaattaaaattttattgacttaggtcactaaatactttaaccaa\n"
        "NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN\n"
        "TATAGGCATAGCGCACAGACAGATAAAAATTACAGAGTACACAACATCCATGAAACGCATTAGCACCACC\n";

    size_t fasta_len = strlen(fasta_data);
    res = uru_dna_encode((const uint8_t*)fasta_data, fasta_len, enc_buf, sizeof(enc_buf), &enc_written);
    assert(res == 0);
    printf("  ✔ FASTA sequence with headers and Ns encoded: %zu -> %zu bytes\n", fasta_len, enc_written);

    res = uru_dna_decode(enc_buf, enc_written, dec_buf, sizeof(dec_buf), &dec_written);
    assert(res == 0);
    assert(dec_written == fasta_len);
    assert(memcmp(fasta_data, dec_buf, fasta_len) == 0);
    printf("  ✔ FASTA with headers, newlines, lowercase, and Ns: 100%% bit-exact match verified!\n");

    printf("All Genomic DNA tests passed successfully!\n");
    return 0;
}
