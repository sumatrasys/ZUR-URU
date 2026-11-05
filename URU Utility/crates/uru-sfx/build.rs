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
        let res_path = out_dir.join("sfx.res");
        let rc_path = manifest_dir.join("sfx.rc");

        // Try compiling with llvm-rc or rc.exe
        let rc_compiler = if which_exists("llvm-rc") {
            "llvm-rc"
        } else if which_exists("rc.exe") {
            "rc.exe"
        } else {
            "llvm-rc"
        };

        let status = Command::new(rc_compiler)
            .current_dir(&manifest_dir)
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status();

        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={}", res_path.display());
            }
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
