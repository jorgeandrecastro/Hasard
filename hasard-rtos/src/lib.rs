#![no_std]
//! Native BL61x RTOS (WIP). Not hardware-validated.

pub mod port;
pub mod sched;
pub mod sync;

pub use sched::{sleep_ms, sleep_ticks, spawn, spawn_prio, start, yield_now, Priority, TaskId, current_task_id, task_notify, task_wait_notification, task_init_notification};
pub use sync::Mutex;

/// RTOS configuration.
pub struct Config {
    /// UART base used for debug traces (BL616 UART0 default: 0x2000A000).
    pub trace_uart_base: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self { trace_uart_base: 0x2000_A000 }
    }
}
pub mod rtos_al;

/// Bind a CLIC IRQ line to a handler (for WiFi/MAC blob IRQs). Use with care.
pub fn bind_irq(line: usize, handler: unsafe extern "C" fn(), priority: u8) {
    port::bind_irq(line, handler, priority);
}
pub fn enable_irq(line: usize, en: bool) { port::enable_irq(line, en); }

/// Monotonic tick count (port-defined rate, `port::TICK_HZ`).
pub fn now_ticks() -> u32 { port::ticks() }
/// Monotonic milliseconds (wraps at u32).
pub fn now_ms() -> u32 { port::ticks().wrapping_mul(1000 / port::TICK_HZ) }

#[cfg(feature = "time")]
pub mod time_driver;


