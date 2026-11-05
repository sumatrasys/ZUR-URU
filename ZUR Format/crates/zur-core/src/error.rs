// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use thiserror::Error;
use zur_spec::SpecError;

#[derive(Error, Debug)]
pub enum ZurError {
    #[error("Specification error: {0}")]
    Spec(#[from] SpecError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Hash mismatch: expected {expected}, calculated {calculated}")]
    HashMismatch {
        expected: String,
        calculated: String,
    },

    #[error("Corrupt frame: {0}")]
    CorruptFrame(String),

    #[error("Entry not found: {0}")]
    NotFound(String),

    #[error("Security violation: {0}")]
    SecurityViolation(String),

    #[error("Codec error: {0}")]
    Codec(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
