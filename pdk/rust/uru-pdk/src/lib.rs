//! # URU Plugin Development Kit (PDK) - Rust SDK
//!
//! High-performance, memory-safe framework for authoring URU domain compression filters,
//! hardware offloaders, and zero-decompression indexing plugins.

use std::ffi::CString;
use std::os::raw::{c_char, c_void};
use thiserror::Error;

pub mod prelude {
    pub use super::{
        export_uru_plugin, FileMeta, HostContext, UruDomain, UruError, UruPlugin,
    };
}

/// Standard ABI error codes matching `uru_plugin.h`.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum UruError {
    #[error("Invalid argument or null pointer")]
    InvalidArgument,
    #[error("Required hardware absent (standby mode)")]
    HardwareUnavailable,
    #[error("Provided output buffer is insufficient")]
    BufferTooSmall,
    #[error("Execution error or out-of-memory")]
    ExecutionFailure,
    #[error("Chunk format or magic header not supported by accelerator")]
    UnsupportedData,
    #[error("Payload rejected by security/DLP policy")]
    SecurityRejected,
}

impl UruError {
    pub fn to_raw_code(&self) -> i32 {
        match self {
            UruError::InvalidArgument => -1,
            UruError::HardwareUnavailable => -2,
            UruError::BufferTooSmall => -3,
            UruError::ExecutionFailure => -4,
            UruError::UnsupportedData => -5,
            UruError::SecurityRejected => -6,
        }
    }
}

/// Industry Domain Classification Codes matching ABI v2.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UruDomain {
    General = 0,
    FinTech = 1,
    Healthcare = 2,
    Geospatial = 3,
    AiMl = 4,
    MediaVfx = 5,
    SecurityHsm = 6,
}

/// Metadata view of an archived file entry.
#[derive(Debug, Clone)]
pub struct FileMeta<'a> {
    pub filename: &'a str,
    pub extension: &'a str,
    pub mime_type: &'a str,
    pub uncompressed_size: u64,
    pub stream_offset: u64,
}

/// Safe wrapper for host services (logging, telemetry, DMA pinned allocation).
pub struct HostContext<'a> {
    pub raw: Option<&'a RawHostApi>,
}

impl<'a> HostContext<'a> {
    pub fn log_info(&self, msg: &str) {
        self.log(1, msg);
    }

    pub fn log_warn(&self, msg: &str) {
        self.log(2, msg);
    }

    pub fn log_error(&self, msg: &str) {
        self.log(3, msg);
    }

    fn log(&self, level: i32, msg: &str) {
        if let Some(host) = self.raw {
            if let Some(cb) = host.log_message {
                if let Ok(c_msg) = CString::new(msg) {
                    unsafe { cb(level, c_msg.as_ptr()) };
                }
            }
        }
    }

    pub fn report_progress(&self, completed: u64, total: u64) {
        if let Some(host) = self.raw {
            if let Some(cb) = host.report_progress {
                unsafe { cb(completed, total) };
            }
        }
    }

    pub fn report_telemetry(&self, key: &str, val: f64) {
        if let Some(host) = self.raw {
            if let Some(cb) = host.report_telemetry {
                if let Ok(c_key) = CString::new(key) {
                    unsafe { cb(c_key.as_ptr(), val) };
                }
            }
        }
    }
}

/// Main trait that custom URU plugins implement.
pub trait UruPlugin: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn domain(&self) -> UruDomain {
        UruDomain::General
    }

    fn initialize(&mut self, _host: &HostContext) -> Result<(), UruError> {
        Ok(())
    }

    fn shutdown(&mut self) {}

    /// Forward chunk transformation (compression, delta encoding, tensor reordering).
    fn process_chunk(&self, input: &[u8], output: &mut [u8]) -> Result<usize, UruError>;

    /// Inverse chunk transformation (decompression, decoding).
    fn invert_chunk(&self, _input: &[u8], _output: &mut [u8]) -> Result<usize, UruError> {
        Err(UruError::UnsupportedData)
    }

    /// Builds custom sub-second domain index.
    fn build_domain_index(
        &self,
        _meta: &FileMeta,
        _data: &[u8],
        _index_out: &mut [u8],
    ) -> Result<usize, UruError> {
        Ok(0)
    }

    /// Queries embedded index for byte offsets.
    fn query_domain_index(&self, _query: &str, _index_data: &[u8]) -> Vec<u64> {
        Vec::new()
    }

    /// Security redaction and PII/DLP masking hook.
    fn security_redact(&self, _meta: &FileMeta, _data: &mut [u8]) -> usize {
        0
    }
}

// ----------------------------------------------------------------------------
// Internal C-ABI Bindings
// ----------------------------------------------------------------------------

#[repr(C)]
pub struct RawHostApi {
    pub host_abi_version: u32,
    pub alloc_pinned: Option<unsafe extern "C" fn(usize) -> *mut c_void>,
    pub free_pinned: Option<unsafe extern "C" fn(*mut c_void)>,
    pub log_message: Option<unsafe extern "C" fn(i32, *const c_char)>,
    pub report_progress: Option<unsafe extern "C" fn(u64, u64)>,
    pub report_telemetry: Option<unsafe extern "C" fn(*const c_char, f64)>,
}

#[repr(C)]
pub struct RawFileMeta {
    pub filename: *const c_char,
    pub extension: *const c_char,
    pub mime_type: *const c_char,
    pub uncompressed_size: u64,
    pub stream_offset: u64,
}

