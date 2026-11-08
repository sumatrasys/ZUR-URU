// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use flate2::read::{GzDecoder, GzEncoder};
use flate2::Compression;
use std::io::Read;
use thiserror::Error;

pub mod gdeflate;
pub mod numeric;
pub mod prefilter;
pub mod tensor;

pub use gdeflate::GDeflateEngine;
pub use prefilter::{detect_executable_arch, prefilter_decode, prefilter_encode, PrefilterArch};
pub use tensor::{bitshuffle_decode, bitshuffle_encode, byte_group_decode, byte_group_encode};

#[derive(Error, Debug)]
pub enum CodecError {
    #[error("I/O error during compression/decompression: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unsupported codec or algorithm: {0}")]
    Unsupported(String),

    #[error("Corrupt bitstream: {0}")]
    CorruptData(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    Store,
    Deflate,
    Zstd,
    Lzma2,
    Zopfli,
}

#[derive(Debug, Clone)]
pub struct CodecParams {
    pub level: u32,
    pub dictionary_size: usize,
    /// Maximum decompressed output size allowed (guards against decompression bombs).
    /// Defaults to 256 MiB. Callers should set this from MemoryGovernor::codec_dict_bytes.
    pub max_output_bytes: usize,
}

impl Default for CodecParams {
    fn default() -> Self {
        Self {
            level: 6,
            dictionary_size: 4 * 1024 * 1024,    // 4 MiB dictionary
            max_output_bytes: 256 * 1024 * 1024, // 256 MiB safe default
        }
    }
}

pub trait CompressionEngine: Send + Sync {
    fn algorithm(&self) -> Algorithm;
    fn compress(&self, input: &[u8], params: &CodecParams) -> Result<Vec<u8>, CodecError>;
    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError>;
    /// Decompress with an explicit output size ceiling (default: calls decompress).
    /// Override in engines that support a configurable limit (e.g. ZstdEngine).
    fn decompress_bounded(
        &self,
        input: &[u8],
        _max_output_bytes: usize,
    ) -> Result<Vec<u8>, CodecError> {
        self.decompress(input)
    }
    fn is_hardware_accelerated(&self) -> bool {
        false
    }
}

/// Raw Store Engine (Pass-through with zero overhead)
pub struct StoreEngine;

impl CompressionEngine for StoreEngine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Store
    }

    fn compress(&self, input: &[u8], _params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        Ok(input.to_vec())
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        Ok(input.to_vec())
    }
}

/// SIMD-accelerated DEFLATE/GZIP/ZLIB engine powered by libdeflate (AVX-512 / AVX2 / NEON).
pub struct LibdeflateEngine;

impl LibdeflateEngine {
    /// Decompress raw DEFLATE data where output size is known (e.g. from ZIP entries).
    pub fn decompress_deflate(input: &[u8], exact_size: usize) -> Result<Vec<u8>, CodecError> {
        let mut decompressor = libdeflater::Decompressor::new();
        let mut out = vec![0u8; exact_size];
        let bytes_written = decompressor
            .deflate_decompress(input, &mut out)
            .map_err(|e| {
                CodecError::CorruptData(format!("libdeflate raw deflate error: {:?}", e))
            })?;
        out.truncate(bytes_written);
        Ok(out)
    }

