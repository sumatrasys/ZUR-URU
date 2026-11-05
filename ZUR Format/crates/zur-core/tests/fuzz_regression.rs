// Differential Fuzz & Regression Stress Suite
// Project Architect: Saleesh (https://github.com/saleesh4u)
//
// Systematically feeds corrupted bitstreams, boundary-crossing payloads,
// and pathological patterns to guarantee crash-free parsing and zero panics.

use std::io::Cursor;
use zur_core::reader::ZurReader;
use zur_core::splat::SpatialSplatCodec;
use zur_core::vectorcdc::VectorCdc;
use zur_core::vortex::VortexCodec;
use zur_core::writer::ZurWriter;

/// Simple deterministic pseudo-random number generator for reproducible fuzz tests
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.state >> 32) as u32
    }

    fn fill_bytes(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(4) {
            let val = self.next_u32().to_le_bytes();
            for (i, b) in chunk.iter_mut().enumerate() {
                *b = val[i];
            }
        }
    }
}

#[test]
fn test_fuzz_zur_reader_random_bitstreams() {
    let mut rng = SimpleRng::new(0xDEADBEEFCAFE);
    let sample_sizes = [0, 1, 7, 8, 63, 64, 65, 127, 128, 512, 4096, 65536];

    for &size in &sample_sizes {
        for _ in 0..25 {
            let mut noise = vec![0u8; size];
            rng.fill_bytes(&mut noise);

            let cursor = Cursor::new(noise);
            // Must return Err or Ok, but MUST NEVER PANIC
            let _ = ZurReader::open(cursor);
        }
    }
}

#[test]
fn test_fuzz_zur_reader_mutated_valid_archive() {
    let mut rng = SimpleRng::new(0x1337C0DE);

    // Build authentic base archive
    let mut base_buf = Cursor::new(Vec::new());
    {
        let mut writer = ZurWriter::new(&mut base_buf).unwrap();
        let mut f_data = Cursor::new(b"Authentic valid payload text for fuzz test base!");
        writer
            .add_file(0, "test.txt", 0o644, 0, &mut f_data)
            .unwrap();
        writer.finalize().unwrap();
    }
    let valid_bytes = base_buf.into_inner();
    assert!(!valid_bytes.is_empty());

    // Run 100 bit-flip and truncation mutations
    for _ in 0..100 {
        let mut mutated = valid_bytes.clone();
        let mutation_type = rng.next_u32() % 3;

        match mutation_type {
            0 => {
                // Truncate at random position
                let trunc_pos = (rng.next_u32() as usize) % mutated.len();
                mutated.truncate(trunc_pos);
            }
            1 => {
                // Single-bit flip
                let byte_idx = (rng.next_u32() as usize) % mutated.len();
                let bit_idx = rng.next_u32() % 8;
                mutated[byte_idx] ^= 1 << bit_idx;
            }
            2 => {
                // Multi-byte corruption in header or footer
                let start = (rng.next_u32() as usize) % (mutated.len().saturating_sub(16).max(1));
                for j in 0..16.min(mutated.len() - start) {
                    mutated[start + j] = (rng.next_u32() & 0xFF) as u8;
                }
            }
            _ => unreachable!(),
        }

        let cursor = Cursor::new(mutated);
        // Ensure no panics, memory violations, or hangs
        let _ = ZurReader::open(cursor);
    }
}

#[test]
fn test_fuzz_vectorcdc_pathological_streams() {
    let min_s = 64;
    let avg_s = 256;
    let max_s = 1024;

    // 1. All-zero buffer (stress zero-run fast forwarding)
    let zeros = vec![0u8; 65536];
    let chunks: Vec<_> = VectorCdc::with_sizes(&zeros, min_s, avg_s, max_s).collect();
    assert!(!chunks.is_empty());
    for (i, c) in chunks.iter().enumerate() {
        if i + 1 < chunks.len() {
            assert!(c.length >= min_s, "Chunk too small: {}", c.length);
            assert!(c.length <= max_s, "Chunk too large: {}", c.length);
        }
    }

    // 2. All-0xFF buffer
    let ones = vec![0xFFu8; 65536];
    let chunks: Vec<_> = VectorCdc::with_sizes(&ones, min_s, avg_s, max_s).collect();
    assert!(!chunks.is_empty());
    for (i, c) in chunks.iter().enumerate() {
        if i + 1 < chunks.len() {
            assert!(c.length >= min_s, "Chunk too small: {}", c.length);
            assert!(c.length <= max_s, "Chunk too large: {}", c.length);
        }
    }

    // 3. High-entropy PRNG
    let mut rng = SimpleRng::new(0xCAFEBABE);
    let mut noise = vec![0u8; 65536];
    rng.fill_bytes(&mut noise);
    let chunks: Vec<_> = VectorCdc::with_sizes(&noise, min_s, avg_s, max_s).collect();
    assert!(!chunks.is_empty());
    for (i, c) in chunks.iter().enumerate() {
        if i + 1 < chunks.len() {
            assert!(c.length >= min_s);
            assert!(c.length <= max_s);
        }
    }
}

#[test]
fn test_fuzz_vortex_corrupted_inputs() {
    let mut rng = SimpleRng::new(0x5054321);

    for _ in 0..50 {
        let len = (rng.next_u32() as usize % 1024) + 1;
        let mut noise = vec![0u8; len];
        rng.fill_bytes(&mut noise);

        // Decompress arbitrary byte arrays: must reject gracefully with Err, no panics
        let _ = VortexCodec::decompress_tabular(&noise);
    }
}

#[test]
fn test_fuzz_splat_corrupted_inputs() {
    let mut rng = SimpleRng::new(0x99887766);

    for _ in 0..50 {
        let len = (rng.next_u32() as usize % 2048) + 1;
        let mut noise = vec![0u8; len];
        rng.fill_bytes(&mut noise);

        // Reinterleave arbitrary byte noise: must reject gracefully with Err, no panics
        let _ = SpatialSplatCodec::reinterleave(&noise);
    }
}
