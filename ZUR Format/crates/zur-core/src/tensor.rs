// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;

pub const FLOAT_WIDTH_16: u8 = 2; // BF16 or FP16
pub const FLOAT_WIDTH_32: u8 = 4; // FP32

/// Encodes raw floating point byte stream into transposed byte-planes with delta encoding on exponent planes
pub fn float_split_encode(data: &[u8], width: u8) -> Result<Vec<u8>, ZurError> {
    if width != 2 && width != 4 {
        return Err(ZurError::Codec(format!(
            "Unsupported float width: {} (expected 2 or 4)",
            width
        )));
    }

    let w = width as usize;
    let num_elements = data.len() / w;
    let remainder = data.len() % w;

    let mut out = Vec::with_capacity(1 + 4 + data.len());
    out.push(width);
    out.extend_from_slice(&(num_elements as u32).to_le_bytes());

    if w == 2 {
        // 16-bit floats (BF16 / FP16)
        // Little-endian: byte 0 is mantissa low, byte 1 is sign + exponent
        let mut plane_hi = Vec::with_capacity(num_elements);
        let mut plane_lo = Vec::with_capacity(num_elements);

        for i in 0..num_elements {
            let lo = data[i * 2];
            let hi = data[i * 2 + 1];
            plane_hi.push(hi);
            plane_lo.push(lo);
        }

        // Delta-encode high plane (sign + exponent)
        let mut delta_hi = Vec::with_capacity(num_elements);
        let mut prev = 0u8;
        for &byte in &plane_hi {
            delta_hi.push(byte.wrapping_sub(prev));
            prev = byte;
        }

        out.extend_from_slice(&delta_hi);
        out.extend_from_slice(&plane_lo);
    } else {
        // 32-bit floats (FP32)
        // Little-endian: byte 3 is sign + exponent high, byte 2 is exponent low + mantissa high, byte 1, 0 are mantissa low
        let mut plane3 = Vec::with_capacity(num_elements);
        let mut plane2 = Vec::with_capacity(num_elements);
        let mut plane1 = Vec::with_capacity(num_elements);
        let mut plane0 = Vec::with_capacity(num_elements);

        for i in 0..num_elements {
            plane0.push(data[i * 4]);
            plane1.push(data[i * 4 + 1]);
            plane2.push(data[i * 4 + 2]);
            plane3.push(data[i * 4 + 3]);
        }

        // Delta-encode exponent planes (plane 3 and plane 2)
        let mut delta3 = Vec::with_capacity(num_elements);
        let mut prev3 = 0u8;
        for &b in &plane3 {
            delta3.push(b.wrapping_sub(prev3));
            prev3 = b;
        }

        let mut delta2 = Vec::with_capacity(num_elements);
        let mut prev2 = 0u8;
        for &b in &plane2 {
            delta2.push(b.wrapping_sub(prev2));
            prev2 = b;
        }

        out.extend_from_slice(&delta3);
        out.extend_from_slice(&delta2);
        out.extend_from_slice(&plane1);
        out.extend_from_slice(&plane0);
    }

    // Append remainder bytes (if data length was not evenly divisible by width)
    if remainder > 0 {
        out.extend_from_slice(&data[num_elements * w..]);
    }

    Ok(out)
}

