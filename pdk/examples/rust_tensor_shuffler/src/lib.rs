//! # AI / ML Tensor Plane Shuffler Plugin for URU
//!
//! Separates high bytes (exponent/sign) and low bytes (mantissa) for 16-bit tensors (FP16 / BF16).
//! This dramatically increases compressibility for LLM and Vision checkpoint weights (.safetensors, .gguf).

use uru_pdk::prelude::*;

#[derive(Default)]
pub struct TensorShufflerPlugin;

impl UruPlugin for TensorShufflerPlugin {
    fn name(&self) -> &'static str {
        "uru-tensor-shuffler"
    }

    fn domain(&self) -> UruDomain {
        UruDomain::AiMl
    }

    fn initialize(&mut self, host: &HostContext) -> Result<(), UruError> {
        host.log_info("Initialized uru-tensor-shuffler: AI Tensor Plane Preconditioner");
        Ok(())
    }

    /// Forward pass: Reorganizes 16-bit elements into two distinct contiguous planes:
    /// Plane 0: [High bytes (Sign + Exponent)]
    /// Plane 1: [Low bytes (Mantissa)]
    fn process_chunk(&self, input: &[u8], output: &mut [u8]) -> Result<usize, UruError> {
        if output.len() < input.len() {
            return Err(UruError::BufferTooSmall);
        }

        let num_elements = input.len() / 2;
        let remainder = input.len() % 2;

        let (high_plane, low_plane) = output[..num_elements * 2].split_at_mut(num_elements);

        for i in 0..num_elements {
            low_plane[i] = input[2 * i];
            high_plane[i] = input[2 * i + 1];
        }

        // Copy trailing odd byte if any
        if remainder != 0 {
            output[num_elements * 2] = input[num_elements * 2];
        }

        Ok(input.len())
    }

    /// Inverse pass: Re-interleaves high and low planes back into original 16-bit tensor stream.
    fn invert_chunk(&self, input: &[u8], output: &mut [u8]) -> Result<usize, UruError> {
        if output.len() < input.len() {
            return Err(UruError::BufferTooSmall);
        }

        let num_elements = input.len() / 2;
        let remainder = input.len() % 2;

        let (high_plane, low_plane) = input[..num_elements * 2].split_at(num_elements);

        for i in 0..num_elements {
            output[2 * i] = low_plane[i];
            output[2 * i + 1] = high_plane[i];
        }

        if remainder != 0 {
            output[num_elements * 2] = input[num_elements * 2];
        }

        Ok(input.len())
    }
}

// Export the native C-ABI dynamic library symbol
export_uru_plugin!(TensorShufflerPlugin::default());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_roundtrip() {
        let plugin = TensorShufflerPlugin::default();

        // Simulated FP16 weight values: [0x1234, 0x5678, 0x9ABC]
        let original: Vec<u8> = vec![0x34, 0x12, 0x78, 0x56, 0xBC, 0x9A];
        let mut shuffled = vec![0u8; original.len()];
        let mut reconstructed = vec![0u8; original.len()];

        let written = plugin.process_chunk(&original, &mut shuffled).unwrap();
        assert_eq!(written, original.len());

        // Expected high plane: [0x12, 0x56, 0x9A]
        // Expected low plane:  [0x34, 0x78, 0xBC]
        assert_eq!(shuffled, vec![0x12, 0x56, 0x9A, 0x34, 0x78, 0xBC]);

        let restored_written = plugin.invert_chunk(&shuffled, &mut reconstructed).unwrap();
        assert_eq!(restored_written, original.len());
        assert_eq!(original, reconstructed);
    }
}

