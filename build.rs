use std::path::{Path, PathBuf};
use std::process::Command;

fn find_msvc_rc(target: &str) -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }

    let arch = if target.starts_with("i686") { "x86" } else { "x64" };
    let prog_files = std::env::var("ProgramFiles(x86)")
        .unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let kits_bin = Path::new(&prog_files).join(r"Windows Kits\10\bin");

    if let Ok(entries) = std::fs::read_dir(&kits_bin) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();

        for ver_dir in versions {
            let candidate = ver_dir.join(arch).join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    None
}

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/lightning_green.ico");
    println!("cargo:rerun-if-changed=assets/lightning_yellow.ico");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");

    if target_env == "msvc" {
        let rc_exe = find_msvc_rc(&target)
            .expect("Windows SDK rc.exe not found; required for MSVC resource compilation");
        let res_path = Path::new(&out_dir).join("app.res");
        let res_str = res_path.to_string_lossy().into_owned();

        let status = Command::new(&rc_exe)
            .args(["/nologo", "/fo", &res_str, "app.rc"])
            .status()
            .expect("Failed to execute rc.exe");

        assert!(status.success(), "rc.exe failed with status: {}", status);
        println!("cargo:rustc-link-arg={}", res_path.display());
    } else {
        let format = if target.starts_with("i686") {
            "pe-i386"
        } else {
            "pe-x86-64"
        };
        let res_path = format!("{}/resource.res", out_dir.replace('\\', "/"));

        let status = Command::new("windres")
            .args(["app.rc", "-F", format, "-O", "coff", "-o", &res_path])
            .status()
            .expect("Failed to execute windres");

        assert!(status.success(), "windres failed with status: {}", status);
        println!("cargo:rustc-link-arg={}", res_path);
    }
}
