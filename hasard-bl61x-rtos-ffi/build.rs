use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=BL_SDK_BASE");
    println!("cargo:rerun-if-env-changed=HASARD_WIFI_SDK_C");
    let sdk_c = env::var_os("CARGO_FEATURE_SDK_C").is_some() || env::var("HASARD_WIFI_SDK_C").ok().as_deref() == Some("1");
    if !sdk_c { return; }
    let Some(base) = env::var("BL_SDK_BASE").ok().map(PathBuf::from).filter(|p| p.is_dir()) else { return; };
    let target = env::var("TARGET").unwrap_or_default();
    if !target.starts_with("riscv32") { return; }

    let mut b = cc::Build::new();
    b.flag("-march=rv32imafc");
    b.flag("-mabi=ilp32f");
    b.flag_if_supported("-mcmodel=medlow");
    b.flag_if_supported("-ffunction-sections");
    b.flag_if_supported("-fdata-sections");
    b.flag_if_supported("-Os");
    b.warnings(false);
    b.define("BL616", None);
    b.define("CONFIG_FREERTOS", None);
    b.define("CFG_FREERTOS", None);

    let freertos = base.join("components/os/freertos");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let cfg = manifest.join("csrc/include/FreeRTOSConfig.h");
    b.include(manifest.join("csrc/include"));
    b.include(freertos.join("include"));
    b.include(freertos.join("portable/GCC/RISC-V/common"));
    b.include(freertos.join("portable/GCC/RISC-V/common/chip_specific_extensions/RV32I_CLINT_no_extensions"));
    b.include(base.join("components/utils/include"));
    b.include(base.join("drivers/lhal/include"));
    b.include(base.join("drivers/soc/bl616/std/include"));
    b.include(base.join("drivers/soc/bl616/std/include/hardware"));
    b.include(base.join("drivers/soc/bl616/std/include/hardware/bl616"));
    b.include(base.join("components/wireless/wifi6/include"));
    b.include(base.join("components/wireless/wifi6/macsw_os_adapter/include"));
    b.include(base.join("components/wireless/wl80211/include"));
    b.include(base.join("components/wireless/macsw/include"));
    b.include(base.join("components/wireless/macsw/inc"));
    b.flag(&format!("-include{}", cfg.display()));
    b.flag_if_supported("-isystem/usr/lib/picolibc/riscv64-unknown-elf/include");
    b.define("portasmHANDLE_INTERRUPT", "interrupt_entry");
    b.define("default_interrupt_handler", "freertos_risc_v_trap_handler");
    b.define("configMTIME_BASE_ADDRESS", Some("0xE000BFF8UL"));
    b.define("configMTIMECMP_BASE_ADDRESS", Some("0xE0004000UL"));

    for s in ["tasks.c", "queue.c", "list.c"] {
        let p = freertos.join(s);
        if p.exists() { b.file(p); }
    }
    let heap = freertos.join("portable/MemMang/heap_4.c");
    if heap.exists() { b.file(heap); }
    for f in ["csrc/port.c", "csrc/portASM.S", "csrc/rtos_al.c", "csrc/freertos_support.c", "csrc/freertos_irq_stack.S", "csrc/irq_dispatch.c"] {
        b.file(manifest.join(f));
        println!("cargo:rerun-if-changed={f}");
    }
    b.compile("hasard_bl61x_rtos_ffi");
}
