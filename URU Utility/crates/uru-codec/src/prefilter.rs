// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Multi-Architecture Executable Pre-Filtering
//!
//! Transforms relative jump/call displacement offsets into normalized absolute addresses
//! prior to LZ77/Zstd entropy compression. When code repeatedly calls common functions
//! (e.g., standard library routines, runtime stubs), relative offsets vary by call-site PC,
//! destroying compression match lengths. Normalizing them to absolute virtual addresses
//! yields identical 4-byte byte sequences across all call sites, improving compression
//! ratios on compiled binaries by up to 15-30%.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrefilterArch {
    /// x86 / x86_64 BCJ filter (transforms 0xE8 CALL and 0xE9 JMP 32-bit relative offsets)
    X86_64,
    /// ARM64 (AArch64) branch filter (transforms BL and B 26-bit immediate offsets)
    Arm64,
    /// RISC-V filter (transforms JAL 20-bit immediate offsets)
    RiscV,
}

/// Applies forward executable pre-filtering in-place to normalize branch targets.
pub fn prefilter_encode(arch: PrefilterArch, data: &mut [u8]) {
    match arch {
        PrefilterArch::X86_64 => bcj_x86_encode(data),
        PrefilterArch::Arm64 => arm64_encode(data),
        PrefilterArch::RiscV => riscv_encode(data),
    }
}

/// Applies reverse executable pre-filtering in-place to restore original relative offsets.
pub fn prefilter_decode(arch: PrefilterArch, data: &mut [u8]) {
    match arch {
        PrefilterArch::X86_64 => bcj_x86_decode(data),
        PrefilterArch::Arm64 => arm64_decode(data),
        PrefilterArch::RiscV => riscv_decode(data),
    }
}

// ============================================================================
// x86 / x86_64 BCJ Filter Implementation
// ============================================================================

fn bcj_x86_encode(data: &mut [u8]) {
    let len = data.len();
    if len < 5 {
        return;
    }

    let limit = len - 5;
    let mut i = 0;
    while i <= limit {
        let b = data[i];
        if b == 0xE8 || b == 0xE9 {
            // Read 32-bit little-endian relative offset
            let rel = u32::from_le_bytes([data[i + 1], data[i + 2], data[i + 3], data[i + 4]]);
            // Transform: abs = rel + (i + 5)
            let abs_addr = rel.wrapping_add((i as u32).wrapping_add(5));
            let bytes = abs_addr.to_le_bytes();
            data[i + 1..i + 5].copy_from_slice(&bytes);
            i += 5;
        } else {
            i += 1;
        }
    }
}

fn bcj_x86_decode(data: &mut [u8]) {
    let len = data.len();
    if len < 5 {
        return;
    }

    let limit = len - 5;
    let mut i = 0;
    while i <= limit {
        let b = data[i];
        if b == 0xE8 || b == 0xE9 {
            // Read 32-bit little-endian absolute address
            let abs_addr = u32::from_le_bytes([data[i + 1], data[i + 2], data[i + 3], data[i + 4]]);
            // Inverse transform: rel = abs - (i + 5)
            let rel = abs_addr.wrapping_sub((i as u32).wrapping_add(5));
            let bytes = rel.to_le_bytes();
            data[i + 1..i + 5].copy_from_slice(&bytes);
            i += 5;
        } else {
            i += 1;
        }
    }
}

// ============================================================================
// ARM64 (AArch64) Branch Filter Implementation
// ============================================================================

// B:  0001 01xx xxxx xxxx xxxx xxxx xxxx xxxx (0x14000000)
// BL: 1001 01xx xxxx xxxx xxxx xxxx xxxx xxxx (0x94000000)
// Mask: 0xFC000000
const ARM64_OPCODE_MASK: u32 = 0xFC000000;
const ARM64_OPCODE_B: u32 = 0x14000000;
const ARM64_OPCODE_BL: u32 = 0x94000000;
const ARM64_IMM26_MASK: u32 = 0x03FFFFFF;

fn arm64_encode(data: &mut [u8]) {
    let len = data.len();
    let word_count = len / 4;

    for w in 0..word_count {
        let offset = w * 4;
        let mut instr = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);

        let opcode = instr & ARM64_OPCODE_MASK;
        if opcode == ARM64_OPCODE_B || opcode == ARM64_OPCODE_BL {
            let rel_words = instr & ARM64_IMM26_MASK;
            // Sign-extend 26-bit to 32-bit
            let signed_rel = if (rel_words & 0x02000000) != 0 {
                (rel_words | 0xFC000000) as i32
            } else {
                rel_words as i32
            };

            // Transform relative word offset to absolute word offset
            let abs_word = (w as i32).wrapping_add(signed_rel);
            let new_imm26 = (abs_word as u32) & ARM64_IMM26_MASK;

            instr = (instr & ARM64_OPCODE_MASK) | new_imm26;
            let bytes = instr.to_le_bytes();
            data[offset..offset + 4].copy_from_slice(&bytes);
        }
    }
}

fn arm64_decode(data: &mut [u8]) {
    let len = data.len();
    let word_count = len / 4;

    for w in 0..word_count {
        let offset = w * 4;
        let mut instr = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);

        let opcode = instr & ARM64_OPCODE_MASK;
        if opcode == ARM64_OPCODE_B || opcode == ARM64_OPCODE_BL {
            let abs_imm26 = instr & ARM64_IMM26_MASK;
            let signed_abs = if (abs_imm26 & 0x02000000) != 0 {
                (abs_imm26 | 0xFC000000) as i32
            } else {
                abs_imm26 as i32
            };

            // Inverse transform: rel = abs - current_word
            let rel_word = signed_abs.wrapping_sub(w as i32);
            let orig_imm26 = (rel_word as u32) & ARM64_IMM26_MASK;

            instr = (instr & ARM64_OPCODE_MASK) | orig_imm26;
            let bytes = instr.to_le_bytes();
            data[offset..offset + 4].copy_from_slice(&bytes);
        }
    }
}

