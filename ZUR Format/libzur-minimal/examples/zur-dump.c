/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

#include "../include/libzur.h"
#include <stdio.h>
#include <inttypes.h>

int main(int argc, char** argv) {
    if (argc < 2) {
        fprintf(stderr, "Usage: %s <archive.zur>\n", argv[0]);
        return 1;
    }

    int err = 0;
    zur_archive_t* arc = zur_open_file(argv[1], &err);
    if (!arc) {
        fprintf(stderr, "Error opening .zur archive: error code %d\n", err);
        return 1;
    }

    const zur_header_t* header = zur_get_header(arc);
    const zur_footer_t* footer = zur_get_footer(arc);

    printf("====================================================\n");
    printf(".zur Universal Archive Inspection (libzur-minimal C99)\n");
    printf("====================================================\n");
    printf("Format Version:    v%u.%u\n", header->version_major, header->version_minor);
    printf("Container Profile: %u\n", header->profile);
    printf("Generation:        %" PRIu64 "\n", footer->generation);
    printf("Declared Entries:  %" PRIu64 "\n", footer->entry_count);
    printf("Total Raw Bytes:   %" PRIu64 " bytes\n", footer->total_raw_bytes);
    printf("Index Offset:      0x%" PRIx64 "\n", footer->index_offset);
    printf("Index Length:      %" PRIu64 " bytes\n", footer->index_length);

    printf("\nParsed Journal Entries (%zu entries found):\n", zur_entry_count(arc));
    printf("----------------------------------------------------\n");
    printf("%-6s | %-4s | %-10s | %s\n", "ID", "Type", "Size", "Path");
    printf("----------------------------------------------------\n");

    for (size_t i = 0; i < zur_entry_count(arc); ++i) {
        const zur_entry_t* e = zur_entry_by_index(arc, i);
        const char* type_str = (e->entry_type == ZUR_ENTRY_DIRECTORY) ? "DIR" : "FILE";
        printf("%-6" PRIu64 " | %-4s | %-10" PRIu64 " | %s\n",
               e->entry_id, type_str, e->file_size, e->full_path);
    }

    int verify_status = zur_verify_archive_integrity(arc);
    printf("----------------------------------------------------\n");
    printf("Cryptographic & Magic Integrity Check: %s\n",
           (verify_status == ZUR_OK) ? "PASS (100% OK)" : "FAIL");

    zur_close(arc);
    return 0;
}
