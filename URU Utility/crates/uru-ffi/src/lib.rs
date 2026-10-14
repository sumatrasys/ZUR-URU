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
    if dest.is_null() || dest_len == 0 {
        return URU_ERR_INVALID_ARG;
    }
    let src_bytes = src.as_bytes();
    if src_bytes.len() >= dest_len {
        return URU_ERR_BUFFER_TOO_SMALL;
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
    static VERSION: &[u8] = b"0.1.0\0";
    VERSION.as_ptr() as *const c_char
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
                set_error(err_buf, err_buf_len, "archive_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };

        let out_str = match unsafe { c_to_str(out_dir) } {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "out_dir pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };

        let governor = if let Some(mem_str) = unsafe { c_to_str(max_memory) } {
            let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            match MemoryGovernor::parse_size(mem_str) {
                Ok(bytes) => Some(MemoryGovernor::new(bytes, cores)),
                Err(e) => {
                    set_error(err_buf, err_buf_len, &format!("Invalid max_memory parameter: {}", e));
                    return URU_ERR_INVALID_ARG;
                }
            }
        } else {
            None
        };

        let policy = ExtractionPolicy::default();
        let arc_p = Path::new(arc_str);
        let out_p = Path::new(out_str);

        match UruEngine::extract_with_options(
            arc_p,
            out_p,
            &policy,
            None,
            governor.as_ref(),
            None,
        ) {
            Ok(_) => URU_OK,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Extraction failed: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
}

/// Creates an archive from a list of input files or directories.
#[no_mangle]
pub extern "C" fn uru_create(
    archive_path: *const c_char,
    input_paths: *const *const c_char,
    input_count: usize,
    _codec: *const c_char,
    level: i32,
    sign_key_path: *const c_char,
    err_buf: *mut c_char,
    err_buf_len: usize,
) -> i32 {
    let result = catch_unwind(|| {
        let arc_str = match unsafe { c_to_str(archive_path) } {
            Some(s) => s,
            None => {
                set_error(err_buf, err_buf_len, "archive_path pointer is null or invalid UTF-8");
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
                    set_error(err_buf, err_buf_len, &format!("input_paths[{}] is invalid", i));
                    return URU_ERR_INVALID_ARG;
                }
            }
        }

        let arc_p = Path::new(arc_str);
        let format = match UruEngine::detect_format(arc_p) {
            Ok(f) => f,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Format detection error: {}", e));
                return URU_ERR_EXECUTION;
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
                    set_error(err_buf, err_buf_len, &format!("Failed to read sign key: {}", e));
                    return URU_ERR_INVALID_ARG;
                }
            }
        } else {
            None
        };

        let safe_level = if level <= 0 { 3 } else { level as u32 };

        match UruEngine::create_with_options(
            arc_p,
            &sources,
            format,
            safe_level,
            0,
            None,
            None,
            None,
            sign_key.as_ref(),
        ) {
            Ok(_) => URU_OK,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Archive creation error: {}", e));
                URU_ERR_EXECUTION
            }
        }
    });
    result.unwrap_or(URU_ERR_PANIC)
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
                set_error(err_buf, err_buf_len, "archive_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };

        let arc_p = Path::new(arc_str);
        let format = match UruEngine::detect_format(arc_p) {
            Ok(f) => f,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Failed to detect format: {}", e));
                return URU_ERR_EXECUTION;
            }
        };

        let pubkey_bytes = if let Some(hex_str) = unsafe { c_to_str(pubkey_hex) } {
            match parse_hex_32(hex_str) {
                Some(pk) => Some(pk),
                None => {
                    set_error(err_buf, err_buf_len, "Public key must be 64 hexadecimal characters");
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
                        set_error(err_buf, err_buf_len, &format!("Failed to parse .zur archive: {}", e));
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
                            set_error(err_buf, err_buf_len, "No matching or valid signature found for public key");
                            URU_ERR_VERIFICATION
                        }
                        Err(e) => {
                            set_error(err_buf, err_buf_len, &format!("Signature verification failure: {}", e));
                            URU_ERR_VERIFICATION
                        }
                    }
                } else {
                    URU_OK
                }
            }
            _ => {
                match UruEngine::list(arc_p) {
                    Ok(_) => URU_OK,
                    Err(e) => {
                        set_error(err_buf, err_buf_len, &format!("Integrity test failed: {}", e));
                        URU_ERR_VERIFICATION
                    }
                }
            }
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
                set_error(err_buf, err_buf_len, "archive_path pointer is null or invalid UTF-8");
                return URU_ERR_INVALID_ARG;
            }
        };

        let file = match File::open(arc_str) {
            Ok(f) => f,
            Err(e) => {
                set_error(err_buf, err_buf_len, &format!("Failed to open archive: {}", e));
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
                unsafe { *out_entropy = 0.0; }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_uru_version() {
        let v = uru_version();
        let s = unsafe { CStr::from_ptr(v).to_str().unwrap() };
        assert_eq!(s, "0.1.0");
    }

    #[test]
    fn test_hardware_probe_c_abi() {
        let mut buf = vec![0u8; 4096];
        let rc = uru_probe_hardware_json(buf.as_mut_ptr() as *mut c_char, buf.len());
        assert_eq!(rc, URU_OK);
        let s = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char).to_str().unwrap() };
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
}
