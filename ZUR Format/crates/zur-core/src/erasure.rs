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
    data_shards: usize,          // K
    parity_shards: usize,        // M
    cauchy_matrix: Vec<Vec<u8>>, // M rows x K columns
}

impl CauchyReedSolomon {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, ZurError> {
        if data_shards == 0 || parity_shards == 0 {
            return Err(ZurError::CorruptFrame(
                "Shard counts must be non-zero".to_string(),
            ));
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
    data_shards: usize,           // K
    parity_shards: usize,         // M
    cauchy_matrix: Vec<Vec<u16>>, // M rows x K columns
}

impl CauchyReedSolomon16 {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, ZurError> {
        if data_shards == 0 || parity_shards == 0 {
            return Err(ZurError::CorruptFrame(
                "Shard counts must be non-zero".to_string(),
            ));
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

// ============================================================================
// Additive FFT Reed-Solomon Codec over GF(2^16) (Cantor Basis, O(N log N))
// ============================================================================

const LEO_BITS: usize = 16;
const LEO_ORDER: usize = 65536;
const LEO_MODULUS: u16 = 65535;
const LEO_POLYNOMIAL: u32 = 0x1002D;

const CANTOR_BASIS: [u16; 16] = [
    0x0001, 0xACCA, 0x3C0E, 0x163E, 0xC582, 0xED2E, 0x914C, 0x4012, 0x6C98, 0x10D8, 0x6A72, 0xB900,
    0xFDB8, 0xFB34, 0xFF38, 0x991E,
];

#[inline(always)]
fn add_mod(a: u16, b: u16) -> u16 {
    let sum = a as u32 + b as u32;
    (sum + (sum >> 16)) as u16
}

#[inline(always)]
fn sub_mod(a: u16, b: u16) -> u16 {
    let dif = (a as u32).wrapping_sub(b as u32);
    (dif.wrapping_add(dif >> 16)) as u16
}

/// Global precomputed tables for Cantor-basis Additive FFT over GF(2^16)
pub struct LeopardTables {
    exp_lut: Box<[u16; LEO_ORDER]>,
    log_lut: Box<[u16; LEO_ORDER]>,
    fft_skew_storage: Box<[u16; LEO_ORDER]>,
    log_walsh: Box<[u16; LEO_ORDER]>,
}

impl LeopardTables {
    pub fn get() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<LeopardTables> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(Self::init)
    }

    fn init() -> Self {
        let mut exp_vec = vec![0u16; LEO_ORDER];
        let mut log_vec = vec![0u16; LEO_ORDER];

        let mut state = 1u32;
        for i in 0..LEO_MODULUS as usize {
            exp_vec[state as usize] = i as u16;
            state <<= 1;
            if state >= LEO_ORDER as u32 {
                state ^= LEO_POLYNOMIAL;
            }
        }
        exp_vec[0] = LEO_MODULUS;

        log_vec[0] = 0;
        for i in 0..LEO_BITS {
            let basis = CANTOR_BASIS[i];
            let width = 1usize << i;
            for j in 0..width {
                log_vec[j + width] = log_vec[j] ^ basis;
            }
        }

        for i in 0..LEO_ORDER {
            log_vec[i] = exp_vec[log_vec[i] as usize];
        }

        for i in 0..LEO_ORDER {
            exp_vec[log_vec[i] as usize] = i as u16;
        }
        exp_vec[LEO_MODULUS as usize] = exp_vec[0];

        let multiply_log_local = |a: u16, log_b: u16, log_lut: &[u16], exp_lut: &[u16]| -> u16 {
            if a == 0 {
                0
            } else {
                exp_lut[add_mod(log_lut[a as usize], log_b) as usize]
            }
        };

        let mut fft_skew = vec![0u16; LEO_ORDER];
        let mut temp = [0u16; LEO_BITS - 1];
        for i in 1..LEO_BITS {
            temp[i - 1] = 1u16 << i;
        }

        for m in 0..(LEO_BITS - 1) {
            let step = 1usize << (m + 1);
            fft_skew[(1usize << m) - 1] = 0;

            for i in m..(LEO_BITS - 1) {
                let s = 1usize << (i + 1);
                let mut j = (1usize << m) - 1;
                while j < s {
                    fft_skew[j + s] = fft_skew[j] ^ temp[i];
                    j += step;
                }
            }

            temp[m] = LEO_MODULUS
                - log_vec[multiply_log_local(
                    temp[m],
                    log_vec[(temp[m] ^ 1) as usize],
                    &log_vec,
                    &exp_vec,
                ) as usize];

            for i in (m + 1)..(LEO_BITS - 1) {
                let s_val = add_mod(log_vec[(temp[i] ^ 1) as usize], temp[m]);
                temp[i] = multiply_log_local(temp[i], s_val, &log_vec, &exp_vec);
            }
        }

        for i in 0..LEO_MODULUS as usize {
            fft_skew[i] = log_vec[fft_skew[i] as usize];
        }

        let mut fft_skew_storage = vec![0u16; LEO_ORDER];
        fft_skew_storage[1..LEO_ORDER].copy_from_slice(&fft_skew[0..(LEO_ORDER - 1)]);

        let mut log_walsh = vec![0u16; LEO_ORDER];
        log_walsh.copy_from_slice(&log_vec);
        log_walsh[0] = 0;
        fwht_slice(&mut log_walsh, LEO_ORDER, LEO_ORDER);

        Self {
            exp_lut: exp_vec.into_boxed_slice().try_into().unwrap(),
            log_lut: log_vec.into_boxed_slice().try_into().unwrap(),
            fft_skew_storage: fft_skew_storage.into_boxed_slice().try_into().unwrap(),
            log_walsh: log_walsh.into_boxed_slice().try_into().unwrap(),
        }
    }

    #[inline(always)]
    pub fn multiply_log(&self, a: u16, log_b: u16) -> u16 {
        if a == 0 {
            0
        } else {
            self.exp_lut[add_mod(self.log_lut[a as usize], log_b) as usize]
        }
    }
}

fn fwht_slice(data: &mut [u16], m: usize, truncated: usize) {
    let mut dist = 1usize;
    while dist < m {
        let step = dist * 2;
        let mut r = 0usize;
        while r < truncated {
            for i in r..(r + dist) {
                let a = data[i];
                let b = data[i + dist];
                data[i] = add_mod(a, b);
                data[i + dist] = sub_mod(a, b);
            }
            r += step;
        }
        dist <<= 1;
    }
}

/// 256-word scalar lookup table for L1 cache-accelerated vector multiplication
struct MulTable {
    lo: [u16; 256],
    hi: [u16; 256],
}

impl MulTable {
    #[inline(always)]
    fn new(log_m: u16, tables: &LeopardTables) -> Self {
        let mut lo = [0u16; 256];
        let mut hi = [0u16; 256];
        for b in 0..256 {
            lo[b] = tables.multiply_log(b as u16, log_m);
            hi[b] = tables.multiply_log((b as u16) << 8, log_m);
        }
        Self { lo, hi }
    }

