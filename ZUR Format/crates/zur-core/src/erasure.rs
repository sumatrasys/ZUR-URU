// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;

/// Galois Field GF(2^8) with irreducible polynomial x^8 + x^4 + x^3 + x^2 + 1 (0x11D)
pub struct GaloisField {
    exp: [u8; 512],
    log: [u8; 256],
}

impl GaloisField {
    pub fn new() -> Self {
        let mut exp = [0u8; 512];
        let mut log = [0u8; 256];
        let mut x = 1u16;

        for i in 0..255 {
            let byte = x as u8;
            exp[i] = byte;
            exp[i + 255] = byte;
            log[byte as usize] = i as u8;

            x <<= 1;
            if (x & 0x100) != 0 {
                x ^= 0x11D;
            }
        }

        Self { exp, log }
    }

    #[inline(always)]
    pub fn add(&self, a: u8, b: u8) -> u8 {
        a ^ b
    }

    #[inline(always)]
    pub fn sub(&self, a: u8, b: u8) -> u8 {
        a ^ b
    }

    #[inline(always)]
    pub fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            0
        } else {
            let idx = self.log[a as usize] as usize + self.log[b as usize] as usize;
            self.exp[idx]
        }
    }

    #[inline(always)]
    pub fn div(&self, a: u8, b: u8) -> u8 {
        if a == 0 {
            0
        } else if b == 0 {
            panic!("GaloisField: division by zero");
        } else {
            let idx = (self.log[a as usize] as usize + 255) - (self.log[b as usize] as usize);
            self.exp[idx]
        }
    }

    #[inline(always)]
    pub fn inv(&self, a: u8) -> u8 {
        if a == 0 {
            panic!("GaloisField: inverse of zero");
        } else {
            let idx = 255 - self.log[a as usize] as usize;
            self.exp[idx]
        }
    }
}

/// Systematic Cauchy Reed-Solomon Codec over GF(2^8)
pub struct CauchyReedSolomon {
    gf: GaloisField,
    data_shards: usize,   // K
    parity_shards: usize, // M
    cauchy_matrix: Vec<Vec<u8>>, // M rows x K columns
}

impl CauchyReedSolomon {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, ZurError> {
        if data_shards == 0 || parity_shards == 0 {
            return Err(ZurError::CorruptFrame("Shard counts must be non-zero".to_string()));
        }
        if data_shards + parity_shards > 256 {
            return Err(ZurError::CorruptFrame(
                "Total shards (data + parity) cannot exceed 256 in GF(2^8)".to_string(),
            ));
        }

        let gf = GaloisField::new();

        // Cauchy Matrix: C[i][j] = 1 / (X[i] ^ Y[j])
        // Let X[i] = i for i in 0..M
        // Let Y[j] = M + j for j in 0..K
        // X and Y are strictly disjoint subsets of GF(2^8)
        let mut cauchy_matrix = Vec::with_capacity(parity_shards);
        for i in 0..parity_shards {
            let mut row = Vec::with_capacity(data_shards);
            let x = i as u8;
            for j in 0..data_shards {
                let y = (parity_shards + j) as u8;
                let diff = gf.add(x, y);
                row.push(gf.inv(diff));
            }
            cauchy_matrix.push(row);
        }

        Ok(Self {
            gf,
            data_shards,
            parity_shards,
            cauchy_matrix,
        })
    }

