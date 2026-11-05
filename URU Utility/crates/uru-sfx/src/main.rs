//! URU Standalone Self-Extracting Executable (SFX) Stub
//! Project Architect: Saleesh (https://github.com/saleesh4u)

use std::env;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use uru_sfx::{extract_zip, extract_zur, locate_sfx_payload, SfxPayloadType};

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: usize, lp_text: *const u16, lp_caption: *const u16, u_type: u32) -> i32;
}

#[cfg(windows)]
fn show_alert(title: &str, text: &str, is_error: bool) {
    use std::os::windows::ffi::OsStrExt;
    let wtitle: Vec<u16> = std::ffi::OsStr::new(title)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let wtext: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let flags = if is_error {
        0x00000010 /* MB_ICONERROR */
    } else {
        0x00000040 /* MB_ICONINFORMATION */
    };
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
    let wtitle: Vec<u16> = std::ffi::OsStr::new(title)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let wtext: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(Some(0))
        .collect();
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

fn main() {
    let current_exe = match env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            show_alert(
                "URU SFX Error",
                &format!("Cannot locate SFX executable: {}", e),
                true,
            );
            std::process::exit(1);
        }
    };

    let mut file = match File::open(&current_exe) {
        Ok(f) => f,
        Err(e) => {
            show_alert(
                "URU SFX Error",
                &format!("Cannot open SFX executable file: {}", e),
                true,
            );
            std::process::exit(1);
        }
    };

    let mut data = Vec::new();
    if let Err(e) = file.read_to_end(&mut data) {
        show_alert(
            "URU SFX Error",
            &format!("Cannot read SFX payload data: {}", e),
            true,
        );
        std::process::exit(1);
    }

    let (offset, payload_type) = match locate_sfx_payload(&data) {
        Some(res) => res,
        None => {
            show_alert(
                "URU SFX Error",
                "This self-extracting archive does not contain an embedded payload, or the payload is corrupt.",
                true,
            );
            std::process::exit(1);
        }
    };

    let is_zur = payload_type == SfxPayloadType::Zur;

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
            if is_zur {
                "ZUR High-Efficiency Container"
            } else {
                "ZIP Standard Archive"
            },
            target_dir.display()
        );

        if !show_confirm("URU Self-Extractor", &prompt_msg) {
            std::process::exit(0);
        }
    }

    if let Err(e) = fs::create_dir_all(&target_dir) {
        show_alert(
            "Extraction Error",
            &format!("Failed to create destination folder:\n{}", e),
            true,
        );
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
            show_alert(
                "Extraction Failed",
                &format!("Error extracting archive:\n{}", err),
                true,
            );
            std::process::exit(1);
        }
    }
}
