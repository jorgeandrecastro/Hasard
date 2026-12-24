//! GPIO driver for the GD32VW553 (ports A, B and C).
//!
//! Pins are zero-sized typed handles created from a [`Pin`], then converted
//! to [`Input`], [`Output`] or [`Alternate`] (alternate function, for
//! peripheral pins such as UART TX/RX). Converting a pin enables its port
//! clock in RCU and programs the mode/pull/output-speed registers.
//!
//! Pin modes follow the GD32VW55x SPL `GPIO_CTLx` encoding: `00` input,
//! `01` general-purpose output, `10` alternate function. Pull encoding in
//! `GPIO_PUDx`: `00` none, `01` pull-up, `10` pull-down. Output data is
//! driven through the `GPIO_BOP` set/clear bits.

use core::convert::Infallible;

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};

use crate::pac;

/// Port A identifier.
pub const PORT_A: u8 = 0;
/// Port B identifier.
pub const PORT_B: u8 = 1;
/// Port C identifier.
pub const PORT_C: u8 = 2;

const MODE_INPUT: u32 = 0b00;
const MODE_OUTPUT: u32 = 0b01;
const MODE_ALTERNATE: u32 = 0b10;

/// Input pull resistor configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pull {
    /// No pull resistor.
    None,
    /// Pull-up resistor.
    Up,
    /// Pull-down resistor.
    Down,
}

impl Pull {
    fn bits(self) -> u32 {
        match self {
            Pull::None => 0b00,
            Pull::Up => 0b01,
            Pull::Down => 0b10,
        }
    }
}

/// An unconfigured GPIO pin. `PORT` is [`PORT_A`], [`PORT_B`] or [`PORT_C`].
#[derive(Clone, Copy, Debug)]
pub struct Pin<const PORT: u8, const N: u8>;

/// A GPIO pin configured as an input.
#[derive(Clone, Copy, Debug)]
pub struct Input<const PORT: u8, const N: u8>;

/// A GPIO pin configured as a push-pull output.
#[derive(Clone, Copy, Debug)]
pub struct Output<const PORT: u8, const N: u8>;

/// A GPIO pin routed to a peripheral alternate function.
#[derive(Clone, Copy, Debug)]
pub struct Alternate<const PORT: u8, const N: u8>;

fn regs<const PORT: u8>() -> &'static pac::gpioa::RegisterBlock {
    let base = match PORT {
        PORT_A => pac::memory_map::GPIOA_BASE,
        PORT_B => pac::memory_map::GPIOB_BASE,
        PORT_C => pac::memory_map::GPIOC_BASE,
        _ => panic!("invalid GPIO port"),
    };
    // SAFETY: the GPIO register block is a fixed-layout MMIO block of
    // 32-bit registers at `base`.
    unsafe { &*(base as *const pac::gpioa::RegisterBlock) }
}

fn enable_clock<const PORT: u8>() {
    // SAFETY: the RCU register block is a fixed-layout MMIO block at RCU_BASE.
    let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
    match PORT {
        PORT_A => {
            rcu.ahb1en().modify(|_r, w| w.paen().set_bit());
        }
        PORT_B => {
            rcu.ahb1en().modify(|_r, w| w.pben().set_bit());
        }
        PORT_C => {
            rcu.ahb1en().modify(|_r, w| w.pcen().set_bit());
        }
        _ => panic!("invalid GPIO port"),
    }
}

