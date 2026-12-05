use crate::RegExt;
use pio::{InstructionOperands, SetDestination};

use super::instance::{on_pio_drop, pin_offset};
use super::{Config, Direction, FifoJoin, Instance, Pin, ShiftDirection, StateMachineRx, StateMachineTx, StatusSource};
use crate::gpio::Level;
use crate::pac;

/// A type representing a single PIO state machine.
pub struct StateMachine<'d, PIO: Instance, const SM: usize> {
    rx: StateMachineRx<'d, PIO, SM>,
    tx: StateMachineTx<'d, PIO, SM>,
}

impl<'d, PIO: Instance, const SM: usize> Drop for StateMachine<'d, PIO, SM> {
    fn drop(&mut self) {
        PIO::PIO.ctrl().write_clear(|w| w.set_sm_enable(1 << SM));
        on_pio_drop::<PIO>();
    }
}

impl<'d, PIO: Instance + 'd, const SM: usize> StateMachine<'d, PIO, SM> {
    pub(super) const fn new() -> Self {
        Self {
            rx: StateMachineRx::new(),
            tx: StateMachineTx::new(),
        }
    }

    // ------------------------------------------------------------------
    // Configuration
    // ------------------------------------------------------------------

    /// Set the config for a given PIO state machine.
    pub fn set_config(&mut self, config: &Config<'d, PIO>) {
        config.validate();
        Self::apply_shiftctrl(config);
        Self::apply_pinctrl(config);
        Self::apply_execctrl(config);

        if let Some(origin) = config.origin {
            unsafe { self.exec_jmp(origin) }
        }
    }

    fn apply_shiftctrl(config: &Config<'d, PIO>) {
        let sm = Self::this_sm();
        sm.clkdiv().write(|w| w.0 = config.clock_divider_x256 << 8);
        sm.shiftctrl().write(|w| {
            w.set_fjoin_rx(config.fifo_join == FifoJoin::RxOnly);
            w.set_fjoin_tx(config.fifo_join == FifoJoin::TxOnly);
            w.set_pull_thresh(config.shift_out.threshold);
            w.set_push_thresh(config.shift_in.threshold);
            w.set_out_shiftdir(config.shift_out.direction == ShiftDirection::Right);
            w.set_in_shiftdir(config.shift_in.direction == ShiftDirection::Right);
            w.set_autopull(config.shift_out.auto_fill);
            w.set_autopush(config.shift_in.auto_fill);
            w.set_fjoin_rx_get(config.fifo_join == FifoJoin::RxAsControl || config.fifo_join == FifoJoin::PioScratch);
            w.set_fjoin_rx_put(config.fifo_join == FifoJoin::RxAsStatus || config.fifo_join == FifoJoin::PioScratch);
            w.set_in_count(config.in_count);
        });
    }

    /// Writes PINCTRL, and establishes / updates GPIOBASE.
    fn apply_pinctrl(config: &Config<'d, PIO>) {
        let sm = Self::this_sm();
        let pins = &config.pins;
        let gpio_base_latched = PIO::PIO.gpiobase().read().gpiobase();

        let mut low_ok = true;
        let mut high_ok = true;

        let ranges = [
            pins.in_base..pins.in_base + config.in_count,
            pins.sideset_base..pins.sideset_base + pins.sideset_count,
            pins.set_base..pins.set_base + pins.set_count,
            pins.out_base..pins.out_base + pins.out_count,
        ];
        for range in ranges {
            for pin in range {
                low_ok &= pin < 32;
                high_ok &= pin >= 16;
            }
        }

        let mut bypass = config.input_sync_bypass_mask;
        while bypass != 0 {
            let pin = bypass.trailing_zeros() as u8;
            low_ok &= pin < 32;
            high_ok &= pin >= 16;
            bypass &= bypass - 1;
        }

        if let Some(jmp_pin) = config.exec.jmp_pin {
            low_ok &= jmp_pin < 32;
            high_ok &= jmp_pin >= 16;
        }

        if (!low_ok && !high_ok) || (!high_ok && gpio_base_latched) {
            let last = |base: u8, count: u8| (base + count).saturating_sub(1);
            panic!(
                "All pins must either be <32 or >=16, in:{:?}-{:?}, side:{:?}-{:?}, set:{:?}-{:?}, out:{:?}-{:?}, bypass:{:#x}",
                pins.in_base,
                last(pins.in_base, config.in_count),
                pins.sideset_base,
                last(pins.sideset_base, pins.sideset_count),
                pins.set_base,
                last(pins.set_base, pins.set_count),
                pins.out_base,
                last(pins.out_base, pins.out_count),
                config.input_sync_bypass_mask,
            )
        }
        let shift = if low_ok && !gpio_base_latched { 0 } else { 16 };

        if !gpio_base_latched && shift == 16 {
            // GPIOBASE set for the first time, update all other SMs
            for i in 0..4 {
                if i != SM {
                    PIO::PIO.sm(i).pinctrl().modify(|w| {
                        w.set_in_base(w.in_base().saturating_sub(shift));
                        w.set_sideset_base(w.sideset_base().saturating_sub(shift));
                        w.set_set_base(w.set_base().saturating_sub(shift));
                        w.set_out_base(w.out_base().saturating_sub(shift));
                    });
                }
            }
        }

        debug!(
            "Configuring pinctrl in_base={}, out_base={}, shift={}",
            pins.in_base, pins.out_base, shift,
        );
        sm.pinctrl().write(|w| {
            w.set_sideset_count(pins.sideset_count);
            w.set_set_count(pins.set_count);
            w.set_out_count(pins.out_count);
            w.set_in_base(pins.in_base.saturating_sub(shift));
            w.set_sideset_base(pins.sideset_base.saturating_sub(shift));
            w.set_set_base(pins.set_base.saturating_sub(shift));
            w.set_out_base(pins.out_base.saturating_sub(shift));
        });

        PIO::PIO.gpiobase().write(|w| w.set_gpiobase(shift == 16));

        if config.input_sync_bypass_mask != 0 {
            PIO::PIO
                .input_sync_bypass()
                .write_set(|w| *w = (config.input_sync_bypass_mask >> shift) as u32);
        }
    }

    fn apply_execctrl(config: &Config<'d, PIO>) {
        Self::this_sm().execctrl().write(|w| {
            w.set_side_en(config.exec.side_en);
            w.set_side_pindir(config.exec.side_pindir);
            w.set_jmp_pin(config.exec.jmp_pin.unwrap_or_default().saturating_sub(Self::pin_base()));
            w.set_out_en_sel(config.out_en_sel);
            w.set_inline_out_en(config.inline_out_en);
            w.set_out_sticky(config.out_sticky);
            w.set_wrap_top(config.exec.wrap_top);
            w.set_wrap_bottom(config.exec.wrap_bottom);
            w.set_status_sel(match config.status_sel {
                StatusSource::TxFifoLevel => pac::pio::vals::ExecctrlStatusSel::Txlevel,
                StatusSource::RxFifoLevel => pac::pio::vals::ExecctrlStatusSel::Rxlevel,
                StatusSource::Irq => pac::pio::vals::ExecctrlStatusSel::Irq,
            });
            #[allow(clippy::useless_conversion)]
            w.set_status_n(config.status_n.into());
        });
    }

    // ------------------------------------------------------------------
    // Accessors
    // ------------------------------------------------------------------

    /// Get pointer to rx fifo
    pub fn rx_fifo_ptr(&self) -> *mut u32 {
        PIO::PIO.rxf(SM).as_ptr()
    }

    /// Get pointer to tx fifo
    pub fn tx_fifo_ptr(&self) -> *mut u32 {
        PIO::PIO.txf(SM).as_ptr()
    }

    /// Get dma Treq of rx fifo
    pub fn rx_treq(&self) -> crate::pac::dma::vals::TreqSel {
        self.rx.dreq()
    }

    /// Get dma Treq of tx fifo
    pub fn tx_treq(&self) -> crate::pac::dma::vals::TreqSel {
        self.tx.dreq()
    }

    /// Read current instruction address for this state machine
    pub fn get_addr(&self) -> u8 {
        Self::this_sm().addr().read().addr()
    }

    /// Read TX FIFO threshold for this state machine.
    pub fn get_tx_threshold(&self) -> u8 {
        Self::this_sm().shiftctrl().read().pull_thresh()
    }

    /// Set/change the TX FIFO threshold for this state machine.
    pub fn set_tx_threshold(&mut self, threshold: u8) {
        assert!(threshold <= 32);
        Self::this_sm().shiftctrl().modify(|w| {
            w.set_pull_thresh(threshold);
        });
    }

    /// Read RX FIFO threshold for this state machine.
    pub fn get_rx_threshold(&self) -> u8 {
        Self::this_sm().shiftctrl().read().push_thresh()
    }

    /// Set/change the RX FIFO threshold for this state machine.
    pub fn set_rx_threshold(&mut self, threshold: u8) {
        assert!(threshold <= 32);
        Self::this_sm().shiftctrl().modify(|w| {
            w.set_push_thresh(threshold);
        });
    }

    /// Set/change both TX and RX FIFO thresholds for this state machine.
    pub fn set_thresholds(&mut self, threshold: u8) {
        assert!(threshold <= 32);
        Self::this_sm().shiftctrl().modify(|w| {
            w.set_push_thresh(threshold);
            w.set_pull_thresh(threshold);
        });
    }

    /// Set the clock divider for this state machine.
    ///
    /// The divider is a fixed-point number with 16 integer bits and 8 fractional bits,
    /// see [`Config::clock_divider_x256`].
    pub fn set_clock_divider_x256(&mut self, clock_divider: u32) {
        Self::this_sm().clkdiv().write(|w| w.0 = clock_divider << 8);
    }

    #[inline(always)]
    pub(super) fn this_sm() -> crate::pac::pio::StateMachine {
        PIO::PIO.sm(SM)
    }

    // ------------------------------------------------------------------
    // Run control
    // ------------------------------------------------------------------

    /// Restart this state machine.
    pub fn restart(&mut self) {
        let mask = 1u8 << SM;
        PIO::PIO.ctrl().write_set(|w| w.set_sm_restart(mask));
    }

    /// Enable state machine.
    pub fn set_enable(&mut self, enable: bool) {
        let mask = 1u8 << SM;
        if enable {
            PIO::PIO.ctrl().write_set(|w| w.set_sm_enable(mask));
        } else {
            PIO::PIO.ctrl().write_clear(|w| w.set_sm_enable(mask));
        }
    }

    /// Check if state machine is enabled.
    pub fn is_enabled(&self) -> bool {
        PIO::PIO.ctrl().read().sm_enable() & (1u8 << SM) != 0
    }

    /// Restart a state machine's clock divider from an initial phase of 0.
    pub fn clkdiv_restart(&mut self) {
        let mask = 1u8 << SM;
        PIO::PIO.ctrl().write_set(|w| w.set_clkdiv_restart(mask));
    }

    pub(super) fn with_paused(&mut self, f: impl FnOnce(&mut Self)) {
        let enabled = self.is_enabled();
        self.set_enable(false);
        let pincfg = Self::this_sm().pinctrl().read();
        let execcfg = Self::this_sm().execctrl().read();
        Self::this_sm().execctrl().write_clear(|w| w.set_out_sticky(true));
        f(self);
        Self::this_sm().pinctrl().write_value(pincfg);
        Self::this_sm().execctrl().write_value(execcfg);
        self.set_enable(enabled);
    }

    pub(super) fn pin_base() -> u8 {
        if PIO::PIO.gpiobase().read().gpiobase() { 16 } else { 0 }
    }

    /// Pin number relative to GPIOBASE; panics if the pin is outside the window chosen by `set_config`.
    pub(super) fn pin_offset(pin: &Pin<'d, PIO>) -> u8 {
        pin_offset::<PIO>(pin.pin())
    }

    /// Sets pin directions. This pauses the current state machine to run `SET` commands
    /// and temporarily unsets the `OUT_STICKY` bit.
    pub fn set_pin_dirs(&mut self, dir: Direction, pins: &[&Pin<'d, PIO>]) {
        self.with_paused(|sm| {
            for pin in pins {
                Self::this_sm().pinctrl().write(|w| {
                    w.set_set_base(Self::pin_offset(pin));
                    w.set_set_count(1);
                });
                // SET PINDIRS, (dir)
                let instr = InstructionOperands::SET {
                    destination: SetDestination::PINDIRS,
                    data: dir as u8,
                }
                .encode();
                unsafe { sm.exec_instr(instr) };
            }
        });
    }

    /// Sets pin output values. This pauses the current state machine to run
    /// `SET` commands and temporarily unsets the `OUT_STICKY` bit.
    pub fn set_pins(&mut self, level: Level, pins: &[&Pin<'d, PIO>]) {
        self.with_paused(|sm| {
            for pin in pins {
                Self::this_sm().pinctrl().write(|w| {
                    w.set_set_base(Self::pin_offset(pin));
                    w.set_set_count(1);
                });
                // SET PINS, (level)
                let instr = InstructionOperands::SET {
                    destination: SetDestination::PINS,
                    data: level as u8,
                }
                .encode();
                unsafe { sm.exec_instr(instr) };
            }
        });
    }

    /// Flush FIFOs for state machine.
    pub fn clear_fifos(&mut self) {
        // Toggle FJOIN_RX to flush FIFOs
        let shiftctrl = Self::this_sm().shiftctrl();
        shiftctrl.modify(|w| {
            w.set_fjoin_rx(!w.fjoin_rx());
        });
        shiftctrl.modify(|w| {
            w.set_fjoin_rx(!w.fjoin_rx());
        });
    }

    /// Instruct state machine to execute a given instructions
    ///
    /// # Safety
    ///
    /// The state machine must be in a state where executing an arbitrary instruction does not
    /// crash it.
    pub unsafe fn exec_instr(&mut self, instr: u16) {
        Self::this_sm().instr().write(|w| w.set_instr(instr));
    }

    /// Return a read handle for reading state machine outputs.
    pub fn rx(&mut self) -> &mut StateMachineRx<'d, PIO, SM> {
        &mut self.rx
    }

    /// Return a handle for writing to inputs.
    pub fn tx(&mut self) -> &mut StateMachineTx<'d, PIO, SM> {
        &mut self.tx
    }

    /// Return both read and write handles for the state machine.
    pub fn rx_tx(&mut self) -> (&mut StateMachineRx<'d, PIO, SM>, &mut StateMachineTx<'d, PIO, SM>) {
        (&mut self.rx, &mut self.tx)
    }

    /// Return the contents of the nth entry of the RX FIFO
    /// (should be used only when the FIFO config is set to [`FifoJoin::RxAsStatus`])
    pub fn get_rxf_entry(&self, n: usize) -> u32 {
        PIO::PIO.rxf_putget(SM).putget(n).read()
    }

    /// Set the contents of the nth entry of the RX FIFO
    /// (should be used only when the FIFO config is set to [`FifoJoin::RxAsControl`])
    pub fn set_rxf_entry(&self, n: usize, val: u32) {
        PIO::PIO.rxf_putget(SM).putget(n).write_value(val)
    }
}
