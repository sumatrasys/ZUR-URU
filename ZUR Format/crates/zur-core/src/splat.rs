//! 3D Gaussian Splatting & Spatial Computing Compression Engine (SPZ / SOG)
//! Project Architect: Saleesh (https://github.com/saleesh4u)
//!
//! Provides high-density attribute stream de-interleaving, Morton-order (Z-curve)
//! spatial locality clustering, and "Smallest-Three" unit quaternion quantization
//! for 3D Gaussian Splatting (.ply, .splat, .sog) assets.

use std::io;

/// A single 3D Gaussian Splat element (uncompressed representation)
#[derive(Debug, Clone, PartialEq)]
pub struct GaussianSplat {
    /// 3D Center Position (X, Y, Z) in meters/world coordinates
    pub position: [f32; 3],
    /// 3D Log-scale axes (Sx, Sy, Sz)
    pub scale: [f32; 3],
    /// Normalized Unit Quaternion rotation (W, X, Y, Z)
    pub rotation: [f32; 4],
    /// Base color RGB (0.0 to 1.0)
    pub color: [f32; 3],
    /// Sigmoid opacity (0.0 to 1.0)
    pub opacity: f32,
}

impl GaussianSplat {
    pub const RAW_SIZE: usize = 12 + 12 + 16 + 12 + 4; // 56 bytes per raw splat
}

/// Smallest-Three Unit Quaternion compressed representation (6 bytes)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmallestThreeQuat {
    /// Index of the omitted largest component (0 = W, 1 = X, 2 = Y, 3 = Z)
    pub largest_idx: u8,
    /// The three retained components quantized to 16-bit signed integers
    pub quantized: [i16; 3],
}

impl SmallestThreeQuat {
    // Range of components not including the largest is [-1/sqrt(2), 1/sqrt(2)] ~ [-0.70710678, 0.70710678]
    const INV_SQRT2: f32 = 0.7071067811865475;
    const SCALE: f32 = 32767.0;

    /// Compresses a normalized unit quaternion [w, x, y, z] to SmallestThreeQuat
    pub fn compress(q: [f32; 4]) -> Self {
        // Find component with largest absolute value
        let mut largest_idx = 0;
        let mut max_abs = q[0].abs();
        for i in 1..4 {
            let abs_val = q[i].abs();
            if abs_val > max_abs {
                max_abs = abs_val;
                largest_idx = i;
            }
        }

        // Canonical sign: ensure largest component is positive
        let sign = if q[largest_idx] < 0.0 { -1.0 } else { 1.0 };
        let normalized = [q[0] * sign, q[1] * sign, q[2] * sign, q[3] * sign];

        let mut retained = [0.0f32; 3];
        let mut dest_idx = 0;
        for i in 0..4 {
            if i != largest_idx {
                retained[dest_idx] = normalized[i];
                dest_idx += 1;
            }
        }

        let mut quantized = [0i16; 3];
        for i in 0..3 {
            let clamped = (retained[i] / Self::INV_SQRT2).clamp(-1.0, 1.0);
            quantized[i] = (clamped * Self::SCALE).round() as i16;
        }

        Self {
            largest_idx: largest_idx as u8,
            quantized,
        }
    }

    /// Decompresses a SmallestThreeQuat back to a normalized unit quaternion [w, x, y, z]
    pub fn decompress(&self) -> [f32; 4] {
        let mut retained = [0.0f32; 3];
        let mut sum_sq = 0.0f32;
        for i in 0..3 {
            let val = (self.quantized[i] as f32 / Self::SCALE) * Self::INV_SQRT2;
            retained[i] = val;
            sum_sq += val * val;
        }

        let largest_val = (1.0f32 - sum_sq).max(0.0).sqrt();

        let mut result = [0.0f32; 4];
        let mut src_idx = 0;
        for i in 0..4 {
            if i == self.largest_idx as usize {
                result[i] = largest_val;
            } else {
                result[i] = retained[src_idx];
                src_idx += 1;
            }
        }

        result
    }
}

/// 3D Morton Order (Z-curve) code generator for spatial re-ordering
pub struct MortonOrder;