fn set_mode<const PORT: u8>(n: u8, mode: u32) {
    let reg = regs::<PORT>().ctl();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= mode << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_pull<const PORT: u8>(n: u8, pull: Pull) {
    let reg = regs::<PORT>().pud();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= pull.bits() << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_output_speed<const PORT: u8>(n: u8, speed: u32) {
    let reg = regs::<PORT>().ospd();
    let shift = 2 * u32::from(n);
    let mut v = reg.read().bits();
    v &= !(0b11 << shift);
    v |= speed << shift;
    reg.write(|w| unsafe { w.bits(v) });
}

fn set_afsel<const PORT: u8>(n: u8, af: u8) {
    let shift = 4 * u32::from(n % 8);
    if n < 8 {
        let reg = regs::<PORT>().afsel0();
        let mut v = reg.read().bits();
        v &= !(0xF << shift);
        v |= (u32::from(af) & 0xF) << shift;
        reg.write(|w| unsafe { w.bits(v) });
    } else {
        let reg = regs::<PORT>().afsel1();
        let mut v = reg.read().bits();
        v &= !(0xF << shift);
        v |= (u32::from(af) & 0xF) << shift;
        reg.write(|w| unsafe { w.bits(v) });
    }
}

fn set_open_drain<const PORT: u8>(n: u8) {
    let reg = regs::<PORT>().omode();
    let mut v = reg.read().bits();
    v |= 1u32 << n;
    reg.write(|w| unsafe { w.bits(v) });
}

fn write_bop<const PORT: u8>(n: u8, high: bool) {
    // BOP bits 0..15 set the output, bits 16..31 clear it (SPL layout).
    let bits = if high { 1u32 << n } else { 1u32 << (n + 16) };
    regs::<PORT>().bop().write(|w| unsafe { w.bits(bits) });
}

impl<const PORT: u8, const N: u8> Pin<PORT, N> {
    /// Creates an unconfigured pin handle (no register is touched yet).
    pub const fn new() -> Self {
        Self
    }

    /// Configures the pin as an input with the given pull.
    pub fn into_input(self, pull: Pull) -> Input<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_INPUT);
        set_pull::<PORT>(N, pull);
        Input
    }

    /// Configures the pin as a push-pull output, initially `high` or low.
    pub fn into_output(self, high: bool) -> Output<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_OUTPUT);
        write_bop::<PORT>(N, high);
        Output
    }

    /// Routes the pin to alternate function `af` (0..=15, e.g. 7 for
    /// UART1 TX on PB15) at the maximum output speed encoding.
    pub fn into_alternate_function(self, af: u8) -> Alternate<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_ALTERNATE);
        set_afsel::<PORT>(N, af);
        set_output_speed::<PORT>(N, 0b11);
        Alternate
    }

    /// Routes the pin to alternate function `af` in open-drain mode with
    /// the internal pull-up enabled (I2C SCL/SDA usage, e.g. I2C0 on
    /// PA2/PA3 AF4). External pull-ups are still recommended.
    pub fn into_alternate_function_open_drain(self, af: u8) -> Alternate<PORT, N> {
        enable_clock::<PORT>();
        set_mode::<PORT>(N, MODE_ALTERNATE);
        set_afsel::<PORT>(N, af);
        set_output_speed::<PORT>(N, 0b11);
        set_open_drain::<PORT>(N);
        set_pull::<PORT>(N, Pull::Up);
        Alternate
    }
}

impl<const PORT: u8, const N: u8> Default for Pin<PORT, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PORT: u8, const N: u8> ErrorType for Output<PORT, N> {
    type Error = Infallible;
}

impl<const PORT: u8, const N: u8> OutputPin for Output<PORT, N> {
    fn set_high(&mut self) -> Result<(), Self::Error> {
        write_bop::<PORT>(N, true);
        Ok(())
    }

    fn set_low(&mut self) -> Result<(), Self::Error> {
        write_bop::<PORT>(N, false);
        Ok(())
    }
}

impl<const PORT: u8, const N: u8> ErrorType for Input<PORT, N> {
    type Error = Infallible;
}

impl<const PORT: u8, const N: u8> InputPin for Input<PORT, N> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.is_high_raw())
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(!self.is_high_raw())
    }
}

impl<const PORT: u8, const N: u8> Input<PORT, N> {
    fn is_high_raw(&self) -> bool {
        let v = regs::<PORT>().istat().read().bits();
        (v >> N) & 1 == 1
    }

    /// Waits for a rising edge on this pin.
    ///
    /// With the `gpio-irq` feature the wait parks on the EXTI
    /// interrupt (ECLIC lines 25-29, 42, 59) and wakes on the edge;
    /// without it, the pin level is polled cooperatively (returns
    /// when the pin reads high — level semantics, no edge memory).
    ///
    /// Only one waiter per EXTI line is supported (a new wait on the
    /// same line replaces the previous waker). Distinct lines can be
    /// awaited concurrently. EXTI routes by line number, so a line
    /// cannot be used by two ports at once (e.g. PA2 and PB2 share
    /// line 2).
    pub async fn wait_for_rising_edge(&mut self) {
        self.wait_for_edge(true, false).await
    }

