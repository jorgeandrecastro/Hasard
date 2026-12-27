fn main() {
    // No runtime/device.x is shipped (see README.md): generation uses an
    // interrupt-stripped SVD copy, the IRQ/FIQ numbers live in the
    // committed SVD and in src/memory_map.rs. This build script only
    // keeps the crate layout aligned with the other Hasard PACs and
    // reserves the hook for a future runtime port.
    println!("cargo:rerun-if-changed=build.rs");
}
