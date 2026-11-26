/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Plugin Development Kit (PDK) - C++20 Modern Header-Only Framework
 * Provides RAII, zero-copy std::span abstractions, typed domain metadata,
 * and seamless C-ABI v2 boundary mapping.
 *
 * SPDX-License-Identifier: Apache-2.0
 * Licensed under the Apache License, Version 2.0 (see LICENSE-APACHE & NOTICE).
 */

#ifndef URU_PLUGIN_HPP
#define URU_PLUGIN_HPP

#include "uru_plugin.h"

#include <cstdint>
#include <cstddef>
#include <string>
#include <string_view>
#include <span>
#include <vector>
#include <memory>
#include <stdexcept>
#include <functional>
#include <optional>

namespace uru {

/**
 * @brief Strong enum class for industry domains matching ABI v2.
 */
enum class Domain : uint32_t {
    General      = URU_DOMAIN_GENERAL,
    FinTech      = URU_DOMAIN_FINTECH,
    Healthcare   = URU_DOMAIN_HEALTHCARE,
    Geospatial   = URU_DOMAIN_GEOSPATIAL,
    AiMl         = URU_DOMAIN_AI_ML,
    MediaVfx     = URU_DOMAIN_MEDIA_VFX,
    SecurityHsm  = URU_DOMAIN_SECURITY_HSM
};

/**
 * @brief High-level typed result struct for chunk transformation.
 */
struct TransformResult {
    int32_t status_code{URU_PLUGIN_OK};
    size_t bytes_written{0};

    [[nodiscard]] bool ok() const noexcept { return status_code == URU_PLUGIN_OK; }
};

/**
 * @brief Lightweight view of an entry being archived.
 */
struct FileMetaView {
    std::string_view filename;
    std::string_view extension;
    std::string_view mime_type;
    uint64_t uncompressed_size{0};
    uint64_t stream_offset{0};

    static FileMetaView from_c(const UruFileMeta* meta) noexcept {
        if (!meta) return {};
        return FileMetaView{
            meta->filename ? meta->filename : "",
            meta->extension ? meta->extension : "",
            meta->mime_type ? meta->mime_type : "",
            meta->uncompressed_size,
            meta->stream_offset
        };
    }
};

/**
 * @brief Host context wrapper providing safe logging, telemetry, and DMA pinned allocation.
 */
class HostContext {
public:
    explicit HostContext(const UruHostApi* api = nullptr) : m_api(api) {}

    void log(int level, std::string_view msg) const noexcept {
        if (m_api && m_api->log_message) {
            std::string null_term(msg);
            m_api->log_message(level, null_term.c_str());
        }
    }

    void log_info(std::string_view msg) const noexcept { log(URU_LOG_INFO, msg); }
    void log_warn(std::string_view msg) const noexcept { log(URU_LOG_WARN, msg); }
    void log_error(std::string_view msg) const noexcept { log(URU_LOG_ERROR, msg); }

    void report_progress(uint64_t completed, uint64_t total) const noexcept {
        if (m_api && m_api->report_progress) {
            m_api->report_progress(completed, total);
        }
    }

    void report_telemetry(std::string_view key, double val) const noexcept {
        if (m_api && m_api->report_telemetry) {
            std::string k(key);
            m_api->report_telemetry(k.c_str(), val);
        }
    }

    [[nodiscard]] void* alloc_pinned(size_t bytes) const noexcept {
        if (m_api && m_api->alloc_pinned) {
            return m_api->alloc_pinned(bytes);
        }
        return nullptr;
    }

    void free_pinned(void* ptr) const noexcept {
        if (m_api && m_api->free_pinned && ptr) {
            m_api->free_pinned(ptr);
        }
    }

private:
    const UruHostApi* m_api;
};

/**
 * @brief Abstract modern C++ base class for URU plugins.
 * Inherit from this class and register with URU_REGISTER_CPP_PLUGIN(DerivedClass).
 */
class Plugin {
public:
    virtual ~Plugin() = default;

    [[nodiscard]] virtual std::string_view name() const noexcept = 0;
    [[nodiscard]] virtual Domain domain() const noexcept { return Domain::General; }

    virtual bool initialize(const HostContext& host) { return true; }
    virtual void shutdown() noexcept {}

    /**
     * @brief Forward chunk processing (e.g. byte shuffle, preconditioning, or hardware encoding).
     */
    virtual TransformResult process_chunk(std::span<const uint8_t> input, std::span<uint8_t> output) = 0;

    /**
     * @brief Inverse chunk processing (e.g. un-shuffle, restore original bytes).
     */
    virtual TransformResult invert_chunk(std::span<const uint8_t> input, std::span<uint8_t> output) {
        return {URU_PLUGIN_ERR_UNSUPPORTED_DATA, 0};
    }

    /**
     * @brief Builds domain-specific sub-second index.
     */
    virtual TransformResult build_index(const FileMetaView& meta, std::span<const uint8_t> data, std::span<uint8_t> index_out) {
        return {URU_PLUGIN_OK, 0};
    }