    /// Waits for a falling edge on this pin. See
    /// [`Input::wait_for_rising_edge`] for the feature behaviour.
    pub async fn wait_for_falling_edge(&mut self) {
        self.wait_for_edge(false, true).await
    }

    /// Waits for any edge (rising or falling) on this pin. See
    /// [`Input::wait_for_rising_edge`] for the feature behaviour.
    pub async fn wait_for_any_edge(&mut self) {
        self.wait_for_edge(true, true).await
    }

    async fn wait_for_edge(&mut self, rising: bool, falling: bool) {
        #[cfg(feature = "gpio-irq")]
        {
            bind_exti_lines_once();
            let line = N as usize;
            let line_bit = 1u32 << N;
            // Clear stale latch, then arm edges/route. `EXTI_FIRED`
            // latches bits the IRQ handler already cleared in PD (handler
            // acks PD to deassert the line), so poll cannot miss an edge
            // that fired after arming.
            use core::sync::atomic::Ordering;
            EXTI_FIRED.fetch_and(!line_bit, Ordering::SeqCst);
            configure_exti::<PORT>(N, rising, falling);
            core::future::poll_fn(|cx| {
                park_exti(line, cx.waker());
                let pd = exti_regs().pd().read().bits();
                let fired = EXTI_FIRED.load(Ordering::SeqCst);
                if (pd | fired) & line_bit != 0 {
                    exti_regs().pd().write(|w| unsafe { w.bits(line_bit) });
                    EXTI_FIRED.fetch_and(!line_bit, Ordering::SeqCst);
                    core::task::Poll::Ready(())
                } else {
                    core::task::Poll::Pending
                }
            })
            .await
        }
        #[cfg(not(feature = "gpio-irq"))]
        {
            // Cooperative level polling: wake ourselves every poll and
            // complete once the pin reaches the target level. For
            // any-edge, complete on the opposite of the level observed
            // at entry.
            let initial = self.is_high_raw();
            let want_high = if rising && falling { !initial } else { rising };
            core::future::poll_fn(|cx| {
                cx.waker().wake_by_ref();
                let high = self.is_high_raw();
                let ready = if rising && falling {
                    high != initial
                } else {
                    high == want_high
                };
                if ready {
                    core::task::Poll::Ready(())
                } else {
                    core::task::Poll::Pending
                }
            })
            .await
        }
    }
}

/// EXTI register block (fixed-layout MMIO at EXTI_BASE).
#[cfg(feature = "gpio-irq")]
fn exti_regs() -> &'static pac::exti::RegisterBlock {
    // SAFETY: fixed-layout EXTI register block at EXTI_BASE.
    unsafe { &*(pac::memory_map::EXTI_BASE as *const pac::exti::RegisterBlock) }
}

/// SYSCFG register block (fixed-layout MMIO at SYSCFG_BASE).
#[cfg(feature = "gpio-irq")]
fn syscfg_regs() -> &'static pac::syscfg::RegisterBlock {
    // SAFETY: fixed-layout SYSCFG register block at SYSCFG_BASE.
    unsafe { &*(pac::memory_map::SYSCFG_BASE as *const pac::syscfg::RegisterBlock) }
}

/// Waker parked per EXTI line (one waiter per line). Distinct lines
/// can be awaited concurrently; a second waiter on the same line
/// replaces the first (same contract as CH32).
#[cfg(feature = "gpio-irq")]
static EXTI_WAKERS: [critical_section::Mutex<core::cell::RefCell<Option<core::task::Waker>>>; 16] =
    [const { critical_section::Mutex::new(core::cell::RefCell::new(None)) }; 16];

/// Lines whose EXTI pending bit was latched by the IRQ handler. A
/// software flag is needed because the handler must clear PD to
/// deassert the ECLIC line, but the poll may not have observed PD yet.
#[cfg(feature = "gpio-irq")]
static EXTI_FIRED: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

#[cfg(feature = "gpio-irq")]
fn park_exti(line: usize, waker: &core::task::Waker) {
    critical_section::with(|cs| {
        let mut slot = EXTI_WAKERS[line].borrow(cs).borrow_mut();
        match &*slot {
            Some(w) if w.will_wake(waker) => {}
            _ => *slot = Some(waker.clone()),
        }
    });
}

