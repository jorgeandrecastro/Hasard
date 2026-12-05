//! PIO driver.
use core::marker::PhantomData;
use core::sync::atomic::Ordering;

use hazard3_hal_internal::Peri;

use crate::interrupt::typelevel::{Binding, Interrupt};

mod batch;
mod common;
mod config;
mod fifo;
mod instance;
mod instr;
mod irq;
mod pin;
mod state_machine;

#[doc(inline)]
pub use pio as program;

pub use batch::PioBatch;
pub use common::{Common, InstanceMemory, LoadError, LoadedProgram};
pub use config::{
    Config, Direction, ExecConfig, FifoJoin, PinConfig, ShiftConfig, ShiftDirection, StatusN, StatusSource,
};
pub use fifo::{FifoInFuture, FifoOutFuture, StateMachineRx, StateMachineTx};
pub use instance::Instance;
#[allow(unused_imports)]
pub(crate) use instance::State;
pub use irq::{InterruptHandler, Irq, IrqFlags, IrqFuture};
pub use pin::{Pin, PioPin};
pub use state_machine::StateMachine;

/// An instance of the PIO driver.
pub struct Pio<'d, PIO: Instance> {
    /// PIO handle.
    pub common: Common<'d, PIO>,
    /// PIO IRQ flags.
    pub irq_flags: IrqFlags<'d, PIO>,
    /// IRQ0 configuration.
    pub irq0: Irq<'d, PIO, 0>,
    /// IRQ1 configuration.
    pub irq1: Irq<'d, PIO, 1>,
    /// IRQ2 configuration.
    pub irq2: Irq<'d, PIO, 2>,
    /// IRQ3 configuration.
    pub irq3: Irq<'d, PIO, 3>,
    /// State machine 0 handle.
    pub sm0: StateMachine<'d, PIO, 0>,
    /// State machine 1 handle.
    pub sm1: StateMachine<'d, PIO, 1>,
    /// State machine 2 handle.
    pub sm2: StateMachine<'d, PIO, 2>,
    /// State machine 3 handle.
    pub sm3: StateMachine<'d, PIO, 3>,
    _pio: PhantomData<&'d mut PIO>,
}

impl<'d, PIO: Instance> Pio<'d, PIO> {
    /// Create a new instance of a PIO peripheral.
    pub fn new(_pio: Peri<'d, PIO>, _irq: impl Binding<PIO::Interrupt, InterruptHandler<PIO>>) -> Self {
        PIO::state().users.store(instance::PIO_USERS, Ordering::Release);
        PIO::state().used_pins.store(0, Ordering::Release);
        PIO::Interrupt::unpend();

        unsafe { PIO::Interrupt::enable() };
        Self {
            common: Common::new(),
            irq_flags: IrqFlags::new(),
            irq0: Irq::new(),
            irq1: Irq::new(),
            irq2: Irq::new(),
            irq3: Irq::new(),
            sm0: StateMachine::new(),
            sm1: StateMachine::new(),
            sm2: StateMachine::new(),
            sm3: StateMachine::new(),
            _pio: PhantomData,
        }
    }

    /// Get the PIO register block.
    #[cfg(feature = "unstable-pac")]
    pub fn regs(&self) -> &hazard3_rp_pac::pio::Pio {
        PIO::PIO
    }
}
