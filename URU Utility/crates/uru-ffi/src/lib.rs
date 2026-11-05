// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! URU Universal C-ABI Shared & Static Library FFI
//!
//! Exposes a high-performance C ABI for integrating URU archive operations,
//! hardware telemetry probing, cryptographic verification, and Shannon entropy
//! analysis into C, C++, Python, Go, Node.js, and other languages.

use std::ffi::CStr;
use std::fs::File;
use std::io::Read;
use std::os::raw::c_char;
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};

use uru_core::{ArchiveFormat, ExtractionPolicy, MemoryGovernor, UruEngine};
use uru_hardware::HardwareTopology;

pub const URU_OK: i32 = 0;
pub const URU_ERR_INVALID_ARG: i32 = -1;
pub const URU_ERR_EXECUTION: i32 = -2;
pub const URU_ERR_VERIFICATION: i32 = -3;
pub const URU_ERR_BUFFER_TOO_SMALL: i32 = -4;
pub const URU_ERR_PANIC: i32 = -5;

fn write_to_c_buf(src: &str, dest: *mut c_char, dest_len: usize) -> i32 {
    let src_bytes = src.as_bytes();
    if dest.is_null() || dest_len == 0 {
        return (src_bytes.len() + 1) as i32;
    }
    if src_bytes.len() >= dest_len {
        // Return required buffer capacity (+ null terminator) so callers can resize dynamically
        return (src_bytes.len() + 1) as i32;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(src_bytes.as_ptr(), dest as *mut u8, src_bytes.len());
        *dest.add(src_bytes.len()) = 0;
    }
    URU_OK
}

fn set_error(err_buf: *mut c_char, err_buf_len: usize, msg: &str) {
    if !err_buf.is_null() && err_buf_len > 0 {
        let _ = write_to_c_buf(msg, err_buf, err_buf_len);
    }
}

unsafe fn c_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        None
    } else {
        CStr::from_ptr(ptr).to_str().ok()
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn parse_hex_32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 {
        return None;
    }
    let mut arr = [0u8; 32];
    for i in 0..32 {
        let byte = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
        arr[i] = byte;
    }
    Some(arr)
}

fn calculate_raw_shannon_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let len_f = data.len() as f64;
    let mut entropy = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len_f;
            entropy -= p * p.log2();
        }
    }
    entropy // 0.0 to 8.0 bits per byte
}

/// Returns the semver version string of the compiled URU library.
#[no_mangle]
pub extern "C" fn uru_version() -> *const c_char {
    // Use a lazy static NUL-terminated version string derived from Cargo.toml
    use std::sync::OnceLock;
    static VERSION_CSTR: OnceLock<std::ffi::CString> = OnceLock::new();
    let cstr = VERSION_CSTR.get_or_init(|| {
        std::ffi::CString::new(env!("CARGO_PKG_VERSION"))
            .unwrap_or_else(|_| std::ffi::CString::new("0.0.0").unwrap())
    });
    cstr.as_ptr()
}

