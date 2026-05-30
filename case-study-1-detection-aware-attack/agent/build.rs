use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("payload.bin");

    let status = Command::new("cargo")
        .args(&["build", "--manifest-path", "../payload/Cargo.toml", "--release"])
        .status()
        .expect("failed to run cargo build for payload");

    if !status.success() {
        panic!("failed to compile payload");
    }

    let workspace_dir = env::current_dir().unwrap().parent().unwrap().to_path_buf();
    let payload_binary = workspace_dir
        .join("target")
        .join("release")
        .join("payload");

    if !payload_binary.exists() {
        panic!("payload binary not found at {:?}", payload_binary);
    }

    std::fs::copy(&payload_binary, &dest_path)
        .expect("failed to copy payload binary to OUT_DIR");

    println!("cargo:rerun-if-changed=../payload/src/main.rs");
}