/// Decodes transposed byte-planes back to the exact original floating point byte stream
pub fn float_split_decode(data: &[u8], original_len: usize) -> Result<Vec<u8>, ZurError> {
    if data.len() < 5 {
        return Err(ZurError::Codec("Float split data too short".to_string()));
    }

    let width = data[0];
    let num_elements = u32::from_le_bytes(data[1..5].try_into().unwrap()) as usize;
    let w = width as usize;

    if width != 2 && width != 4 {
        return Err(ZurError::Codec(format!(
            "Unsupported float width in header: {}",
            width
        )));
    }

    let mut out = vec![0u8; original_len];
    let payload = &data[5..];

    if w == 2 {
        if payload.len() < num_elements * 2 {
            return Err(ZurError::Codec(
                "Corrupt 16-bit float planes payload".to_string(),
            ));
        }

        let delta_hi = &payload[0..num_elements];
        let plane_lo = &payload[num_elements..num_elements * 2];

        // Reconstruct high plane from deltas
        let mut plane_hi = Vec::with_capacity(num_elements);
        let mut prev = 0u8;
        for &d in delta_hi {
            let byte = prev.wrapping_add(d);
            plane_hi.push(byte);
            prev = byte;
        }

        // Interleave back into little-endian 16-bit words
        for i in 0..num_elements {
            out[i * 2] = plane_lo[i];
            out[i * 2 + 1] = plane_hi[i];
        }
    } else {
        if payload.len() < num_elements * 4 {
            return Err(ZurError::Codec(
                "Corrupt 32-bit float planes payload".to_string(),
            ));
        }

        let delta3 = &payload[0..num_elements];
        let delta2 = &payload[num_elements..num_elements * 2];
        let plane1 = &payload[num_elements * 2..num_elements * 3];
        let plane0 = &payload[num_elements * 3..num_elements * 4];

        let mut plane3 = Vec::with_capacity(num_elements);
        let mut prev3 = 0u8;
        for &d in delta3 {
            let b = prev3.wrapping_add(d);
            plane3.push(b);
            prev3 = b;
        }

        let mut plane2 = Vec::with_capacity(num_elements);
        let mut prev2 = 0u8;
        for &d in delta2 {
            let b = prev2.wrapping_add(d);
            plane2.push(b);
            prev2 = b;
        }

        for i in 0..num_elements {
            out[i * 4] = plane0[i];
            out[i * 4 + 1] = plane1[i];
            out[i * 4 + 2] = plane2[i];
            out[i * 4 + 3] = plane3[i];
        }
    }

    // Copy any remainder bytes
    let remainder_offset = num_elements * w;
    let remainder_in_payload = num_elements * w;
    if original_len > remainder_offset && payload.len() > remainder_in_payload {
        let rem_len = original_len - remainder_offset;
        out[remainder_offset..remainder_offset + rem_len]
            .copy_from_slice(&payload[remainder_in_payload..remainder_in_payload + rem_len]);
    }

    Ok(out)
}

/// Helper to compress float weights with FLOAT_SPLIT + Zstd
pub fn compress_floats_split_zstd(data: &[u8], width: u8, level: i32) -> Result<Vec<u8>, ZurError> {
    let split = float_split_encode(data, width)?;
    zstd::encode_all(&split[..], level)
        .map_err(|e| ZurError::Codec(format!("Zstd float split compression failed: {}", e)))
}

/// Helper to decompress FLOAT_SPLIT + Zstd
pub fn decompress_floats_split_zstd(
    compressed: &[u8],
    original_len: usize,
) -> Result<Vec<u8>, ZurError> {
    let split = zstd::decode_all(compressed)
        .map_err(|e| ZurError::Codec(format!("Zstd float split decompression failed: {}", e)))?;
    float_split_decode(&split, original_len)
}

pub const BITSHUFFLE_MAGIC: u8 = 0x53; // 'S'

/// Transposes an 8x8 bit matrix stored in a 64-bit word in constant time (Hacker's Delight 7.3).
/// Involutive: transpose_8x8(transpose_8x8(x)) == x.
#[inline(always)]
pub fn transpose_8x8(mut x: u64) -> u64 {
    let t = (x ^ (x >> 7)) & 0x00AA00AA00AA00AA;
    x = x ^ t ^ (t << 7);
    let t = (x ^ (x >> 14)) & 0x0000CCCC0000CCCC;
    x = x ^ t ^ (t << 14);
    let t = (x ^ (x >> 28)) & 0x00000000F0F0F0F0;
    x = x ^ t ^ (t << 28);
    x
}

/// AVX2-accelerated 8-plane bit extraction for 32 consecutive bytes.
/// Produces 4 bytes per bit plane (32 bits), matching transpose_8x8 across 4 consecutive groups of 8 elements.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn extract_8_planes_32bytes_avx2(bytes32: &[u8]) -> [u32; 8] {
    use std::arch::x86_64::*;
    let mut v = _mm256_loadu_si256(bytes32.as_ptr() as *const __m256i);
    let mut res = [0u32; 8];
    for bit in (0..8).rev() {
        res[bit] = _mm256_movemask_epi8(v) as u32;
        v = _mm256_add_epi8(v, v);
    }
    res
}

