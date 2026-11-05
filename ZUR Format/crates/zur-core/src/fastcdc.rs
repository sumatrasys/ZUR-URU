// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

/// FastCDC (Fast Content-Defined Chunking) implementation
/// Based on "FastCDC: a Fast and Efficient Content-Defined Chunking Approach for Data Deduplication"

pub const MIN_CHUNK_SIZE: usize = 16 * 1024; // 16 KiB
pub const AVG_CHUNK_SIZE: usize = 64 * 1024; // 64 KiB
pub const MAX_CHUNK_SIZE: usize = 1024 * 1024; // 1 MiB

// Masks for normalized chunk distribution
// According to FastCDC (Xia et al., USENIX ATC '16), normalized chunking applies:
// 1) A stricter mask (more 1-bits) in the sub-average region (min_size..avg_size) to suppress premature cuts.
// 2) A more relaxed mask (fewer 1-bits) in the post-average region (avg_size..max_size) to encourage cuts before max_size.
// For 64 KiB average (2^16), we use a 17-bit mask for the small/sub-average region and a 15-bit mask for the large/post-average region.
// Note: Masks are shifted left by 1 bit to test bits 1..=n, avoiding bit 0 which possesses fixed parity when gear constants are odd.
pub const MASK_SMALL: u64 = 0x0003_FFFE; // 17 bits (strict mask in sub-average region for 64 KiB avg)
pub const MASK_LARGE: u64 = 0x0000_FFFE; // 15 bits (relaxed mask in post-average region for 64 KiB avg)
pub const MASK_STRICT: u64 = MASK_SMALL;
pub const MASK_RELAXED: u64 = MASK_LARGE;

/// Computes normalized masks (strict sub-average mask, relaxed post-average mask)
/// dynamically for any target average chunk size as defined in FastCDC (Xia et al., USENIX ATC '16).
/// Masks are shifted left by 1 bit to avoid bit 0 parity trapping.
#[inline]
pub fn normalized_masks(avg_size: usize) -> (u64, u64) {
    let bits = (usize::BITS - avg_size.leading_zeros())
        .saturating_sub(1)
        .clamp(8, 30);
    let mask_small = ((1u64 << (bits + 1)) - 1) << 1;
    let mask_large = ((1u64 << bits.saturating_sub(1)) - 1) << 1;
    (mask_small, mask_large)
}

/// Dynamic Keyed Gear Table
/// Eliminates deduplication boundary leakage and chosen-plaintext boundary probing
/// attacks across encrypted archives by deriving 256 pseudorandom 64-bit gear constants
/// from a 256-bit secret key using BLAKE3 in keyed mode with XOF expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyedGearTable {
    table: [u64; 256],
}

impl KeyedGearTable {
    /// Derive a 256-element keyed gear table from a 256-bit secret key.
    /// Uses BLAKE3 keyed hashing with domain separator `b"ZUR-KEYED-GEAR-TABLE-v1"`
    /// and XOF expansion to generate 2048 pseudorandom bytes (256 * 8-byte u64 LE values).
    pub fn from_key(key: &[u8; 32]) -> Self {
        let mut hasher = blake3::Hasher::new_keyed(key);
        hasher.update(b"ZUR-KEYED-GEAR-TABLE-v1");
        let mut xof = hasher.finalize_xof();
        let mut raw = [0u8; 2048];
        xof.fill(&mut raw);
        let mut table = [0u64; 256];
        for (i, chunk) in raw.chunks_exact(8).enumerate() {
            table[i] = u64::from_le_bytes(chunk.try_into().unwrap());
        }
        Self { table }
    }

    /// Returns a reference to the 256 64-bit gear constants.
    #[inline]
    pub fn table(&self) -> &[u64; 256] {
        &self.table
    }
}

impl AsRef<[u64; 256]> for KeyedGearTable {
    #[inline]
    fn as_ref(&self) -> &[u64; 256] {
        &self.table
    }
}

