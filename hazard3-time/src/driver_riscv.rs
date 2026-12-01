//! # Embassy time driver for the Hazard3 RISC-V machine timer
//!
//! Uses the 64-bit `MTIME` / `MTIMECMP` pair of the RP2350 SIO block.
//! Because the counter is 64 bits wide, there is no overflow/period handling,
//! no critical section in [`now`](hazard3_time_driver::Driver::now) and a single
//! compare register is enough for the alarm.
//!
//! ## Usage
//!
//! ```ignore
//! // 1. Make sure the 1 µs tick generator of the RP2350 is running, then:
//! hazard3_time::driver_riscv::init(1_000_000, false);
//!
//! // 2. Route the machine timer interrupt to the driver:
//! #[unsafe(no_mangle)]
//! extern "C" fn MachineTimer() {
//!     unsafe { hazard3_time::driver_riscv::on_interrupt() };
//! }
//! ```
//!
//! `mstatus.MIE` (global interrupt enable) is left to the executor / the application.
//!
//! The register addresses below follow the RP2350 datasheet (SIO, `MTIME_CTRL`,
//! `MTIME`, `MTIMEH`, `MTIMECMP`, `MTIMECMPH`). Double check them against your datasheet revision.
#![deny(missing_docs)]

use core::cell::RefCell;
use core::sync::atomic::{AtomicU32, Ordering};

use critical_section::{CriticalSection, Mutex};
use hazard3_time_driver::{Driver, TICK_HZ, time_driver_impl};
use hazard3_time_queue_utils::Queue;

const SIO_BASE: usize = 0xd000_0000;
const MTIME_CTRL: usize = SIO_BASE + 0x1a4;
const MTIME_LO: usize = SIO_BASE + 0x1b0;
const MTIME_HI: usize = SIO_BASE + 0x1b4;
const MTIMECMP_LO: usize = SIO_BASE + 0x1b8;
const MTIMECMP_HI: usize = SIO_BASE + 0x1bc;

const CTRL_EN: u32 = 1 << 0;
const CTRL_FULLSPEED: u32 = 1 << 1;

/// `mie.MTIE` (machine timer interrupt enable).
#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
const MIE_MTIE: usize = 1 << 7;

/// MTIME ticks per embassy tick. Zero until the driver is initialized.
static DIV: AtomicU32 = AtomicU32::new(0);

time_driver_impl!(
    static TIME_DRIVER: RiscvDriver = RiscvDriver {
        queue: Mutex::new(RefCell::new(Queue::new())),
});

#[inline(always)]
fn read(addr: usize) -> u32 {
    unsafe { (addr as *const u32).read_volatile() }
}

#[inline(always)]
fn write(addr: usize, value: u32) {
    unsafe { (addr as *mut u32).write_volatile(value) }
}

/// Glitch-free 64-bit read of `MTIME` on RV32.
#[inline]
fn mtime() -> u64 {
    loop {
        let hi = read(MTIME_HI);
        let lo = read(MTIME_LO);
        if read(MTIME_HI) == hi {
            return ((hi as u64) << 32) | lo as u64;
        }
    }
}

/// Glitch-free 64-bit write of `MTIMECMP` on RV32 (RISC-V privileged spec, 3.2.1).
#[inline]
fn write_mtimecmp(value: u64) {
    write(MTIMECMP_HI, u32::MAX);
    write(MTIMECMP_LO, value as u32);
    write(MTIMECMP_HI, (value >> 32) as u32);
}

#[inline]
fn enable_mtimer_irq() {
    #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
    unsafe {
        core::arch::asm!("csrs mie, {0}", in(reg) MIE_MTIE, options(nomem, nostack));
    }
}

/// Initialize the driver.
///
/// * `mtime_hz`: frequency at which `MTIME` counts. It must be a multiple of [`TICK_HZ`].
///   With `fullspeed == false` this is the SIO tick (usually 1 MHz), with `fullspeed == true`
///   it is `clk_sys`.
/// * `fullspeed`: count at `clk_sys` instead of the tick generator.
///
/// This also enables the machine timer interrupt (`mie.MTIE`).
pub fn init(mtime_hz: u32, fullspeed: bool) {
    let tick_hz = TICK_HZ as u32;
    assert!(
        mtime_hz >= tick_hz && mtime_hz % tick_hz == 0,
        "mtime_hz must be a multiple of TICK_HZ"
    );
    assert!(DIV.load(Ordering::Acquire) == 0, "time driver already initialized");

    write_mtimecmp(u64::MAX);

    let mut ctrl = read(MTIME_CTRL) | CTRL_EN;
    if fullspeed {
        ctrl |= CTRL_FULLSPEED;
    } else {
        ctrl &= !CTRL_FULLSPEED;
    }
    write(MTIME_CTRL, ctrl);

    DIV.store(mtime_hz / tick_hz, Ordering::Release);
    enable_mtimer_irq();
}

/// Should be called from the machine timer interrupt handler.
///
/// # Safety
///
/// Must only be called from the `MachineTimer` interrupt.
pub unsafe fn on_interrupt() {
    unsafe { TIME_DRIVER.on_interrupt() }
}

/// Embassy time driver backed by the RISC-V machine timer.
pub struct RiscvDriver {
    queue: Mutex<RefCell<Queue>>,
}

impl core::fmt::Debug for RiscvDriver {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RiscvDriver").field("queue", &self.queue).finish()
    }
}

impl RiscvDriver {
    /// See [`on_interrupt`].
    ///
    /// # Safety
    ///
    /// Must only be called from the `MachineTimer` interrupt.
    pub unsafe fn on_interrupt(&self) {
        // MTIP is level-triggered: it stays pending until MTIMECMP is moved forward,
        // which `reprogram` does (or parks it at u64::MAX when the queue is empty).
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();
            self.reprogram(cs, &mut queue);
        });
    }

    fn reprogram(&self, cs: CriticalSection, queue: &mut Queue) {
        let mut next = queue.next_expiration(self.now());
        while !self.set_alarm(cs, next) {
            next = queue.next_expiration(self.now());
        }
    }

    /// Returns `false` if `timestamp` is already in the past.
    fn set_alarm(&self, _cs: CriticalSection, timestamp: u64) -> bool {
        let div = DIV.load(Ordering::Relaxed) as u64;
        assert!(div != 0, "time driver not initialized");

        if timestamp == u64::MAX {
            // No alarm pending: park the comparator.
            write_mtimecmp(u64::MAX);
            return true;
        }
        if timestamp <= self.now() {
            return false;
        }
        // If MTIME already passed the compare value by the time it is written,
        // MTIP is asserted right away, so no alarm can be missed.
        write_mtimecmp(timestamp.saturating_mul(div));
        true
    }
}

impl Driver for RiscvDriver {
    #[inline]
    fn now(&self) -> u64 {
        match DIV.load(Ordering::Relaxed) {
            0 => 0,
            // Avoid a (slow, software) 64-bit division on RV32 in the common 1:1 case.
            1 => mtime(),
            div => mtime() / div as u64,
        }
    }

    fn schedule_wake(&self, at: u64, waker: &core::task::Waker) {
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();
            if queue.schedule_wake(at, waker) {
                self.reprogram(cs, &mut queue);
            }
        })
    }
}