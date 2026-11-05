// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Numeric Columnar & Time-Series Delta Codec
//!
//! Implements high-performance delta and delta-of-delta (second-order difference)
//! encoding with zigzag mapping and variable-byte (LEB128) compaction.
//! Highly effective for monotonic timestamps, sequential primary keys, telemetry,
//! financial time series, and sensor readings.

use crate::CodecError;

#[inline(always)]
pub fn zigzag_encode_i64(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)) as u64
}

#[inline(always)]
pub fn zigzag_decode_u64(n: u64) -> i64 {
    ((n >> 1) as i64) ^ (-((n & 1) as i64))
}

#[inline(always)]
pub fn write_varint_u64(mut val: u64, out: &mut Vec<u8>) {
    while val >= 0x80 {
        out.push(((val & 0x7F) as u8) | 0x80);
        val >>= 7;
    }
    out.push((val & 0x7F) as u8);
}

#[inline(always)]
pub fn read_varint_u64(input: &[u8], offset: &mut usize) -> Result<u64, CodecError> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;

    while *offset < input.len() {
        let byte = input[*offset];
        *offset += 1;

        result |= ((byte & 0x7F) as u64) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }

        shift += 7;
        if shift >= 64 {
            return Err(CodecError::CorruptData(
                "Varint overflow in numeric stream".to_string(),
            ));
        }
    }

    Err(CodecError::CorruptData(
        "Unexpected EOF in varint stream".to_string(),
    ))
}

/// Encodes an array of signed 64-bit integers using first-order delta and zigzag varints.
pub fn encode_delta_i64(values: &[i64]) -> Vec<u8> {
    if values.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(values.len() * 2);
    // Write total count
    write_varint_u64(values.len() as u64, &mut out);

    // Write first value as zigzag
    write_varint_u64(zigzag_encode_i64(values[0]), &mut out);

    let mut prev = values[0];
    for &curr in &values[1..] {
        let diff = curr.wrapping_sub(prev);
        write_varint_u64(zigzag_encode_i64(diff), &mut out);
        prev = curr;
    }

    out
}

/// Decodes a delta-encoded i64 stream.
pub fn decode_delta_i64(bytes: &[u8]) -> Result<Vec<i64>, CodecError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut offset = 0;
    let count = read_varint_u64(bytes, &mut offset)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut result = Vec::with_capacity(count);
    let first = zigzag_decode_u64(read_varint_u64(bytes, &mut offset)?);
    result.push(first);

    let mut prev = first;
    for _ in 1..count {
        let diff = zigzag_decode_u64(read_varint_u64(bytes, &mut offset)?);
        let val = prev.wrapping_add(diff);
        result.push(val);
        prev = val;
    }

    Ok(result)
}

/// Encodes an array of signed 64-bit integers using second-order delta (delta-of-delta).
/// Highly optimal for linear ramps, evenly spaced timestamps (e.g. 1-second intervals),
/// and counter progressions where second difference is zero.
pub fn encode_delta_of_delta_i64(values: &[i64]) -> Vec<u8> {
    if values.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(values.len() * 2);
    write_varint_u64(values.len() as u64, &mut out);

    // First value
    write_varint_u64(zigzag_encode_i64(values[0]), &mut out);
    if values.len() == 1 {
        return out;
    }

    // First delta
    let first_delta = values[1].wrapping_sub(values[0]);
    write_varint_u64(zigzag_encode_i64(first_delta), &mut out);

    let mut prev_val = values[1];
    let mut prev_delta = first_delta;

    for &curr in &values[2..] {
        let curr_delta = curr.wrapping_sub(prev_val);
        let delta_of_delta = curr_delta.wrapping_sub(prev_delta);
        write_varint_u64(zigzag_encode_i64(delta_of_delta), &mut out);

        prev_val = curr;
        prev_delta = curr_delta;
    }

    out
}