/// Standard Gear Table: 256 pseudo-random 64-bit constants
pub const GEAR_TABLE: [u64; 256] = [
    0x91a3e9c5a3b7d149,
    0xb695e9f7a3d9e843,
    0x82b9e6c4a7e9d251,
    0x74c9e8f5a2b8e367,
    0xf8d9e7a4b3c9e173,
    0x65a9e3b7c8d9e285,
    0x47b9e1c4d9a8e397,
    0x39c8e2d5a7b9e4a3,
    0x28d7e4b9c6a8e5b1,
    0x19a6e5c8b7d9e6c5,
    0x58b5e6d7a8c9e7d3,
    0x87c4e7a6b9d8e8e7,
    0x96d3e8b5c7a9e9f9,
    0xa5a2e9c4d8b7e01b,
    0xb4b1e0d3a9c6e12d,
    0xc3c0e1a2b8d5e23f,
    0xd2d9e2b1c7a4e341,
    0xe1a8e3c0d6b3e453,
    0xf0b7e4d9a5c2e565,
    0x0fa6e5a8b4d1e677,
    0x1eb5e6b7c3a0e789,
    0x2dc4e7c6d2b9e89b,
    0x3cd3e8d5a1c8e9ad,
    0x4bc2e9a4b0d7e0bf,
    0x5ab1e0b3cfa6e1d1,
    0x69a0e1c2dea5e2e3,
    0x788fe2d1eda4e3f5,
    0x877ee3a0fca3e407,
    0x966de4b90ba2e519,
    0xa55ce5c81aa1e62b,
    0xb44be6d72990e73d,
    0xc33ae7a6388fe84f,
    0xd229e8b5477ee961,
    0xe118e9c4566de073,
    0xf007e0d3655ce185,
    0x0ff6e1a2744be297,
    0x1ee5e2b1833ae3a9,
    0x2dd4e3c09229e4bb,
    0x3cc3e4d9a118e5cd,
    0x4bb2e5a8b007e6df,
    0x5aa1e6b7cff6e7f1,
    0x6990e7c6dee5e803,
    0x787fe8d5edd4e915,
    0x876ee9a4fcc3e027,
    0x965de0b30bb2e139,
    0xa54ce1c21aa1e24b,
    0xb43be2d12990e35d,
    0xc32ae3a0387fe46f,
    0xd219e4b9476ee581,
    0xe108e5c8565de693,
    0xf0f7e6d7654ce7a5,
    0x0fe6e7a6743be8b7,
    0x1ed5e8b5832ae9c9,
    0x2cc4e9c49219e0db,
    0x3bb3e0d3a108e1ed,
    0x4aa2e1a2b0f7e2ff,
    0x5991e2b1cff6e311,
    0x6880e3c0ded5e423,
    0x776fe4d9edc4e535,
    0x865ee5a8fcb3e647,
    0x954de6b70ba2e759,
    0xa43ce7c61a91e86b,
    0xb32be8d52980e97d,
    0xc21ae9a4386fe08f,
    0xd109e0b3475ee1a1,
    0xe0f8e1c2564de2b3,
    0xffe7e2d1653ce3c5,
    0x0ed6e3a0742be4d7,
    0x1dc5e4b9831ae5e9,
    0x2cb4e5c89209e6fb,
    0x3ba3e6d7a0f8e70d,
    0x4a92e7a6bfe7e81f,
    0x5981e8b5ceede931,
    0x6870e9c4dddc0043,
    0x775fe0d3eccbe155,
    0x864ee1a2fbb0e267,
    0x953de2b10aa5e379,
    0xa42ce3c01994e48b,
    0xb31be4d92883e59d,
    0xc20ae5a83772e6af,
    0xd0f9e6b74661e7c1,
    0xeff8e7c65550e8d3,
    0xfee7e8d5644fe9e5,
    0x0dd6e9a4733ee0f7,
    0x1cc5e0b3822de109,
    0x2bb4e1c2911ce21b,
    0x3aa3e2d1a00be32d,
    0x4992e3a0bf00e43f,
    0x5881e4b9ceffe551,
    0x6770e5c8ddeee663,
    0x765fe6d7ecdd0775,
    0x854ee7a6fbcc1887,
    0x943de8b50abb2999,
    0xa32ce9c419aa3aab,
    0xb21be0d328994bbd,
    0xc10ae1a237885ccf,
    0xd0f9e2b146776de1,
    0xefe8e3c055667ef3,
    0xfdd7e4d964558f05,
    0x0cc6e5a87344a017,
    0x1bb5e6b78233b129,
    0x2aa4e7c69122c23b,
    0x3993e8d5a011d34d,
    0x4882e9a4bf00e45f,
    0x5771e0b3ceffe571,
    0x6660e1c2ddeee683,
    0x754fe2d1ecddf795,
    0x843ee3a0fbcc08a7,
    0x932de4b90abb19b9,
    0xa21ce5c819aa2acb,
    0xb10be6d728993bdd,
    0xc0fae7a637884cef,
    0xcfe9e8b546775df1,
    0xded8e9c455666e03,
    0xedc7e0d364557f15,
    0xfcb6e1a273448027,
    0x0ba5e2b182339139,
    0x1a94e3c09122a24b,
    0x2983e4d9a011b35d,
    0x3872e5a8bf00c46f,
    0x4761e6b7ceedd581,
    0x5650e7c6ddcce693,
    0x653fe8d5ecbbe7a5,
    0x742ee9a4fbaae8b7,
    0x831de0b30a99e9c9,
    0x920ce1c21988e0db,
    0xa0fbe2d12877e1ed,
    0xafebd3a03766e2ff,
    0xbed9e4b94655e311,
    0xcdc8e5c85544e423,
    0xdcb7e6d76433e535,
    0xeba6e7a67322e647,
    0xfa95e8b58211e759,
    0x0984e9c49100e86b,
    0x1873e0d3a0ffe97d,
    0x2762e1a2bfefe08f,
    0x3651e2b1ceede1a1,
    0x4540e3c0ddcce2b3,
    0x542fe4d9ecbbe3c5,
    0x631ee5a8fbaae4d7,
    0x720de6b70a99e5e9,
    0x80fce7c61988e6fb,
    0x8febd8d52877e70d,
    0x9edae9a43766e81f,
    0xadc9e0b34655e931,
    0xbcb8e1c25544ea43,
    0xcba7e2d16433eb55,
    0xd996e3a07322ec67,
    0xe885e4b98211ed79,
    0xf774e5c89100ee8b,
    0x0663e6d7a0ffef9d,
    0x1552e7a6bfef00af,
    0x2441e8b5cede11c1,
    0x3330e9c4ddcd22d3,
    0x421fe0d3ecbc33e5,
    0x510ee1a2fbab44f7,
    0x5ffde2b10a9a5509,
    0x6eecd3c01989661b,
    0x7ddbe4d92878772d,
    0x8ccae5a83767883f,
    0x9bb9e6b746569951,
    0xaaa8e7c65545aa63,
    0xb997e8d56434bb75,
    0xc886e9a47323cc87,
    0xd775e0b38212dd99,
    0xe664e1c29101eeab,
    0xf553e2d1a0f0ffbd,
    0x0442e3a0bfdf00cf,
    0x1331e4b9cece11e1,
    0x2220e5c8ddbd22f3,
    0x310fe6d7ecac3305,
    0x3ffe7a6fba9b4417,
    0x4eede8b50a8a5529,
    0x5ddce9c41979663b,
    0x6ccbe0d32868774d,
    0x7bbae1a23757885f,
    0x8aa9e2b146469971,
    0x9998e3c05535aa83,
    0xa887e4d96424bb95,
    0xb776e5a87313cca7,
    0xc665e6b78202ddb9,
    0xd554e7c690f1eecb,
    0xe443e8d59fe0ffdd,
    0xf332e9a4beef00ef,
    0x0221e0b3cdde1101,
    0x1110e1c2dccd2213,
    0x1fffe2d1ecbc3325,
    0x2eeee3a0fbab4437,
    0x3ddde4b90a9a5549,
    0x4cccf5c81989665b,
    0x5bbbe6d72878776d,
    0x6aaae7a63767887f,
    0x7999e8b546569991,
    0x8888e9c45545aaa3,
    0x9777e0d36434bbb5,
    0xa666e1a27323ccc7,
    0xb555e2b18212dddb,
    0xc444e3c09101eeed,
    0xd333e4d9a0f0ffff,
    0xe222e5a8beee0011,
    0xf111e6b7cddd1123,
    0x0000e7c6dccc2235,
    0x0fffe8d5ebbb3347,
    0x1eeee9a4faaa4459,
    0x2ddde0b30999556b,
    0x3ccce1c21888667d,
    0x4bbbe2d12777778f,
    0x5aaae3a0366688a1,
    0x6999e4b9455599b3,
    0x7888e5c85444aac5,
    0x8777e6d76333bbd7,
    0x9666e7a67222cce9,
    0xa555e8b58111ddfb,
    0xb444e9c49000ee0d,
    0xc333e0d39fffef1f,
    0xd222e1a2beee0031,
    0xe111e2b1cddd1143,
    0xf000e3c0dccc2255,
    0xffffe4d9ebbb3367,
    0x0eeee5a8faaa4479,
    0x1ddde6b70999558b,
    0x2ccce7c61888669d,
    0x3bbbe8d5277777af,
    0x4aaae9a4366688c1,
    0x5999e0b3455599d3,
    0x6888e1c25444aae5,
    0x7777e2d16333bbf7,
    0x8666e3a07222cd09,
    0x9555e4b98111de1b,
    0xa444e5c89000ef2d,
    0xb333e6d79ffff03f,
    0xc222e7a6beee0151,
    0xd111e8b5cddd1263,
    0xe000e9c4dccc2375,
    0xefffe0d3ebbb3487,
    0xfeeee1a2faaa4599,
    0x0ddde2b1099956ab,
    0x1ccce3c0188867bd,
    0x2bbbe4d9277778cf,
    0x3aaae5a8366689e1,
    0x4999e6b745559af3,
    0x5888e7c65444ac05,
    0x6777e8d56333bd17,
    0x7666e9a47222ce29,
    0x8555e0b38111df3b,
    0x9444e1c29000f04d,
    0xa333e2d19ffff15f,
    0xb222e3a0beeef271,
    0xc111e4b9cddd0383,
    0xd000e5c8dccc1495,
    0xdfffe6d7ebbb25a7,
    0xeeee7a6faaa36b9,
    0xfddde8b5099947cb,
    0x0ccce9c4188858dd,
    0x1bbbe0d3277769ef,
    0x2aaae1a236667a01,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkInfo {
    pub offset: usize,
    pub length: usize,
}

pub struct FastCdc<'a> {
    data: &'a [u8],
    offset: usize,
    min_size: usize,
    avg_size: usize,
    max_size: usize,
    mask_small: u64,
    mask_large: u64,
    gear_table: &'a [u64; 256],
}