    #[inline(always)]
    fn mul_word(&self, w: u16) -> u16 {
        self.lo[(w & 0xFF) as usize] ^ self.hi[(w >> 8) as usize]
    }

    #[inline(always)]
    fn mul_slice(&self, dest: &mut [u16], src: &[u16]) {
        for (d, &s) in dest.iter_mut().zip(src.iter()) {
            *d = self.mul_word(s);
        }
    }

    #[inline(always)]
    fn mul_add_slice(&self, dest: &mut [u16], src: &[u16]) {
        for (d, &s) in dest.iter_mut().zip(src.iter()) {
            *d ^= self.mul_word(s);
        }
    }
}

#[inline(always)]
fn get_2_mut<T>(slice: &mut [T], a: usize, b: usize) -> (&mut T, &mut T) {
    debug_assert!(a != b && a < slice.len() && b < slice.len());
    let ptr = slice.as_mut_ptr();
    unsafe { (&mut *ptr.add(a), &mut *ptr.add(b)) }
}

#[inline(always)]
fn get_4_mut<T>(
    slice: &mut [T],
    a: usize,
    b: usize,
    c: usize,
    d: usize,
) -> (&mut T, &mut T, &mut T, &mut T) {
    debug_assert!(a != b && a != c && a != d && b != c && b != d && c != d);
    let ptr = slice.as_mut_ptr();
    unsafe {
        (
            &mut *ptr.add(a),
            &mut *ptr.add(b),
            &mut *ptr.add(c),
            &mut *ptr.add(d),
        )
    }
}

#[inline(always)]
fn ifft_dit2(x: &mut [u16], y: &mut [u16], log_m: u16, tables: &LeopardTables) {
    for (y_val, &x_val) in y.iter_mut().zip(x.iter()) {
        *y_val ^= x_val;
    }
    if log_m != LEO_MODULUS {
        let mul_table = MulTable::new(log_m, tables);
        mul_table.mul_add_slice(x, y);
    }
}

#[inline(always)]
fn fft_dit2(x: &mut [u16], y: &mut [u16], log_m: u16, tables: &LeopardTables) {
    if log_m != LEO_MODULUS {
        let mul_table = MulTable::new(log_m, tables);
        mul_table.mul_add_slice(x, y);
    }
    for (y_val, &x_val) in y.iter_mut().zip(x.iter()) {
        *y_val ^= x_val;
    }
}

fn ifft_transform(work: &mut [Vec<u16>], m: usize, skew_lut_offset: usize, tables: &LeopardTables) {
    let mut dist = 1usize;
    let mut dist4 = 4usize;
    while dist4 <= m {
        for r in (0..m).step_by(dist4) {
            let i_end = r + dist;
            let log_m01 = tables.fft_skew_storage[skew_lut_offset + i_end];
            let log_m02 = tables.fft_skew_storage[skew_lut_offset + i_end + dist];
            let log_m23 = tables.fft_skew_storage[skew_lut_offset + i_end + dist * 2];

            for i in 0..dist {
                let idx0 = r + i;
                let idx1 = r + dist + i;
                let idx2 = r + dist * 2 + i;
                let idx3 = r + dist * 3 + i;

                let (w0, w1, w2, w3) = get_4_mut(work, idx0, idx1, idx2, idx3);

                // Layer 1
                ifft_dit2(w0, w1, log_m01, tables);
                ifft_dit2(w2, w3, log_m23, tables);

                // Layer 2
                ifft_dit2(w0, w2, log_m02, tables);
                ifft_dit2(w1, w3, log_m02, tables);
            }
        }
        dist = dist4;
        dist4 <<= 2;
    }

    if dist < m {
        let log_m = tables.fft_skew_storage[skew_lut_offset + dist];
        for i in 0..dist {
            let (w0, w1) = get_2_mut(work, i, i + dist);
            ifft_dit2(w0, w1, log_m, tables);
        }
    }
}

fn fft_transform(work: &mut [Vec<u16>], m: usize, skew_lut_offset: usize, tables: &LeopardTables) {
    let mut dist4 = m;
    let mut dist = m >> 2;
    while dist != 0 {
        for r in (0..m).step_by(dist4) {
            let i_end = r + dist;
            let log_m01 = tables.fft_skew_storage[skew_lut_offset + i_end];
            let log_m02 = tables.fft_skew_storage[skew_lut_offset + i_end + dist];
            let log_m23 = tables.fft_skew_storage[skew_lut_offset + i_end + dist * 2];

            for i in 0..dist {
                let idx0 = r + i;
                let idx1 = r + dist + i;
                let idx2 = r + dist * 2 + i;
                let idx3 = r + dist * 3 + i;

                let (w0, w1, w2, w3) = get_4_mut(work, idx0, idx1, idx2, idx3);

                // Layer 1
                fft_dit2(w0, w2, log_m02, tables);
                fft_dit2(w1, w3, log_m02, tables);

                // Layer 2
                fft_dit2(w0, w1, log_m01, tables);
                fft_dit2(w2, w3, log_m23, tables);
            }
        }
        dist4 = dist;
        dist >>= 2;
    }

    if dist4 == 2 {
        for r in (0..m).step_by(2) {
            let log_m = tables.fft_skew_storage[skew_lut_offset + r + 1];
            let (w0, w1) = get_2_mut(work, r, r + 1);
            fft_dit2(w0, w1, log_m, tables);
        }
    }
}

#[inline(always)]
fn bytes_to_words(bytes: &[u8], words: &mut [u16]) {
    let word_count = (bytes.len() + 1) / 2;
    for w in 0..word_count {
        let b0 = bytes.get(w * 2).copied().unwrap_or(0);
        let b1 = bytes.get(w * 2 + 1).copied().unwrap_or(0);
        words[w] = u16::from_le_bytes([b0, b1]);
    }
}

#[inline(always)]
fn words_to_bytes(words: &[u16], bytes: &mut [u8]) {
    let shard_len = bytes.len();
    for (w, &word_val) in words.iter().enumerate() {
        let [b0, b1] = word_val.to_le_bytes();
        let off = w * 2;
        if off < shard_len {
            bytes[off] = b0;
        }
        if off + 1 < shard_len {
            bytes[off + 1] = b1;
        }
    }
}

#[inline(always)]
fn next_pow2(v: usize) -> usize {
    if v <= 1 {
        return 1;
    }
    let mut r = 1usize;
    while r < v {
        r <<= 1;
    }
    r
}

/// High-Performance O(N log N) Additive FFT Reed-Solomon Codec over GF(2^16).
///
/// Implements Lin-Chung-Han Cantor-basis Additive Fast Fourier Transform (AFFT)
/// for near-instant multi-gigabyte bit-rot sealing, cold storage redundancy,
/// and high-parity erasure recovery across up to 65,535 shards.
pub struct AdditiveFftReedSolomon16 {
    data_shards: usize,
    parity_shards: usize,
}

impl AdditiveFftReedSolomon16 {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, ZurError> {
        if data_shards == 0 || parity_shards == 0 {
            return Err(ZurError::CorruptFrame(
                "Shard counts must be non-zero".to_string(),
            ));
        }
        if data_shards + parity_shards > 65535 {
            return Err(ZurError::CorruptFrame(
                "Total shards (data + parity) cannot exceed 65,535 in GF(2^16)".to_string(),
            ));
        }

