use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search={}", out.display());

    // device.x : produit par generate.sh (svd2rust). Vide tant que la PAC n'est pas générée.
    if env::var_os("CARGO_FEATURE_RT").is_some() {
        let dst = out.join("device.x");
        if PathBuf::from("device.x").exists() {
            fs::copy("device.x", dst).unwrap();
        } else {
            fs::write(dst, "/* device.x non généré : lancer ./generate.sh */\n").unwrap();
        }
        println!("cargo:rerun-if-changed=device.x");
    }

    if env::var_os("CARGO_FEATURE_MEMORY_X").is_some() {
        fs::copy("memory.x", out.join("memory.x")).unwrap();
        println!("cargo:rerun-if-changed=memory.x");
    }

    println!("cargo:rerun-if-changed=build.rs");
}
