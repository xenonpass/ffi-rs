// build script for btne-ffi-rs

use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let lib_dir = manifest_dir.join("static");

    // link static archive
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=butane");

    // link platform-specific libraries
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match target_os.as_str() {
        "macos" | "ios" => {
            println!("cargo:rustc-link-lib=framework=Security");
        }
        "windows" => {
            println!("cargo:rustc-link-lib=bcrypt");
        }
        _ => {}
    }

    println!("cargo:rerun-if-changed=static/libbutane.a");
    println!("cargo:rerun-if-changed=build.rs");
}