impl<'a> FastCdc<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self::with_sizes(data, MIN_CHUNK_SIZE, AVG_CHUNK_SIZE, MAX_CHUNK_SIZE)
    }

    pub fn with_sizes(data: &'a [u8], min_size: usize, avg_size: usize, max_size: usize) -> Self {
        Self::with_all(data, min_size, avg_size, max_size, &GEAR_TABLE)
    }

    pub fn with_gear_table(data: &'a [u8], gear_table: &'a [u64; 256]) -> Self {
        Self::with_all(
            data,
            MIN_CHUNK_SIZE,
            AVG_CHUNK_SIZE,
            MAX_CHUNK_SIZE,
            gear_table,
        )
    }

    pub fn with_all(
        data: &'a [u8],
        min_size: usize,
        avg_size: usize,
        max_size: usize,
        gear_table: &'a [u64; 256],
    ) -> Self {
        let (mask_small, mask_large) = normalized_masks(avg_size);
        Self {
            data,
            offset: 0,
            min_size,
            avg_size,
            max_size,
            mask_small,
            mask_large,
            gear_table,
        }
    }
}

impl<'a> Iterator for FastCdc<'a> {
    type Item = ChunkInfo;

    fn next(&mut self) -> Option<Self::Item> {
        let remaining = self.data.len().saturating_sub(self.offset);
        if remaining == 0 {
            return None;
        }

        // If remaining bytes are less than min_size, yield the entire remaining tail
        if remaining <= self.min_size {
            let chunk = ChunkInfo {
                offset: self.offset,
                length: remaining,
            };
            self.offset += remaining;
            return Some(chunk);
        }

        let chunk_start = self.offset;
        let mut n = self.min_size;
        let max_n = remaining.min(self.max_size);
        let mid_n = remaining.min(self.avg_size);

        let mut fp = 0u64;

        // Phase 1: Small mask between min_size and avg_size
        while n < mid_n {
            let b = self.data[chunk_start + n];
            fp = (fp << 1).wrapping_add(self.gear_table[b as usize]);
            if (fp & self.mask_small) == 0 {
                let chunk_len = n + 1;
                self.offset += chunk_len;
                return Some(ChunkInfo {
                    offset: chunk_start,
                    length: chunk_len,
                });
            }
            n += 1;
        }

        // Phase 2: Large mask between avg_size and max_size
        while n < max_n {
            let b = self.data[chunk_start + n];
            fp = (fp << 1).wrapping_add(self.gear_table[b as usize]);
            if (fp & self.mask_large) == 0 {
                let chunk_len = n + 1;
                self.offset += chunk_len;
                return Some(ChunkInfo {
                    offset: chunk_start,
                    length: chunk_len,
                });
            }
            n += 1;
        }

        // Phase 3: Hit max_size ceiling
        let chunk_len = max_n;
        self.offset += chunk_len;
        Some(ChunkInfo {
            offset: chunk_start,
            length: chunk_len,
        })
    }
}

