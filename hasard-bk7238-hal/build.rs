use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var_os("CARGO_FEATURE_RT").is_some() {
        let dst = out.join("bk7238.x");
        fs::copy("bk7238.x", &dst).unwrap();
        println!("cargo:rustc-link-search={}", out.display());
        // Applies to bins/examples built from this package. External
        // applications using this HAL as a dependency pass the same
        // argument from their own build script (see README.md).
        println!("cargo:rustc-link-arg=-Tbk7238.x");
    }
    println!("cargo:rerun-if-changed=bk7238.x");
    println!("cargo:rerun-if-changed=build.rs");
}
