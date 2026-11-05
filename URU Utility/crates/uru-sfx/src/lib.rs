//! URU Standalone Self-Extracting Executable (SFX) Library
//! Project Architect: Saleesh (https://github.com/saleesh4u)

use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::Path;
use zur_core::reader::ZurReader;

pub const ZUR_MAGIC: &[u8; 8] = b"\x89ZUR\r\n\x1a\n";
pub const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";

/// Computes the offset where PE section data ends and the appended overlay begins.
/// Returns `None` if the input is not a valid PE executable or has no overlay.
pub fn get_pe_overlay_offset(data: &[u8]) -> Option<usize> {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return None;
    }
    let e_lfanew = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if data.len() < e_lfanew + 24 || &data[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return None;
    }
    let num_sections =
        u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?) as usize;
    let opt_hdr_size =
        u16::from_le_bytes(data[e_lfanew + 20..e_lfanew + 22].try_into().ok()?) as usize;
    let sec_offset = e_lfanew + 24 + opt_hdr_size;

    let mut max_end = 0usize;
    for i in 0..num_sections {
        let sec = sec_offset + i * 40;
        if data.len() < sec + 24 {
            return None;
        }
        let raw_size = u32::from_le_bytes(data[sec + 16..sec + 20].try_into().ok()?) as usize;
        let raw_ptr = u32::from_le_bytes(data[sec + 20..sec + 24].try_into().ok()?) as usize;
        let sec_end = raw_ptr.saturating_add(raw_size);
        if sec_end > max_end {
            max_end = sec_end;
        }
    }
    if max_end > 0 && max_end < data.len() {
        Some(max_end)
    } else {
        None
    }
}

/// Finds the first occurrence of a sub-byte slice in a haystack.
pub fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Identifies the format and starting offset of an embedded archive payload.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SfxPayloadType {
    Zur,
    Zip,
}

/// Locates the payload within an executable binary.
pub fn locate_sfx_payload(data: &[u8]) -> Option<(usize, SfxPayloadType)> {
    let overlay_base = get_pe_overlay_offset(data).unwrap_or(0);
    let search_slice = &data[overlay_base..];

    if search_slice.starts_with(ZUR_MAGIC) {
        return Some((overlay_base, SfxPayloadType::Zur));
    }
    if search_slice.starts_with(ZIP_MAGIC) {
        return Some((overlay_base, SfxPayloadType::Zip));
    }

    if let Some(pos) = find_subsequence(search_slice, ZUR_MAGIC) {
        Some((overlay_base + pos, SfxPayloadType::Zur))
    } else if let Some(pos) = find_subsequence(search_slice, ZIP_MAGIC) {
        Some((overlay_base + pos, SfxPayloadType::Zip))
    } else {
        None
    }
}

/// Extracts a standard ZIP payload to the target directory.
pub fn extract_zip(payload: &[u8], dest: &Path) -> Result<usize, io::Error> {
    let cursor = Cursor::new(payload);
    let mut zip =
        zip::ZipArchive::new(cursor).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let mut count = 0;

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mangled = entry.mangled_name();
        let outpath = dest.join(mangled);

        if entry.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&outpath)?;
            io::copy(&mut entry, &mut outfile)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Extracts a native ZUR payload to the target directory.
pub fn extract_zur(payload: &[u8], dest: &Path) -> Result<usize, io::Error> {
    let cursor = Cursor::new(payload);
    let mut reader =
        ZurReader::open(cursor).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    reader
        .extract_all(dest)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
}