    /// Decompress GZIP stream using libdeflate SIMD kernels.
    /// If expected size is unknown, extracts it from the GZIP ISIZE footer, with progressive buffer expansion if needed.
    pub fn decompress_gzip_bounded(
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CodecError> {
        if input.len() < 10 {
            return Err(CodecError::CorruptData("GZIP data too short".into()));
        }

        // Fast path: GZIP ISIZE is in the last 4 bytes (modulo 2^32)
        let mut target_capacity = if input.len() >= 8 {
            let isize =
                u32::from_le_bytes(input[input.len() - 4..].try_into().unwrap_or([0, 0, 0, 0]))
                    as usize;
            if isize > 0 && isize <= max_output_bytes {
                isize
            } else {
                (input.len() * 4).clamp(1024, max_output_bytes)
            }
        } else {
            (input.len() * 4).clamp(1024, max_output_bytes)
        };

        let mut decompressor = libdeflater::Decompressor::new();
        loop {
            let mut out = vec![0u8; target_capacity];
            match decompressor.gzip_decompress(input, &mut out) {
                Ok(actual_size) => {
                    out.truncate(actual_size);
                    return Ok(out);
                }
                Err(libdeflater::DecompressionError::InsufficientSpace) => {
                    if target_capacity >= max_output_bytes {
                        return Err(CodecError::CorruptData(
                            "libdeflate output exceeded max bounded bytes".into(),
                        ));
                    }
                    target_capacity = (target_capacity * 2).min(max_output_bytes);
                }
                Err(e) => {
                    return Err(CodecError::CorruptData(format!(
                        "libdeflate gzip error: {:?}",
                        e
                    )));
                }
            }
        }
    }

    /// Compress raw DEFLATE stream using libdeflate.
    pub fn compress_deflate(input: &[u8], level: u32) -> Result<Vec<u8>, CodecError> {
        let lvl = libdeflater::CompressionLvl::new(level.clamp(1, 12) as i32)
            .unwrap_or_else(|_| libdeflater::CompressionLvl::default());
        let mut compressor = libdeflater::Compressor::new(lvl);
        let max_len = compressor.deflate_compress_bound(input.len());
        let mut out = vec![0u8; max_len];
        let actual_size = compressor
            .deflate_compress(input, &mut out)
            .map_err(|e| CodecError::CorruptData(format!("libdeflate compress error: {:?}", e)))?;
        out.truncate(actual_size);
        Ok(out)
    }

    /// Compress GZIP stream using libdeflate.
    pub fn compress_gzip(input: &[u8], level: u32) -> Result<Vec<u8>, CodecError> {
        let lvl = libdeflater::CompressionLvl::new(level.clamp(1, 12) as i32)
            .unwrap_or_else(|_| libdeflater::CompressionLvl::default());
        let mut compressor = libdeflater::Compressor::new(lvl);
        let max_len = compressor.gzip_compress_bound(input.len());
        let mut out = vec![0u8; max_len];
        let actual_size = compressor.gzip_compress(input, &mut out).map_err(|e| {
            CodecError::CorruptData(format!("libdeflate gzip compress error: {:?}", e))
        })?;
        out.truncate(actual_size);
        Ok(out)
    }
}

/// Standard / Accelerated Deflate & Gzip Engine (libdeflate SIMD with flate2 fallback)
pub struct DeflateEngine;

impl CompressionEngine for DeflateEngine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Deflate
    }

    fn compress(&self, input: &[u8], params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        if let Ok(compressed) = LibdeflateEngine::compress_gzip(input, params.level) {
            return Ok(compressed);
        }

        let level = params.level.clamp(0, 9);
        let mut encoder = GzEncoder::new(input, Compression::new(level));
        let mut buffer = Vec::new();
        encoder.read_to_end(&mut buffer)?;
        Ok(buffer)
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        self.decompress_bounded(input, CodecParams::default().max_output_bytes)
    }

    fn decompress_bounded(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CodecError> {
        if let Ok(decompressed) = LibdeflateEngine::decompress_gzip_bounded(input, max_output_bytes)
        {
            return Ok(decompressed);
        }

        let mut decoder = GzDecoder::new(input);
        let mut buffer = Vec::new();
        let mut take = (&mut decoder).take(max_output_bytes as u64);
        take.read_to_end(&mut buffer)?;
        Ok(buffer)
    }

    fn is_hardware_accelerated(&self) -> bool {
        true
    }
}

/// Zstandard Engine
pub struct ZstdEngine;

impl CompressionEngine for ZstdEngine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Zstd
    }

    fn compress(&self, input: &[u8], params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        let level = params.level.clamp(1, 22) as i32;
        let compressed = zstd::bulk::compress(input, level)?;
        Ok(compressed)
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        // Use the default 256 MiB ceiling; prefer decompress_bounded when governor is available.
        self.decompress_bounded(input, CodecParams::default().max_output_bytes)
    }

    fn decompress_bounded(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CodecError> {
        let decompressed = zstd::bulk::decompress(input, max_output_bytes)?;
        Ok(decompressed)
    }
}

pub struct Lzma2Engine;

impl CompressionEngine for Lzma2Engine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Lzma2
    }

    fn compress(&self, input: &[u8], _params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        let mut reader = std::io::Cursor::new(input);
        let mut compressed = Vec::new();
        lzma_rs::lzma2_compress(&mut reader, &mut compressed)
            .map_err(|e| CodecError::CorruptData(format!("LZMA2 compression failure: {}", e)))?;
        Ok(compressed)
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        let mut reader = std::io::Cursor::new(input);
        let mut decompressed = Vec::new();
        lzma_rs::lzma2_decompress(&mut reader, &mut decompressed)
            .map_err(|e| CodecError::CorruptData(format!("LZMA2 decompression failure: {}", e)))?;
        Ok(decompressed)
    }
}

