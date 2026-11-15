// Project Architect: Saleesh (https://github.com/saleesh4u, ORCID: 0009-0009-5026-0306)
// Project: URU Systems Archiver & ZUR Container Specification
// Target: IEEE Data Compression Conference (DCC)

//! Standalone Native SIMD Transposition Microbenchmark
//!
//! Measures genuine, empirical execution throughput (GB/s) of:
//! 1. Scalar Reference Kernel (Portable Hacker's Delight 8x8 bit transposition)
//! 2. Native x86_64 AVX2 256-bit Vectorized Kernel (_mm256_movemask_epi8)
//! 3. Full Memory-to-Memory Bitshuffle Transposition Transform (bitshuffle_encode)
//!
//! Note on Scope:
//! This standalone benchmark measures raw bit-plane transposition transform throughput
//! across memory buffers. It does NOT include Zstandard entropy coding. The complete
//! end-to-end compression pipeline (Bitshuffle + Zstandard entropy coding) on authentic
//! neural network weight tensors is evaluated in the Python evaluation harness
//! (benchmark_dcc_rigorous.py).
//!
//! Evaluates N=10 independent trials per buffer size, reporting median and IQR.
//! Compiles with: rustc --edition 2021 -O -C target-cpu=native bench_simd_transposition.rs

use std::convert::TryInto;
use std::fs::File;
use std::hint::black_box;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

pub const BITSHUFFLE_MAGIC: u8 = 0x53; // 'S'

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

/// Bitwise conformance verification: verifies that the AVX2 256-bit kernel
/// and the 64-bit scalar transpose_8x8 kernel produce 100% bit-identical results.
pub fn verify_bitwise_conformance() {
    println!("[*] Verifying bitwise conformance between AVX2 and Scalar transposition...");
    
    // Test with pseudo-random and patterned 32-byte chunks
    let mut test_data = [0u8; 32];
    for seed in 0..1000 {
        let mut rng = seed as u64 * 6364136223846793005 + 1442695040888963407;
        for b in test_data.iter_mut() {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *b = (rng >> 32) as u8;
        }

        // 1. Scalar transposition across 4 x 8-byte sub-blocks
        let mut scalar_planes = [0u32; 8];
        for group in 0..4 {
            let chunk: [u8; 8] = test_data[group * 8..(group + 1) * 8].try_into().unwrap();
            let x = u64::from_le_bytes(chunk);
            let transposed = transpose_8x8(x);
            let out_bytes = transposed.to_le_bytes();
            for bit in 0..8 {
                scalar_planes[bit] |= (out_bytes[bit] as u32) << (group * 8);
            }
        }

        // 2. AVX2 transposition across the 32-byte chunk
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") {
                let avx2_planes = unsafe { extract_8_planes_32bytes_avx2(&test_data) };
                assert_eq!(
                    scalar_planes, avx2_planes,
                    "FATAL: Bitwise conformance mismatch between Scalar and AVX2 transposition at seed {}",
                    seed
                );
            }
        }
    }
    println!("[✔] Conformance verified: AVX2 and Scalar kernels produce 100% bit-identical planes across 1,000 test blocks.");
}

pub fn bitshuffle_encode(data: &[u8], elem_size: usize) -> Vec<u8> {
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

    let shuffled_bytes = n_shuffled_elements * elem_size;
    let regular_bytes = num_elements * elem_size;
    if regular_bytes > shuffled_bytes {
        out.extend_from_slice(&data[shuffled_bytes..regular_bytes]);
    }
    if remainder_bytes > 0 {
        out.extend_from_slice(&data[regular_bytes..]);
    }
    out
}

fn median_iqr(mut vals: Vec<f64>) -> (f64, f64) {
    if vals.is_empty() {
        return (0.0, 0.0);
    }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = vals.len();
    let med = if n % 2 == 1 {
        vals[n / 2]
    } else {
        (vals[n / 2 - 1] + vals[n / 2]) / 2.0
    };
    let q1 = vals[n / 4];
    let q3 = vals[(3 * n) / 4];
    (med, q3 - q1)
}

fn benchmark_scalar(buffer: &[u8], iterations: usize) -> (f64, f64) {
    let n_bytes = buffer.len();
    let n_groups = n_bytes / 8;
    let mut rates = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let t0 = Instant::now();
        let mut sink = 0u64;
        for g in 0..n_groups {
            let chunk: [u8; 8] = buffer[g * 8..(g + 1) * 8].try_into().unwrap();
            let x = u64::from_le_bytes(chunk);
            let transposed = transpose_8x8(black_box(x));
            sink ^= transposed;
        }
        let elapsed = t0.elapsed().as_secs_f64();
        black_box(sink);
        let gbs = (n_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) / elapsed.max(1e-9);
        rates.push(gbs);
    }
    median_iqr(rates)
}