        Ok(Self {
            data_shards,
            parity_shards,
        })
    }

    pub fn data_shards(&self) -> usize {
        self.data_shards
    }

    pub fn parity_shards(&self) -> usize {
        self.parity_shards
    }

    /// Computes M parity shards from K data shards via O(N log N) Additive FFT.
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

        let tables = LeopardTables::get();
        let word_count = (shard_len + 1) / 2;
        let k = self.data_shards;
        let m = next_pow2(self.parity_shards);

        let mut work: Vec<Vec<u16>> = (0..m).map(|_| vec![0u16; word_count]).collect();

        // First block of m data shards
        for i in 0..k.min(m) {
            bytes_to_words(data[i], &mut work[i]);
        }

        ifft_transform(&mut work, m, m, tables);

        // Subsequent blocks of m
        let mut b = m;
        while b < k {
            let mut block_work: Vec<Vec<u16>> = (0..m).map(|_| vec![0u16; word_count]).collect();
            for i in 0..(k - b).min(m) {
                bytes_to_words(data[b + i], &mut block_work[i]);
            }
            ifft_transform(&mut block_work, m, m + b, tables);
            for i in 0..m {
                for (w, &bw) in work[i].iter_mut().zip(block_work[i].iter()) {
                    *w ^= bw;
                }
            }
            b += m;
        }

