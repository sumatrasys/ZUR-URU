#include "../include/libzur.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

const uint8_t ZUR_MAGIC[8]        = { 0x89, 0x5A, 0x55, 0x52, 0x0D, 0x0A, 0x1A, 0x0A };
const uint8_t ZUR_FRAME_MAGIC[4]  = { 0x5A, 0x52, 0x46, 0x31 }; // 'ZRF1'
const uint8_t ZUR_FOOTER_MAGIC[8] = { 0x5A, 0x55, 0x52, 0x46, 0x4F, 0x4F, 0x54, 0x31 }; // 'ZURFOOT1'

static uint32_t CRC32_TABLE[256];
static int crc_table_initialized = 0;

static void init_crc_table(void) {
    for (uint32_t i = 0; i < 256; ++i) {
        uint32_t c = i;
        for (int k = 0; k < 8; ++k) {
            c = (c & 1) ? (0xEDB88320 ^ (c >> 1)) : (c >> 1);
        }
        CRC32_TABLE[i] = c;
    }
    crc_table_initialized = 1;
}

uint32_t zur_crc32c(const uint8_t* data, size_t len) {
    if (!crc_table_initialized) {
        init_crc_table();
    }
    uint32_t crc = 0xFFFFFFFF;
    for (size_t i = 0; i < len; ++i) {
        crc = CRC32_TABLE[(crc ^ data[i]) & 0xFF] ^ (crc >> 8);
    }
    return crc ^ 0xFFFFFFFF;
}


struct zur_archive {
    zur_header_t header;
    zur_footer_t footer;
    const uint8_t* mem_buffer;
    size_t mem_len;
    FILE* file_handle;
    size_t entries_count;
    zur_entry_t* entries;
};

/* Little-endian integer readers */
static uint16_t read_u16_le(const uint8_t* p) {
    return (uint16_t)p[0] | ((uint16_t)p[1] << 8);
}

static uint32_t read_u32_le(const uint8_t* p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) | ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static uint64_t read_u64_le(const uint8_t* p) {
    return (uint64_t)p[0] | ((uint64_t)p[1] << 8) | ((uint64_t)p[2] << 16) | ((uint64_t)p[3] << 24) |
           ((uint64_t)p[4] << 32) | ((uint64_t)p[5] << 40) | ((uint64_t)p[6] << 48) | ((uint64_t)p[7] << 56);
}

static int64_t read_i64_le(const uint8_t* p) {
    return (int64_t)read_u64_le(p);
}

static int parse_entry_record(const uint8_t* buf, size_t len, size_t* bytes_consumed, zur_entry_t* entry) {
    if (len < 8 + 8 + 1 + 4 + 8 + 8 + 32 + 2) {
        return ZUR_ERR_CORRUPT_FRAME;
    }

    const uint8_t* p = buf;
    entry->entry_id = read_u64_le(p); p += 8;
    entry->parent_id = read_u64_le(p); p += 8;
    entry->entry_type = *p++;
    entry->mode = read_u32_le(p); p += 4;
    entry->mtime_nanos = read_i64_le(p); p += 8;
    entry->file_size = read_u64_le(p); p += 8;
    memcpy(entry->file_blake3, p, 32); p += 32;

    uint16_t name_len = read_u16_le(p); p += 2;
    if ((size_t)(p - buf) + name_len + 4 > len) {
        return ZUR_ERR_CORRUPT_FRAME;
    }
    size_t copy_name_len = name_len < 255 ? name_len : 255;
    memcpy(entry->name, p, copy_name_len);
    entry->name[copy_name_len] = '\0';
    p += name_len;

    uint32_t ext_count = read_u32_le(p); p += 4;
    entry->extents_count = ext_count;
    entry->extents = NULL;

    if (ext_count > 0) {
        entry->extents = (zur_extent_t*)malloc(ext_count * sizeof(zur_extent_t));
        if (!entry->extents) return ZUR_ERR_IO;

        for (uint32_t i = 0; i < ext_count; ++i) {
            if ((size_t)(p - buf) + 1 + 48 > len) {
                free(entry->extents);
                entry->extents = NULL;
                return ZUR_ERR_CORRUPT_FRAME;
            }
            uint8_t tag = *p++;
            entry->extents[i].tag = tag;
            memcpy(entry->extents[i].chunk.chunk_id, p, 32); p += 32;
            entry->extents[i].chunk.block_frame_offset = read_u64_le(p); p += 8;
            entry->extents[i].chunk.offset_in_raw_block = read_u32_le(p); p += 4;
            entry->extents[i].chunk.chunk_len = read_u32_le(p); p += 4;
        }
    }

    *bytes_consumed = (size_t)(p - buf);
    return ZUR_OK;
}