    /**
     * @brief Queries embedded index without decompressing full archive.
     */
    virtual std::vector<uint64_t> query_index(std::string_view query, std::span<const uint8_t> index_data) {
        return {};
    }

    /**
     * @brief Security and content redaction hook (HIPAA / GDPR / PII).
     */
    virtual size_t redact_content(const FileMetaView& meta, std::span<uint8_t> data) {
        return 0;
    }
};

namespace detail {

template <typename T>
class PluginAdapter {
public:
    static inline std::unique_ptr<T> instance;
    static inline std::string name_storage;
    static inline UruPluginInterface interface_storage{};

    static int32_t init_thunk() {
        if (!instance) instance = std::make_unique<T>();
        return URU_PLUGIN_OK;
    }

    static int32_t init_v2_thunk(const UruHostApi* host) {
        if (!instance) instance = std::make_unique<T>();
        HostContext ctx(host);
        return instance->initialize(ctx) ? URU_PLUGIN_OK : URU_PLUGIN_ERR_EXECUTION;
    }

    static int32_t shutdown_thunk() {
        if (instance) {
            instance->shutdown();
            instance.reset();
        }
        return URU_PLUGIN_OK;
    }

    static int32_t process_chunk_thunk(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written) {
        if (!instance) return URU_PLUGIN_ERR_EXECUTION;
        if (!in || !out || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;

        auto res = instance->process_chunk(std::span<const uint8_t>(in, in_len), std::span<uint8_t>(out, out_cap));
        *out_written = res.bytes_written;
        return res.status_code;
    }

    static int32_t invert_chunk_thunk(const uint8_t* in, size_t in_len, uint8_t* out, size_t out_cap, size_t* out_written) {
        if (!instance) return URU_PLUGIN_ERR_EXECUTION;
        if (!in || !out || !out_written) return URU_PLUGIN_ERR_INVALID_ARG;

        auto res = instance->invert_chunk(std::span<const uint8_t>(in, in_len), std::span<uint8_t>(out, out_cap));
        *out_written = res.bytes_written;
        return res.status_code;
    }

    static int32_t build_index_thunk(const UruFileMeta* meta, const uint8_t* data, size_t data_len, uint8_t* idx_out, size_t idx_cap, size_t* idx_written) {
        if (!instance) return URU_PLUGIN_ERR_EXECUTION;
        if (!data || !idx_out || !idx_written) return URU_PLUGIN_ERR_INVALID_ARG;

        auto meta_view = FileMetaView::from_c(meta);
        auto res = instance->build_index(meta_view, std::span<const uint8_t>(data, data_len), std::span<uint8_t>(idx_out, idx_cap));
        *idx_written = res.bytes_written;
        return res.status_code;
    }

    static int32_t query_index_thunk(const char* query, const uint8_t* idx_data, size_t idx_len, uint64_t* match_offsets, size_t max_matches, size_t* num_matches) {
        if (!instance) return URU_PLUGIN_ERR_EXECUTION;
        if (!query || !idx_data || !match_offsets || !num_matches) return URU_PLUGIN_ERR_INVALID_ARG;

        auto matches = instance->query_index(query, std::span<const uint8_t>(idx_data, idx_len));
        size_t count = std::min(matches.size(), max_matches);
        for (size_t i = 0; i < count; ++i) {
            match_offsets[i] = matches[i];
        }
        *num_matches = count;
        return URU_PLUGIN_OK;
    }

    static int32_t security_redact_thunk(const UruFileMeta* meta, uint8_t* data, size_t data_len, size_t* redacted_count) {
        if (!instance) return URU_PLUGIN_ERR_EXECUTION;
        if (!data || !redacted_count) return URU_PLUGIN_ERR_INVALID_ARG;

        auto meta_view = FileMetaView::from_c(meta);
        *redacted_count = instance->redact_content(meta_view, std::span<uint8_t>(data, data_len));
        return URU_PLUGIN_OK;
    }

    static const UruPluginInterface* get_interface() {
        if (!instance) instance = std::make_unique<T>();

        name_storage = std::string(instance->name());
        interface_storage.abi_version = URU_PLUGIN_ABI_VERSION_2;
        interface_storage.plugin_name = name_storage.c_str();
        interface_storage.domain_id = static_cast<uint32_t>(instance->domain());
        interface_storage.init = init_thunk;
        interface_storage.init_v2 = init_v2_thunk;
        interface_storage.shutdown = shutdown_thunk;
        interface_storage.process_chunk = process_chunk_thunk;
        interface_storage.invert_chunk = invert_chunk_thunk;
        interface_storage.build_domain_index = build_index_thunk;
        interface_storage.query_domain_index = query_index_thunk;
        interface_storage.security_redact = security_redact_thunk;

        return &interface_storage;
    }
};

} // namespace detail

} // namespace uru

/**
 * @brief Macro to register a modern C++ URU plugin.
 */
#define URU_REGISTER_CPP_PLUGIN(PluginClass) \
    extern "C" URU_PLUGIN_EXPORT const UruPluginInterface* uru_plugin_entry(void) { \
        return ::uru::detail::PluginAdapter<PluginClass>::get_interface(); \
    }

#endif /* URU_PLUGIN_HPP */

