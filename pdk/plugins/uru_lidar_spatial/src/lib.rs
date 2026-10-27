// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! URU LiDAR 3D Point Cloud Spatial Sorter & Delta Plugin
//!
//! Reversible 3D Morton (Z-order curve) spatial re-ordering and
//! planar delta prediction for LAS/LAZ point cloud datasets.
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

static PLUGIN_NAME: &[u8] = b"uru-lidar-spatial-sorter\0";
const ULID_MAGIC: u32 = 0x44494C55; // "ULID" in Little Endian

#[repr(C, packed)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LasPoint0 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub intensity: u16,
    pub flags: u8,
    pub classification: u8,
}

/// Spreads 21 lowest bits of n by inserting two zero bits between each bit
fn part1_by_2(mut n: u64) -> u64 {
    n &= 0x1fffff;
    n = (n | (n << 32)) & 0x1f00000000ffff;
    n = (n | (n << 16)) & 0x1f0000ff0000ff;
    n = (n | (n << 8))  & 0x100f00f00f00f00f;
    n = (n | (n << 4))  & 0x10c30c30c30c30c3;
    n = (n | (n << 2))  & 0x1249249249249249;
    n
}

/// Calculates 3D Morton code (Z-order space-filling curve coordinate)
pub fn morton_encode_3d(x: u32, y: u32, z: u32) -> u64 {
    (part1_by_2(z as u64) << 2) | (part1_by_2(y as u64) << 1) | part1_by_2(x as u64)
}

extern "C" fn lidar_init() -> i32 {
    URU_PLUGIN_OK
}

extern "C" fn lidar_shutdown() -> i32 {
    URU_PLUGIN_OK
}