    /// Computes M parity shards from K data shards.
    /// Each shard must have the identical byte length.
    pub fn encode(&self, data: &[&[u8]]) -> Result<Vec<Vec<u8>>, ZurError> {
        if data.len() != self.data_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Expected {} data shards, got {}",
                self.data_shards,
                data.len()
            )));
        }

        let shard_len = data[0].len();
        for d in data.iter() {
            if d.len() != shard_len {
                return Err(ZurError::CorruptFrame(
                    "All shards must have identical byte lengths".to_string(),
                ));
            }
        }

        let mut parities = Vec::with_capacity(self.parity_shards);
        for i in 0..self.parity_shards {
            let mut parity_shard = vec![0u8; shard_len];
            let row = &self.cauchy_matrix[i];

            for j in 0..self.data_shards {
                let coeff = row[j];
                let d = data[j];
                for (byte_idx, &val) in d.iter().enumerate() {
                    let prod = self.gf.mul(coeff, val);
                    parity_shard[byte_idx] = self.gf.add(parity_shard[byte_idx], prod);
                }
            }
            parities.push(parity_shard);
        }

        Ok(parities)
    }

    /// Reconstructs missing shards given an array of Options (Some for present, None for erased).
    /// `shards` has length `data_shards + parity_shards`.
    /// Requires at least `data_shards` shards to be present.
    pub fn reconstruct(&self, shards: &mut [Option<Vec<u8>>]) -> Result<(), ZurError> {
        let total_shards = self.data_shards + self.parity_shards;
        if shards.len() != total_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Expected {} total shards, got {}",
                total_shards,
                shards.len()
            )));
        }

        // Count present shards and find shard length
        let mut present_indices = Vec::new();
        let mut missing_indices = Vec::new();
        let mut shard_len = 0;

        for (idx, shard_opt) in shards.iter().enumerate() {
            if let Some(s) = shard_opt {
                present_indices.push(idx);
                shard_len = s.len();
            } else {
                missing_indices.push(idx);
            }
        }

        if missing_indices.is_empty() {
            return Ok(()); // Nothing to reconstruct
        }

        if present_indices.len() < self.data_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Cannot recover: {} shards missing, only {} present (need at least {})",
                missing_indices.len(),
                present_indices.len(),
                self.data_shards
            )));
        }

        // We choose K present shards to form an invertible K x K matrix
        let selected_indices = &present_indices[..self.data_shards];

        // Construct K x K encoding matrix E where row k represents equation for selected_indices[k]
        // If selected_indices[k] < data_shards: it's identity row! (d_k = 1 * d_k)
        // If selected_indices[k] >= data_shards: it's row (selected_indices[k] - data_shards) of Cauchy matrix
        let mut matrix: Vec<Vec<u8>> = Vec::with_capacity(self.data_shards);
        for &shard_idx in selected_indices {
            if shard_idx < self.data_shards {
                let mut row = vec![0u8; self.data_shards];
                row[shard_idx] = 1;
                matrix.push(row);
            } else {
                let parity_idx = shard_idx - self.data_shards;
                matrix.push(self.cauchy_matrix[parity_idx].clone());
            }
        }

        // Invert the K x K matrix using Gaussian elimination
        let inv_matrix = self.invert_matrix(&matrix)?;

        // Reconstruct all original data shards: Data = inv_matrix * SelectedShards
        let mut reconstructed_data: Vec<Vec<u8>> = Vec::with_capacity(self.data_shards);

        for row_idx in 0..self.data_shards {
            let mut data_shard = vec![0u8; shard_len];
            let row = &inv_matrix[row_idx];

            for (col_idx, &shard_idx) in selected_indices.iter().enumerate() {
                let coeff = row[col_idx];
                let src_shard = shards[shard_idx].as_ref().unwrap();

                for byte_idx in 0..shard_len {
                    let prod = self.gf.mul(coeff, src_shard[byte_idx]);
                    data_shard[byte_idx] = self.gf.add(data_shard[byte_idx], prod);
                }
            }
            reconstructed_data.push(data_shard);
        }

        // Populate reconstructed data shards into shards slice
        for i in 0..self.data_shards {
            if shards[i].is_none() {
                shards[i] = Some(reconstructed_data[i].clone());
            }
        }

        // If any parity shard was missing, re-encode it from the recovered data shards
        let data_refs: Vec<&[u8]> = (0..self.data_shards)
            .map(|i| shards[i].as_ref().unwrap().as_slice())
            .collect();
        let re_encoded_parities = self.encode(&data_refs)?;

        for p_idx in 0..self.parity_shards {
            let global_idx = self.data_shards + p_idx;
            if shards[global_idx].is_none() {
                shards[global_idx] = Some(re_encoded_parities[p_idx].clone());
            }
        }

        Ok(())
    }

    /// Matrix inversion over GF(2^8) via Gauss-Jordan elimination
    fn invert_matrix(&self, matrix: &[Vec<u8>]) -> Result<Vec<Vec<u8>>, ZurError> {
        let n = matrix.len();
        let mut aug: Vec<Vec<u8>> = Vec::with_capacity(n);

        for (i, row) in matrix.iter().enumerate() {
            let mut aug_row = vec![0u8; 2 * n];
            for (j, &val) in row.iter().enumerate() {
                aug_row[j] = val;
            }
            aug_row[n + i] = 1; // Identity on the right half
            aug.push(aug_row);
        }

        // Forward and backward elimination
        for i in 0..n {
            // Find pivot
            let mut pivot_row = i;
            while pivot_row < n && aug[pivot_row][i] == 0 {
                pivot_row += 1;
            }

            if pivot_row == n {
                return Err(ZurError::CorruptFrame(
                    "Cauchy matrix singular (cannot invert)".to_string(),
                ));
            }

            if pivot_row != i {
                aug.swap(i, pivot_row);
            }

            // Scale pivot row so aug[i][i] becomes 1
            let pivot_val = aug[i][i];
            let pivot_inv = self.gf.inv(pivot_val);
            for j in 0..(2 * n) {
                aug[i][j] = self.gf.mul(aug[i][j], pivot_inv);
            }

            // Eliminate column i in all other rows
            for r in 0..n {
                if r != i {
                    let factor = aug[r][i];
                    if factor != 0 {
                        for c in 0..(2 * n) {
                            let prod = self.gf.mul(factor, aug[i][c]);
                            aug[r][c] = self.gf.add(aug[r][c], prod);
                        }
                    }
                }
            }
        }

        // Extract inverse from right half
        let mut inv = Vec::with_capacity(n);
        for row in aug {
            inv.push(row[n..2 * n].to_vec());
        }

        Ok(inv)
    }
}