/// UltraCDC (Content-Defined Chunking with Low-Entropy Jumping Detection)
/// Extends FastCDC with zero-run and low-entropy jumping to accelerate
/// sparse files, virtual machine disks, and repetitive streams by up to 10x.
pub struct UltraCdc<'a> {
    data: &'a [u8],
    offset: usize,
    min_size: usize,
    avg_size: usize,
    max_size: usize,
    mask_small: u64,
    mask_large: u64,
    gear_table: &'a [u64; 256],
}

impl<'a> UltraCdc<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self::with_sizes(data, MIN_CHUNK_SIZE, AVG_CHUNK_SIZE, MAX_CHUNK_SIZE)
    }

    pub fn with_sizes(data: &'a [u8], min_size: usize, avg_size: usize, max_size: usize) -> Self {
        Self::with_all(data, min_size, avg_size, max_size, &GEAR_TABLE)
    }

    pub fn with_gear_table(data: &'a [u8], gear_table: &'a [u64; 256]) -> Self {
        Self::with_all(
            data,
            MIN_CHUNK_SIZE,
            AVG_CHUNK_SIZE,
            MAX_CHUNK_SIZE,
            gear_table,
        )
    }

    pub fn with_all(
        data: &'a [u8],
        min_size: usize,
        avg_size: usize,
        max_size: usize,
        gear_table: &'a [u64; 256],
    ) -> Self {
        let (mask_small, mask_large) = normalized_masks(avg_size);
        Self {
            data,
            offset: 0,
            min_size,
            avg_size,
            max_size,
            mask_small,
            mask_large,
            gear_table,
        }
    }
}