/// Shared EXTI handler (all lines): ack pending bits, latch them in
/// `EXTI_FIRED`, then wake parked waiters for each pending line.
#[cfg(feature = "gpio-irq")]
extern "C" fn exti_wake() {
    let regs = exti_regs();
    let pd = regs.pd().read().bits();
    if pd == 0 {
        return;
    }
    regs.pd().write(|w| unsafe { w.bits(pd) });
    EXTI_FIRED.fetch_or(pd, core::sync::atomic::Ordering::SeqCst);
    for line in 0..16usize {
        if pd & (1u32 << line) != 0 {
            let waker = critical_section::with(|cs| EXTI_WAKERS[line].borrow(cs).borrow_mut().take());
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}

#[cfg(feature = "gpio-irq")]
fn bind_exti_lines_once() {
    use crate::interrupt::{ExternalInterrupt, Priority, bind};
    use core::sync::atomic::{AtomicBool, Ordering};
    static BOUND: AtomicBool = AtomicBool::new(false);
    if BOUND.swap(true, Ordering::SeqCst) {
        return;
    }
    for irq in [
        ExternalInterrupt::EXTI0,
        ExternalInterrupt::EXTI1,
        ExternalInterrupt::EXTI2,
        ExternalInterrupt::EXTI3,
        ExternalInterrupt::EXTI4,
        ExternalInterrupt::EXTI5_9,
        ExternalInterrupt::EXTI10_15,
    ] {
        bind(irq, exti_wake, Priority::DEFAULT);
    }
}

/// Routes EXTI line `line` to port `PORT` in SYSCFG and arms the
/// requested edge(s) as interrupts (SPL `exti_init` sequence).
#[cfg(feature = "gpio-irq")]
fn configure_exti<const PORT: u8>(line: u8, rising: bool, falling: bool) {
    // SYSCFG (and EXTI, same APB2 clock gate) must be clocked before
    // any EXTISS/INTEN write sticks — the SPL examples enable
    // RCU_SYSCFG before syscfg_exti_line_config().
    // SAFETY: fixed-layout RCU register block at RCU_BASE.
    let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
    rcu.apb2en().modify(|_r, w| w.syscfgen().set_bit());

    let syscfg = syscfg_regs();
    let shift = 4 * (line % 4) as u32;
    let mask: u32 = 0xF << shift;
    let value = u32::from(PORT) << shift;
    let rmw = |reg_bits: u32| (reg_bits & !mask) | value;
    match line / 4 {
        0 => {
            let r = syscfg.extiss0();
            r.write(|w| unsafe { w.bits(rmw(r.read().bits())) });
        }
        1 => {
            let r = syscfg.extiss1();
            r.write(|w| unsafe { w.bits(rmw(r.read().bits())) });
        }
        2 => {
            let r = syscfg.extiss2();
            r.write(|w| unsafe { w.bits(rmw(r.read().bits())) });
        }
        _ => {
            let r = syscfg.extiss3();
            r.write(|w| unsafe { w.bits(rmw(r.read().bits())) });
        }
    }

    let exti = exti_regs();
    let bit = 1u32 << line;
    // Clear any stale pending flag, reset mode/edge enables, then arm.
    exti.pd().write(|w| unsafe { w.bits(bit) });
    let clear = |bits: u32| bits & !bit;
    let mut v = exti.inten().read().bits();
    v = clear(v);
    exti.inten().write(|w| unsafe { w.bits(v) });
    let mut v = exti.even().read().bits();
    v = clear(v);
    exti.even().write(|w| unsafe { w.bits(v) });
    let mut v = exti.rten().read().bits();
    v = clear(v);
    if rising {
        v |= bit;
    }
    exti.rten().write(|w| unsafe { w.bits(v) });
    let mut v = exti.ften().read().bits();
    v = clear(v);
    if falling {
        v |= bit;
    }
    exti.ften().write(|w| unsafe { w.bits(v) });
    let mut v = exti.inten().read().bits();
    v |= bit;
    exti.inten().write(|w| unsafe { w.bits(v) });
}
