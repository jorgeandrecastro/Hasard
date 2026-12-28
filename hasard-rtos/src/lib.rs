#![no_std]
//! Native BL61x RTOS (WIP). Not hardware-validated.

pub mod port;
pub mod sched;

pub use sched::{sleep_ms, sleep_ticks, spawn, spawn_prio, start, yield_now, Priority, TaskId};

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