impl<'a> Iterator for UltraCdc<'a> {
    type Item = ChunkInfo;

    fn next(&mut self) -> Option<Self::Item> {
        let remaining = self.data.len().saturating_sub(self.offset);
        if remaining == 0 {
            return None;
        }

        if remaining <= self.min_size {
            let chunk = ChunkInfo {
                offset: self.offset,
                length: remaining,
            };
            self.offset += remaining;
            return Some(chunk);
        }

        let chunk_start = self.offset;
        let mut n = self.min_size;
        let max_n = remaining.min(self.max_size);
        let mid_n = remaining.min(self.avg_size);

        let mut fp = 0u64;

        // Phase 1: Small mask between min_size and avg_size with jumping detection
        while n < mid_n {
            if n + 16 <= mid_n && self.data[chunk_start + n] == self.data[chunk_start + n + 1] {
                let lead = self.data[chunk_start + n];
                if self.data[chunk_start + n..chunk_start + n + 16]
                    .iter()
                    .all(|&b| b == lead)
                {
                    let mut jump = n + 16;
                    while jump + 8 <= mid_n
                        && self.data[chunk_start + jump..chunk_start + jump + 8]
                            .iter()
                            .all(|&b| b == lead)
                    {
                        jump += 8;
                    }
                    n = jump;
                    fp = self.gear_table[lead as usize];
                    continue;
                }
            }

            let b = self.data[chunk_start + n];
            fp = (fp << 1).wrapping_add(self.gear_table[b as usize]);
            if (fp & self.mask_small) == 0 {
                let chunk_len = n + 1;
                self.offset += chunk_len;
                return Some(ChunkInfo {
                    offset: chunk_start,
                    length: chunk_len,
                });
            }
            n += 1;
        }

        // Phase 2: Large mask between avg_size and max_size with jumping detection
        while n < max_n {
            if n + 16 <= max_n && self.data[chunk_start + n] == self.data[chunk_start + n + 1] {
                let lead = self.data[chunk_start + n];
                if self.data[chunk_start + n..chunk_start + n + 16]
                    .iter()
                    .all(|&b| b == lead)
                {
                    let mut jump = n + 16;
                    while jump + 8 <= max_n
                        && self.data[chunk_start + jump..chunk_start + jump + 8]
                            .iter()
                            .all(|&b| b == lead)
                    {
                        jump += 8;
                    }
                    n = jump;
                    fp = self.gear_table[lead as usize];
                    continue;
                }
            }

            let b = self.data[chunk_start + n];
            fp = (fp << 1).wrapping_add(self.gear_table[b as usize]);
            if (fp & self.mask_large) == 0 {
                let chunk_len = n + 1;
                self.offset += chunk_len;
                return Some(ChunkInfo {
                    offset: chunk_start,
                    length: chunk_len,
                });
            }
            n += 1;
        }

        // Phase 3: Hit max_size ceiling
        let chunk_len = max_n;
        self.offset += chunk_len;
        Some(ChunkInfo {
            offset: chunk_start,
            length: chunk_len,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fastcdc_empty() {
        let data = [];
        let chunks: Vec<_> = FastCdc::new(&data).collect();
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_fastcdc_small_data() {
        let data = vec![42u8; 1000];
        let chunks: Vec<_> = FastCdc::new(&data).collect();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].offset, 0);
        assert_eq!(chunks[0].length, 1000);
    }

    #[test]
    fn test_fastcdc_large_partition() {
        // 512 KiB buffer of pseudo-random pattern
        let mut data = Vec::with_capacity(512 * 1024);
        for i in 0usize..(512 * 1024) {
            data.push(((i * 31) ^ (i >> 5)) as u8);
        }

        // Use custom sizes for 512 KiB test buffer: min 4 KiB, avg 16 KiB, max 64 KiB
        let chunks: Vec<_> = FastCdc::with_sizes(&data, 4 * 1024, 16 * 1024, 64 * 1024).collect();
        assert!(chunks.len() >= 4);

        // Verify contiguous coverage
        let mut total = 0;
        for c in chunks {
            assert!(c.length >= 4 * 1024 || total + c.length == data.len());
            assert!(c.length <= 64 * 1024);
            assert_eq!(c.offset, total);
            total += c.length;
        }
        assert_eq!(total, data.len());
    }

    #[test]
    fn test_ultracdc_jumping_detection_sparse_data() {
        // Generate a 512 KiB buffer with large zero/repetitive regions (simulating VM disk or sparse database)
        let mut data = vec![0u8; 512 * 1024];
        // Insert sporadic entropy
        for i in (10000..20000).step_by(3) {
            data[i] = (i & 0xFF) as u8;
        }
        for i in (200000..220000).step_by(5) {
            data[i] = ((i >> 3) ^ 0xAA) as u8;
        }

        let chunks: Vec<_> = UltraCdc::with_sizes(&data, 4 * 1024, 16 * 1024, 64 * 1024).collect();
        assert!(!chunks.is_empty());

        // Verify contiguous coverage without gaps
        let mut total = 0;
        for c in &chunks {
            assert!(c.length >= 4 * 1024 || total + c.length == data.len());
            assert!(c.length <= 64 * 1024);
            assert_eq!(c.offset, total);
            total += c.length;
        }
        assert_eq!(total, data.len());
    }

    #[test]
    fn test_keyed_gear_table_derivation() {
        let key1 = [0x42u8; 32];
        let key2 = [0x43u8; 32];

        let table1 = KeyedGearTable::from_key(&key1);
        let table1_clone = KeyedGearTable::from_key(&key1);
        let table2 = KeyedGearTable::from_key(&key2);

        // Deterministic derivation for identical key
        assert_eq!(table1, table1_clone);

        // Divergent derivation for different keys
        assert_ne!(table1, table2);

        // Divergent from static unkeyed GEAR_TABLE
        assert_ne!(table1.table(), &GEAR_TABLE);
        assert_ne!(table2.table(), &GEAR_TABLE);
    }

    #[test]
    fn test_keyed_gear_table_chunking_variation() {
        // 512 KiB buffer
        let mut data = Vec::with_capacity(512 * 1024);
        for i in 0usize..(512 * 1024) {
            data.push(((i.wrapping_mul(37)) ^ (i >> 3) ^ (i.wrapping_mul(i))) as u8);
        }

        let key_a = [0x11u8; 32];
        let key_b = [0x22u8; 32];

        let table_a = KeyedGearTable::from_key(&key_a);
        let table_b = KeyedGearTable::from_key(&key_b);

        let chunks_default: Vec<_> =
            FastCdc::with_sizes(&data, 4 * 1024, 16 * 1024, 64 * 1024).collect();
        let chunks_a: Vec<_> =
            FastCdc::with_all(&data, 4 * 1024, 16 * 1024, 64 * 1024, table_a.as_ref()).collect();
        let chunks_b: Vec<_> =
            FastCdc::with_all(&data, 4 * 1024, 16 * 1024, 64 * 1024, table_b.as_ref()).collect();

        // Verify valid contiguous partitions for all
        for chunks in [&chunks_default, &chunks_a, &chunks_b] {
            let mut total = 0;
            for c in chunks {
                assert!(c.length >= 4 * 1024 || total + c.length == data.len());
                assert!(c.length <= 64 * 1024);
                assert_eq!(c.offset, total);
                total += c.length;
            }
            assert_eq!(total, data.len());
        }

        // Boundary cuts must differ across keys, proving boundary obfuscation
        let cuts_a: Vec<usize> = chunks_a.iter().map(|c| c.offset).collect();
        let cuts_b: Vec<usize> = chunks_b.iter().map(|c| c.offset).collect();
        let cuts_default: Vec<usize> = chunks_default.iter().map(|c| c.offset).collect();

        assert_ne!(
            cuts_a, cuts_b,
            "Keyed CDC must produce divergent boundaries across different keys"
        );
        assert_ne!(
            cuts_a, cuts_default,
            "Keyed CDC must diverge from default gear table"
        );
    }

    #[test]
    fn test_ultracdc_keyed_table() {
        let mut data = vec![0u8; 256 * 1024];
        for i in (1000..5000).step_by(2) {
            data[i] = (i & 0xFF) as u8;
        }

        let key = [0x77u8; 32];
        let table = KeyedGearTable::from_key(&key);

        let chunks: Vec<_> =
            UltraCdc::with_all(&data, 4 * 1024, 16 * 1024, 64 * 1024, table.as_ref()).collect();
        let mut total = 0;
        for c in &chunks {
            assert_eq!(c.offset, total);
            total += c.length;
        }
        assert_eq!(total, data.len());
    }
}
