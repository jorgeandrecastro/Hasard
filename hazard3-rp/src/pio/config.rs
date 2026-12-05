use core::marker::PhantomData;

use super::common::LoadedProgram;
use super::pin::assert_consecutive;
use super::{Instance, Pin};

/// FIFO config.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum FifoJoin {
    /// Both TX and RX fifo is enabled
    #[default]
    Duplex,
    /// Rx fifo twice as deep. TX fifo disabled
    RxOnly,
    /// Tx fifo twice as deep. RX fifo disabled
    TxOnly,
    /// Enable random writes (`FJOIN_RX_PUT`) from the state machine (through ISR),
    /// and random reads from the system (using [`StateMachine::get_rxf_entry`](super::StateMachine::get_rxf_entry)).
    RxAsStatus,
    /// Enable random reads (`FJOIN_RX_GET`) from the state machine (through OSR),
    /// and random writes from the system (using [`StateMachine::set_rxf_entry`](super::StateMachine::set_rxf_entry)).
    RxAsControl,
    /// FJOIN_RX_PUT | FJOIN_RX_GET: RX can be used as a scratch register,
    /// not accessible from the CPU
    PioScratch,
}

/// Shift direction.
#[allow(missing_docs)]
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum ShiftDirection {
    #[default]
    Right = 1,
    Left = 0,
}

/// Pin direction.
#[allow(missing_docs)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Direction {
    In = 0,
    Out = 1,
}

/// Which fifo level to use in status check.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum StatusSource {
    #[default]
    /// All-ones if TX FIFO level < N, otherwise all-zeroes.
    TxFifoLevel = 0,
    /// All-ones if RX FIFO level < N, otherwise all-zeroes.
    RxFifoLevel = 1,
    /// All-ones if the indexed IRQ flag is raised, otherwise all-zeroes
    Irq = 2,
}

/// Comparison level or IRQ index for the MOV x, STATUS instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum StatusN {
    /// IRQ flag in this PIO block
    This(u8),
    /// IRQ flag in the next lower PIO block
    Lower(u8),
    /// IRQ flag in the next higher PIO block
    Higher(u8),
}

impl Default for StatusN {
    fn default() -> Self {
        Self::This(0)
    }
}

impl From<StatusN> for crate::pac::pio::vals::ExecctrlStatusN {
    fn from(s: StatusN) -> Self {
        let x = match s {
            StatusN::This(n) => n,
            StatusN::Lower(n) => n + 0x08,
            StatusN::Higher(n) => n + 0x10,
        };
        crate::pac::pio::vals::ExecctrlStatusN::from_bits(x)
    }
}

/// PIO Execution config.
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub struct ExecConfig {
    /// If true, the MSB of the Delay/Side-set instruction field is used as side-set enable, rather than a side-set data bit.
    pub side_en: bool,
    /// If true, side-set data is asserted to pin directions, instead of pin values.
    pub side_pindir: bool,
    /// Pin to trigger jump.
    pub jmp_pin: Option<u8>,
    /// After reaching this address, execution is wrapped to wrap_bottom.
    pub wrap_top: u8,
    /// After reaching wrap_top, execution is wrapped to this address.
    pub wrap_bottom: u8,
}

/// PIO shift register config for input or output.
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ShiftConfig {
    /// Number of bits shifted out of OSR before autopull.
    pub threshold: u8,
    /// Shift direction.
    pub direction: ShiftDirection,
    /// For output: Pull automatically output shift register is emptied.
    /// For input: Push automatically when the input shift register is filled.
    pub auto_fill: bool,
}

/// PIO pin config.
#[derive(Clone, Copy, Default, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PinConfig {
    /// The number of MSBs of the Delay/Side-set instruction field which are used for side-set.
    pub sideset_count: u8,
    /// The number of pins asserted by a SET. In the range 0 to 5 inclusive.
    pub set_count: u8,
    /// The number of pins asserted by an OUT PINS, OUT PINDIRS or MOV PINS instruction. In the range 0 to 32 inclusive.
    pub out_count: u8,
    /// The pin which is mapped to the least-significant bit of a state machine's IN data bus.
    pub in_base: u8,
    /// The lowest-numbered pin that will be affected by a side-set operation.
    pub sideset_base: u8,
    /// The lowest-numbered pin that will be affected by a SET PINS or SET PINDIRS instruction.
    pub set_base: u8,
    /// The lowest-numbered pin that will be affected by an OUT PINS, OUT PINDIRS or MOV PINS instruction.
    pub out_base: u8,
}

/// PIO config.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config<'d, PIO: Instance> {
    /// Clock divider for state machines, as a fixed-point number with 16 integer bits
    /// and 8 fractional bits (the divider multiplied by 256). For example, `256` divides
    /// by 1, `640` divides by 2.5. Must be between `1 << 8` and `65536 << 8` inclusive.
    pub clock_divider_x256: u32,
    /// Which data bit to use for inline OUT enable.
    pub out_en_sel: u8,
    /// Use a bit of OUT data as an auxiliary write enable When used in conjunction with OUT_STICKY.
    pub inline_out_en: bool,
    /// Continuously assert the most recent OUT/SET to the pins.
    pub out_sticky: bool,
    /// Which source to use for checking status.
    pub status_sel: StatusSource,
    /// Status comparison level.
    pub status_n: StatusN,
    pub(super) exec: ExecConfig,
    pub(super) origin: Option<u8>,
    /// Configure FIFO allocation.
    pub fifo_join: FifoJoin,
    /// Input shifting config.
    pub shift_in: ShiftConfig,
    /// Output shifting config.
    pub shift_out: ShiftConfig,
    // PINCTRL
    pub(super) pins: PinConfig,
    pub(super) in_count: u8,
    pub(super) input_sync_bypass_mask: u64,
    _pio: PhantomData<&'d mut PIO>,
}

