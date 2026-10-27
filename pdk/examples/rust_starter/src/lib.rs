// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! URU Reference Rust Plugin Starter
//!
//! Demonstrates how to create a native dynamic library plugin in safe Rust
//! adhering to the frozen C-ABI contract without external dependencies.

use std::ffi::c_char;

pub const URU_PLUGIN_ABI_VERSION: u32 = 1;

pub const URU_PLUGIN_OK: i32 = 0;
pub const URU_PLUGIN_ERR_INVALID_ARG: i32 = -1;
pub const URU_PLUGIN_ERR_HARDWARE_NA: i32 = -2;
pub const URU_PLUGIN_ERR_BUFFER_TOO_SMALL: i32 = -3;
pub const URU_PLUGIN_ERR_EXECUTION: i32 = -4;

#[repr(C)]
pub struct UruPluginInterface {
    pub abi_version: u32,
    pub plugin_name: *const c_char,
    pub init: extern "C" fn() -> i32,
    pub shutdown: extern "C" fn() -> i32,
    pub process_chunk: extern "C" fn(
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_capacity: usize,
        out_written: *mut usize,
    ) -> i32,
}

unsafe impl Send for UruPluginInterface {}
unsafe impl Sync for UruPluginInterface {}

static PLUGIN_NAME: &[u8] = b"uru-rust-starter-plugin\0";

extern "C" fn sample_init() -> i32 {
    // Perform any hardware capability probes or memory pool initialization here
    URU_PLUGIN_OK
}

extern "C" fn sample_shutdown() -> i32 {
    // Release any cached resources or handles
    URU_PLUGIN_OK
}

extern "C" fn sample_process_chunk(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    out_written: *mut usize,
) -> i32 {
    if input.is_null() || output.is_null() || out_written.is_null() {
        return URU_PLUGIN_ERR_INVALID_ARG;
    }

    if output_capacity < input_len {
        return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
    }

    unsafe {
        let in_slice = std::slice::from_raw_parts(input, input_len);
        let out_slice = std::slice::from_raw_parts_mut(output, output_capacity);

        // Example high-performance transform: XOR with constant mask 0x3C
        for (i, &b) in in_slice.iter().enumerate() {
            out_slice[i] = b ^ 0x3C;
        }

        *out_written = input_len;
    }

    URU_PLUGIN_OK
}

static G_PLUGIN: UruPluginInterface = UruPluginInterface {
    abi_version: URU_PLUGIN_ABI_VERSION,
    plugin_name: PLUGIN_NAME.as_ptr() as *const c_char,
    init: sample_init,
    shutdown: sample_shutdown,
    process_chunk: sample_process_chunk,
};

#[no_mangle]
pub extern "C" fn uru_plugin_entry() -> *const UruPluginInterface {
    &G_PLUGIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_plugin_entry_and_chunk() {
        let entry_ptr = uru_plugin_entry();
        assert!(!entry_ptr.is_null());
        let interface = unsafe { &*entry_ptr };
        assert_eq!(interface.abi_version, URU_PLUGIN_ABI_VERSION);
        assert_eq!((interface.init)(), URU_PLUGIN_OK);

        let input = b"Sample payload for rust plugin testing";
        let mut output = [0u8; 128];
        let mut written = 0usize;

        let status = (interface.process_chunk)(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut written,
        );
        assert_eq!(status, URU_PLUGIN_OK);
        assert_eq!(written, input.len());

        assert_eq!((interface.shutdown)(), URU_PLUGIN_OK);
    }
}