        // Final FFT with skew_lut_offset = 0
        fft_transform(&mut work, m, 0, tables);

        let mut parities = Vec::with_capacity(self.parity_shards);
        for i in 0..self.parity_shards {
            let mut p_bytes = vec![0u8; shard_len];
            words_to_bytes(&work[i], &mut p_bytes);
            parities.push(p_bytes);
        }

        Ok(parities)
    }

    /// Reconstructs missing shards given an array of Options (Some for present, None for erased).
    /// `shards` has length `data_shards + parity_shards`.
    pub fn reconstruct(&self, shards: &mut [Option<Vec<u8>>]) -> Result<(), ZurError> {
        let total_shards = self.data_shards + self.parity_shards;
        if shards.len() != total_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Expected {} total shards, got {}",
                total_shards,
                shards.len()
            )));
        }

        let mut present_data_count = 0usize;
        let mut present_parity_count = 0usize;
        let mut missing_data_indices = Vec::new();
        let mut shard_len = 0usize;

        for i in 0..self.data_shards {
            if let Some(ref s) = shards[i] {
                present_data_count += 1;
                shard_len = s.len();
            } else {
                missing_data_indices.push(i);
            }
        }

        for p in 0..self.parity_shards {
            let global_idx = self.data_shards + p;
            if let Some(ref s) = shards[global_idx] {
                present_parity_count += 1;
                shard_len = s.len();
            }
        }

