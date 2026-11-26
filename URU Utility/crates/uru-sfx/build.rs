use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").unwrap_or_default();
    println!("cargo:rerun-if-changed=sfx.rc");
    println!("cargo:rerun-if-changed=uru_sfx.ico");

    if target.contains("windows") {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let rc_path = manifest_dir.join("sfx.rc");
        let obj_path = out_dir.join("sfx.o");

        let windres_bin = if which_exists("llvm-windres-19") {
            "llvm-windres-19"
        } else if which_exists("llvm-windres") {
            "llvm-windres"
        } else if which_exists("x86_64-w64-mingw32-windres") {
            "x86_64-w64-mingw32-windres"
        } else if which_exists("windres") {
            "windres"
        } else {
            "llvm-windres"
        };

        let mut cmd = Command::new(windres_bin);
        cmd.current_dir(&manifest_dir);
        if windres_bin.contains("llvm-windres") && !target.is_empty() {
            cmd.arg(format!("--target={}", target));
        }
        let status = cmd.arg(&rc_path).arg(&obj_path).status();

        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={}", obj_path.display());
            } else {
                eprintln!("Warning: Failed to compile sfx.rc using {}", windres_bin);
            }
        } else {
            eprintln!("Warning: Could not execute windres binary: {}", windres_bin);
        }
    }
}

fn which_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
