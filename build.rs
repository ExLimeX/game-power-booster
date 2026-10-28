use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/lightning_green.ico");
    println!("cargo:rerun-if-changed=assets/lightning_yellow.ico");

    let target = std::env::var("TARGET").unwrap_or_default();
    let format = if target.starts_with("i686") {
        "pe-i386"
    } else {
        "pe-x86-64"
    };

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let res_path = format!("{}/resource.res", out_dir.replace('\\', "/"));

    let _ = Command::new("windres")
        .args(&["app.rc", "-F", format, "-O", "coff", "-o", &res_path])
        .status();

    println!("cargo:rustc-link-arg={}", res_path);
}
