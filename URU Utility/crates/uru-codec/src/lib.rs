// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use flate2::read::{GzDecoder, GzEncoder};
use flate2::Compression;
use std::io::Read;
use thiserror::Error;

pub mod numeric;
pub mod prefilter;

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
            dictionary_size: 4 * 1024 * 1024, // 4 MiB dictionary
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
    fn decompress_bounded(&self, input: &[u8], _max_output_bytes: usize) -> Result<Vec<u8>, CodecError> {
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

/// Standard Deflate / Gzip Engine
pub struct DeflateEngine;

impl CompressionEngine for DeflateEngine {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Deflate
    }

    fn compress(&self, input: &[u8], params: &CodecParams) -> Result<Vec<u8>, CodecError> {
        let level = params.level.clamp(0, 9);
        let mut encoder = GzEncoder::new(input, Compression::new(level));
        let mut buffer = Vec::new();
        encoder.read_to_end(&mut buffer)?;
        Ok(buffer)
    }

    fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CodecError> {
        let mut decoder = GzDecoder::new(input);
        let mut buffer = Vec::new();
        decoder.read_to_end(&mut buffer)?;
        Ok(buffer)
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

    fn decompress_bounded(&self, input: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, CodecError> {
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

/// Factory helper to obtain an engine instance for a given algorithm
pub fn get_engine(algo: Algorithm) -> Box<dyn CompressionEngine> {
    match algo {
        Algorithm::Store => Box::new(StoreEngine),
        Algorithm::Deflate => Box::new(DeflateEngine),
        Algorithm::Zstd => Box::new(ZstdEngine),
        Algorithm::Lzma2 => Box::new(Lzma2Engine),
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
        let comp = engine.compress(data, &CodecParams::default()).unwrap();
        let decomp = engine.decompress(&comp).unwrap();
        assert_eq!(decomp, data);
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
}
