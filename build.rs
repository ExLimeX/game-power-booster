use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/lightning_green.ico");
    println!("cargo:rerun-if-changed=assets/lightning_yellow.ico");

    let _ = Command::new("windres")
        .args(&["app.rc", "-O", "coff", "-o", "resource.res"])
        .status();

    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let res_path = format!("{}/resource.res", dir.replace('\\', "/"));
    println!("cargo:rustc-link-arg={}", res_path);
}