static void rebuild_full_paths(zur_archive_t* arc) {
    for (size_t i = 0; i < arc->entries_count; ++i) {
        zur_entry_t* e = &arc->entries[i];
        char parts[16][256];
        int part_count = 0;

        snprintf(parts[part_count++], sizeof(parts[0]), "%s", e->name);
        uint64_t cur_parent = e->parent_id;

        while (cur_parent != 0 && part_count < 16) {
            bool found = false;
            for (size_t j = 0; j < arc->entries_count; ++j) {
                if (arc->entries[j].entry_id == cur_parent) {
                    snprintf(parts[part_count++], sizeof(parts[0]), "%s", arc->entries[j].name);
                    cur_parent = arc->entries[j].parent_id;
                    found = true;
                    break;
                }
            }
            if (!found) break;
        }

        e->full_path[0] = '\0';
        for (int p = part_count - 1; p >= 0; --p) {
            strncat(e->full_path, parts[p], sizeof(e->full_path) - strlen(e->full_path) - 1);
            if (p > 0) {
                strncat(e->full_path, "/", sizeof(e->full_path) - strlen(e->full_path) - 1);
            }
        }
    }
}

zur_archive_t* zur_open_memory(const uint8_t* buffer, size_t len, int* err) {
    if (!buffer || len < 64 + 128) {
        if (err) *err = ZUR_ERR_INVALID_ARG;
        return NULL;
    }

    // 1. Verify Header
    zur_header_t header;
    memcpy(&header, buffer, 64);
    if (memcmp(header.magic, ZUR_MAGIC, 8) != 0) {
        if (err) *err = ZUR_ERR_INVALID_MAGIC;
        return NULL;
    }
    uint32_t calc_hcrc = zur_crc32c(buffer, 60);
    if (calc_hcrc != header.header_crc32c) {
        if (err) *err = ZUR_ERR_CHECKSUM_MISMATCH;
        return NULL;
    }

    // 2. Verify Footer
    zur_footer_t footer;
    memcpy(&footer, buffer + len - 128, 128);
    if (memcmp(footer.footer_magic, ZUR_FOOTER_MAGIC, 8) != 0) {
        if (err) *err = ZUR_ERR_INVALID_MAGIC;
        return NULL;
    }
    uint32_t calc_fcrc = zur_crc32c(buffer + len - 128, 124);
    if (calc_fcrc != footer.footer_crc32c) {
        if (err) *err = ZUR_ERR_CHECKSUM_MISMATCH;
        return NULL;
    }

    zur_archive_t* arc = (zur_archive_t*)calloc(1, sizeof(zur_archive_t));
    if (!arc) {
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    arc->header = header;
    arc->footer = footer;
    arc->mem_buffer = buffer;
    arc->mem_len = len;

    // Scan ENTRY frames in append-only log
    size_t capacity = 64;
    arc->entries = (zur_entry_t*)malloc(capacity * sizeof(zur_entry_t));
    arc->entries_count = 0;

    size_t offset = 64;
    while (offset + 24 <= len) {
        if (memcmp(buffer + offset, ZUR_FRAME_MAGIC, 4) == 0) {
            zur_frame_outer_t outer;
            memcpy(&outer, buffer + offset, 24);
            uint32_t outer_crc = zur_crc32c(buffer + offset, 20);
            if (outer_crc == outer.crc32c && offset + 24 + outer.stored_len <= len) {
                const uint8_t* body = buffer + offset + 24;
                if (outer.stored_len >= 16 + 32) {
                    zur_frame_inner_t inner;
                    memcpy(&inner, body, 16);
                    if (inner.frame_type == ZUR_FRAME_ENTRY) {
                        zur_entry_t entry;
                        memset(&entry, 0, sizeof(entry));
                        size_t consumed = 0;
                        if (parse_entry_record(body + 16, outer.stored_len - 16 - 32, &consumed, &entry) == ZUR_OK) {
                            if (arc->entries_count >= capacity) {
                                capacity *= 2;
                                arc->entries = (zur_entry_t*)realloc(arc->entries, capacity * sizeof(zur_entry_t));
                            }
                            arc->entries[arc->entries_count++] = entry;
                        }
                    }
                }
                offset += 24 + outer.stored_len;
                continue;
            }
        }
        offset++;
    }

    rebuild_full_paths(arc);

    if (err) *err = ZUR_OK;
    return arc;
}

zur_archive_t* zur_open_file(const char* path, int* err) {
    FILE* f = fopen(path, "rb");
    if (!f) {
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }

    fseek(f, 0, SEEK_END);
    long len = ftell(f);
    if (len < 64 + 128) {
        fclose(f);
        if (err) *err = ZUR_ERR_INVALID_ARG;
        return NULL;
    }

    uint8_t* buf = (uint8_t*)malloc(len);
    if (!buf) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }

    fseek(f, 0, SEEK_SET);
    if (fread(buf, 1, len, f) != (size_t)len) {
        free(buf);
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }

    zur_archive_t* arc = zur_open_memory(buf, len, err);
    if (!arc) {
        free(buf);
        fclose(f);
        return NULL;
    }

    arc->file_handle = f;
    return arc;
}

