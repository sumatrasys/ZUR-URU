// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! URU AI & LLM Quantized Tensor Shuffler Plugin
//!
//! De-interleaves mixed floating-point scales and 4-bit/8-bit quantized weights
//! into contiguous homogeneous bit-planes for maximum compression density.
//!
//! Conforms to URU Frozen C-ABI v1.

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

static PLUGIN_NAME: &[u8] = b"uru-tensor-shuffler\0";
const UTEN_MAGIC: u32 = 0x4E455455; // "UTEN" in Little Endian

// Standard GGUF Q4_0 block size: 2 bytes fp16 scale + 16 bytes weights (32 4-bit weights) = 18 bytes
pub const Q4_0_BLOCK_BYTES: usize = 18;
pub const Q4_0_SCALE_BYTES: usize = 2;
pub const Q4_0_WEIGHT_BYTES: usize = 16;

extern "C" fn tensor_init() -> i32 {
    URU_PLUGIN_OK
}

extern "C" fn tensor_shutdown() -> i32 {
    URU_PLUGIN_OK
}

/// De-interleaves Q4_0 quantized tensor blocks:
/// [Scale0, Weights0, Scale1, Weights1, ...]
/// into continuous planar channels:
/// [All Scales...] [All Low-Nibbles...] [All High-Nibbles...]
pub fn uru_tensor_encode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    let num_blocks = input.len() / Q4_0_BLOCK_BYTES;

    if num_blocks < 8 {
        // Too small for tensor planar separation, pass-through
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let header_size = 12; // magic (4) + num_blocks (4) + remainder_len (4)
    let processed_len = num_blocks * Q4_0_BLOCK_BYTES;
    let remainder_len = input.len() - processed_len;
    let total_required = header_size + processed_len + remainder_len;

    if output.len() < total_required {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    // Write header
    output[0..4].copy_from_slice(&UTEN_MAGIC.to_le_bytes());
    output[4..8].copy_from_slice(&(num_blocks as u32).to_le_bytes());
    output[8..12].copy_from_slice(&(remainder_len as u32).to_le_bytes());

    let scale_total = num_blocks * Q4_0_SCALE_BYTES; // 2 bytes per block
    let low_plane_total = num_blocks * 8;            // 16 nibbles = 8 bytes per block
    let _high_plane_total = num_blocks * 8;          // 16 nibbles = 8 bytes per block

    let scale_offset = header_size;
    let low_nibble_offset = scale_offset + scale_total;
    let high_nibble_offset = low_nibble_offset + low_plane_total;

    let mut scale_cursor = scale_offset;
    let mut low_cursor = low_nibble_offset;
    let mut high_cursor = high_nibble_offset;

    for b in 0..num_blocks {
        let block_start = b * Q4_0_BLOCK_BYTES;

        // 1. Copy 2-byte FP16 scale
        output[scale_cursor..scale_cursor + 2].copy_from_slice(&input[block_start..block_start + 2]);
        scale_cursor += 2;

        // 2. Extract 16 low and 16 high nibbles from weight bytes
        let weight_start = block_start + 2;
        let mut lows = [0u8; 16];
        let mut highs = [0u8; 16];
        for w in 0..16 {
            let byte = input[weight_start + w];
            lows[w] = byte & 0x0F;
            highs[w] = (byte >> 4) & 0x0F;
        }

        // Pack 16 low nibbles into 8 consecutive bytes
        for k in 0..8 {
            output[low_cursor + k] = (lows[2 * k + 1] << 4) | lows[2 * k];
        }
        low_cursor += 8;

        // Pack 16 high nibbles into 8 consecutive bytes
        for k in 0..8 {
            output[high_cursor + k] = (highs[2 * k + 1] << 4) | highs[2 * k];
        }
        high_cursor += 8;
    }

    // Copy any trailing remainder bytes
    if remainder_len > 0 {
        let remainder_start = processed_len;
        output[high_cursor..high_cursor + remainder_len].copy_from_slice(&input[remainder_start..]);
    }

    Ok(total_required)
}

/// Re-interleaves planar channels back into exact original GGUF Q4_0 tensor bytes
pub fn uru_tensor_decode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    if input.len() < 12 {
        return Err(URU_PLUGIN_ERR_INVALID_ARG);
    }

    let magic = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    if magic != UTEN_MAGIC {
        // Pass-through raw data
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let num_blocks = u32::from_le_bytes([input[4], input[5], input[6], input[7]]) as usize;
    let remainder_len = u32::from_le_bytes([input[8], input[9], input[10], input[11]]) as usize;

    let processed_len = num_blocks * Q4_0_BLOCK_BYTES;
    let total_orig_len = processed_len + remainder_len;

    if output.len() < total_orig_len {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    let header_size = 12;
    let scale_total = num_blocks * Q4_0_SCALE_BYTES;
    let low_plane_total = num_blocks * 8;
    let _high_plane_total = num_blocks * 8;

    let scale_offset = header_size;
    let low_nibble_offset = scale_offset + scale_total;
    let high_nibble_offset = low_nibble_offset + low_plane_total;

    let mut scale_cursor = scale_offset;
    let mut low_cursor = low_nibble_offset;
    let mut high_cursor = high_nibble_offset;

    for b in 0..num_blocks {
        let block_start = b * Q4_0_BLOCK_BYTES;

        // 1. Restore 2-byte scale
        output[block_start..block_start + 2].copy_from_slice(&input[scale_cursor..scale_cursor + 2]);
        scale_cursor += 2;

        // 2. Unpack 16 low and 16 high nibbles from planar streams
        let mut lows = [0u8; 16];
        let mut highs = [0u8; 16];

        for k in 0..8 {
            let packed_low = input[low_cursor + k];
            lows[2 * k] = packed_low & 0x0F;
            lows[2 * k + 1] = (packed_low >> 4) & 0x0F;

            let packed_high = input[high_cursor + k];
            highs[2 * k] = packed_high & 0x0F;
            highs[2 * k + 1] = (packed_high >> 4) & 0x0F;
        }
        low_cursor += 8;
        high_cursor += 8;

        // 3. Re-combine low and high nibbles into original 16 weight bytes
        let weight_start = block_start + 2;
        for w in 0..16 {
            output[weight_start + w] = (highs[w] << 4) | lows[w];
        }
    }

    // Restore remainder bytes
    if remainder_len > 0 {
        let remainder_source = high_cursor;
        output[processed_len..processed_len + remainder_len].copy_from_slice(&input[remainder_source..remainder_source + remainder_len]);
    }

    Ok(total_orig_len)
}

extern "C" fn process_chunk_entry(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    out_written: *mut usize,
) -> i32 {
    if input.is_null() || output.is_null() || out_written.is_null() {
        return URU_PLUGIN_ERR_INVALID_ARG;
    }

    let in_slice = unsafe { std::slice::from_raw_parts(input, input_len) };
    let out_slice = unsafe { std::slice::from_raw_parts_mut(output, output_capacity) };

    if in_slice.len() >= 4 && &in_slice[0..4] == &UTEN_MAGIC.to_le_bytes() {
        match uru_tensor_decode(in_slice, out_slice) {
            Ok(w) => {
                unsafe { *out_written = w; }
                URU_PLUGIN_OK
            }
            Err(e) => e,
        }
    } else {
        match uru_tensor_encode(in_slice, out_slice) {
            Ok(w) => {
                unsafe { *out_written = w; }
                URU_PLUGIN_OK
            }
            Err(e) => e,
        }
    }
}

static G_PLUGIN: UruPluginInterface = UruPluginInterface {
    abi_version: URU_PLUGIN_ABI_VERSION,
    plugin_name: PLUGIN_NAME.as_ptr() as *const c_char,
    init: tensor_init,
    shutdown: tensor_shutdown,
    process_chunk: process_chunk_entry,
};

#[no_mangle]
pub extern "C" fn uru_plugin_entry() -> *const UruPluginInterface {
    &G_PLUGIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_q4_0_roundtrip_bit_exact() {
        // Create 200 blocks of synthetic Q4_0 quantized weights
        let num_blocks = 200;
        let mut original = Vec::with_capacity(num_blocks * Q4_0_BLOCK_BYTES + 7);

        for b in 0..num_blocks {
            // FP16 scale (e.g. 0.05 in fp16 representation)
            let scale_bits = (0x3C00u16 ^ (b as u16)).to_le_bytes();
            original.extend_from_slice(&scale_bits);

            // 16 bytes of 4-bit weights
            for w in 0..Q4_0_WEIGHT_BYTES {
                let high_nibble = ((w * 3) & 0x0F) as u8;
                let low_nibble = (((w + b) * 5) & 0x0F) as u8;
                original.push((high_nibble << 4) | low_nibble);
            }
        }

        // Add 7 trailing remainder bytes (simulating unaligned chunk edge)
        original.extend_from_slice(b"TAIL7!!");

        let mut enc_buf = vec![0u8; original.len() * 2];
        let mut dec_buf = vec![0u8; original.len() * 2];

        let enc_len = uru_tensor_encode(&original, &mut enc_buf).expect("Encoding failed");
        assert!(enc_len > 0);

        let dec_len = uru_tensor_decode(&enc_buf[..enc_len], &mut dec_buf).expect("Decoding failed");
        assert_eq!(dec_len, original.len());

        assert_eq!(&dec_buf[..dec_len], &original[..], "Restored quantized tensor weights must match bit-for-bit!");
    }
}