/// Probes host hardware topology and returns JSON string.
#[no_mangle]
pub extern "C" fn uru_probe_hardware_json(out_buf: *mut c_char, out_buf_len: usize) -> i32 {
    let result = catch_unwind(|| {
        if out_buf.is_null() || out_buf_len == 0 {
            return URU_ERR_INVALID_ARG;
        }
        let topo = HardwareTopology::probe();
        let json = match serde_json::to_string(&topo) {
            Ok(j) => j,
            Err(_) => return URU_ERR_EXECUTION,
        };
        write_to_c_buf(&json, out_buf, out_buf_len)
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Extracts an archive safely to the destination directory.
#[no_mangle]
pub extern "C" fn uru_extract(
    archive_path: *const c_char,
    out_dir: *const c_char,
    max_memory: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "archive_path pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let out_str = match unsafe { c_to_str(out_dir) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "out_dir pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let governor = if let Some(mem_str) = unsafe { c_to_str(max_memory) } {
            let cores = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1);
            match MemoryGovernor::parse_size(mem_str) {
                Ok(bytes) => Some(MemoryGovernor::new(bytes, cores)),
                Err(e) => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        &format!("Invalid max_memory parameter: {}", e),
                    );
                    return URU_ERR_INVALID_ARG;
                }
            }
        } else {
            None
        };

        let policy = ExtractionPolicy::default();
        let arc_p = Path::new(arc_str);
        let out_p = Path::new(out_str);

        match UruEngine::extract_with_options(arc_p, out_p, &policy, None, governor.as_ref(), None)
        {
            Ok(_) => URU_OK,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Extraction failed: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Creates an archive with extended options including Post-Quantum cryptography and encryption passwords.
#[no_mangle]
pub extern "C" fn uru_create_ex(
    archive_path: *const c_char,
    input_paths: *const *const c_char,
    input_count: usize,
    _codec: *const c_char,
    level: i32,
    parity: u8,
    password: *const c_char,
    post_quantum: bool,
    sign_key_path: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "archive_path pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        if input_paths.is_null() || input_count == 0 {
            set_error(err_buf, err_buf_len, "input_paths cannot be null or empty");
            return URU_ERR_INVALID_ARG;
        }

        let mut sources = Vec::with_capacity(input_count);
        for i in 0..input_count {
            let p_ptr = unsafe { *input_paths.add(i) };
            match unsafe { c_to_str(p_ptr) } {
                Some(s) => sources.push(PathBuf::from(s)),
                None => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        &format!("input_paths[{}] is invalid", i),
                    );
                    return URU_ERR_INVALID_ARG;
                }
            }
        }

        let arc_p = Path::new(arc_str);

        // Determine archive format: honour explicit codec hint, fall back to extension detection.
        let format = if let Some(codec_str) = unsafe { c_to_str(_codec) } {
            match codec_str.to_lowercase().as_str() {
                "zur" | "application/x-zur-archive" => ArchiveFormat::Zur,
                "7z" | "sevenzip" | "application/x-7z-compressed" => ArchiveFormat::SevenZip,
                "rar" | "application/vnd.rar" | "application/x-rar-compressed" => {
                    ArchiveFormat::Rar
                }
                "zip" | "application/zip" => ArchiveFormat::Zip,
                "tar.gz" | "tgz" | "application/x-tar+gzip" => ArchiveFormat::TarGz,
                "tar.zst" | "tzst" | "application/x-tar+zstd" => ArchiveFormat::TarZst,
                _ => match UruEngine::detect_format(arc_p) {
                    Ok(f) => f,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("Format detection error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                },
            }
        } else {
            match UruEngine::detect_format(arc_p) {
                Ok(f) => f,
                Err(e) => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        &format!("Format detection error: {}", e),
                    );
                    return URU_ERR_EXECUTION;
                }
            }
        };

        let sign_key = if let Some(key_str) = unsafe { c_to_str(sign_key_path) } {
            match std::fs::read(key_str) {
                Ok(bytes) => {
                    if bytes.len() == 32 {
                        let mut arr = [0u8; 32];
                        arr.copy_from_slice(&bytes);
                        Some(arr)
                    } else if bytes.len() == 64 {
                        let mut arr = [0u8; 32];
                        arr.copy_from_slice(&bytes[..32]);
                        Some(arr)
                    } else {
                        set_error(err_buf, err_buf_len, "Signing key must be 32 raw bytes");
                        return URU_ERR_INVALID_ARG;
                    }
                }
                Err(e) => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        &format!("Failed to read sign key: {}", e),
                    );
                    return URU_ERR_INVALID_ARG;
                }
            }
        } else {
            None
        };

        let pwd_opt = unsafe { c_to_str(password) };
        let safe_level = if level <= 0 { 3 } else { level as u32 };

        match UruEngine::create_with_brand_and_pq(
            arc_p,
            &sources,
            format,
            safe_level,
            parity,
            pwd_opt,
            None,
            None,
            sign_key.as_ref(),
            None,
            post_quantum,
        ) {
            Ok(_) => URU_OK,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Archive creation error: {}", e),
                );
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Creates an archive from a list of input files or directories (backwards-compatible wrapper).
#[no_mangle]
pub extern "C" fn uru_create(
    archive_path: *const c_char,
    input_paths: *const *const c_char,
    input_count: usize,
    codec: *const c_char,
    level: i32,
    sign_key_path: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    uru_create_ex(
        archive_path,
        input_paths,
        input_count,
        codec,
        level,
        0,
        std::ptr::null(),
        false,
        sign_key_path,
        err_buf,
        err_buf_len,
    )
}