/// Galois Field GF(2^16) with irreducible primitive polynomial x^16 + x^12 + x^3 + x + 1 (0x1100B)
pub struct GaloisField16;

impl GaloisField16 {
    pub const fn new() -> Self {
        Self
    }

    #[inline(always)]
    pub fn add(&self, a: u16, b: u16) -> u16 {
        a ^ b
    }

    #[inline(always)]
    pub fn sub(&self, a: u16, b: u16) -> u16 {
        a ^ b
    }

    #[inline(always)]
    pub fn mul(&self, mut a: u16, mut b: u16) -> u16 {
        let mut p = 0u16;
        while b > 0 {
            if (b & 1) != 0 {
                p ^= a;
            }
            let high = (a & 0x8000) != 0;
            a <<= 1;
            if high {
                a ^= 0x100B;
            }
            b >>= 1;
        }
        p
    }

    #[inline(always)]
    pub fn inv(&self, a: u16) -> u16 {
        if a == 0 {
            panic!("GaloisField16: inverse of zero");
        }
        // By Fermat's Little Theorem in GF(2^16): a^(2^16 - 2) = a^65534
        let mut res = 1u16;
        let mut base = a;
        let mut exp = 65534u32;
        while exp > 0 {
            if (exp & 1) != 0 {
                res = self.mul(res, base);
            }
            base = self.mul(base, base);
            exp >>= 1;
        }
        res
    }

    #[inline(always)]
    pub fn div(&self, a: u16, b: u16) -> u16 {
        if a == 0 {
            0
        } else if b == 0 {
            panic!("GaloisField16: division by zero");
        } else {
            self.mul(a, self.inv(b))
        }
    }
}

/// High-Capacity Systematic Cauchy Reed-Solomon Codec over GF(2^16).
/// Supports up to 65,535 total shards (data + parity) for hyper-scale archives,
/// cold cloud storage, and distributed object recovery.
pub struct CauchyReedSolomon16 {
    gf: GaloisField16,
    data_shards: usize,   // K
    parity_shards: usize, // M
    cauchy_matrix: Vec<Vec<u16>>, // M rows x K columns
}

impl CauchyReedSolomon16 {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, ZurError> {
        if data_shards == 0 || parity_shards == 0 {
            return Err(ZurError::CorruptFrame("Shard counts must be non-zero".to_string()));
        }
        if data_shards + parity_shards > 65535 {
            return Err(ZurError::CorruptFrame(
                "Total shards (data + parity) cannot exceed 65,535 in GF(2^16)".to_string(),
            ));
        }

        let gf = GaloisField16::new();

        // Cauchy Matrix: C[i][j] = 1 / (X[i] ^ Y[j])
        // X and Y are strictly disjoint subsets of GF(2^16)
        let mut cauchy_matrix = Vec::with_capacity(parity_shards);
        for i in 0..parity_shards {
            let mut row = Vec::with_capacity(data_shards);
            let x = i as u16;
            for j in 0..data_shards {
                let y = (parity_shards + j) as u16;
                let diff = gf.add(x, y);
                row.push(gf.inv(diff));
            }
            cauchy_matrix.push(row);
        }

        Ok(Self {
            gf,
            data_shards,
            parity_shards,
            cauchy_matrix,
        })
    }

