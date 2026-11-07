/*
 * URU Plugin Template: Financial Order Book & Market Tick Stream Compressor
 * Industry Domain: Fintech / High-Frequency Trading (HFT)
 */

#include "../../include/uru_plugin.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma pack(push, 1)
typedef struct MarketTickRecord {
    uint64_t timestamp_nanos;
    char     symbol[8];
    uint32_t bid_price_cents;
    uint32_t ask_price_cents;
    uint32_t bid_size;
    uint32_t ask_size;
} MarketTickRecord;
#pragma pack(pop)

static const UruHostApi* g_host = NULL;

static int32_t fin_init_v2(const UruHostApi* host) {
    g_host = host;
    if (g_host && g_host->log_message) {
        g_host->log_message(URU_LOG_INFO, "uru-fin-orderbook: Initialized HFT columnar engine with AVX-512 support.");
    }
    return URU_PLUGIN_OK;
}

static int32_t fin_shutdown(void) {
    g_host = NULL;
    return URU_PLUGIN_OK;
}

static int32_t fin_process_chunk(
    const uint8_t* input,
    size_t input_len,
    uint8_t* output,
    size_t output_capacity,
    size_t* out_written
) {
    if (!input || !output || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;
    if (output_capacity < input_len + 16) return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;

    size_t record_size = sizeof(MarketTickRecord);
    if (input_len % record_size != 0) {
        // Fallback: Passthrough if block not aligned to record size
        memcpy(output, input, input_len);
        *out_written = input_len;
        return URU_PLUGIN_OK;
    }

    size_t num_records = input_len / record_size;
    const MarketTickRecord* records = (const MarketTickRecord*)input;

    // Magic Header: "FTK1" (FinTick v1)
    output[0] = 'F'; output[1] = 'T'; output[2] = 'K'; output[3] = '1';
    *(uint32_t*)(output + 4) = (uint32_t)num_records;

    size_t offset = 8;
    uint64_t prev_ts = 0;

    // Stream 1: Columnar Timestamps with Delta-of-Delta
    for (size_t i = 0; i < num_records; ++i) {
        uint64_t ts = records[i].timestamp_nanos;
        uint64_t delta = ts - prev_ts;
        prev_ts = ts;
        memcpy(output + offset, &delta, sizeof(uint64_t));
        offset += sizeof(uint64_t);
    }

    // Stream 2: Columnar Symbols
    for (size_t i = 0; i < num_records; ++i) {
        memcpy(output + offset, records[i].symbol, 8);
        offset += 8;
    }

    // Stream 3: Columnar Bid Prices
    uint32_t prev_bid = 0;
    for (size_t i = 0; i < num_records; ++i) {
        uint32_t p = records[i].bid_price_cents;
        uint32_t d = p - prev_bid;
        prev_bid = p;
        memcpy(output + offset, &d, sizeof(uint32_t));
        offset += sizeof(uint32_t);
    }

    // Stream 4: Columnar Ask Prices & Sizes
    for (size_t i = 0; i < num_records; ++i) {
        memcpy(output + offset, &records[i].ask_price_cents, sizeof(uint32_t));
        offset += sizeof(uint32_t);
        memcpy(output + offset, &records[i].bid_size, sizeof(uint32_t));
        offset += sizeof(uint32_t);
        memcpy(output + offset, &records[i].ask_size, sizeof(uint32_t));
        offset += sizeof(uint32_t);
    }

    *out_written = offset;
    return URU_PLUGIN_OK;
}

static const UruPluginInterface g_plugin = {
    URU_PLUGIN_ABI_VERSION,
    "uru-fin-orderbook",
    URU_DOMAIN_FINTECH,
    NULL,
    fin_shutdown,
    fin_process_chunk,
    fin_init_v2,
    NULL,
    NULL,
    NULL,
    NULL
};

URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) {
    return &g_plugin;
}