        if missing_data_indices.is_empty() {
            // Data shards are intact. If any parity shard is missing, regenerate it
            let missing_parity =
                (0..self.parity_shards).any(|p| shards[self.data_shards + p].is_none());
            if missing_parity {
                let data_refs: Vec<&[u8]> = (0..self.data_shards)
                    .map(|i| shards[i].as_ref().unwrap().as_slice())
                    .collect();
                let parities = self.encode(&data_refs)?;
                for p in 0..self.parity_shards {
                    let global_idx = self.data_shards + p;
                    if shards[global_idx].is_none() {
                        shards[global_idx] = Some(parities[p].clone());
                    }
                }
            }
            return Ok(());
        }

        let total_present = present_data_count + present_parity_count;
        if total_present < self.data_shards {
            return Err(ZurError::CorruptFrame(format!(
                "Cannot recover: {} shards missing, only {} present (need at least {})",
                total_shards - total_present,
                total_present,
                self.data_shards
            )));
        }

        let tables = LeopardTables::get();
        let word_count = (shard_len + 1) / 2;
        let orig_count = self.data_shards;
        let rec_count = self.parity_shards;

        let m = next_pow2(rec_count);
        let n = next_pow2(m + orig_count);

        let mut error_locations = vec![0u16; LEO_ORDER];
        for p in 0..rec_count {
            if shards[orig_count + p].is_none() {
                error_locations[p] = 1;
            }
        }
        for p in rec_count..m {
            error_locations[p] = 1;
        }
        for i in 0..orig_count {
            if shards[i].is_none() {
                error_locations[m + i] = 1;
            }
        }

        fwht_slice(&mut error_locations, LEO_ORDER, m + orig_count);
        for i in 0..LEO_ORDER {
            error_locations[i] = ((error_locations[i] as u32 * tables.log_walsh[i] as u32)
                % LEO_MODULUS as u32) as u16;
        }
        fwht_slice(&mut error_locations, LEO_ORDER, LEO_ORDER);

        let mut work: Vec<Vec<u16>> = (0..n).map(|_| vec![0u16; word_count]).collect();

        // Load recovery shards weighted by error locator
        for p in 0..rec_count {
            if let Some(ref p_bytes) = shards[orig_count + p] {
                let mut words = vec![0u16; word_count];
                bytes_to_words(p_bytes, &mut words);
                let mul_table = MulTable::new(error_locations[p], tables);
                mul_table.mul_slice(&mut work[p], &words);
            }
        }

        // Load original shards weighted by error locator
        for i in 0..orig_count {
            if let Some(ref d_bytes) = shards[i] {
                let mut words = vec![0u16; word_count];
                bytes_to_words(d_bytes, &mut words);
                let mul_table = MulTable::new(error_locations[m + i], tables);
                mul_table.mul_slice(&mut work[m + i], &words);
            }
        }

        // IFFT decoder on size n at offset 0
        ifft_transform(&mut work, n, 0, tables);

        // Formal derivative in Cantor basis
        for i in 1..n {
            let width = ((i ^ (i - 1)) + 1) >> 1;
            for w in 0..width {
                let src_idx = i + w;
                let dst_idx = i - width + w;
                let (dst, src) = get_2_mut(&mut work, dst_idx, src_idx);
                for (d, &s) in dst.iter_mut().zip(src.iter()) {
                    *d ^= s;
                }
            }
        }

        // FFT decoder on size n at offset 0
        fft_transform(&mut work, n, 0, tables);