    pub fn data_shards(&self) -> usize {
        self.data_shards
    }

    pub fn parity_shards(&self) -> usize {
        self.parity_shards
    }

    /// Computes M parity shards from K data shards over 16-bit word units.
    pub fn encode(&self, data: &[&[u8]]) -> Result<Vec<Vec<u8>>, ZurError> {
        if data.len() != self.data_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Expected {} data shards, got {}",
                self.data_shards,
                data.len()
            )));
        }

        let shard_len = data[0].len();
        for d in data.iter() {
            if d.len() != shard_len {
                return Err(ZurError::CorruptFrame(
                    "All shards must have identical byte lengths".to_string(),
                ));
            }
        }

        let word_count = (shard_len + 1) / 2;
        let mut parities = Vec::with_capacity(self.parity_shards);

        for i in 0..self.parity_shards {
            let mut parity_words = vec![0u16; word_count];
            let row = &self.cauchy_matrix[i];

            for j in 0..self.data_shards {
                let coeff = row[j];
                let d = data[j];

                for w in 0..word_count {
                    let b0 = d.get(w * 2).copied().unwrap_or(0);
                    let b1 = d.get(w * 2 + 1).copied().unwrap_or(0);
                    let word_val = u16::from_le_bytes([b0, b1]);

                    let prod = self.gf.mul(coeff, word_val);
                    parity_words[w] = self.gf.add(parity_words[w], prod);
                }
            }

            let mut parity_bytes = Vec::with_capacity(shard_len);
            for w in 0..word_count {
                let bytes = parity_words[w].to_le_bytes();
                if parity_bytes.len() < shard_len {
                    parity_bytes.push(bytes[0]);
                }
                if parity_bytes.len() < shard_len {
                    parity_bytes.push(bytes[1]);
                }
            }
            parities.push(parity_bytes);
        }

        Ok(parities)
    }

    /// Reconstructs missing shards given an array of Options (Some for present, None for erased).
    pub fn reconstruct(&self, shards: &mut [Option<Vec<u8>>]) -> Result<(), ZurError> {
        let total_shards = self.data_shards + self.parity_shards;
        if shards.len() != total_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Expected {} total shards, got {}",
                total_shards,
                shards.len()
            )));
        }

        let mut present_indices = Vec::new();
        let mut missing_indices = Vec::new();
        let mut shard_len = 0;

        for (idx, shard_opt) in shards.iter().enumerate() {
            if let Some(s) = shard_opt {
                present_indices.push(idx);
                shard_len = s.len();
            } else {
                missing_indices.push(idx);
            }
        }

        if missing_indices.is_empty() {
            return Ok(());
        }

        if present_indices.len() < self.data_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Cannot recover: {} shards missing, only {} present (need at least {})",
                missing_indices.len(),
                present_indices.len(),
                self.data_shards
            )));
        }

        let selected_indices = &present_indices[..self.data_shards];
        let word_count = (shard_len + 1) / 2;

        let mut matrix: Vec<Vec<u16>> = Vec::with_capacity(self.data_shards);
        for &shard_idx in selected_indices {
            if shard_idx < self.data_shards {
                let mut row = vec![0u16; self.data_shards];
                row[shard_idx] = 1;
                matrix.push(row);
            } else {
                let parity_idx = shard_idx - self.data_shards;
                matrix.push(self.cauchy_matrix[parity_idx].clone());
            }
        }

        let inv_matrix = self.invert_matrix(&matrix)?;
        let mut reconstructed_data: Vec<Vec<u8>> = Vec::with_capacity(self.data_shards);

        for row_idx in 0..self.data_shards {
            let mut data_words = vec![0u16; word_count];
            let row = &inv_matrix[row_idx];

            for (col_idx, &shard_idx) in selected_indices.iter().enumerate() {
                let coeff = row[col_idx];
                let src_shard = shards[shard_idx].as_ref().unwrap();

                for w in 0..word_count {
                    let b0 = src_shard.get(w * 2).copied().unwrap_or(0);
                    let b1 = src_shard.get(w * 2 + 1).copied().unwrap_or(0);
                    let word_val = u16::from_le_bytes([b0, b1]);

                    let prod = self.gf.mul(coeff, word_val);
                    data_words[w] = self.gf.add(data_words[w], prod);
                }
            }

            let mut data_bytes = Vec::with_capacity(shard_len);
            for w in 0..word_count {
                let bytes = data_words[w].to_le_bytes();
                if data_bytes.len() < shard_len {
                    data_bytes.push(bytes[0]);
                }
                if data_bytes.len() < shard_len {
                    data_bytes.push(bytes[1]);
                }
            }
            reconstructed_data.push(data_bytes);
        }

        for i in 0..self.data_shards {
            if shards[i].is_none() {
                shards[i] = Some(reconstructed_data[i].clone());
            }
        }

        let data_refs: Vec<&[u8]> = (0..self.data_shards)
            .map(|i| shards[i].as_ref().unwrap().as_slice())
            .collect();
        let re_encoded_parities = self.encode(&data_refs)?;

        for p_idx in 0..self.parity_shards {
            let global_idx = self.data_shards + p_idx;
            if shards[global_idx].is_none() {
                shards[global_idx] = Some(re_encoded_parities[p_idx].clone());
            }
        }

        Ok(())
    }

    /// Matrix inversion over GF(2^16) via Gauss-Jordan elimination
    fn invert_matrix(&self, matrix: &[Vec<u16>]) -> Result<Vec<Vec<u16>>, ZurError> {
        let n = matrix.len();
        let mut aug: Vec<Vec<u16>> = Vec::with_capacity(n);

        for (i, row) in matrix.iter().enumerate() {
            let mut aug_row = vec![0u16; 2 * n];
            for (j, &val) in row.iter().enumerate() {
                aug_row[j] = val;
            }
            aug_row[n + i] = 1;
            aug.push(aug_row);
        }

        for i in 0..n {
            let mut pivot_row = i;
            while pivot_row < n && aug[pivot_row][i] == 0 {
                pivot_row += 1;
            }

            if pivot_row == n {
                return Err(ZurError::CorruptFrame(
                    "Cauchy GF(2^16) matrix singular (cannot invert)".to_string(),
                ));
            }

            if pivot_row != i {
                aug.swap(i, pivot_row);
            }

            let pivot_val = aug[i][i];
            let pivot_inv = self.gf.inv(pivot_val);
            for j in 0..(2 * n) {
                aug[i][j] = self.gf.mul(aug[i][j], pivot_inv);
            }

            for r in 0..n {
                if r != i {
                    let factor = aug[r][i];
                    if factor != 0 {
                        for c in 0..(2 * n) {
                            let prod = self.gf.mul(factor, aug[i][c]);
                            aug[r][c] = self.gf.add(aug[r][c], prod);
                        }
                    }
                }
            }
        }

        let mut inv = Vec::with_capacity(n);
        for row in aug {
            inv.push(row[n..2 * n].to_vec());
        }

        Ok(inv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_galois_field_arithmetic() {
        let gf = GaloisField::new();
        assert_eq!(gf.add(42, 42), 0);
        assert_eq!(gf.sub(100, 50), 100 ^ 50);

        // a * 1 = a
        for a in 1..=255 {
            assert_eq!(gf.mul(a, 1), a);
            let inv_a = gf.inv(a);
            assert_eq!(gf.mul(a, inv_a), 1);
        }
    }

    #[test]
    fn test_cauchy_reed_solomon_reconstruction_single_erasure() {
        // 4 Data shards + 2 Parity shards
        let rs = CauchyReedSolomon::new(4, 2).unwrap();

        let d0 = b"First block of important archive data!".to_vec();
        let d1 = b"Second block with different byte content".to_vec();
        let d2 = b"Third block with critical file records!!".to_vec();
        let d3 = b"Fourth block containing file extents!!!!".to_vec();

        let max_len = [d0.len(), d1.len(), d2.len(), d3.len()].into_iter().max().unwrap();
        let mut d0 = d0; d0.resize(max_len, 0);
        let mut d1 = d1; d1.resize(max_len, 0);
        let mut d2 = d2; d2.resize(max_len, 0);
        let mut d3 = d3; d3.resize(max_len, 0);

        let data = [&d0[..], &d1[..], &d2[..], &d3[..]];
        let parities = rs.encode(&data).unwrap();
        assert_eq!(parities.len(), 2);

        // Simulate erasure: erase block 1 and block 3 (2 missing data shards out of 2 parity)
        let mut shards: Vec<Option<Vec<u8>>> = vec![
            Some(d0.clone()),
            None, // Erased d1!
            Some(d2.clone()),
            None, // Erased d3!
            Some(parities[0].clone()),
            Some(parities[1].clone()),
        ];

        rs.reconstruct(&mut shards).unwrap();

        // Verify recovered shards
        assert_eq!(shards[1].as_ref().unwrap(), &d1);
        assert_eq!(shards[3].as_ref().unwrap(), &d3);
    }

    #[test]
    fn test_cauchy_reed_solomon_reconstruction_parity_and_data_erasure() {
        // 3 Data shards + 2 Parity shards
        let rs = CauchyReedSolomon::new(3, 2).unwrap();

        let d0 = vec![11u8; 128];
        let d1 = vec![22u8; 128];
        let d2 = vec![33u8; 128];

        let parities = rs.encode(&[&d0, &d1, &d2]).unwrap();

        // Erase 1 data shard and 1 parity shard
        let mut shards: Vec<Option<Vec<u8>>> = vec![
            None, // Erased d0!
            Some(d1.clone()),
            Some(d2.clone()),
            Some(parities[0].clone()),
            None, // Erased parity 1!
        ];

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[0].as_ref().unwrap(), &d0);
        assert_eq!(shards[4].as_ref().unwrap(), &parities[1]);
    }

    #[test]
    fn test_galois_field16_arithmetic() {
        let gf = GaloisField16::new();
        assert_eq!(gf.add(1337, 1337), 0);
        assert_eq!(gf.sub(5000, 2000), 5000 ^ 2000);

        for a in [1u16, 2, 7, 257, 1024, 42000, 65535] {
            assert_eq!(gf.mul(a, 1), a);
            let inv_a = gf.inv(a);
            assert_eq!(gf.mul(a, inv_a), 1);
        }
    }

    #[test]
    fn test_cauchy_reed_solomon16_reconstruction() {
        // 4 Data shards + 3 Parity shards
        let rs = CauchyReedSolomon16::new(4, 3).unwrap();

        let d0 = b"Large-scale cloud archive shard #0".to_vec();
        let d1 = b"Distributed object storage shard #1".to_vec();
        let d2 = b"Enterprise cold backup data shard #2".to_vec();
        let d3 = b"Immutable telemetry block data #3!!".to_vec();

        let max_len = [d0.len(), d1.len(), d2.len(), d3.len()].into_iter().max().unwrap();
        let mut d0 = d0; d0.resize(max_len, 0);
        let mut d1 = d1; d1.resize(max_len, 0);
        let mut d2 = d2; d2.resize(max_len, 0);
        let mut d3 = d3; d3.resize(max_len, 0);

        let data = [&d0[..], &d1[..], &d2[..], &d3[..]];
        let parities = rs.encode(&data).unwrap();
        assert_eq!(parities.len(), 3);

        // Erase 2 data shards and 1 parity shard (3 erasures out of 3 parity shards)
        let mut shards: Vec<Option<Vec<u8>>> = vec![
            None, // Erased d0!
            Some(d1.clone()),
            None, // Erased d2!
            Some(d3.clone()),
            Some(parities[0].clone()),
            None, // Erased parity 1!
            Some(parities[2].clone()),
        ];

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[0].as_ref().unwrap(), &d0);
        assert_eq!(shards[2].as_ref().unwrap(), &d2);
        assert_eq!(shards[5].as_ref().unwrap(), &parities[1]);
    }

    #[test]
    fn test_cauchy_reed_solomon16_scale_exceeding_256_shards() {
        // Test high shard capacity: 260 Data shards + 4 Parity shards (Total 264 > 256 byte limit)
        let rs = CauchyReedSolomon16::new(260, 4).unwrap();
        assert_eq!(rs.data_shards(), 260);
        assert_eq!(rs.parity_shards(), 4);

        // Small 16-byte payloads
        let raw_data: Vec<Vec<u8>> = (0..260)
            .map(|i| vec![(i as u8).wrapping_mul(17); 16])
            .collect();

        let data_refs: Vec<&[u8]> = raw_data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 4);

        // Erase 3 data shards
        let mut shards: Vec<Option<Vec<u8>>> = raw_data.iter().map(|d| Some(d.clone())).collect();
        for p in &parities {
            shards.push(Some(p.clone()));
        }

        shards[5] = None;
        shards[120] = None;
        shards[258] = None;

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[5].as_ref().unwrap(), &raw_data[5]);
        assert_eq!(shards[120].as_ref().unwrap(), &raw_data[120]);
        assert_eq!(shards[258].as_ref().unwrap(), &raw_data[258]);
    }
}