#[repr(C)]
pub struct RawPluginInterface {
    pub abi_version: u32,
    pub plugin_name: *const c_char,
    pub domain_id: u32,
    pub init: Option<unsafe extern "C" fn() -> i32>,
    pub shutdown: Option<unsafe extern "C" fn() -> i32>,
    pub process_chunk: Option<
        unsafe extern "C" fn(*const u8, usize, *mut u8, usize, *mut usize) -> i32,
    >,
    pub init_v2: Option<unsafe extern "C" fn(*const RawHostApi) -> i32>,
    pub invert_chunk: Option<
        unsafe extern "C" fn(*const u8, usize, *mut u8, usize, *mut usize) -> i32,
    >,
    pub build_domain_index: Option<
        unsafe extern "C" fn(
            *const RawFileMeta,
            *const u8,
            usize,
            *mut u8,
            usize,
            *mut usize,
        ) -> i32,
    >,
    pub query_domain_index: Option<
        unsafe extern "C" fn(
            *const c_char,
            *const u8,
            usize,
            *mut u64,
            usize,
            *mut usize,
        ) -> i32,
    >,
    pub security_redact:
        Option<unsafe extern "C" fn(*const RawFileMeta, *mut u8, usize, *mut usize) -> i32>,
}

/// Helper macro to generate the entrypoint symbol for URU.
#[macro_export]
macro_rules! export_uru_plugin {
    ($constructor:expr) => {
        static mut PLUGIN_INSTANCE: Option<Box<dyn $crate::UruPlugin>> = None;
        static mut PLUGIN_NAME_C: Option<std::ffi::CString> = None;
        static mut PLUGIN_INTERFACE: Option<$crate::RawPluginInterface> = None;

        unsafe extern "C" fn uru_init_thunk() -> i32 {
            0
        }

        unsafe extern "C" fn uru_init_v2_thunk(host: *const $crate::RawHostApi) -> i32 {
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if PLUGIN_INSTANCE.is_none() {
                    let mut p = Box::new($constructor);
                    let raw_host = if host.is_null() { None } else { Some(&*host) };
                    let ctx = $crate::HostContext { raw: raw_host };
                    if let Err(e) = p.initialize(&ctx) {
                        return e.to_raw_code();
                    }
                    PLUGIN_INSTANCE = Some(p);
                }
                0
            }));
            res.unwrap_or(-4)
        }

        unsafe extern "C" fn uru_shutdown_thunk() -> i32 {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if let Some(mut p) = PLUGIN_INSTANCE.take() {
                    p.shutdown();
                }
            }));
            0
        }

        unsafe extern "C" fn uru_process_chunk_thunk(
            input: *const u8,
            input_len: usize,
            output: *mut u8,
            output_cap: usize,
            out_written: *mut usize,
        ) -> i32 {
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if input.is_null() || output.is_null() || out_written.is_null() {
                    return -1;
                }
                if let Some(ref p) = PLUGIN_INSTANCE {
                    let in_slice = std::slice::from_raw_parts(input, input_len);
                    let out_slice = std::slice::from_raw_parts_mut(output, output_cap);
                    match p.process_chunk(in_slice, out_slice) {
                        Ok(written) => {
                            *out_written = written;
                            0
                        }
                        Err(e) => e.to_raw_code(),
                    }
                } else {
                    -4
                }
            }));
            res.unwrap_or(-4)
        }

        unsafe extern "C" fn uru_invert_chunk_thunk(
            input: *const u8,
            input_len: usize,
            output: *mut u8,
            output_cap: usize,
            out_written: *mut usize,
        ) -> i32 {
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if input.is_null() || output.is_null() || out_written.is_null() {
                    return -1;
                }
                if let Some(ref p) = PLUGIN_INSTANCE {
                    let in_slice = std::slice::from_raw_parts(input, input_len);
                    let out_slice = std::slice::from_raw_parts_mut(output, output_cap);
                    match p.invert_chunk(in_slice, out_slice) {
                        Ok(written) => {
                            *out_written = written;
                            0
                        }
                        Err(e) => e.to_raw_code(),
                    }
                } else {
                    -4
                }
            }));
            res.unwrap_or(-4)
        }

        #[no_mangle]
        pub unsafe extern "C" fn uru_plugin_entry() -> *const $crate::RawPluginInterface {
            if PLUGIN_INTERFACE.is_none() {
                let p = Box::new($constructor);
                let name = p.name();
                let domain = p.domain() as u32;
                PLUGIN_NAME_C = Some(std::ffi::CString::new(name).unwrap_or_default());
                PLUGIN_INSTANCE = Some(p);

                PLUGIN_INTERFACE = Some($crate::RawPluginInterface {
                    abi_version: 2,
                    plugin_name: PLUGIN_NAME_C.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                    domain_id: domain,
                    init: Some(uru_init_thunk),
                    shutdown: Some(uru_shutdown_thunk),
                    process_chunk: Some(uru_process_chunk_thunk),
                    init_v2: Some(uru_init_v2_thunk),
                    invert_chunk: Some(uru_invert_chunk_thunk),
                    build_domain_index: None,
                    query_domain_index: None,
                    security_redact: None,
                });
            }
            PLUGIN_INTERFACE.as_ref().map(|s| s as *const _).unwrap_or(std::ptr::null())
        }
    };
}