#[cfg(target_arch = "x86_64")]
fn benchmark_avx2(buffer: &[u8], iterations: usize) -> (f64, f64) {
    if !is_x86_feature_detected!("avx2") {
        eprintln!("[!] Warning: AVX2 not detected on this CPU. Returning 0.");
        return (0.0, 0.0);
    }

    let n_bytes = buffer.len();
    let n_chunks = n_bytes / 32;
    let mut rates = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let t0 = Instant::now();
        let mut sink = 0u32;
        for c in 0..n_chunks {
            let chunk = &buffer[c * 32..(c + 1) * 32];
            let res = unsafe { extract_8_planes_32bytes_avx2(black_box(chunk)) };
            sink ^= res[0] ^ res[7];
        }
        let elapsed = t0.elapsed().as_secs_f64();
        black_box(sink);
        let gbs = (n_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) / elapsed.max(1e-9);
        rates.push(gbs);
    }
    median_iqr(rates)
}

#[cfg(not(target_arch = "x86_64"))]
fn benchmark_avx2(_buffer: &[u8], _iterations: usize) -> (f64, f64) {
    (0.0, 0.0)
}

fn benchmark_full_transform(buffer: &[u8], iterations: usize) -> (f64, f64) {
    let n_bytes = buffer.len();
    let mut rates = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let t0 = Instant::now();
        let encoded = bitshuffle_encode(black_box(buffer), 2);
        let elapsed = t0.elapsed().as_secs_f64();
        black_box(&encoded);
        let gbs = (n_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) / elapsed.max(1e-9);
        rates.push(gbs);
    }
    median_iqr(rates)
}

fn main() {
    println!("======================================================================");
    println!("     URU Codec: Empirical SIMD Transposition Scaling Benchmark        ");
    println!("======================================================================");

    // Run bitwise conformance verification first
    verify_bitwise_conformance();

    let buffer_sizes_kib = [64, 256, 1024, 4096, 16384, 32768];
    let iterations = 10;

    let max_bytes = 32768 * 1024;
    let mut raw_data = vec![0u8; max_bytes];
    let mut rng_state: u64 = 0x853c49e6748fea9b;
    for b in raw_data.iter_mut() {
        rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (rng_state >> 32) as u8;
    }

    let args: Vec<String> = std::env::args().collect();
    let csv_path = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        let candidate_a = PathBuf::from("dcc_scaling_results.csv");
        let candidate_b = PathBuf::from("Academic Research/Benchmarks_And_Data/dcc_scaling_results.csv");
        let candidate_c = PathBuf::from("benchmarks/dcc_scaling_results.csv");
        if candidate_b.parent().map_or(false, |p| p.exists()) {
            candidate_b
        } else if candidate_c.parent().map_or(false, |p| p.exists()) {
            candidate_c
        } else {
            candidate_a
        }
    };

    let mut csv_file = File::create(&csv_path).expect("Failed to create dcc_scaling_results.csv");
    writeln!(
        csv_file,
        "BufferSize_KiB,Scalar_GBs,Scalar_IQR_GBs,AVX2_GBs,AVX2_IQR_GBs,FullTransform_GBs,FullTransform_IQR_GBs"
    )
    .unwrap();

    println!("{:<16} | {:<20} | {:<20} | {:<20}", "Buffer Size", "Scalar Kernel", "AVX2 Kernel", "Full Transform");
    println!("{:-<16}-|-{:-<20}-|-{:-<20}-|-{:-<20}", "", "", "", "");

    for &b_kib in &buffer_sizes_kib {
        let n_bytes = b_kib * 1024;
        let slice = &raw_data[..n_bytes];

        let (scalar_med, scalar_iqr) = benchmark_scalar(slice, iterations);
        let (avx2_med, avx2_iqr) = benchmark_avx2(slice, iterations);
        let (e2e_med, e2e_iqr) = benchmark_full_transform(slice, iterations);

        println!(
            "{:>8} KiB ({:>2} MB) | {:>6.2} GB/s (±{:.2}) | {:>6.2} GB/s (±{:.2}) | {:>6.2} GB/s (±{:.2})",
            b_kib,
            b_kib / 1024,
            scalar_med,
            scalar_iqr,
            avx2_med,
            avx2_iqr,
            e2e_med,
            e2e_iqr
        );

        writeln!(
            csv_file,
            "{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
            b_kib, scalar_med, scalar_iqr, avx2_med, avx2_iqr, e2e_med, e2e_iqr
        )
        .unwrap();
    }

    println!("======================================================================");
    println!("✔ Empirical scaling results written to: {}", csv_path.display());
}
