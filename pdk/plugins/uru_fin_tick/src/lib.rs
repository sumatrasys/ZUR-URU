//! URU Financial Tick Stream Columnar Compressor & Decorrelator Plugin
//!
//! High-frequency market logs (trades, depth, quotes) are traditionally stored row-by-row:
//! [timestamp_ns: u64, price: i64, volume: u32, flags: u16, reserved: u16] = 24 bytes/tick.
//!
//! Interleaving timestamps, prices, and volumes creates high entropy.
//! This plugin performs columnar decomposition with:
//! 1. Timestamps: Second-order delta prediction (delta-of-delta) + 8-way byte lane transposition.
//! 2. Prices: First-order delta decorrelation + 8-way byte lane transposition.
//! 3. Volumes & Flags: Columnar lane transposition.
//!
//! The transformation is 100% lossless and reversible bit-for-bit.

use std::os::raw::c_char;

pub const URU_PLUGIN_ABI_VERSION: u32 = 1;
pub const URU_PLUGIN_OK: i32 = 0;
pub const URU_PLUGIN_ERR_INVALID_ARG: i32 = -1;
pub const URU_PLUGIN_ERR_BUFFER_TOO_SMALL: i32 = -2;

pub const UFIN_MAGIC: u32 = 0x4E494655; // 'UFIN' in little-endian
pub const TICK_RECORD_BYTES: usize = 24;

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

static PLUGIN_NAME: &[u8] = b"uru_fin_tick\0";

extern "C" fn fin_init() -> i32 {
    URU_PLUGIN_OK
}

extern "C" fn fin_shutdown() -> i32 {
    URU_PLUGIN_OK
}

