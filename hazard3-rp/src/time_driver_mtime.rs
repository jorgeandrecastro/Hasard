//! Timer driver based on the RISC-V machine timer (`MTIME` / `MTIMECMP`).
//!
//! Alternative to the default `TIMER0` based driver (feature `time-driver`).
//! It leaves `TIMER0` and its IRQs free for the application.
//! Enabled with the `time-driver-mtime` feature. Experimental: use it from a single core.

/// safety: must be called exactly once at bootup, after `clocks::init`
/// (which starts the 1 µs RISC-V tick generator).
pub unsafe fn init() {
    // `MTIME` counts at 1 MHz (tick generator), which matches the 1 MHz embassy tick rate.
    hazard3_time::driver_riscv::init(1_000_000, false);
}

// The machine timer interrupt (`mcause` = 7) is not an external interrupt: the trap handler
// in `arch` must jump to this symbol.
#[cfg(feature = "riscv")]
#[unsafe(no_mangle)]
extern "C" fn MachineTimer() {
    unsafe { hazard3_time::driver_riscv::on_interrupt() };
}