        // Reveal missing original shards
        for &i in &missing_data_indices {
            let inv_log = ((LEO_MODULUS as u32 + LEO_MODULUS as u32
                - error_locations[m + i] as u32)
                % LEO_MODULUS as u32) as u16;
            let mul_table = MulTable::new(inv_log, tables);
            let mut healed_words = vec![0u16; word_count];
            mul_table.mul_slice(&mut healed_words, &work[m + i]);

            let mut healed_bytes = vec![0u8; shard_len];
            words_to_bytes(&healed_words, &mut healed_bytes);
            shards[i] = Some(healed_bytes);
        }

        // If any parity shards were missing, re-encode them from the fully recovered data shards
        let missing_parity = (0..rec_count).any(|p| shards[orig_count + p].is_none());
        if missing_parity {
            let data_refs: Vec<&[u8]> = (0..orig_count)
                .map(|i| shards[i].as_ref().unwrap().as_slice())
                .collect();
            let re_encoded = self.encode(&data_refs)?;
            for p in 0..rec_count {
                let global_idx = orig_count + p;
                if shards[global_idx].is_none() {
                    shards[global_idx] = Some(re_encoded[p].clone());
                }
            }
        }

        Ok(())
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

        let max_len = [d0.len(), d1.len(), d2.len(), d3.len()]
            .into_iter()
            .max()
            .unwrap();
        let mut d0 = d0;
        d0.resize(max_len, 0);
        let mut d1 = d1;
        d1.resize(max_len, 0);
        let mut d2 = d2;
        d2.resize(max_len, 0);
        let mut d3 = d3;
        d3.resize(max_len, 0);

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

        let max_len = [d0.len(), d1.len(), d2.len(), d3.len()]
            .into_iter()
            .max()
            .unwrap();
        let mut d0 = d0;
        d0.resize(max_len, 0);
        let mut d1 = d1;
        d1.resize(max_len, 0);
        let mut d2 = d2;
        d2.resize(max_len, 0);
        let mut d3 = d3;
        d3.resize(max_len, 0);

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

    #[test]
    fn test_additive_fft_rs16_basic_reconstruction() {
        let rs = AdditiveFftReedSolomon16::new(6, 3).unwrap();
        assert_eq!(rs.data_shards(), 6);
        assert_eq!(rs.parity_shards(), 3);

        let d0 = b"Alpha shard data for zero-trust vault block #00".to_vec();
        let d1 = b"Beta shard data for quantum post-quantum tree #01".to_vec();
        let d2 = b"Gamma shard data for high resilience archive #02".to_vec();
        let d3 = b"Delta shard data for additive FFT self-heal #03".to_vec();
        let d4 = b"Epsilon shard data for high density payload #04".to_vec();
        let d5 = b"Zeta shard data for cold storage protection #05".to_vec();

        let max_len = [d0.len(), d1.len(), d2.len(), d3.len(), d4.len(), d5.len()]
            .into_iter()
            .max()
            .unwrap();

        let mut data = vec![d0, d1, d2, d3, d4, d5];
        for d in &mut data {
            d.resize(max_len, 0);
        }

        let data_refs: Vec<&[u8]> = data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 3);

