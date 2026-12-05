use core::marker::PhantomData;

use super::{Instance, StateMachine};

/// Represents multiple state machines in a single type.
pub struct PioBatch<'a, PIO: Instance> {
    clkdiv_restart: u8,
    sm_restart: u8,
    sm_enable_mask: u8,
    sm_enable: u8,
    _pio: PhantomData<&'a PIO>,
}

impl<'a, PIO: Instance> Default for PioBatch<'a, PIO> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, PIO: Instance> PioBatch<'a, PIO> {
    /// Create nop PioBatch object
    pub fn new() -> Self {
        Self {
            clkdiv_restart: 0,
            sm_restart: 0,
            sm_enable_mask: 0,
            sm_enable: 0,
            _pio: PhantomData,
        }
    }

    /// Restart a state machine's clock divider from an initial phase of 0.
    pub fn restart<const SM: usize>(&mut self, _sm: &mut StateMachine<'a, PIO, SM>) {
        self.clkdiv_restart |= 1 << SM;
    }

    /// Restart a state machine (clears its internal state, see `CTRL.SM_RESTART`).
    pub fn restart_sm<const SM: usize>(&mut self, _sm: &mut StateMachine<'a, PIO, SM>) {
        self.sm_restart |= 1 << SM;
    }

    /// Enable a specific state machine.
    pub fn set_enable<const SM: usize>(&mut self, _sm: &mut StateMachine<'a, PIO, SM>, enable: bool) {
        self.sm_enable_mask |= 1 << SM;
        self.sm_enable = (self.sm_enable & !(1 << SM)) | ((enable as u8) << SM);
    }

    /// Apply changes to state machines in a batch, then reset the batch.
    pub fn execute(&mut self) {
        PIO::PIO.ctrl().modify(|w| {
            w.set_clkdiv_restart(self.clkdiv_restart);
            w.set_sm_restart(self.sm_restart);
            w.set_sm_enable((w.sm_enable() & !self.sm_enable_mask) | self.sm_enable);
        });
        *self = Self::new();
    }
}
