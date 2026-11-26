/*
 * SPDX-License-Identifier: Apache-2.0
 * Copyright (c) 2026 Saleesh (https://github.com/saleesh4u) — Sumatra Singularity (https://github.com/sumatrasys)
 * Licensed under the Apache License, Version 2.0 (the "License"); see LICENSE-APACHE and NOTICE.
 */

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
    char brand[64];
    char preferred_extension[16];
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

    /* Gracefully skip trailing namespaced attributes if present */
    if ((size_t)(p - buf) + 2 <= len) {
        uint16_t attr_count = read_u16_le(p); p += 2;
        for (uint16_t a = 0; a < attr_count; ++a) {
            if ((size_t)(p - buf) + 2 > len) break;
            uint16_t k_len = read_u16_le(p); p += 2;
            p += k_len;
            if ((size_t)(p - buf) + 4 > len) break;
            uint32_t v_len = read_u32_le(p); p += 4;
            p += v_len;
        }
    }

    *bytes_consumed = (size_t)(p - buf);
    return ZUR_OK;
}

static void parse_app_id_payload(const uint8_t* payload, size_t payload_len, char* out_brand, size_t brand_max, char* out_ext, size_t ext_max) {
    if (payload_len < 2) return;
    const uint8_t* p = payload;
    uint16_t brand_len = read_u16_le(p); p += 2;
    if ((size_t)(2 + brand_len) <= payload_len) {
        size_t c_len = brand_len < (brand_max - 1) ? brand_len : (brand_max - 1);
        memcpy(out_brand, p, c_len);
        out_brand[c_len] = '\0';
        p += brand_len;
        size_t rem = payload_len - (2 + brand_len);
        if (rem >= 6 + 2) {
            p += 6; // skip version [3 x u16]
            uint16_t ext_len = read_u16_le(p); p += 2;
            rem -= 8;
            if (rem >= ext_len) {
                size_t c_ext = ext_len < (ext_max - 1) ? ext_len : (ext_max - 1);
                memcpy(out_ext, p, c_ext);
                out_ext[c_ext] = '\0';
            }
        }
    }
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
                    } else if (inner.frame_type == ZUR_FRAME_APP_ID) {
                        parse_app_id_payload(body + 16, outer.stored_len - 16 - 32, arc->brand, sizeof(arc->brand), arc->preferred_extension, sizeof(arc->preferred_extension));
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

    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    long len = ftell(f);
    if (len < 64 + 128) {
        fclose(f);
        if (err) *err = ZUR_ERR_INVALID_ARG;
        return NULL;
    }

    // 1. Seek and verify 64-byte Header
    if (fseek(f, 0, SEEK_SET) != 0) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    zur_header_t header;
    if (fread(&header, 1, 64, f) != 64) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    if (memcmp(header.magic, ZUR_MAGIC, 8) != 0) {
        fclose(f);
        if (err) *err = ZUR_ERR_INVALID_MAGIC;
        return NULL;
    }
    uint32_t calc_hcrc = zur_crc32c((const uint8_t*)&header, 60);
    if (calc_hcrc != header.header_crc32c) {
        fclose(f);
        if (err) *err = ZUR_ERR_CHECKSUM_MISMATCH;
        return NULL;
    }

    // 2. Seek and verify 128-byte Footer without buffering archive payload
    if (fseek(f, len - 128, SEEK_SET) != 0) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    zur_footer_t footer;
    if (fread(&footer, 1, 128, f) != 128) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    if (memcmp(footer.footer_magic, ZUR_FOOTER_MAGIC, 8) != 0) {
        fclose(f);
        if (err) *err = ZUR_ERR_INVALID_MAGIC;
        return NULL;
    }
    uint32_t calc_fcrc = zur_crc32c((const uint8_t*)&footer, 124);
    if (calc_fcrc != footer.footer_crc32c) {
        fclose(f);
        if (err) *err = ZUR_ERR_CHECKSUM_MISMATCH;
        return NULL;
    }

    zur_archive_t* arc = (zur_archive_t*)calloc(1, sizeof(zur_archive_t));
    if (!arc) {
        fclose(f);
        if (err) *err = ZUR_ERR_IO;
        return NULL;
    }
    arc->header = header;
    arc->footer = footer;
    arc->mem_buffer = NULL;
    arc->mem_len = (size_t)len;
    arc->file_handle = f;

    size_t capacity = 64;
    arc->entries = (zur_entry_t*)malloc(capacity * sizeof(zur_entry_t));
    arc->entries_count = 0;

    // 3. Scan frame headers by seeking directly across frame offsets
    size_t offset = 64;
    while (offset + 24 <= (size_t)len - 128) {
        if (fseek(f, offset, SEEK_SET) != 0) break;
        zur_frame_outer_t outer;
        if (fread(&outer, 1, 24, f) != 24) break;

        if (memcmp(outer.frame_magic, ZUR_FRAME_MAGIC, 4) != 0) {
            offset++;
            continue;
        }

        uint32_t outer_crc = zur_crc32c((const uint8_t*)&outer, 20);
        if (outer_crc != outer.crc32c) {
            offset++;
            continue;
        }

        if (outer.stored_len >= 16 + 32) {
            zur_frame_inner_t inner;
            if (fread(&inner, 1, 16, f) == 16) {
                if (inner.frame_type == ZUR_FRAME_ENTRY) {
                    size_t payload_len = outer.stored_len - 16 - 32;
                    uint8_t* payload = (uint8_t*)malloc(payload_len);
                    if (payload) {
                        if (fread(payload, 1, payload_len, f) == payload_len) {
                            zur_entry_t entry;
                            memset(&entry, 0, sizeof(entry));
                            size_t consumed = 0;
                            if (parse_entry_record(payload, payload_len, &consumed, &entry) == ZUR_OK) {
                                if (arc->entries_count >= capacity) {
                                    capacity *= 2;
                                    arc->entries = (zur_entry_t*)realloc(arc->entries, capacity * sizeof(zur_entry_t));
                                }
                                arc->entries[arc->entries_count++] = entry;
                            }
                        }
                        free(payload);
                    }
                } else if (inner.frame_type == ZUR_FRAME_APP_ID) {
                    size_t payload_len = outer.stored_len - 16 - 32;
                    uint8_t* payload = (uint8_t*)malloc(payload_len);
                    if (payload) {
                        if (fread(payload, 1, payload_len, f) == payload_len) {
                            parse_app_id_payload(payload, payload_len, arc->brand, sizeof(arc->brand), arc->preferred_extension, sizeof(arc->preferred_extension));
                        }
                        free(payload);
                    }
                }
            }
        }

        offset += 24 + outer.stored_len;
    }

    rebuild_full_paths(arc);

    if (err) *err = ZUR_OK;
    return arc;
}