        // Erase 2 data shards: shard 1 and shard 4
        let mut shards: Vec<Option<Vec<u8>>> = vec![
            Some(data[0].clone()),
            None, // Erased d1!
            Some(data[2].clone()),
            Some(data[3].clone()),
            None, // Erased d4!
            Some(data[5].clone()),
            Some(parities[0].clone()),
            Some(parities[1].clone()),
            Some(parities[2].clone()),
        ];

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[1].as_ref().unwrap(), &data[1]);
        assert_eq!(shards[4].as_ref().unwrap(), &data[4]);
    }

    #[test]
    fn test_additive_fft_rs16_mixed_erasures() {
        let rs = AdditiveFftReedSolomon16::new(12, 6).unwrap();

        let raw_data: Vec<Vec<u8>> = (0..12)
            .map(|i| vec![(i as u8).wrapping_mul(31) ^ 0xAA; 64])
            .collect();

        let data_refs: Vec<&[u8]> = raw_data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 6);

        // Erase 3 data shards (2, 5, 9) and 3 parity shards (0, 3, 4)
        let mut shards: Vec<Option<Vec<u8>>> = raw_data.iter().map(|d| Some(d.clone())).collect();
        for p in &parities {
            shards.push(Some(p.clone()));
        }

        shards[2] = None;
        shards[5] = None;
        shards[9] = None;
        shards[12 + 0] = None;
        shards[12 + 3] = None;
        shards[12 + 4] = None;

        rs.reconstruct(&mut shards).unwrap();

        for i in 0..12 {
            assert_eq!(shards[i].as_ref().unwrap(), &raw_data[i]);
        }
        for p in 0..6 {
            assert_eq!(shards[12 + p].as_ref().unwrap(), &parities[p]);
        }
    }

    #[test]
    fn test_additive_fft_rs16_odd_shard_length() {
        let rs = AdditiveFftReedSolomon16::new(4, 2).unwrap();

        // 77 bytes (odd length)
        let raw_data: Vec<Vec<u8>> = (0..4)
            .map(|i| vec![(i as u8).wrapping_mul(7); 77])
            .collect();

        let data_refs: Vec<&[u8]> = raw_data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 2);
        assert_eq!(parities[0].len(), 77);
        assert_eq!(parities[1].len(), 77);

        let mut shards: Vec<Option<Vec<u8>>> = raw_data.iter().map(|d| Some(d.clone())).collect();
        for p in &parities {
            shards.push(Some(p.clone()));
        }

        shards[1] = None;
        shards[3] = None;

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[1].as_ref().unwrap(), &raw_data[1]);
        assert_eq!(shards[3].as_ref().unwrap(), &raw_data[3]);
        assert_eq!(shards[1].as_ref().unwrap().len(), 77);
    }

    #[test]
    fn test_additive_fft_rs16_large_scale() {
        // High shard scale: K=64 data shards, M=32 parity shards
        let rs = AdditiveFftReedSolomon16::new(64, 32).unwrap();

        let raw_data: Vec<Vec<u8>> = (0..64)
            .map(|i| vec![(i as u8).wrapping_mul(19); 32])
            .collect();

        let data_refs: Vec<&[u8]> = raw_data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 32);

        let mut shards: Vec<Option<Vec<u8>>> = raw_data.iter().map(|d| Some(d.clone())).collect();
        for p in &parities {
            shards.push(Some(p.clone()));
        }

        // Erase 32 data shards (every even index: 0, 2, 4, ..., 62)
        for i in (0..64).step_by(2) {
            shards[i] = None;
        }

        rs.reconstruct(&mut shards).unwrap();

        for i in 0..64 {
            assert_eq!(shards[i].as_ref().unwrap(), &raw_data[i]);
        }
    }

    #[test]
    fn test_additive_fft_rs16_multi_kilobyte_high_throughput() {
        // 8 Data shards of 32 KB each (total 256 KB) + 4 Parity shards
        let rs = AdditiveFftReedSolomon16::new(8, 4).unwrap();

        let raw_data: Vec<Vec<u8>> = (0..8)
            .map(|i| vec![(i as u8).wrapping_mul(43); 32 * 1024])
            .collect();

        let data_refs: Vec<&[u8]> = raw_data.iter().map(|d| d.as_slice()).collect();
        let parities = rs.encode(&data_refs).unwrap();
        assert_eq!(parities.len(), 4);
        assert_eq!(parities[0].len(), 32 * 1024);

        let mut shards: Vec<Option<Vec<u8>>> = raw_data.iter().map(|d| Some(d.clone())).collect();
        for p in &parities {
            shards.push(Some(p.clone()));
        }

        // Erase 4 data shards
        shards[0] = None;
        shards[3] = None;
        shards[5] = None;
        shards[7] = None;

        rs.reconstruct(&mut shards).unwrap();

        assert_eq!(shards[0].as_ref().unwrap(), &raw_data[0]);
        assert_eq!(shards[3].as_ref().unwrap(), &raw_data[3]);
        assert_eq!(shards[5].as_ref().unwrap(), &raw_data[5]);
        assert_eq!(shards[7].as_ref().unwrap(), &raw_data[7]);
    }
}