/// Transposes row-oriented 24-byte market ticks into columnar byte-lanes with delta-of-delta prediction.
pub fn uru_fin_encode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    let num_ticks = input.len() / TICK_RECORD_BYTES;

    if num_ticks < 8 {
        // Not enough ticks to benefit from columnar transposition; pass through
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let header_size = 12;
    let processed_len = num_ticks * TICK_RECORD_BYTES;
    let remainder_len = input.len() - processed_len;
    let total_required = header_size + processed_len + remainder_len;

    if output.len() < total_required {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    // Write header: [Magic: 4, num_ticks: 4, remainder_len: 4]
    output[0..4].copy_from_slice(&UFIN_MAGIC.to_le_bytes());
    output[4..8].copy_from_slice(&(num_ticks as u32).to_le_bytes());
    output[8..12].copy_from_slice(&(remainder_len as u32).to_le_bytes());

    // Allocate scratch vectors for column values
    let mut ts_deltas = vec![0i64; num_ticks];
    let mut price_deltas = vec![0i64; num_ticks];
    let mut volumes = vec![0u32; num_ticks];
    let mut flags_res = vec![0u32; num_ticks];

    let mut prev_ts = 0i64;
    let mut prev_delta_ts = 0i64;
    let mut prev_price = 0i64;

    for i in 0..num_ticks {
        let offset = i * TICK_RECORD_BYTES;
        let ts = i64::from_le_bytes(input[offset..offset + 8].try_into().unwrap());
        let price = i64::from_le_bytes(input[offset + 8..offset + 16].try_into().unwrap());
        let volume = u32::from_le_bytes(input[offset + 16..offset + 20].try_into().unwrap());
        let flags_and_res = u32::from_le_bytes(input[offset + 20..offset + 24].try_into().unwrap());

        if i == 0 {
            ts_deltas[0] = ts;
            price_deltas[0] = price;
        } else if i == 1 {
            let delta = ts.wrapping_sub(prev_ts);
            ts_deltas[1] = delta;
            prev_delta_ts = delta;
            price_deltas[1] = price.wrapping_sub(prev_price);
        } else {
            let delta = ts.wrapping_sub(prev_ts);
            let d2 = delta.wrapping_sub(prev_delta_ts);
            ts_deltas[i] = d2;
            prev_delta_ts = delta;
            price_deltas[i] = price.wrapping_sub(prev_price);
        }

        prev_ts = ts;
        prev_price = price;
        volumes[i] = volume;
        flags_res[i] = flags_and_res;
    }

    // Write columnar lanes into output
    let mut cursor = header_size;

    // 1. Timestamps: 8 byte lanes of length num_ticks
    for lane in 0..8 {
        let shift = lane * 8;
        let lane_slice = &mut output[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            lane_slice[i] = ((ts_deltas[i] as u64) >> shift) as u8;
        }
        cursor += num_ticks;
    }

    // 2. Prices: 8 byte lanes of length num_ticks
    for lane in 0..8 {
        let shift = lane * 8;
        let lane_slice = &mut output[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            lane_slice[i] = ((price_deltas[i] as u64) >> shift) as u8;
        }
        cursor += num_ticks;
    }

    // 3. Volumes: 4 byte lanes of length num_ticks
    for lane in 0..4 {
        let shift = lane * 8;
        let lane_slice = &mut output[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            lane_slice[i] = ((volumes[i] as u32) >> shift) as u8;
        }
        cursor += num_ticks;
    }

    // 4. Flags & Reserved: 4 byte lanes of length num_ticks
    for lane in 0..4 {
        let shift = lane * 8;
        let lane_slice = &mut output[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            lane_slice[i] = ((flags_res[i] as u32) >> shift) as u8;
        }
        cursor += num_ticks;
    }

    // Trailing unaligned remainder
    if remainder_len > 0 {
        output[cursor..cursor + remainder_len].copy_from_slice(&input[processed_len..]);
    }

    Ok(total_required)
}

/// Re-integrates columnar byte-lanes back into exact row-oriented market ticks.
pub fn uru_fin_decode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    if input.len() < 12 {
        return Err(URU_PLUGIN_ERR_INVALID_ARG);
    }

    let magic = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    if magic != UFIN_MAGIC {
        // Pass-through raw uncompressed data
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let num_ticks = u32::from_le_bytes([input[4], input[5], input[6], input[7]]) as usize;
    let remainder_len = u32::from_le_bytes([input[8], input[9], input[10], input[11]]) as usize;

    let processed_len = num_ticks * TICK_RECORD_BYTES;
    let total_orig_len = processed_len + remainder_len;

    if output.len() < total_orig_len {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    let header_size = 12;
    let mut cursor = header_size;

    // 1. Reconstruct ts_deltas from 8 byte lanes
    let mut ts_deltas = vec![0i64; num_ticks];
    for lane in 0..8 {
        let shift = lane * 8;
        let lane_slice = &input[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            let b = lane_slice[i] as u64;
            ts_deltas[i] |= (b << shift) as i64;
        }
        cursor += num_ticks;
    }

    // 2. Reconstruct price_deltas from 8 byte lanes
    let mut price_deltas = vec![0i64; num_ticks];
    for lane in 0..8 {
        let shift = lane * 8;
        let lane_slice = &input[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            let b = lane_slice[i] as u64;
            price_deltas[i] |= (b << shift) as i64;
        }
        cursor += num_ticks;
    }

    // 3. Reconstruct volumes from 4 byte lanes
    let mut volumes = vec![0u32; num_ticks];
    for lane in 0..4 {
        let shift = lane * 8;
        let lane_slice = &input[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            let b = lane_slice[i] as u32;
            volumes[i] |= b << shift;
        }
        cursor += num_ticks;
    }

    // 4. Reconstruct flags & reserved from 4 byte lanes
    let mut flags_res = vec![0u32; num_ticks];
    for lane in 0..4 {
        let shift = lane * 8;
        let lane_slice = &input[cursor..cursor + num_ticks];
        for i in 0..num_ticks {
            let b = lane_slice[i] as u32;
            flags_res[i] |= b << shift;
        }
        cursor += num_ticks;
    }

    // 5. Integrate delta-of-delta and write back rows
    let mut cur_ts = 0i64;
    let mut cur_delta_ts = 0i64;
    let mut cur_price = 0i64;

    for i in 0..num_ticks {
        if i == 0 {
            cur_ts = ts_deltas[0];
            cur_price = price_deltas[0];
        } else if i == 1 {
            cur_delta_ts = ts_deltas[1];
            cur_ts = cur_ts.wrapping_add(cur_delta_ts);
            cur_price = cur_price.wrapping_add(price_deltas[1]);
        } else {
            let d2 = ts_deltas[i];
            cur_delta_ts = cur_delta_ts.wrapping_add(d2);
            cur_ts = cur_ts.wrapping_add(cur_delta_ts);
            cur_price = cur_price.wrapping_add(price_deltas[i]);
        }

        let offset = i * TICK_RECORD_BYTES;
        output[offset..offset + 8].copy_from_slice(&cur_ts.to_le_bytes());
        output[offset + 8..offset + 16].copy_from_slice(&cur_price.to_le_bytes());
        output[offset + 16..offset + 20].copy_from_slice(&volumes[i].to_le_bytes());
        output[offset + 20..offset + 24].copy_from_slice(&flags_res[i].to_le_bytes());
    }

    // Restore trailing remainder
    if remainder_len > 0 {
        output[processed_len..processed_len + remainder_len].copy_from_slice(&input[cursor..cursor + remainder_len]);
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

    if in_slice.len() >= 4 && &in_slice[0..4] == &UFIN_MAGIC.to_le_bytes() {
        match uru_fin_decode(in_slice, out_slice) {
            Ok(w) => {
                unsafe { *out_written = w; }
                URU_PLUGIN_OK
            }
            Err(e) => e,
        }
    } else {
        match uru_fin_encode(in_slice, out_slice) {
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
    init: fin_init,
    shutdown: fin_shutdown,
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
    fn test_fin_tick_roundtrip_bit_exact() {
        // Generate 500 simulated realistic financial market ticks
        let num_ticks = 500;
        let mut original = Vec::with_capacity(num_ticks * TICK_RECORD_BYTES + 5);

        let mut base_ts: i64 = 1_700_000_000_000_000_000; // 2023 nanosecond epoch
        let mut base_price: i64 = 45_000_500_000;          // $45,000.5000 in microcents
        let prev_interval: i64 = 250_000;              // 250 microseconds

        for i in 0..num_ticks {
            // Timestamp with small jitter around interval
            let jitter = ((i as i64 * 37) % 500) - 250;
            let interval = prev_interval + jitter;
            base_ts += interval;

            // Price oscillating with small tick steps
            let price_step = ((i as i64 * 13) % 7) - 3;
            base_price += price_step * 50; // 50 cent increments

            let volume: u32 = 10 + ((i as u32 * 7) % 100);
            let flags: u16 = (i % 4) as u16;
            let reserved: u16 = 0;

            original.extend_from_slice(&base_ts.to_le_bytes());
            original.extend_from_slice(&base_price.to_le_bytes());
            original.extend_from_slice(&volume.to_le_bytes());
            original.extend_from_slice(&flags.to_le_bytes());
            original.extend_from_slice(&reserved.to_le_bytes());
        }

        // Add 5 unaligned trailing bytes (e.g. partial socket frame)
        original.extend_from_slice(b"TAIL5");

        let mut enc_buf = vec![0u8; original.len() * 2];
        let mut dec_buf = vec![0u8; original.len() * 2];

        let enc_len = uru_fin_encode(&original, &mut enc_buf).expect("Encoding failed");
        assert!(enc_len > 0);

        let dec_len = uru_fin_decode(&enc_buf[..enc_len], &mut dec_buf).expect("Decoding failed");
        assert_eq!(dec_len, original.len());

        assert_eq!(&dec_buf[..dec_len], &original[..], "Decoded market ticks must match bit-for-bit!");
    }
}
