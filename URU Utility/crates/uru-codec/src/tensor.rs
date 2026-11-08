// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! SIMD Bitshuffle AI Tensor & Floating-Point Filter
//!
//! Reorganizes contiguous arrays of numerical elements (FP16, BF16, FP32, INT32, INT64)
//! by transposing bit-planes bit-by-bit. This groups sign, exponent, and high-order mantissa
//! bits into long, low-entropy contiguous runs.
//!
//! Especially on neural network weights (.safetensors, .pt, .onnx, .npy, .arrow),
//! Bitshuffle + Zstandard yields 20-40% higher compression ratios than raw dictionary matching.

use crate::CodecError;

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
pub fn bitshuffle_encode(data: &[u8], elem_size: usize) -> Result<Vec<u8>, CodecError> {
    if elem_size != 1 && elem_size != 2 && elem_size != 4 && elem_size != 8 {
        return Err(CodecError::Unsupported(format!(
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
pub fn bitshuffle_decode(data: &[u8], original_len: usize) -> Result<Vec<u8>, CodecError> {
    if data.len() < 10 {
        return Err(CodecError::CorruptData(
            "Bitshuffle stream too short for header".to_string(),
        ));
    }

    if data[0] != BITSHUFFLE_MAGIC {
        return Err(CodecError::CorruptData(format!(
            "Invalid bitshuffle magic: 0x{:02x} (expected 0x{:02x})",
            data[0], BITSHUFFLE_MAGIC
        )));
    }

    let elem_size = data[1] as usize;
    if elem_size != 1 && elem_size != 2 && elem_size != 4 && elem_size != 8 {
        return Err(CodecError::Unsupported(format!(
            "Unsupported bitshuffle element size in header: {}",
            elem_size
        )));
    }

    let num_elements = u32::from_le_bytes(data[2..6].try_into().unwrap()) as usize;
    let expected_len = u32::from_le_bytes(data[6..10].try_into().unwrap()) as usize;

    if expected_len != original_len {
        return Err(CodecError::CorruptData(format!(
            "Bitshuffle length mismatch: expected {}, header says {}",
            original_len, expected_len
        )));
    }

    let n_groups = num_elements / 8;
    let n_shuffled_elements = n_groups * 8;
    let num_planes = elem_size * 8;
    let planes_len = num_planes * n_groups;

    if data.len() < 10 + planes_len {
        return Err(CodecError::CorruptData(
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
            return Err(CodecError::CorruptData(
                "Corrupt bitshuffle trailing bytes".to_string(),
            ));
        }
        out[shuffled_bytes..shuffled_bytes + trailing_len]
            .copy_from_slice(&trailing_source[..trailing_len]);
    }

    Ok(out)
}

pub const BYTE_GROUP_MAGIC: u8 = 0x47; // 'G'

/// Encodes raw buffer using ZipNN-style byte grouping (transposing byte planes without delta scrambling)
pub fn byte_group_encode(data: &[u8], elem_size: usize) -> Result<Vec<u8>, CodecError> {
    if elem_size != 2 && elem_size != 4 && elem_size != 8 {
        return Err(CodecError::Unsupported(format!(
            "Unsupported byte group element size: {} (expected 2, 4, or 8)",
            elem_size
        )));
    }

    let num_elements = data.len() / elem_size;
    let remainder = data.len() % elem_size;

    let mut out = Vec::with_capacity(10 + data.len());
    out.push(BYTE_GROUP_MAGIC);
    out.push(elem_size as u8);
    out.extend_from_slice(&(num_elements as u32).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());

    // Group most significant byte (exponent) down to least significant byte (mantissa)
    for b in (0..elem_size).rev() {
        for i in 0..num_elements {
            out.push(data[i * elem_size + b]);
        }
    }

    if remainder > 0 {
        out.extend_from_slice(&data[num_elements * elem_size..]);
    }

    Ok(out)
}

/// Decodes byte-grouped tensor back to original byte order
pub fn byte_group_decode(data: &[u8], original_len: usize) -> Result<Vec<u8>, CodecError> {
    if data.len() < 10 {
        return Err(CodecError::CorruptData("Byte group header too short".to_string()));
    }
    if data[0] != BYTE_GROUP_MAGIC {
        return Err(CodecError::CorruptData("Invalid byte group magic".to_string()));
    }
    let elem_size = data[1] as usize;
    let num_elements = u32::from_le_bytes(data[2..6].try_into().unwrap()) as usize;
    let expected_len = u32::from_le_bytes(data[6..10].try_into().unwrap()) as usize;

    if expected_len != original_len {
        return Err(CodecError::CorruptData(format!(
            "Byte group length mismatch: expected {}, header says {}",
            original_len, expected_len
        )));
    }

    let payload = &data[10..];
    let grouped_len = num_elements * elem_size;
    if payload.len() < grouped_len {
        return Err(CodecError::CorruptData("Byte group payload truncated".to_string()));
    }

    let mut out = vec![0u8; original_len];
    for (plane_idx, b) in (0..elem_size).rev().enumerate() {
        let plane_offset = plane_idx * num_elements;
        let plane = &payload[plane_offset..plane_offset + num_elements];
        for i in 0..num_elements {
            out[i * elem_size + b] = plane[i];
        }
    }

    if original_len > grouped_len {
        let rem_len = original_len - grouped_len;
        out[grouped_len..].copy_from_slice(&payload[grouped_len..grouped_len + rem_len]);
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uru_codec_bitshuffle_roundtrip() {
        let sample: Vec<u8> = (0..2048).map(|i| (i * 31) as u8).collect();
        for &elem_size in &[1, 2, 4, 8] {
            let encoded = bitshuffle_encode(&sample, elem_size).unwrap();
            let decoded = bitshuffle_decode(&encoded, sample.len()).unwrap();
            assert_eq!(decoded, sample);
        }
    }

    #[test]
    fn test_uru_codec_byte_group_roundtrip() {
        let sample: Vec<u8> = (0..2048).map(|i| (i * 37 + 11) as u8).collect();
        for &elem_size in &[2, 4, 8] {
            let encoded = byte_group_encode(&sample, elem_size).unwrap();
            let decoded = byte_group_decode(&encoded, sample.len()).unwrap();
            assert_eq!(decoded, sample);
        }
    }
}