impl MortonOrder {
    /// Interleaves 10 bits of x, y, z into a 30-bit Morton code
    #[inline]
    fn part1_by_2(mut x: u32) -> u32 {
        x &= 0x000003ff; // x = ---- ---- ---- ---- ---- --98 7654 3210
        x = (x ^ (x << 16)) & 0xff0000ff; // x = ---- --98 ---- ---- ---- ---- 7654 3210
        x = (x ^ (x << 8)) & 0x0300f00f; // x = ---- --98 ---- ---- 7654 ---- ---- 3210
        x = (x ^ (x << 4)) & 0x030c30c3; // x = ---- --98 ---- 76-- --54 ---- 32-- --10
        x = (x ^ (x << 2)) & 0x09249249; // x = ---- 9--8 --7- -6-- 5--4 --3- -2-- 1--0
        x
    }

    /// Computes the 3D Morton code from normalized [0.0, 1.0] coordinates
    pub fn encode_3d(x: f32, y: f32, z: f32) -> u32 {
        let ux = ((x.clamp(0.0, 1.0)) * 1023.0).round() as u32;
        let uy = ((y.clamp(0.0, 1.0)) * 1023.0).round() as u32;
        let uz = ((z.clamp(0.0, 1.0)) * 1023.0).round() as u32;

        (Self::part1_by_2(ux) << 2) | (Self::part1_by_2(uy) << 1) | Self::part1_by_2(uz)
    }
}

/// Spatial Splat Transcoder: provides lossless de-interleaving and high-density packaging
pub struct SpatialSplatCodec;

impl SpatialSplatCodec {
    /// De-interleaves a slice of homogeneous GaussianSplats into separate contiguous channels:
    /// [Pos_X...][Pos_Y...][Pos_Z...][Scale_X...][Scale_Y...][Scale_Z...][Quat...][Color...][Opacity...]
    pub fn deinterleave(splats: &[GaussianSplat]) -> Vec<u8> {
        let n = splats.len();
        let mut output = Vec::with_capacity(n * GaussianSplat::RAW_SIZE);

        // Header: Magic b"SOG1", count (u32 LE)
        output.extend_from_slice(b"SOG1");
        output.extend_from_slice(&(n as u32).to_le_bytes());

        // Channel 1-3: Positions
        for s in splats {
            output.extend_from_slice(&s.position[0].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.position[1].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.position[2].to_le_bytes());
        }

        // Channel 4-6: Scales
        for s in splats {
            output.extend_from_slice(&s.scale[0].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.scale[1].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.scale[2].to_le_bytes());
        }

        // Channel 7: Compressed Quaternions (6 bytes each via SmallestThreeQuat)
        for s in splats {
            let q_comp = SmallestThreeQuat::compress(s.rotation);
            output.push(q_comp.largest_idx);
            output.extend_from_slice(&q_comp.quantized[0].to_le_bytes());
            output.extend_from_slice(&q_comp.quantized[1].to_le_bytes());
            output.extend_from_slice(&q_comp.quantized[2].to_le_bytes());
        }

        // Channel 8-10: Colors
        for s in splats {
            output.extend_from_slice(&s.color[0].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.color[1].to_le_bytes());
        }
        for s in splats {
            output.extend_from_slice(&s.color[2].to_le_bytes());
        }

        // Channel 11: Opacities
        for s in splats {
            output.extend_from_slice(&s.opacity.to_le_bytes());
        }

        output
    }

