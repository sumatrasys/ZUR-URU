//! URU Standalone Self-Extracting Executable (SFX) Stub
//! Project Architect: Saleesh (https://github.com/saleesh4u)

use std::env;
use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use zur_core::reader::ZurReader;

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, lp_text: *const u16, lp_caption: *const u16, u_type: u32) -> i32;
}

#[cfg(windows)]
fn show_alert(title: &str, text: &str, is_error: bool) {
    use std::os::windows::ffi::OsStrExt;
    let wtitle: Vec<u16> = std::ffi::OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let wtext: Vec<u16> = std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let flags = if is_error { 0x00000010 /* MB_ICONERROR */ } else { 0x00000040 /* MB_ICONINFORMATION */ };
    unsafe {
        MessageBoxW(0, wtext.as_ptr(), wtitle.as_ptr(), flags);
    }
}

#[cfg(not(windows))]
fn show_alert(title: &str, text: &str, is_error: bool) {
    if is_error {
        eprintln!("[{}] {}", title, text);
    } else {
        println!("[{}] {}", title, text);
    }
}

#[cfg(windows)]
fn show_confirm(title: &str, text: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let wtitle: Vec<u16> = std::ffi::OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let wtext: Vec<u16> = std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let flags = 0x00000001 /* MB_OKCANCEL */ | 0x00000020 /* MB_ICONQUESTION */;
    unsafe {
        let res = MessageBoxW(0, wtext.as_ptr(), wtitle.as_ptr(), flags);
        res == 1 /* IDOK */
    }
}

#[cfg(not(windows))]
fn show_confirm(title: &str, text: &str) -> bool {
    println!("[{}] {}", title, text);
    println!("Type 'y' to continue, or any other key to cancel: ");
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().eq_ignore_ascii_case("y")
}

fn get_pe_overlay_offset(data: &[u8]) -> Option<usize> {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return None;
    }
    let e_lfanew = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if data.len() < e_lfanew + 24 || &data[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return None;
    }
    let num_sections = u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?) as usize;
    let opt_hdr_size = u16::from_le_bytes(data[e_lfanew + 20..e_lfanew + 22].try_into().ok()?) as usize;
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

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn main() {
    let current_exe = match env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            show_alert("URU SFX Error", &format!("Cannot locate SFX executable: {}", e), true);
            std::process::exit(1);
        }
    };

    let mut file = match File::open(&current_exe) {
        Ok(f) => f,
        Err(e) => {
            show_alert("URU SFX Error", &format!("Cannot open SFX executable file: {}", e), true);
            std::process::exit(1);
        }
    };

    let mut data = Vec::new();
    if let Err(e) = file.read_to_end(&mut data) {
        show_alert("URU SFX Error", &format!("Cannot read SFX payload data: {}", e), true);
        std::process::exit(1);
    }

    let zur_marker = b"\x89ZUR\r\n\x1a\n";
    let zip_marker = b"PK\x03\x04";

    let overlay_base = get_pe_overlay_offset(&data).unwrap_or(0);
    let search_slice = &data[overlay_base..];

    let payload_rel_offset = if search_slice.starts_with(zur_marker) {
        Some(0)
    } else if search_slice.starts_with(zip_marker) {
        Some(0)
    } else {
        find_subsequence(search_slice, zur_marker)
            .or_else(|| find_subsequence(search_slice, zip_marker))
    };

    let offset = match payload_rel_offset {
        Some(rel) => overlay_base + rel,
        None => {
            show_alert(
                "URU SFX Error",
                "This self-extracting archive does not contain an embedded payload, or the payload is corrupt.",
                true,
            );
            std::process::exit(1);
        }
    };

    let is_zur = offset + zur_marker.len() <= data.len() && &data[offset..offset + zur_marker.len()] == zur_marker;

    let exe_stem = current_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("extracted_files");

    let args: Vec<String> = env::args().collect();
    let mut dest_dir = None;
    let mut silent = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-y" | "--silent" => silent = true,
            "-o" | "--out" if i + 1 < args.len() => {
                dest_dir = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "-h" | "--help" => {
                println!("URU Standalone SFX Archive");
                println!("Usage: {} [-y] [-o <destination>]", current_exe.display());
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let target_dir = dest_dir.unwrap_or_else(|| {
        let parent = current_exe.parent().unwrap_or(Path::new("."));
        parent.join(exe_stem)
    });

    if !silent {
        let prompt_msg = format!(
            "URU Standalone Self-Extracting Archive\n\n\
            Format: {}\n\
            Extract to:\n{}\n\n\
            Click OK to extract all files.",
            if is_zur { "ZUR High-Efficiency Container" } else { "ZIP Standard Archive" },
            target_dir.display()
        );

        if !show_confirm("URU Self-Extractor", &prompt_msg) {
            std::process::exit(0);
        }
    }

    if let Err(e) = fs::create_dir_all(&target_dir) {
        show_alert("Extraction Error", &format!("Failed to create destination folder:\n{}", e), true);
        std::process::exit(1);
    }

    let payload_slice = &data[offset..];
    let result = if is_zur {
        extract_zur(payload_slice, &target_dir)
    } else {
        extract_zip(payload_slice, &target_dir)
    };

    match result {
        Ok(count) => {
            if !silent {
                let success_msg = format!(
                    "Successfully extracted {} item(s) to:\n{}",
                    count,
                    target_dir.display()
                );
                show_alert("Extraction Complete", &success_msg, false);
            }
        }
        Err(err) => {
            show_alert("Extraction Failed", &format!("Error extracting archive:\n{}", err), true);
            std::process::exit(1);
        }
    }
}

fn extract_zip(payload: &[u8], dest: &Path) -> Result<usize, io::Error> {
    let cursor = Cursor::new(payload);
    let mut zip = zip::ZipArchive::new(cursor).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let mut count = 0;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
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

fn extract_zur(payload: &[u8], dest: &Path) -> Result<usize, io::Error> {
    let cursor = Cursor::new(payload);
    let mut reader = ZurReader::open(cursor).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    reader.extract_all(dest).map_err(|e| io::Error::new(io::ErrorKind::Other, e))
}