/// Encodes raw buffer (representing array of elem_size items) using SIMD bit-level bitshuffle transpose.
/// elem_size can be 1 (INT8/quantized), 2 (FP16/BF16/INT16), 4 (FP32/INT32), or 8 (FP64/INT64).
pub fn bitshuffle_encode(data: &[u8], elem_size: usize) -> Result<Vec<u8>, ZurError> {
    if elem_size != 1 && elem_size != 2 && elem_size != 4 && elem_size != 8 {
        return Err(ZurError::Codec(format!(
            "Unsupported bitshuffle element size: {} (expected 1, 2, 4, or 8)",
            elem_size
        )));
    }

    let num_elements = data.len() / elem_size;
    let remainder_bytes = data.len() % elem_size;
    let n_groups = num_elements / 8;
    let n_shuffled_elements = n_groups * 8;
    let num_planes = elem_size * 8;
    let planes_len = num_planes * n_groups;

    let mut out = Vec::with_capacity(10 + data.len());
    out.push(BITSHUFFLE_MAGIC);
    out.push(elem_size as u8);
    out.extend_from_slice(&(num_elements as u32).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());

    if n_groups > 0 {
        let mut planes = vec![0u8; planes_len];

        for b in 0..elem_size {
            let mut g = 0;

            #[cfg(target_arch = "x86_64")]
            {
                if is_x86_feature_detected!("avx2") {
                    while g + 4 <= n_groups {
                        let mut chunk = [0u8; 32];
                        for i in 0..32 {
                            chunk[i] = data[(8 * g + i) * elem_size + b];
                        }
                        let res = unsafe { extract_8_planes_32bytes_avx2(&chunk) };
                        for s in 0..8 {
                            let plane_offset = (8 * b + s) * n_groups + g;
                            let bytes = res[s].to_le_bytes();
                            planes[plane_offset..plane_offset + 4].copy_from_slice(&bytes);
                        }
                        g += 4;
                    }
                }
            }

            while g < n_groups {
                let mut in_bytes = [0u8; 8];
                for k in 0..8 {
                    in_bytes[k] = data[(8 * g + k) * elem_size + b];
                }
                let x = u64::from_le_bytes(in_bytes);
                let transposed = transpose_8x8(x);
                let out_bytes = transposed.to_le_bytes();
                for s in 0..8 {
                    planes[(8 * b + s) * n_groups + g] = out_bytes[s];
                }
                g += 1;
            }
        }

        out.extend_from_slice(&planes);
    }

    // Append leftover elements (< 8 elements)
    let shuffled_bytes = n_shuffled_elements * elem_size;
    let regular_bytes = num_elements * elem_size;
    if regular_bytes > shuffled_bytes {
        out.extend_from_slice(&data[shuffled_bytes..regular_bytes]);
    }

    // Append any trailing unaligned remainder bytes
    if remainder_bytes > 0 {
        out.extend_from_slice(&data[regular_bytes..]);
    }

    Ok(out)
}

/// Decodes bit-level bitshuffle transposed planes back into exact original tensor bytes
pub fn bitshuffle_decode(data: &[u8], original_len: usize) -> Result<Vec<u8>, ZurError> {
    if data.len() < 10 {
        return Err(ZurError::Codec(
            "Bitshuffle stream too short for header".to_string(),
        ));
    }

    if data[0] != BITSHUFFLE_MAGIC {
        return Err(ZurError::Codec(format!(
            "Invalid bitshuffle magic: 0x{:02x} (expected 0x{:02x})",
            data[0], BITSHUFFLE_MAGIC
        )));
    }

    let elem_size = data[1] as usize;
    if elem_size != 1 && elem_size != 2 && elem_size != 4 && elem_size != 8 {
        return Err(ZurError::Codec(format!(
            "Unsupported bitshuffle element size in header: {}",
            elem_size
        )));
    }

    let num_elements = u32::from_le_bytes(data[2..6].try_into().unwrap()) as usize;
    let expected_len = u32::from_le_bytes(data[6..10].try_into().unwrap()) as usize;

    if expected_len != original_len {
        return Err(ZurError::Codec(format!(
            "Bitshuffle length mismatch: expected {}, header says {}",
            original_len, expected_len
        )));
    }

    let n_groups = num_elements / 8;
    let n_shuffled_elements = n_groups * 8;
    let num_planes = elem_size * 8;
    let planes_len = num_planes * n_groups;

    if data.len() < 10 + planes_len {
        return Err(ZurError::Codec(
            "Bitshuffle payload smaller than required planes".to_string(),
        ));
    }

    let planes = &data[10..10 + planes_len];
    let mut out = vec![0u8; original_len];

    if n_groups > 0 {
        for b in 0..elem_size {
            for g in 0..n_groups {
                let mut plane_bytes = [0u8; 8];
                for s in 0..8 {
                    plane_bytes[s] = planes[(8 * b + s) * n_groups + g];
                }
                let x = u64::from_le_bytes(plane_bytes);
                let transposed = transpose_8x8(x);
                let restored = transposed.to_le_bytes();
                for k in 0..8 {
                    out[(8 * g + k) * elem_size + b] = restored[k];
                }
            }
        }
    }

    // Copy leftover elements and remainder bytes
    let shuffled_bytes = n_shuffled_elements * elem_size;
    let trailing_len = original_len.saturating_sub(shuffled_bytes);
    let trailing_source = &data[10 + planes_len..];

    if trailing_len > 0 {
        if trailing_source.len() < trailing_len {
            return Err(ZurError::Codec(
                "Corrupt bitshuffle trailing bytes".to_string(),
            ));
        }
        out[shuffled_bytes..shuffled_bytes + trailing_len]
            .copy_from_slice(&trailing_source[..trailing_len]);
    }

    Ok(out)
}