int zur_read_entry_chunk(zur_archive_t* arc, const zur_entry_t* entry, uint64_t offset, uint8_t* out_buf, size_t out_buf_len, size_t* out_len) {
    if (!arc || !entry || !out_buf || !out_len || out_buf_len == 0) {
        return ZUR_ERR_INVALID_ARG;
    }

    *out_len = 0;
    if (offset >= entry->file_size) {
        return ZUR_OK;
    }

    // Determine target slice length capped at remaining file bytes
    uint64_t rem = entry->file_size - offset;
    size_t to_read = (size_t)(rem < (uint64_t)out_buf_len ? rem : (uint64_t)out_buf_len);

    // If entry has no extents or file size is 0, nothing to read
    if (entry->extents_count == 0) {
        *out_len = 0;
        return ZUR_OK;
    }

    // Walk extents to locate the chunk covering the requested offset
    uint64_t cur_extent_start = 0;
    for (size_t i = 0; i < entry->extents_count; ++i) {
        const zur_extent_t* ext = &entry->extents[i];
        uint64_t ext_len = (ext->tag == 1) ? ext->hole_len : (uint64_t)ext->chunk.chunk_len;
        uint64_t cur_extent_end = cur_extent_start + ext_len;

        if (offset >= cur_extent_start && offset < cur_extent_end) {
            uint64_t in_ext_offset = offset - cur_extent_start;
            uint64_t avail_in_ext = ext_len - in_ext_offset;
            size_t copy_size = (size_t)(to_read < avail_in_ext ? to_read : avail_in_ext);

            if (ext->tag == 1) {
                // Sparse hole extent: fill with zeros
                memset(out_buf, 0, copy_size);
                *out_len = copy_size;
                return ZUR_OK;
            } else {
                // Chunk extent
                uint64_t raw_payload_pos = ext->chunk.block_frame_offset + 24 + 16 + ext->chunk.offset_in_raw_block + in_ext_offset;
                if (arc->file_handle) {
                    if (fseek(arc->file_handle, raw_payload_pos, SEEK_SET) == 0) {
                        size_t bytes_read = fread(out_buf, 1, copy_size, arc->file_handle);
                        *out_len = bytes_read;
                        return ZUR_OK;
                    }
                    return ZUR_ERR_IO;
                } else if (arc->mem_buffer && raw_payload_pos + copy_size <= arc->mem_len) {
                    memcpy(out_buf, arc->mem_buffer + raw_payload_pos, copy_size);
                    *out_len = copy_size;
                    return ZUR_OK;
                }
                return ZUR_ERR_IO;
            }
        }

        cur_extent_start = cur_extent_end;
    }

    return ZUR_OK;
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
    /* file_handle and mem_buffer are mutually exclusive:
     * - zur_open_file  sets file_handle, leaves mem_buffer NULL
     * - zur_open_memory sets mem_buffer (caller-owned), leaves file_handle NULL
     * Close or release each independently. */
    if (arc->file_handle) {
        fclose(arc->file_handle);
    }
    /* mem_buffer is caller-supplied to zur_open_memory; do NOT free it here. */
    free(arc);
}

const char* zur_get_brand(const zur_archive_t* arc) {
    return arc ? arc->brand : "";
}

const char* zur_get_preferred_extension(const zur_archive_t* arc) {
    return arc ? arc->preferred_extension : "";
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