/// Ultra-dense Zopfli-grade Deflate/GZip optimizer using iterative shortest-path graph search
pub struct ZopfliEngine;

impl ZopfliEngine {
    /// Compresses data into raw DEFLATE bitstream with optimal block-splitting
    pub fn compress_deflate(input: &[u8], iterations: u64) -> Result<Vec<u8>, CodecError> {
        let mut out = Vec::new();
        let mut options = zopfli::Options::default();
        if let Some(nz) = std::num::NonZeroU64::new(iterations) {
            options.iteration_count = nz;
        }
        zopfli::compress(options, zopfli::Format::Deflate, input, &mut out)
            .map_err(|e| CodecError::CorruptData(format!("Zopfli compression failed: {}", e)))?;
        Ok(out)
    }

    /// Compresses data into standard GZIP format with optimal Huffman tree modeling
    pub fn compress_gzip(input: &[u8], iterations: u64) -> Result<Vec<u8>, CodecError> {
        let mut out = Vec::new();
        let mut options = zopfli::Options::default();
        if let Some(nz) = std::num::NonZeroU64::new(iterations) {
            options.iteration_count = nz;
        }
        zopfli::compress(options, zopfli::Format::Gzip, input, &mut out).map_err(|e| {
            CodecError::CorruptData(format!("Zopfli gzip compression failed: {}", e))
        })?;
        Ok(out)
    }
}

impl CompressionEngine for ZopfliEngine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Zopfli
    }

    fn compress(&self, input: &[u8], params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        let iterations = match params.level {
            1..=3 => 5,
            4..=6 => 15,
            7..=9 => 25,
            _ => 15,
        };
        Self::compress_gzip(input, iterations)
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        DeflateEngine.decompress(input)
    }

    fn decompress_bounded(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CodecError> {
        DeflateEngine.decompress_bounded(input, max_output_bytes)
    }
}

/// Factory helper to obtain an engine instance for a given algorithm
pub fn get_engine(algo: Algorithm) -> Box<dyn CompressionEngine> {
    match algo {
        Algorithm::Store => Box::new(StoreEngine),
        Algorithm::Deflate => Box::new(DeflateEngine),
        Algorithm::Zstd => Box::new(ZstdEngine),
        Algorithm::Lzma2 => Box::new(Lzma2Engine),
        Algorithm::Zopfli => Box::new(ZopfliEngine),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_roundtrip() {
        let data = b"Hello uncompressed raw store!";
        let engine = StoreEngine;
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);
    }

    #[test]
    fn test_deflate_roundtrip() {
        let data = b"Deflate stream compression test data for URU archive!";
        let engine = DeflateEngine;
        assert!(engine.is_hardware_accelerated());
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);
    }

    #[test]
    fn test_libdeflate_raw_and_gzip() {
        let payload = b"Libdeflate SIMD accelerated compression benchmark payload 1234567890 repeating bytes! ";
        let repeated = payload.repeat(100);

        // Test raw deflate
        let raw_deflated =
            LibdeflateEngine::compress_deflate(&repeated, 6).expect("deflate compress");
        let raw_decomp = LibdeflateEngine::decompress_deflate(&raw_deflated, repeated.len())
            .expect("deflate decompress");
        assert_eq!(raw_decomp, repeated);

        // Test gzip
        let gz_compressed = LibdeflateEngine::compress_gzip(&repeated, 6).expect("gzip compress");
        let gz_decomp = LibdeflateEngine::decompress_gzip_bounded(&gz_compressed, 1024 * 1024)
            .expect("gzip decompress");
        assert_eq!(gz_decomp, repeated);
    }

    #[test]
    fn test_zstd_roundtrip() {
        let data = b"Zstandard ultra-fast high-ratio compression in URU!";
        let engine = ZstdEngine;
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);
    }

    #[test]
    fn test_lzma2_roundtrip() {
        let data = b"LZMA2 maximum-density compression engine in URU codec!";
        let engine = Lzma2Engine;
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);
    }

    #[test]
    fn test_zopfli_roundtrip() {
        let data =
            b"Zopfli ultra-dense entropy optimizer testing payload for URU Deflate archives!";
        let engine = ZopfliEngine;
        assert_eq!(engine.algorithm(), Algorithm::Zopfli);
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);

        // Test raw deflate
        let raw_deflate = ZopfliEngine::compress_deflate(data, 5).unwrap();
        let decomp_raw = LibdeflateEngine::decompress_deflate(&raw_deflate, data.len()).unwrap();
        assert_eq!(decomp_raw, data);
    }
}