/// Helper to compress tensors with SIMD Bitshuffle + Zstd
pub fn compress_bitshuffle_zstd(
    data: &[u8],
    elem_size: usize,
    level: i32,
) -> Result<Vec<u8>, ZurError> {
    let shuffled = bitshuffle_encode(data, elem_size)?;
    zstd::encode_all(&shuffled[..], level)
        .map_err(|e| ZurError::Codec(format!("Zstd bitshuffle compression failed: {}", e)))
}

/// Helper to decompress SIMD Bitshuffle + Zstd
pub fn decompress_bitshuffle_zstd(
    compressed: &[u8],
    original_len: usize,
) -> Result<Vec<u8>, ZurError> {
    let shuffled = zstd::decode_all(compressed)
        .map_err(|e| ZurError::Codec(format!("Zstd bitshuffle decompression failed: {}", e)))?;
    bitshuffle_decode(&shuffled, original_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_float16_split_roundtrip() {
        let mut raw_bf16 = Vec::new();
        let mut val: f32 = 0.05;
        for _ in 0..2048 {
            let u = val.to_bits();
            let bf16_u = (u >> 16) as u16;
            raw_bf16.extend_from_slice(&bf16_u.to_le_bytes());
            val = (val * 1.002) % 1.5;
        }

        let encoded = float_split_encode(&raw_bf16, FLOAT_WIDTH_16).unwrap();
        let decoded = float_split_decode(&encoded, raw_bf16.len()).unwrap();
        assert_eq!(decoded, raw_bf16);

        let zstd_raw = zstd::encode_all(&raw_bf16[..], 3).unwrap();
        let zstd_split = compress_floats_split_zstd(&raw_bf16, FLOAT_WIDTH_16, 3).unwrap();

        assert!(zstd_split.len() <= zstd_raw.len());

        let restored = decompress_floats_split_zstd(&zstd_split, raw_bf16.len()).unwrap();
        assert_eq!(restored, raw_bf16);
    }

    #[test]
    fn test_float32_split_roundtrip() {
        let mut raw_fp32 = Vec::new();
        let mut val: f32 = -0.12345;
        for _ in 0..2048 {
            raw_fp32.extend_from_slice(&val.to_le_bytes());
            val = val * 0.999 + 0.001;
        }

        let encoded = float_split_encode(&raw_fp32, FLOAT_WIDTH_32).unwrap();
        let decoded = float_split_decode(&encoded, raw_fp32.len()).unwrap();
        assert_eq!(decoded, raw_fp32);

        let zstd_split = compress_floats_split_zstd(&raw_fp32, FLOAT_WIDTH_32, 3).unwrap();
        let restored = decompress_floats_split_zstd(&zstd_split, raw_fp32.len()).unwrap();
        assert_eq!(restored, raw_fp32);
    }

    #[test]
    fn test_bitshuffle_fp16_roundtrip() {
        let mut raw_fp16 = Vec::new();
        let mut val: f32 = 0.02;
        for _ in 0..4096 {
            let u = val.to_bits();
            let fp16_val = ((u >> 16) & 0xFFFF) as u16;
            raw_fp16.extend_from_slice(&fp16_val.to_le_bytes());
            val = (val * 1.0015) % 1.2;
        }

        let encoded = bitshuffle_encode(&raw_fp16, 2).unwrap();
        let decoded = bitshuffle_decode(&encoded, raw_fp16.len()).unwrap();
        assert_eq!(decoded, raw_fp16);

        let compressed = compress_bitshuffle_zstd(&raw_fp16, 2, 3).unwrap();
        let restored = decompress_bitshuffle_zstd(&compressed, raw_fp16.len()).unwrap();
        assert_eq!(restored, raw_fp16);
    }

    #[test]
    fn test_bitshuffle_fp32_roundtrip() {
        let mut raw_fp32 = Vec::new();
        let mut val: f32 = -0.42;
        for _ in 0..2048 {
            raw_fp32.extend_from_slice(&val.to_le_bytes());
            val = val * 0.998 + 0.002;
        }

        let encoded = bitshuffle_encode(&raw_fp32, 4).unwrap();
        let decoded = bitshuffle_decode(&encoded, raw_fp32.len()).unwrap();
        assert_eq!(decoded, raw_fp32);

        let compressed = compress_bitshuffle_zstd(&raw_fp32, 4, 3).unwrap();
        let restored = decompress_bitshuffle_zstd(&compressed, raw_fp32.len()).unwrap();
        assert_eq!(restored, raw_fp32);
    }

    #[test]
    fn test_bitshuffle_int32_and_int64_roundtrip() {
        // Test INT32
        let mut raw_i32 = Vec::new();
        for i in 0..1024i32 {
            raw_i32.extend_from_slice(&(i * 7).to_le_bytes());
        }
        let encoded_i32 = bitshuffle_encode(&raw_i32, 4).unwrap();
        let decoded_i32 = bitshuffle_decode(&encoded_i32, raw_i32.len()).unwrap();
        assert_eq!(decoded_i32, raw_i32);

        // Test INT64
        let mut raw_i64 = Vec::new();
        for i in 0..512i64 {
            raw_i64.extend_from_slice(&(i * 1000003).to_le_bytes());
        }
        let encoded_i64 = bitshuffle_encode(&raw_i64, 8).unwrap();
        let decoded_i64 = bitshuffle_decode(&encoded_i64, raw_i64.len()).unwrap();
        assert_eq!(decoded_i64, raw_i64);
    }

    #[test]
    fn test_bitshuffle_compression_gain_on_neural_weights() {
        // Generate 64 KB of neural network weights (normal distribution around 0, sigma=0.08)
        let mut raw_weights = Vec::with_capacity(65536);
        let mut seed: u64 = 0x123456789ABCDEF0;
        for _ in 0..32768 {
            // Simple xorshift RNG
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let norm = ((seed as i32) as f32) / (i32::MAX as f32);
            let weight = norm * 0.08; // Small variance, typical of model weights
            let u = weight.to_bits();
            let bf16_u = (u >> 16) as u16;
            raw_weights.extend_from_slice(&bf16_u.to_le_bytes());
        }

        let raw_zstd = zstd::encode_all(&raw_weights[..], 3).unwrap();
        let bitshuffle_zstd = compress_bitshuffle_zstd(&raw_weights, 2, 3).unwrap();

        println!(
            "Neural Weights: {} bytes -> Raw Zstd: {} bytes, Bitshuffle+Zstd: {} bytes",
            raw_weights.len(),
            raw_zstd.len(),
            bitshuffle_zstd.len()
        );

        // Bitshuffle should compress the aligned exponent planes much better than raw Zstd
        assert!(
            bitshuffle_zstd.len() < raw_zstd.len(),
            "Bitshuffle ({} bytes) should beat raw Zstd ({} bytes)",
            bitshuffle_zstd.len(),
            raw_zstd.len()
        );

        let restored = decompress_bitshuffle_zstd(&bitshuffle_zstd, raw_weights.len()).unwrap();
        assert_eq!(restored, raw_weights);
    }

    #[test]
    fn test_bitshuffle_unaligned_lengths() {
        // Test with buffer that is not a multiple of 8 elements and has odd remainder bytes
        for len in 1..75 {
            let sample: Vec<u8> = (0..len).map(|i| (i * 37 + 13) as u8).collect();
            for &elem_size in &[1, 2, 4, 8] {
                let encoded = bitshuffle_encode(&sample, elem_size).unwrap();
                let decoded = bitshuffle_decode(&encoded, sample.len()).unwrap();
                assert_eq!(
                    decoded, sample,
                    "Failed roundtrip for len={}, elem_size={}",
                    len, elem_size
                );
            }
        }
    }
}
