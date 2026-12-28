use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=BL_SDK_BASE");
    println!("cargo:rerun-if-env-changed=BL_SDK_LIBS");
    println!("cargo:rerun-if-env-changed=HASARD_WIFI_SDK_C");

    if env::var_os("CARGO_FEATURE_BLOBS").is_none() {
        return;
    }

    let Some(base) = sdk_base() else { return; };

    // Link prebuilt wireless blobs (proprietary, not rewritten).
    let libs = env::var("BL_SDK_LIBS").ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| {
        [
            "components/wireless/wl80211/lib",
            "components/wireless/wifi6/fhost/lib",
            "components/wireless/macsw/lib",
        ]
        .join(",")
    });
    for rel in libs.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        println!("cargo:rustc-link-search=native={}", base.join(rel).display());
    }
    // Match SDK wifi_sta link set (map shows fhost+macsw; wl80211 overlaps fhost and causes duplicate symbols).
    for lib in [
        "fhost_bl616_default",
        "macsw_bl616",
        "macsw_config_bl616_default",
    ] {
        println!("cargo:rustc-link-lib=static={lib}");
    }

    // Link optional SDK-built bridge lib (preferred robust path).
    if let Ok(dir) = env::var("HASARD_WIFI_BRIDGE_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
        let name = env::var("HASARD_WIFI_BRIDGE_LIB").unwrap_or_else(|_| "hasard_wifi_bridge".into());
        println!("cargo:rustc-link-lib=static={name}");
    } else {
        // Fallback stub bridge (lets Rust side compile/link; no real WiFi).
        let mut bridge = cc::Build::new();
        bridge.file("csrc/hasard_wifi_bridge.c");
        bridge.warnings(false);
        add_riscv_flags(&mut bridge);
        bridge.flag_if_supported("-isystem/usr/lib/picolibc/riscv64-unknown-elf/include");
        bridge.compile("hasard_wifi_bridge");
    }

    // RTOS/port C symbols now provided by hasard-bl61x-rtos-ffi (feature sdk-c).
}

fn sdk_base() -> Option<PathBuf> {
    let base = env::var("BL_SDK_BASE").ok()?;
    let p = PathBuf::from(base);
    if p.is_dir() { Some(p) } else { None }
}

fn add_riscv_flags(build: &mut cc::Build) {
    let target = env::var("TARGET").unwrap_or_default();
    if target.starts_with("riscv32") {
        build.flag("-march=rv32imafc");
        build.flag("-mabi=ilp32f");
        build.flag_if_supported("-mcmodel=medlow");
        build.flag_if_supported("-ffunction-sections");
        build.flag_if_supported("-fdata-sections");
        build.flag_if_supported("-Os");
    }
}