    /// Re-interleaves a de-interleaved byte buffer back into standard GaussianSplat structures
    pub fn reinterleave(bytes: &[u8]) -> Result<Vec<GaussianSplat>, io::Error> {
        if bytes.len() < 8 || &bytes[0..4] != b"SOG1" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid SOG1 spatial splat header",
            ));
        }

        let n = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let mut splats = Vec::with_capacity(n);
        for _ in 0..n {
            splats.push(GaussianSplat {
                position: [0.0; 3],
                scale: [0.0; 3],
                rotation: [1.0, 0.0, 0.0, 0.0],
                color: [0.0; 3],
                opacity: 1.0,
            });
        }

        let mut offset = 8;

        // Read positions
        for i in 0..n {
            splats[i].position[0] =
                f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].position[1] =
                f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].position[2] =
                f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }

        // Read scales
        for i in 0..n {
            splats[i].scale[0] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].scale[1] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].scale[2] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }

        // Read quaternions
        for i in 0..n {
            let largest_idx = bytes[offset];
            offset += 1;
            let q0 = i16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap());
            offset += 2;
            let q1 = i16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap());
            offset += 2;
            let q2 = i16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap());
            offset += 2;

            let st = SmallestThreeQuat {
                largest_idx,
                quantized: [q0, q1, q2],
            };
            splats[i].rotation = st.decompress();
        }

        // Read colors
        for i in 0..n {
            splats[i].color[0] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].color[1] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }
        for i in 0..n {
            splats[i].color[2] = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }

        // Read opacity
        for i in 0..n {
            splats[i].opacity = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 4;
        }

        Ok(splats)
    }

    /// Sorts splats by 3D Morton Order across the bounding box
    pub fn sort_by_morton(splats: &mut [GaussianSplat]) {
        if splats.is_empty() {
            return;
        }

        // Compute bounding box
        let mut min_p = splats[0].position;
        let mut max_p = splats[0].position;

        for s in splats.iter() {
            for i in 0..3 {
                if s.position[i] < min_p[i] {
                    min_p[i] = s.position[i];
                }
                if s.position[i] > max_p[i] {
                    max_p[i] = s.position[i];
                }
            }
        }

        let range = [
            (max_p[0] - min_p[0]).max(1e-5),
            (max_p[1] - min_p[1]).max(1e-5),
            (max_p[2] - min_p[2]).max(1e-5),
        ];

        splats.sort_by_cached_key(|s| {
            let nx = (s.position[0] - min_p[0]) / range[0];
            let ny = (s.position[1] - min_p[1]) / range[1];
            let nz = (s.position[2] - min_p[2]) / range[2];
            MortonOrder::encode_3d(nx, ny, nz)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smallest_three_quaternion_roundtrip() {
        let test_quats = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.5, 0.5, 0.5, 0.5],
            [-0.5, 0.5, -0.5, 0.5],
            [0.7071068, 0.0, 0.7071068, 0.0],
        ];

        for &orig in &test_quats {
            let compressed = SmallestThreeQuat::compress(orig);
            let restored = compressed.decompress();

            // Inner product of unit quaternions should be near 1.0 or -1.0 (equivalent rotations)
            let dot = orig[0] * restored[0]
                + orig[1] * restored[1]
                + orig[2] * restored[2]
                + orig[3] * restored[3];
            assert!(
                dot.abs() > 0.999,
                "Quaternion reconstruction error too large: dot={}, orig={:?}, restored={:?}",
                dot,
                orig,
                restored
            );
        }
    }

    #[test]
    fn test_morton_order_monotonic() {
        let code1 = MortonOrder::encode_3d(0.1, 0.1, 0.1);
        let code2 = MortonOrder::encode_3d(0.9, 0.9, 0.9);
        assert!(code1 < code2);
    }

    #[test]
    fn test_spatial_splat_deinterleave_roundtrip() {
        let splats = vec![
            GaussianSplat {
                position: [1.2, 3.4, 5.6],
                scale: [-1.0, 0.2, 1.5],
                rotation: [0.7071068, 0.0, 0.7071068, 0.0],
                color: [0.8, 0.1, 0.2],
                opacity: 0.95,
            },
            GaussianSplat {
                position: [-10.0, 0.0, 42.5],
                scale: [0.0, 0.0, 0.0],
                rotation: [0.5, 0.5, 0.5, 0.5],
                color: [0.1, 0.9, 0.3],
                opacity: 0.12,
            },
        ];

        let packed = SpatialSplatCodec::deinterleave(&splats);
        let unpacked = SpatialSplatCodec::reinterleave(&packed).unwrap();

        assert_eq!(unpacked.len(), 2);
        assert!((unpacked[0].position[0] - 1.2).abs() < 1e-6);
        assert!((unpacked[1].opacity - 0.12).abs() < 1e-6);
    }

    #[test]
    fn test_spatial_splat_morton_sorting() {
        let mut splats = vec![
            GaussianSplat {
                position: [10.0, 10.0, 10.0],
                scale: [0.0; 3],
                rotation: [1.0, 0.0, 0.0, 0.0],
                color: [0.0; 3],
                opacity: 1.0,
            },
            GaussianSplat {
                position: [0.0, 0.0, 0.0],
                scale: [0.0; 3],
                rotation: [1.0, 0.0, 0.0, 0.0],
                color: [0.0; 3],
                opacity: 1.0,
            },
        ];

        SpatialSplatCodec::sort_by_morton(&mut splats);
        assert_eq!(splats[0].position[0], 0.0);
        assert_eq!(splats[1].position[0], 10.0);
    }
}