/// Returns 1 if archive is protected with NIST FIPS 203 ML-KEM-768 Post-Quantum security, 0 otherwise.
#[no_mangle]
pub extern "C" fn uru_archive_is_post_quantum(archive_path: *const c_char) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => return 0,
        };
        match UruEngine::is_archive_post_quantum(Path::new(arc_str)) {
            Ok(true) => 1,
            _ => 0,
        }
    });
    result.unwrap_or(0)
}

/// Verifies cryptographic and structural integrity of an archive.
#[no_mangle]
pub extern "C" fn uru_verify(
    archive_path: *const c_char,
    pubkey_hex: *const c_char,
    out_root_hash: *mut c_char,
    out_root_hash_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "archive_path pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let arc_p = Path::new(arc_str);
        let format = match UruEngine::detect_format(arc_p) {
            Ok(f) => f,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Failed to detect format: {}", e),
                );
                return URU_ERR_EXECUTION;
            }
        };

        let pubkey_bytes = if let Some(hex_str) = unsafe { c_to_str(pubkey_hex) } {
            match parse_hex_32(hex_str) {
                Some(pk) => Some(pk),
                None => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        "Public key must be 64 hexadecimal characters",
                    );
                    return URU_ERR_INVALID_ARG;
                }
            }
        } else {
            None
        };

        match format {
            ArchiveFormat::Zur => {
                let file = match File::open(arc_p) {
                    Ok(f) => f,
                    Err(e) => {
                        set_error(err_buf, err_buf_len, &format!("Failed to open file: {}", e));
                        return URU_ERR_EXECUTION;
                    }
                };

                let reader = match zur_core::ZurReader::open(file) {
                    Ok(r) => r,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("Failed to parse .zur archive: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };

                let root_hex = hex_encode(&reader.footer().root_hash);
                if !out_root_hash.is_null() && out_root_hash_len > 0 {
                    let _ = write_to_c_buf(&root_hex, out_root_hash, out_root_hash_len);
                }

                if pubkey_bytes.is_some() {
                    match UruEngine::verify_signature(arc_p, pubkey_bytes.as_ref()) {
                        Ok(true) => URU_OK,
                        Ok(false) => {
                            set_error(
                                err_buf,
                                err_buf_len,
                                "No matching or valid signature found for public key",
                            );
                            URU_ERR_VERIFICATION
                        }
                        Err(e) => {
                            set_error(
                                err_buf,
                                err_buf_len,
                                &format!("Signature verification failure: {}", e),
                            );
                            URU_ERR_VERIFICATION
                        }
                    }
                } else {
                    URU_OK
                }
            }
            _ => match UruEngine::list(arc_p) {
                Ok(_) => URU_OK,
                Err(e) => {
                    set_error(
                        err_buf,
                        err_buf_len,
                        &format!("Integrity test failed: {}", e),
                    );
                    URU_ERR_VERIFICATION
                }
            },
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Calculates Shannon entropy and generates bucket distribution across archive chunks.
#[no_mangle]
pub extern "C" fn uru_entropy_analysis(
    archive_path: *const c_char,
    out_entropy: *mut f64,
    out_buckets: *mut u32,
    bucket_count: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "archive_path pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let file = match File::open(arc_str) {
            Ok(f) => f,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Failed to open archive: {}", e),
                );
                return URU_ERR_EXECUTION;
            }
        };

        let mut reader = std::io::BufReader::new(file);
        let mut total_counts = [0usize; 256];
        let mut total_bytes = 0usize;

        let mut page_buf = [0u8; 4096];
        let mut bucket_entropies: Vec<f64> = Vec::new();

        while let Ok(n) = reader.read(&mut page_buf) {
            if n == 0 {
                break;
            }
            total_bytes += n;
            for &b in &page_buf[..n] {
                total_counts[b as usize] += 1;
            }
            let page_ent = calculate_raw_shannon_entropy(&page_buf[..n]) / 8.0; // 0.0 to 1.0
            bucket_entropies.push(page_ent);
        }

        if total_bytes == 0 {
            if !out_entropy.is_null() {
                unsafe {
                    *out_entropy = 0.0;
                }
            }
            return URU_OK;
        }

        // Global Shannon entropy (0.0 to 8.0 bits)
        let len_f = total_bytes as f64;
        let mut global_entropy = 0.0;
        for &c in &total_counts {
            if c > 0 {
                let p = c as f64 / len_f;
                global_entropy -= p * p.log2();
            }
        }

        if !out_entropy.is_null() {
            unsafe {
                *out_entropy = global_entropy;
            }
        }

        // Populate out_buckets with sampled distribution (0..100)
        if !out_buckets.is_null() && bucket_count > 0 {
            let total_pages = bucket_entropies.len();
            for i in 0..bucket_count {
                let val = if total_pages == 0 {
                    0u32
                } else {
                    let page_idx = (i * total_pages) / bucket_count;
                    (bucket_entropies[page_idx.min(total_pages - 1)] * 100.0).round() as u32
                };
                unsafe {
                    *out_buckets.add(i) = val;
                }
            }
        }

        URU_OK
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Lists archive contents and returns JSON array of entry metadata.
#[no_mangle]
pub extern "C" fn uru_list_json(
    archive_path: *const c_char,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "archive_path pointer is null or invalid UTF-8",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let arc_p = Path::new(arc_str);
        let list = match UruEngine::list(arc_p) {
            Ok(l) => l,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Failed to list archive: {}", e),
                );
                return URU_ERR_EXECUTION;
            }
        };

        let json = match serde_json::to_string(&list) {
            Ok(j) => j,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("JSON serialization error: {}", e),
                );
                return URU_ERR_EXECUTION;
            }
        };

        write_to_c_buf(&json, out_buf, out_buf_len)
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Identify format of a file on disk using PRONOM technical registry
#[no_mangle]
pub unsafe extern "C" fn uru_pronom_identify_file(
    file_path: *const c_char,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let path_str = match c_to_str(file_path) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid file_path argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        let p = Path::new(path_str);
        match uru_pronom::PronomMatcher::identify_file(p) {
            Ok(res) => {
                let json = match serde_json::to_string(&res) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("JSON serialization error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_buf, out_buf_len)
            }
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Identification error: {}", e),
                );
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Audit archive using PRONOM technical registry: digital preservation scoring and compliance scanning
#[no_mangle]
pub unsafe extern "C" fn uru_archive_intelligence_audit(
    archive_path: *const c_char,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let arc_p = Path::new(arc_str);
        match UruEngine::audit_archive(arc_p) {
            Ok(report) => {
                let json = match serde_json::to_string(&report) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("JSON serialization error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_buf, out_buf_len)
            }
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Audit error: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Forensic carving: recover recognized files from corrupt or unindexed archives using PRONOM magic signatures
#[no_mangle]
pub unsafe extern "C" fn uru_archive_forensic_carve(
    damaged_archive_path: *const c_char,
    salvage_dest_dir: *const c_char,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(damaged_archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid damaged_archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };
        let dest_str = match c_to_str(salvage_dest_dir) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid salvage_dest_dir argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        let arc_p = Path::new(arc_str);
        let dest_p = Path::new(dest_str);

        match UruEngine::salvage_corrupt_archive(arc_p, dest_p) {
            Ok(carved) => {
                let json = match serde_json::to_string(&carved) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("JSON serialization error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_buf, out_buf_len)
            }
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Forensic carving error: {}", e),
                );
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Retrieve rich in-archive preview, decoded text, and base64 image thumbnail
#[no_mangle]
pub unsafe extern "C" fn uru_archive_get_entry_preview(
    archive_path: *const c_char,
    entry_name: *const c_char,
    max_bytes: usize,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };
        let entry_str = match c_to_str(entry_name) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid entry_name argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        let cap = if max_bytes == 0 {
            4 * 1024 * 1024
        } else {
            max_bytes
        };
        match UruEngine::get_entry_preview(Path::new(arc_str), entry_str, cap) {
            Ok(preview) => {
                let json = match serde_json::to_string(&preview) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("JSON serialization error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_buf, out_buf_len)
            }
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("Preview generation error: {}", e),
                );
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Perform semantic diff and delta comparison between two archives
#[no_mangle]
pub unsafe extern "C" fn uru_archive_semantic_diff(
    archive_a: *const c_char,
    archive_b: *const c_char,
    out_buf: *mut c_char,
    out_buf_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let str_a = match c_to_str(archive_a) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid archive_a argument");
                return URU_ERR_INVALID_ARG;
            }
        };
        let str_b = match c_to_str(archive_b) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid archive_b argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        match UruEngine::diff_archives(Path::new(str_a), Path::new(str_b)) {
            Ok(diff) => {
                let json = match serde_json::to_string(&diff) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(
                            err_buf,
                            err_buf_len,
                            &format!("JSON serialization error: {}", e),
                        );
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_buf, out_buf_len)
            }
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Archive diff error: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Convert an archive into a standalone self-extracting executable (.exe)
#[no_mangle]
pub unsafe extern "C" fn uru_archive_create_sfx(
    archive_path: *const c_char,
    sfx_output_path: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let str_archive = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };
        let str_sfx = match c_to_str(sfx_output_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid sfx_output_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };

        match UruEngine::convert_to_sfx(Path::new(str_archive), Path::new(str_sfx)) {
            Ok(_) => URU_OK,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("SFX creation error: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Mount archive as a virtual user-mode drive
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_mount_archive(
    archive_path: *const c_char,
    mount_point: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };
        let mp_str = match c_to_str(mount_point) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid mount_point argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        let mp_path = PathBuf::from(mp_str);
        let is_cloud = arc_str.starts_with("http://")
            || arc_str.starts_with("https://")
            || arc_str.starts_with("s3://");

        #[cfg(target_os = "windows")]
        {
            use uru_vfs::winfsp::{WinFspFileSystem, WinFspGhostMount, WinFspMountConfig};
            let ghost = if is_cloud {
                WinFspGhostMount::new_cloud(arc_str.to_string())
            } else {
                WinFspGhostMount::new(PathBuf::from(arc_str))
            };
            let config = WinFspMountConfig {
                mountpoint: mp_path,
                volume_prefix: if is_cloud {
                    "URU_CLOUD".to_string()
                } else {
                    "URU_VFS".to_string()
                },
                read_only: true,
            };
            match ghost.mount(&config) {
                Ok(()) => URU_OK,
                Err(e) => {
                    set_error(err_buf, err_buf_len, &format!("WinFsp mount failed: {}", e));
                    URU_ERR_EXECUTION
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = arc_str;
            let _ = mp_path;
            let _ = is_cloud;
            set_error(
                err_buf,
                err_buf_len,
                "Virtual drive letter mounting requires Windows with WinFsp driver runtime.",
            );
            URU_ERR_EXECUTION
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Mount a remote cloud archive (HTTP/HTTPS/S3 Range Request) as a virtual user-mode drive
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_mount_cloud_url(
    url: *const c_char,
    mount_point: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    uru_vfs_mount_archive(url, mount_point, err_buf, err_buf_len)
}

/// Unmount a previously mounted virtual user-mode drive
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_unmount_archive(
    mount_point: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        if let Some(mp_str) = c_to_str(mount_point) {
            #[cfg(target_os = "windows")]
            {
                let is_drive_letter = (mp_str.len() == 2 || mp_str.len() == 3)
                    && mp_str
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_alphabetic())
                        .unwrap_or(false)
                    && mp_str.contains(':');

                if is_drive_letter {
                    use std::ffi::OsStr;
                    use std::os::windows::ffi::OsStrExt;

                    extern "system" {
                        fn DefineDosDeviceW(
                            dwFlags: u32,
                            lpDeviceName: *const u16,
                            lpTargetPath: *const u16,
                        ) -> i32;
                    }

                    let drive_char = mp_str.chars().next().unwrap().to_ascii_uppercase();
                    let drive_dev = format!("{}:", drive_char);
                    let backing_dir =
                        std::env::temp_dir().join(format!("Uru_ProjFs_Drive_{}", drive_char));

                    let dev_w: Vec<u16> = OsStr::new(&drive_dev)
                        .encode_wide()
                        .chain(std::iter::once(0))
                        .collect();
                    let target_w: Vec<u16> = OsStr::new(&backing_dir)
                        .encode_wide()
                        .chain(std::iter::once(0))
                        .collect();

                    unsafe {
                        DefineDosDeviceW(
                            0x00000002 | 0x00000004,
                            dev_w.as_ptr(),
                            target_w.as_ptr(),
                        );
                    }
                    let _ = uru_vfs::projfs::unmount_active_session(&backing_dir);
                    let _ = std::fs::remove_dir(&backing_dir);
                } else {
                    let _ = uru_vfs::projfs::unmount_active_session(std::path::Path::new(mp_str));
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = uru_vfs::projfs::unmount_active_session(std::path::Path::new(mp_str));
            }
        }
        let _ = err_buf;
        let _ = err_buf_len;
        URU_OK
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Checks if Windows Projected File System (ProjFS) is supported and available
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_is_projfs_supported() -> i32 {
    let result = catch_unwind(|| {
        if uru_vfs::projfs::ProjFsGhostMount::is_supported() {
            1
        } else {
            0
        }
    });
    result.unwrap_or(0)
}

/// Mounts an archive directly into a target directory using Windows Projected File System (ProjFS)
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_mount_projfs(
    archive_path: *const c_char,
    mount_dir: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(
                    err_buf,
                    err_buf_len,
                    "Null or invalid archive_path argument",
                );
                return URU_ERR_INVALID_ARG;
            }
        };
        let md_str = match c_to_str(mount_dir) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid mount_dir argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        let is_cloud = arc_str.starts_with("http://")
            || arc_str.starts_with("https://")
            || arc_str.starts_with("s3://");

        let ghost = if is_cloud {
            uru_vfs::projfs::ProjFsGhostMount::new_cloud(arc_str.to_string())
        } else {
            uru_vfs::projfs::ProjFsGhostMount::new(std::path::PathBuf::from(arc_str))
        };

        let config = uru_vfs::projfs::ProjFsMountConfig {
            mountpoint: std::path::PathBuf::from(md_str),
            read_only: true,
        };

        match ghost.mount(&config) {
            Ok(session) => {
                uru_vfs::projfs::register_active_session(session);
                URU_OK
            }
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("ProjFS mount failed: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Unmounts a ProjFS virtual projected directory
#[no_mangle]
pub unsafe extern "C" fn uru_vfs_unmount_projfs(
    mount_dir: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let md_str = match c_to_str(mount_dir) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "Null or invalid mount_dir argument");
                return URU_ERR_INVALID_ARG;
            }
        };

        match uru_vfs::projfs::unmount_active_session(std::path::Path::new(md_str)) {
            Ok(()) => URU_OK,
            Err(e) => {
                set_error(
                    err_buf,
                    err_buf_len,
                    &format!("ProjFS unmount failed: {}", e),
                );
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Proactively scrubs a .zur archive against bit-rot and optionally repairs corrupted blocks via Reed-Solomon parity
#[no_mangle]
pub unsafe extern "C" fn uru_scrub_archive(
    archive_path: *const c_char,
    repair: bool,
    password: *const c_char,
    out_json_buf: *mut c_char,
    out_json_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match c_to_str(archive_path) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "archive_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };
        let pwd_opt = c_to_str(password);
        let path = Path::new(arc_str);

        match UruEngine::scrub(path, repair, pwd_opt) {
            Ok(report) => {
                let json = match serde_json::to_string(&report) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(err_buf, err_buf_len, &format!("JSON serialization failed: {}", e));
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_json_buf, out_json_len)
            }
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Archive scrub failed: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Creates a slimmed copy of an existing .zur archive with semantic cruft pruners
#[no_mangle]
pub unsafe extern "C" fn uru_slim_archive(
    input_path: *const c_char,
    output_path: *const c_char,
    out_json_buf: *mut c_char,
    out_json_len: usize,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let in_str = match c_to_str(input_path) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "input_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };
        let out_str = match c_to_str(output_path) {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "output_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };

        match UruEngine::slim_zur_archive(Path::new(in_str), Path::new(out_str), None) {
            Ok(report) => {
                let json = match serde_json::to_string(&report) {
                    Ok(j) => j,
                    Err(e) => {
                        set_error(err_buf, err_buf_len, &format!("JSON serialization failed: {}", e));
                        return URU_ERR_EXECUTION;
                    }
                };
                write_to_c_buf(&json, out_json_buf, out_json_len)
            }
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Cruft slimming failed: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_uru_version() {
        let v = uru_version();
        let s = unsafe { CStr::from_ptr(v).to_str().unwrap() };
        assert_eq!(s, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn test_hardware_probe_c_abi() {
        let mut buf = vec![0u8; 4096];
        let rc = uru_probe_hardware_json(buf.as_mut_ptr() as *mut c_char, buf.len());
        assert_eq!(rc, URU_OK);
        let s = unsafe {
            CStr::from_ptr(buf.as_ptr() as *const c_char)
                .to_str()
                .unwrap()
        };
        assert!(s.contains("logical_cores"));
        assert!(s.contains("total_ram_bytes"));
    }

    #[test]
    fn test_entropy_analysis_c_abi() {
        let dir = tempfile::tempdir().unwrap();
        let test_file = dir.path().join("entropy_sample.bin");
        std::fs::write(&test_file, [0xAA, 0x55, 0x12, 0x34, 0x00, 0xFF, 0x7E, 0x81]).unwrap();

        let c_path = CString::new(test_file.to_str().unwrap()).unwrap();
        let mut global_ent = 0.0f64;
        let mut buckets = [0u32; 4];
        let mut err_buf = [0u8; 256];

        let rc = uru_entropy_analysis(
            c_path.as_ptr(),
            &mut global_ent,
            buckets.as_mut_ptr(),
            buckets.len(),
            err_buf.as_mut_ptr() as *mut c_char,
            err_buf.len(),
        );

        assert_eq!(rc, URU_OK);
        assert!(global_ent > 0.0);
    }

    #[test]
    fn test_pronom_identify_c_abi() {
        let dir = tempfile::tempdir().unwrap();
        let test_file = dir.path().join("sample.pdf");
        std::fs::write(&test_file, b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n").unwrap();

        let c_path = CString::new(test_file.to_str().unwrap()).unwrap();
        let mut out_buf = vec![0u8; 4096];
        let mut err_buf = vec![0u8; 256];

        let rc = unsafe {
            uru_pronom_identify_file(
                c_path.as_ptr(),
                out_buf.as_mut_ptr() as *mut c_char,
                out_buf.len(),
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len(),
            )
        };

        assert_eq!(rc, URU_OK);
        let s = unsafe {
            CStr::from_ptr(out_buf.as_ptr() as *const c_char)
                .to_str()
                .unwrap()
        };
        assert!(s.contains("fmt/18"));
        assert!(s.contains("Acrobat PDF"));
    }

    #[test]
    fn test_archive_entry_preview_and_diff_c_abi() {
        let dir = tempfile::tempdir().unwrap();
        let file1 = dir.path().join("doc.txt");
        std::fs::write(&file1, b"Hello URU preview and diff system!").unwrap();

        let arc1 = dir.path().join("v1.zip");
        let arc2 = dir.path().join("v2.zip");

        // Create v1
        UruEngine::create(&arc1, &[file1.clone()], uru_core::ArchiveFormat::Zip, 1).unwrap();

        // Create v2 with modified file
        let file2 = dir.path().join("doc.txt");
        std::fs::write(
            &file2,
            b"Hello URU preview and diff system - version 2 with more bytes!",
        )
        .unwrap();
        UruEngine::create(&arc2, &[file2], uru_core::ArchiveFormat::Zip, 1).unwrap();

        // Test preview C-ABI
        let c_arc = CString::new(arc1.to_str().unwrap()).unwrap();
        let c_entry = CString::new("doc.txt").unwrap();
        let mut out_buf = vec![0u8; 8192];
        let mut err_buf = vec![0u8; 256];

        let rc = unsafe {
            uru_archive_get_entry_preview(
                c_arc.as_ptr(),
                c_entry.as_ptr(),
                4096,
                out_buf.as_mut_ptr() as *mut c_char,
                out_buf.len(),
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len(),
            )
        };
        assert_eq!(rc, URU_OK);
        let json = unsafe {
            CStr::from_ptr(out_buf.as_ptr() as *const c_char)
                .to_str()
                .unwrap()
        };
        assert!(json.contains("Hello URU preview"));

        // Test diff C-ABI
        let c_arc2 = CString::new(arc2.to_str().unwrap()).unwrap();
        let mut diff_buf = vec![0u8; 16384];
        let rc_diff = unsafe {
            uru_archive_semantic_diff(
                c_arc.as_ptr(),
                c_arc2.as_ptr(),
                diff_buf.as_mut_ptr() as *mut c_char,
                diff_buf.len(),
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len(),
            )
        };
        assert_eq!(rc_diff, URU_OK);
        let diff_json = unsafe {
            CStr::from_ptr(diff_buf.as_ptr() as *const c_char)
                .to_str()
                .unwrap()
        };
        assert!(diff_json.contains("modified_entries"));
    }
}