// ============================================================================
// RISC-V (RV32/RV64) JAL Filter Implementation
// ============================================================================

// JAL: opcode 0b1101111 (0x6F)
// Imm encoding: imm[20] | imm[10:1] | imm[11] | imm[19:12] | rd(5) | opcode(7)
const RISCV_OPCODE_MASK: u32 = 0x7F;
const RISCV_OPCODE_JAL: u32 = 0x6F;

fn riscv_extract_jal_imm(instr: u32) -> i32 {
    let b20 = (instr >> 31) & 0x1;
    let b10_1 = (instr >> 21) & 0x3FF;
    let b11 = (instr >> 20) & 0x1;
    let b19_12 = (instr >> 12) & 0xFF;

    let imm21 = (b20 << 20) | (b19_12 << 12) | (b11 << 11) | (b10_1 << 1);
    // Sign-extend 21 bits
    if (imm21 & 0x00100000) != 0 {
        (imm21 | 0xFFE00000) as i32
    } else {
        imm21 as i32
    }
}

fn riscv_pack_jal_imm(instr_base: u32, imm: i32) -> u32 {
    let imm21 = imm as u32;
    let b20 = (imm21 >> 20) & 0x1;
    let b10_1 = (imm21 >> 1) & 0x3FF;
    let b11 = (imm21 >> 11) & 0x1;
    let b19_12 = (imm21 >> 12) & 0xFF;

    let imm_packed = (b20 << 31) | (b10_1 << 21) | (b11 << 20) | (b19_12 << 12);
    // Keep rd and opcode (lower 12 bits)
    (instr_base & 0xFFF) | imm_packed
}

fn riscv_encode(data: &mut [u8]) {
    let len = data.len();
    let word_count = len / 4;

    for w in 0..word_count {
        let offset = w * 4;
        let instr = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);

        if (instr & RISCV_OPCODE_MASK) == RISCV_OPCODE_JAL {
            let rel_offset = riscv_extract_jal_imm(instr);
            // Transform relative byte offset to absolute byte offset
            let current_pc = (w * 4) as i32;
            let abs_offset = current_pc.wrapping_add(rel_offset);
            let encoded_instr = riscv_pack_jal_imm(instr, abs_offset);
            data[offset..offset + 4].copy_from_slice(&encoded_instr.to_le_bytes());
        }
    }
}

fn riscv_decode(data: &mut [u8]) {
    let len = data.len();
    let word_count = len / 4;

    for w in 0..word_count {
        let offset = w * 4;
        let instr = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);

        if (instr & RISCV_OPCODE_MASK) == RISCV_OPCODE_JAL {
            let abs_offset = riscv_extract_jal_imm(instr);
            // Inverse transform: rel = abs - current_pc
            let current_pc = (w * 4) as i32;
            let rel_offset = abs_offset.wrapping_sub(current_pc);
            let decoded_instr = riscv_pack_jal_imm(instr, rel_offset);
            data[offset..offset + 4].copy_from_slice(&decoded_instr.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bcj_x86_roundtrip() {
        let mut sample = vec![
            0x90, // NOP
            0xE8, 0x10, 0x00, 0x00, 0x00, // CALL +16
            0x90, 0x90,
            0xE9, 0x50, 0x01, 0x00, 0x00, // JMP +336
            0xCC, 0xC3,
        ];
        let original = sample.clone();

        prefilter_encode(PrefilterArch::X86_64, &mut sample);
        // Ensure values were normalized/modified
        assert_ne!(sample, original);

        // Decode must be bit-exact
        prefilter_decode(PrefilterArch::X86_64, &mut sample);
        assert_eq!(sample, original);
    }

    #[test]
    fn test_arm64_filter_roundtrip() {
        let mut sample = Vec::new();
        // Emit 4 instructions: NOP, BL +1024, ADD, B -2048
        sample.extend_from_slice(&0xD503201F_u32.to_le_bytes()); // NOP
        sample.extend_from_slice(&(ARM64_OPCODE_BL | 256).to_le_bytes()); // BL +256 words
        sample.extend_from_slice(&0x8B000000_u32.to_le_bytes()); // ADD
        sample.extend_from_slice(&(ARM64_OPCODE_B | ((-512_i32 as u32) & ARM64_IMM26_MASK)).to_le_bytes()); // B -512 words

        let original = sample.clone();

        prefilter_encode(PrefilterArch::Arm64, &mut sample);
        assert_ne!(sample, original);

        prefilter_decode(PrefilterArch::Arm64, &mut sample);
        assert_eq!(sample, original);
    }

    #[test]
    fn test_riscv_filter_roundtrip() {
        let mut sample = Vec::new();
        // Emit RISC-V instructions with JAL
        let jal1 = riscv_pack_jal_imm(0x0000006F | (1 << 7), 1024); // JAL ra, +1024
        let jal2 = riscv_pack_jal_imm(0x0000006F | (0 << 7), -2048); // JAL zero, -2048

        sample.extend_from_slice(&0x00000013_u32.to_le_bytes()); // NOP (addi x0, x0, 0)
        sample.extend_from_slice(&jal1.to_le_bytes());
        sample.extend_from_slice(&0x00100073_u32.to_le_bytes()); // EBREAK
        sample.extend_from_slice(&jal2.to_le_bytes());

        let original = sample.clone();

        prefilter_encode(PrefilterArch::RiscV, &mut sample);
        assert_ne!(sample, original);

        prefilter_decode(PrefilterArch::RiscV, &mut sample);
        assert_eq!(sample, original);
    }
}
