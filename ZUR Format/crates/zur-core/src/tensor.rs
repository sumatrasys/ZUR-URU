// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;

pub const FLOAT_WIDTH_16: u8 = 2; // BF16 or FP16
pub const FLOAT_WIDTH_32: u8 = 4; // FP32

/// Encodes raw floating point byte stream into transposed byte-planes with delta encoding on exponent planes
pub fn float_split_encode(data: &[u8], width: u8) -> Result<Vec<u8>, ZurError> {
    if width != 2 && width != 4 {
        return Err(ZurError::Codec(format!("Unsupported float width: {} (expected 2 or 4)", width)));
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
        return Err(ZurError::Codec(format!("Unsupported float width in header: {}", width)));
    }

    let mut out = vec![0u8; original_len];
    let payload = &data[5..];

    if w == 2 {
        if payload.len() < num_elements * 2 {
            return Err(ZurError::Codec("Corrupt 16-bit float planes payload".to_string()));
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
            return Err(ZurError::Codec("Corrupt 32-bit float planes payload".to_string()));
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
pub fn decompress_floats_split_zstd(compressed: &[u8], original_len: usize) -> Result<Vec<u8>, ZurError> {
    let split = zstd::decode_all(compressed)
        .map_err(|e| ZurError::Codec(format!("Zstd float split decompression failed: {}", e)))?;
    float_split_decode(&split, original_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_float16_split_roundtrip() {
        // Generate simulated BF16 neural network weights (e.g. weights centered around 0 with small variance)
        let mut raw_bf16 = Vec::new();
        let mut val: f32 = 0.05;
        for _ in 0..2048 {
            // BF16 is top 16 bits of FP32
            let u = val.to_bits();
            let bf16_u = (u >> 16) as u16;
            raw_bf16.extend_from_slice(&bf16_u.to_le_bytes());
            val = (val * 1.002) % 1.5;
        }

        let encoded = float_split_encode(&raw_bf16, FLOAT_WIDTH_16).unwrap();
        let decoded = float_split_decode(&encoded, raw_bf16.len()).unwrap();
        assert_eq!(decoded, raw_bf16);

        // Verify that FLOAT_SPLIT + Zstd achieves higher compression ratio than raw Zstd
        let zstd_raw = zstd::encode_all(&raw_bf16[..], 3).unwrap();
        let zstd_split = compress_floats_split_zstd(&raw_bf16, FLOAT_WIDTH_16, 3).unwrap();

        println!("BF16 Raw: {} bytes -> Zstd: {} bytes, FLOAT_SPLIT+Zstd: {} bytes",
            raw_bf16.len(), zstd_raw.len(), zstd_split.len());

        assert!(zstd_split.len() <= zstd_raw.len());

        // Decode split zstd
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
}