void zur_close(zur_archive_t* arc) {
    if (!arc) return;
    for (size_t i = 0; i < arc->entries_count; ++i) {
        if (arc->entries[i].extents) {
            free(arc->entries[i].extents);
        }
    }
    if (arc->entries) {
        free(arc->entries);
    }
    if (arc->file_handle) {
        if (arc->mem_buffer) {
            free((void*)arc->mem_buffer);
        }
        fclose(arc->file_handle);
    }
    free(arc);
}

size_t zur_entry_count(const zur_archive_t* arc) {
    return arc ? arc->entries_count : 0;
}

const zur_entry_t* zur_entry_by_index(const zur_archive_t* arc, size_t index) {
    if (!arc || index >= arc->entries_count) return NULL;
    return &arc->entries[index];
}

const zur_entry_t* zur_entry_by_path(const zur_archive_t* arc, const char* path) {
    if (!arc || !path) return NULL;
    for (size_t i = 0; i < arc->entries_count; ++i) {
        if (strcmp(arc->entries[i].full_path, path) == 0 || strcmp(arc->entries[i].name, path) == 0) {
            return &arc->entries[i];
        }
    }
    return NULL;
}

const zur_header_t* zur_get_header(const zur_archive_t* arc) {
    return arc ? &arc->header : NULL;
}

const zur_footer_t* zur_get_footer(const zur_archive_t* arc) {
    return arc ? &arc->footer : NULL;
}

int zur_verify_archive_integrity(const zur_archive_t* arc) {
    if (!arc) return ZUR_ERR_INVALID_ARG;
    if (memcmp(arc->header.magic, ZUR_MAGIC, 8) != 0) return ZUR_ERR_INVALID_MAGIC;
    if (memcmp(arc->footer.footer_magic, ZUR_FOOTER_MAGIC, 8) != 0) return ZUR_ERR_INVALID_MAGIC;
    return ZUR_OK;
}