/// Encodes raw LAS point cloud chunk into spatially clustered planar deltas
pub fn uru_lidar_encode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    let point_size = std::mem::size_of::<LasPoint0>();
    let num_points = input.len() / point_size;

    if num_points < 8 {
        // Too small for spatial clustering, pass-through
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let header_size = 8; // magic (4) + count (4)
    let total_required = header_size + (num_points * point_size) + (num_points * 4); // data + permutation map
    if output.len() < total_required {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    // Cast slice into LasPoint0 array safely
    let mut points = Vec::with_capacity(num_points);
    unsafe {
        let ptr = input.as_ptr() as *const LasPoint0;
        for i in 0..num_points {
            points.push(*ptr.add(i));
        }
    }

    // Find bounding box for Morton normalization
    let min_x = points.iter().map(|p| p.x).min().unwrap_or(0);
    let min_y = points.iter().map(|p| p.y).min().unwrap_or(0);
    let min_z = points.iter().map(|p| p.z).min().unwrap_or(0);

    // Compute Morton code for each point along with its original index
    let mut indexed_morton: Vec<(u64, usize)> = points.iter().enumerate().map(|(idx, p)| {
        let ux = (p.x.wrapping_sub(min_x) as u32) & 0x1fffff;
        let uy = (p.y.wrapping_sub(min_y) as u32) & 0x1fffff;
        let uz = (p.z.wrapping_sub(min_z) as u32) & 0x1fffff;
        (morton_encode_3d(ux, uy, uz), idx)
    }).collect();

    // Sort spatially along 3D space-filling curve
    indexed_morton.sort_unstable_by_key(|&(code, _)| code);

    // Write Header
    output[0..4].copy_from_slice(&ULID_MAGIC.to_le_bytes());
    output[4..8].copy_from_slice(&(num_points as u32).to_le_bytes());

    let mut out_offset = header_size;

    // 1. Write permutation map so inverse transform can restore 100% bit-exact original order
    for &(_, orig_idx) in &indexed_morton {
        output[out_offset..out_offset + 4].copy_from_slice(&(orig_idx as u32).to_le_bytes());
        out_offset += 4;
    }

    // 2. Write spatial delta coordinates along the space-filling curve
    let mut prev_x = 0i32;
    let mut prev_y = 0i32;
    let mut prev_z = 0i32;

    for &(_, orig_idx) in &indexed_morton {
        let p = &points[orig_idx];
        let dx = p.x.wrapping_sub(prev_x);
        let dy = p.y.wrapping_sub(prev_y);
        let dz = p.z.wrapping_sub(prev_z);

        output[out_offset..out_offset + 4].copy_from_slice(&dx.to_le_bytes());
        output[out_offset + 4..out_offset + 8].copy_from_slice(&dy.to_le_bytes());
        output[out_offset + 8..out_offset + 12].copy_from_slice(&dz.to_le_bytes());
        output[out_offset + 12..out_offset + 14].copy_from_slice(&p.intensity.to_le_bytes());
        output[out_offset + 14] = p.flags;
        output[out_offset + 15] = p.classification;

        out_offset += point_size;
        prev_x = p.x;
        prev_y = p.y;
        prev_z = p.z;
    }

    Ok(out_offset)
}

/// Decodes ULID spatially sorted chunk back to 100% bit-exact original point cloud
pub fn uru_lidar_decode(input: &[u8], output: &mut [u8]) -> Result<usize, i32> {
    if input.len() < 8 {
        return Err(URU_PLUGIN_ERR_INVALID_ARG);
    }

    let magic = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    if magic != ULID_MAGIC {
        // Pass through raw data
        if output.len() < input.len() {
            return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
        }
        output[..input.len()].copy_from_slice(input);
        return Ok(input.len());
    }

    let num_points = u32::from_le_bytes([input[4], input[5], input[6], input[7]]) as usize;
    let point_size = std::mem::size_of::<LasPoint0>();
    let raw_bytes = num_points * point_size;

    if output.len() < raw_bytes {
        return Err(URU_PLUGIN_ERR_BUFFER_TOO_SMALL);
    }

    let header_size = 8;
    let perm_map_size = num_points * 4;
    let data_offset = header_size + perm_map_size;

    if input.len() < data_offset + raw_bytes {
        return Err(URU_PLUGIN_ERR_INVALID_ARG);
    }

    // Read permutation map
    let mut perm_map = Vec::with_capacity(num_points);
    for i in 0..num_points {
        let off = header_size + (i * 4);
        let orig_idx = u32::from_le_bytes([input[off], input[off + 1], input[off + 2], input[off + 3]]) as usize;
        perm_map.push(orig_idx);
    }

    // Reconstruct points in spatial order, then scatter to original indices
    let mut restored_points = vec![LasPoint0 { x: 0, y: 0, z: 0, intensity: 0, flags: 0, classification: 0 }; num_points];

    let mut curr_x = 0i32;
    let mut curr_y = 0i32;
    let mut curr_z = 0i32;

    for i in 0..num_points {
        let off = data_offset + (i * point_size);
        let dx = i32::from_le_bytes([input[off], input[off + 1], input[off + 2], input[off + 3]]);
        let dy = i32::from_le_bytes([input[off + 4], input[off + 5], input[off + 6], input[off + 7]]);
        let dz = i32::from_le_bytes([input[off + 8], input[off + 9], input[off + 10], input[off + 11]]);
        let intensity = u16::from_le_bytes([input[off + 12], input[off + 13]]);
        let flags = input[off + 14];
        let classification = input[off + 15];

        curr_x = curr_x.wrapping_add(dx);
        curr_y = curr_y.wrapping_add(dy);
        curr_z = curr_z.wrapping_add(dz);

        let orig_idx = perm_map[i];
        if orig_idx < num_points {
            restored_points[orig_idx] = LasPoint0 {
                x: curr_x,
                y: curr_y,
                z: curr_z,
                intensity,
                flags,
                classification,
            };
        }
    }

    // Copy restored points into output byte buffer
    unsafe {
        let src_bytes = std::slice::from_raw_parts(restored_points.as_ptr() as *const u8, raw_bytes);
        output[..raw_bytes].copy_from_slice(src_bytes);
    }

    Ok(raw_bytes)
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

    if in_slice.len() >= 4 && &in_slice[0..4] == &ULID_MAGIC.to_le_bytes() {
        match uru_lidar_decode(in_slice, out_slice) {
            Ok(w) => {
                unsafe { *out_written = w; }
                URU_PLUGIN_OK
            }
            Err(e) => e,
        }
    } else {
        match uru_lidar_encode(in_slice, out_slice) {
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
    init: lidar_init,
    shutdown: lidar_shutdown,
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
    fn test_morton_encoding_properties() {
        let c1 = morton_encode_3d(0, 0, 0);
        let c2 = morton_encode_3d(1, 0, 0);
        let c3 = morton_encode_3d(0, 1, 0);
        let c4 = morton_encode_3d(0, 0, 1);
        assert_eq!(c1, 0);
        assert_eq!(c2, 1);
        assert_eq!(c3, 2);
        assert_eq!(c4, 4);
    }

    #[test]
    fn test_lidar_roundtrip_bit_exact() {
        // Generate a synthetic point cloud with 500 3D spatial points
        let num_points = 500;
        let mut original = Vec::with_capacity(num_points);
        for i in 0..num_points {
            let angle = (i as f64) * 0.1;
            original.push(LasPoint0 {
                x: (angle.cos() * 10000.0) as i32 + 50000,
                y: (angle.sin() * 10000.0) as i32 + 50000,
                z: (i * 25) as i32 + 1000,
                intensity: ((i * 13) & 0xFFFF) as u16,
                flags: (i % 8) as u8,
                classification: (i % 5) as u8,
            });
        }

        let raw_bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(original.as_ptr() as *const u8, num_points * std::mem::size_of::<LasPoint0>())
        };

        let mut enc_buf = vec![0u8; raw_bytes.len() * 2];
        let mut dec_buf = vec![0u8; raw_bytes.len() * 2];

        let enc_len = uru_lidar_encode(raw_bytes, &mut enc_buf).expect("Encoding failed");
        assert!(enc_len > 0);

        let dec_len = uru_lidar_decode(&enc_buf[..enc_len], &mut dec_buf).expect("Decoding failed");
        assert_eq!(dec_len, raw_bytes.len());

        assert_eq!(&dec_buf[..dec_len], raw_bytes, "Restored point cloud must match original bit-for-bit!");
    }
}