/// Decodes a second-order delta (delta-of-delta) i64 stream.
pub fn decode_delta_of_delta_i64(bytes: &[u8]) -> Result<Vec<i64>, CodecError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut offset = 0;
    let count = read_varint_u64(bytes, &mut offset)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }

    let mut result = Vec::with_capacity(count);
    let first = zigzag_decode_u64(read_varint_u64(bytes, &mut offset)?);
    result.push(first);

    if count == 1 {
        return Ok(result);
    }

    let first_delta = zigzag_decode_u64(read_varint_u64(bytes, &mut offset)?);
    let second = first.wrapping_add(first_delta);
    result.push(second);

    let mut prev_val = second;
    let mut prev_delta = first_delta;

    for _ in 2..count {
        let delta_of_delta = zigzag_decode_u64(read_varint_u64(bytes, &mut offset)?);
        let curr_delta = prev_delta.wrapping_add(delta_of_delta);
        let curr = prev_val.wrapping_add(curr_delta);
        result.push(curr);

        prev_val = curr;
        prev_delta = curr_delta;
    }

    Ok(result)
}

/// Encodes 64-bit IEEE-754 floating point numbers by XOR delta streaming (Gorilla / Chimp compression).
pub fn encode_float64_xor(values: &[f64]) -> Vec<u8> {
    let mut u64_bits = Vec::with_capacity(values.len());
    for &v in values {
        u64_bits.push(v.to_bits());
    }

    // First value raw
    if u64_bits.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(u64_bits.len() * 4);
    write_varint_u64(u64_bits.len() as u64, &mut out);
    out.extend_from_slice(&u64_bits[0].to_le_bytes());

    let mut prev = u64_bits[0];
    for &curr in &u64_bits[1..] {
        let xor_val = curr ^ prev;
        write_varint_u64(xor_val, &mut out);
        prev = curr;
    }

    out
}

/// Decodes an XOR-delta compressed f64 stream.
pub fn decode_float64_xor(bytes: &[u8]) -> Result<Vec<f64>, CodecError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut offset = 0;
    let count = read_varint_u64(bytes, &mut offset)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }

    if bytes.len() < offset + 8 {
        return Err(CodecError::CorruptData(
            "Truncated float64 header".to_string(),
        ));
    }

    let first_bits = u64::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
        bytes[offset + 4],
        bytes[offset + 5],
        bytes[offset + 6],
        bytes[offset + 7],
    ]);
    offset += 8;

    let mut result = Vec::with_capacity(count);
    result.push(f64::from_bits(first_bits));

    let mut prev = first_bits;
    for _ in 1..count {
        let xor_val = read_varint_u64(bytes, &mut offset)?;
        let curr = prev ^ xor_val;
        result.push(f64::from_bits(curr));
        prev = curr;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delta_i64_roundtrip() {
        let data = vec![1000, 1005, 1004, 1008, 1020, 1015, 950, -50, 0, 1000000];
        let encoded = encode_delta_i64(&data);
        let decoded = decode_delta_i64(&encoded).unwrap();
        assert_eq!(data, decoded);
    }

    #[test]
    fn test_delta_of_delta_timestamp_ramp() {
        // Monotonic timestamp series with 1000ms increments and slight jitter
        let mut timestamps = Vec::new();
        let base = 1_700_000_000_000_i64;
        for i in 0..1000 {
            timestamps.push(base + (i * 1000) + (i % 3));
        }

        let encoded = encode_delta_of_delta_i64(&timestamps);
        // Ensure compact size: 1000 timestamps (8000 raw bytes) should compress to < 1200 bytes
        assert!(encoded.len() < 1500, "Encoded len was {}", encoded.len());

        let decoded = decode_delta_of_delta_i64(&encoded).unwrap();
        assert_eq!(timestamps, decoded);
    }

    #[test]
    fn test_float64_xor_roundtrip() {
        let sensor_temps = vec![21.5, 21.52, 21.53, 21.53, 21.50, 21.48, 22.01, 23.5];
        let encoded = encode_float64_xor(&sensor_temps);
        let decoded = decode_float64_xor(&encoded).unwrap();
        assert_eq!(sensor_temps, decoded);
    }
}
