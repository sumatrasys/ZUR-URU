// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Standalone Native SIMD Transposition Benchmark
//!
//! Measures genuine, empirical execution throughput (GB/s and MB/s) of:
//! 1. Scalar Reference (Portable Hacker's Delight 8x8 bit transposition)
//! 2. Native x86_64 AVX2 256-bit Vectorized Transposition (_mm256_movemask_epi8)
//! 3. End-to-end uru_codec bitshuffle_encode pipeline
//!
//! Evaluates N=10 independent trials per buffer size, reporting median and IQR.
//! Outputs directly to dcc_scaling_results.csv.

use std::fs::File;
use std::hint::black_box;
use std::io::Write;
use std::path::Path;
use std::time::Instant;
use uru_codec::tensor::{bitshuffle_encode, transpose_8x8};

#[cfg(target_arch = "x86_64")]
use uru_codec::tensor::extract_8_planes_32bytes_avx2;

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

fn benchmark_end_to_end(buffer: &[u8], iterations: usize) -> (f64, f64) {
    let n_bytes = buffer.len();
    let mut rates = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let t0 = Instant::now();
        let encoded = bitshuffle_encode(black_box(buffer), 2).expect("bitshuffle_encode failed");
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

    let buffer_sizes_kib = [64, 256, 1024, 4096, 16384, 32768];
    let iterations = 10;

    // Seeded pseudo-random data buffer
    let max_bytes = 32768 * 1024;
    let mut raw_data = vec![0u8; max_bytes];
    let mut rng_state: u64 = 0x853c49e6748fea9b;
    for b in raw_data.iter_mut() {
        rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (rng_state >> 32) as u8;
    }

    let csv_path = Path::new("Academic Research/Benchmarks_And_Data/dcc_scaling_results.csv");
    let mut csv_file = File::create(csv_path).expect("Failed to create dcc_scaling_results.csv");
    writeln!(
        csv_file,
        "BufferSize_KiB,Scalar_GBs,Scalar_IQR_GBs,AVX2_GBs,AVX2_IQR_GBs,EndToEnd_GBs,EndToEnd_IQR_GBs"
    )
    .unwrap();

    println!("{:<16} | {:<20} | {:<20} | {:<20}", "Buffer Size", "Scalar Kernel", "AVX2 Kernel", "End-to-End Pipeline");
    println!("{:-<16}-|-{:-<20}-|-{:-<20}-|-{:-<20}", "", "", "", "");

    for &b_kib in &buffer_sizes_kib {
        let n_bytes = b_kib * 1024;
        let slice = &raw_data[..n_bytes];

        let (scalar_med, scalar_iqr) = benchmark_scalar(slice, iterations);
        let (avx2_med, avx2_iqr) = benchmark_avx2(slice, iterations);
        let (e2e_med, e2e_iqr) = benchmark_end_to_end(slice, iterations);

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