impl<'d, PIO: Instance> Default for Config<'d, PIO> {
    fn default() -> Self {
        Self {
            clock_divider_x256: 1 << 8,
            out_en_sel: Default::default(),
            inline_out_en: Default::default(),
            out_sticky: Default::default(),
            status_sel: Default::default(),
            status_n: Default::default(),
            exec: Default::default(),
            origin: Default::default(),
            fifo_join: Default::default(),
            shift_in: Default::default(),
            shift_out: Default::default(),
            pins: Default::default(),
            in_count: Default::default(),
            input_sync_bypass_mask: Default::default(),
            _pio: Default::default(),
        }
    }
}

impl<'d, PIO: Instance> Config<'d, PIO> {
    /// Get execution configuration.
    pub fn get_exec(&self) -> ExecConfig {
        self.exec
    }

    /// Update execution configuration.
    ///
    /// # Safety
    ///
    /// The caller must ensure the new execution configuration is valid for the state machine.
    pub unsafe fn set_exec(&mut self, e: ExecConfig) {
        self.exec = e;
    }

    /// Get pin configuration.
    pub fn get_pins(&self) -> PinConfig {
        self.pins
    }

    /// Update pin configuration.
    ///
    /// # Safety
    ///
    /// The caller must ensure the new pin configuration is valid for the state machine.
    pub unsafe fn set_pins(&mut self, p: PinConfig) {
        self.pins = p;
    }

    /// Configures this state machine to use the given program, including jumping to the origin
    /// of the program. The state machine is not started.
    ///
    /// `side_set` sets the range of pins affected by side-sets. The range must be consecutive.
    /// Sideset pins must configured as outputs using [`StateMachine::set_pin_dirs`](super::StateMachine::set_pin_dirs) to be
    /// effective.
    pub fn use_program(&mut self, prog: &LoadedProgram<'d, PIO>, side_set: &[&Pin<'d, PIO>]) {
        assert!((prog.side_set.bits() - prog.side_set.optional() as u8) as usize == side_set.len());
        assert_consecutive(side_set);
        self.exec.side_en = prog.side_set.optional();
        self.exec.side_pindir = prog.side_set.pindirs();
        self.exec.wrap_bottom = prog.wrap.target;
        self.exec.wrap_top = prog.wrap.source;
        self.pins.sideset_count = prog.side_set.bits();
        self.pins.sideset_base = side_set.first().map_or(0, |p| p.pin());
        self.origin = Some(prog.origin);
    }

    /// Set pin used to signal jump.
    pub fn set_jmp_pin(&mut self, pin: &Pin<'d, PIO>) {
        self.exec.jmp_pin = Some(pin.pin());
    }

    /// Sets the range of pins affected by SET instructions. The range must be consecutive.
    /// Set pins must configured as outputs using [`StateMachine::set_pin_dirs`](super::StateMachine::set_pin_dirs) to be
    /// effective.
    pub fn set_set_pins(&mut self, pins: &[&Pin<'d, PIO>]) {
        assert!(pins.len() <= 5);
        assert_consecutive(pins);
        self.pins.set_base = pins.first().map_or(0, |p| p.pin());
        self.pins.set_count = pins.len() as u8;
    }

    /// Sets the range of pins affected by OUT instructions. The range must be consecutive.
    /// Out pins must configured as outputs using [`StateMachine::set_pin_dirs`](super::StateMachine::set_pin_dirs) to be
    /// effective.
    pub fn set_out_pins(&mut self, pins: &[&Pin<'d, PIO>]) {
        assert_consecutive(pins);
        self.pins.out_base = pins.first().map_or(0, |p| p.pin());
        self.pins.out_count = pins.len() as u8;
    }

    /// Sets the range of pins used by IN instructions. The range must be consecutive.
    /// In pins must configured as inputs using [`StateMachine::set_pin_dirs`](super::StateMachine::set_pin_dirs) to be
    /// effective.
    pub fn set_in_pins(&mut self, pins: &[&Pin<'d, PIO>]) {
        assert_consecutive(pins);
        self.pins.in_base = pins.first().map_or(0, |p| p.pin());
        self.in_count = pins.len() as u8;
    }

    /// Enables input synchronizer bypass for the given pins, applied by
    /// [`StateMachine::set_config`](super::StateMachine::set_config) once `GPIOBASE` is established.
    pub fn set_input_sync_bypass(&mut self, pins: &[&Pin<'d, PIO>]) {
        for pin in pins {
            self.input_sync_bypass_mask |= 1u64 << pin.pin();
        }
    }

    /// Check the invariants required by the hardware registers.
    pub(super) fn validate(&self) {
        // sm expects 0 for 65536, truncation makes that happen
        assert!(self.clock_divider_x256 <= 65536 << 8, "clkdiv must be <= 65536");
        assert!(self.clock_divider_x256 >= 1 << 8, "clkdiv must be >= 1");
        assert!(self.out_en_sel < 32, "out_en_sel must be < 32");
        // sm expects 0 for 32, truncation makes that happen
        assert!(self.shift_in.threshold <= 32, "shift_in.threshold must be <= 32");
        assert!(self.shift_out.threshold <= 32, "shift_out.threshold must be <= 32");
    }
}
