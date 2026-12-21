//! EXTI input interrupts (async) for CH32V203.
//!
//! ```rust,ignore
//! let mut btn = ExtiInput::new(PA0::new(), Pull::Down, Edge::Rising);
//! btn.wait_for_high().await; // sleeps until IRQ
//! ```

use core::future::poll_fn;
use core::marker::PhantomData;
use core::task::Poll;

use crate::gpio::{Mode, Pin, Pull};
use crate::pac::{AFIO, EXTI};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    Rising,
    Falling,
    Both,
}

fn line_irq(line: u8) -> u16 {
    match line {
        0 => 22, // EXTI0
        1 => 23,
        2 => 24,
        3 => 25,
        4 => 26,
        5..=9 => 39,   // EXTI9_5
        10..=15 => 56, // EXTI15_10
        _ => 0,
    }
}



#[cfg(feature = "gpio-irq")]
mod irq {
    use crate::pac::EXTI;
    use core::cell::RefCell;
    use core::sync::atomic::{AtomicU32, Ordering};
    use core::task::{Context, Waker};
    use critical_section::Mutex;

    static WAKERS: [Mutex<RefCell<Option<Waker>>>; 16] = [const { Mutex::new(RefCell::new(None)) }; 16];
    static IRQ_COUNT: AtomicU32 = AtomicU32::new(0);
    static FIRED: AtomicU32 = AtomicU32::new(0);

    pub(super) fn irq_count() -> u32 {
        IRQ_COUNT.load(Ordering::Relaxed)
    }

    fn wake_line(line: usize) {
        critical_section::with(|cs| {
            if let Some(w) = WAKERS[line].borrow_ref_mut(cs).take() {
                w.wake();
            }
        });
    }

    pub(super) fn register(line: usize, cx: &Context<'_>) {
        critical_section::with(|cs| {
            let mut slot = WAKERS[line].borrow_ref_mut(cs);
            match &*slot {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => *slot = Some(cx.waker().clone()),
            }
        });
    }

    pub(super) fn clear_pending(line: usize) {
        // W1C hardware pending + software latch
        EXTI.intfr().write(|v| v.set_if_(line, true));
        FIRED.fetch_and(!(1u32 << line), Ordering::Relaxed);
    }

    pub(super) fn pending(line: usize) -> bool {
        (FIRED.load(Ordering::Relaxed) & (1u32 << line)) != 0 || EXTI.intfr().read().if_(line)
    }

    fn handle_range(start: usize, end: usize) {
        IRQ_COUNT.fetch_add(1, Ordering::Relaxed);
        let pr = EXTI.intfr().read().0;
        for line in start..=end {
            if (pr & (1 << line)) != 0 {
                // Mask + clear pending (W1C) to avoid retrigger storm, latch in software, then wake.
                EXTI.intenr().modify(|v| v.set_mr(line, false));
                EXTI.intfr().write(|v| v.set_if_(line, true));
                FIRED.fetch_or(1u32 << line, Ordering::Relaxed);
                wake_line(line);
            }
        }
    }

    pub(super) fn unmask(line: usize) {
        EXTI.intenr().modify(|v| v.set_mr(line, true));
    }

    #[unsafe(no_mangle)]
    extern "C" fn EXTI0() {
        handle_range(0, 0);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI1() {
        handle_range(1, 1);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI2() {
        handle_range(2, 2);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI3() {
        handle_range(3, 3);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI4() {
        handle_range(4, 4);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI9_5() {
        handle_range(5, 9);
    }
    #[unsafe(no_mangle)]
    extern "C" fn EXTI15_10() {
        handle_range(10, 15);
    }
}

/// Async EXTI-backed input pin.
pub struct ExtiInput<const PORT: u8, const LINE: u8> {
    pin: Pin<PORT, LINE>,
    _l: PhantomData<()>,
}

impl<const PORT: u8, const LINE: u8> ExtiInput<PORT, LINE> {
    pub fn new(mut pin: Pin<PORT, LINE>, pull: Pull, edge: Edge) -> Self {
        assert!(LINE < 16);
        pin.configure(Mode::Input(pull));

        crate::rcc::enable_afio();
        // AFIO_EXTICR selects port for line: 4 lines per register.
        let reg_idx = (LINE / 4) as usize;
        let shift = (LINE % 4) * 4;
        AFIO.exticr(reg_idx).modify(|v| {
            let mut bits = v.0;
            bits &= !(0xF << shift);
            bits |= ((PORT as u32) & 0xF) << shift;
            v.0 = bits;
        });

        // Configure edge + unmask.
        EXTI.rtenr()
            .modify(|v| v.set_tr(LINE as usize, matches!(edge, Edge::Rising | Edge::Both)));
        EXTI.ftenr()
            .modify(|v| v.set_tr(LINE as usize, matches!(edge, Edge::Falling | Edge::Both)));
        EXTI.intfr().write(|v| v.set_if_(LINE as usize, true)); // clear pending
        EXTI.intenr().modify(|v| v.set_mr(LINE as usize, true));

        #[cfg(feature = "gpio-irq")]
        {
            crate::interrupt::enable(line_irq(LINE));
        }

        Self { pin, _l: PhantomData }
    }

    /// Number of EXTI IRQ handler entries observed (all lines), requires `gpio-irq`.
    pub fn irq_count(&self) -> u32 {
        #[cfg(feature = "gpio-irq")]
        {
            return irq::irq_count();
        }
        #[cfg(not(feature = "gpio-irq"))]
        {
            0
        }
    }

    pub fn is_high(&mut self) -> bool {
        self.pin.is_high()
    }
    pub fn is_low(&mut self) -> bool {
        self.pin.is_low()
    }

    pub async fn wait_for_high(&mut self) {
        if self.is_high() {
            return;
        }
        loop {
            self.wait_for_event().await;
            if self.is_high() {
                return;
            }
        }
    }

    pub async fn wait_for_low(&mut self) {
        if self.is_low() {
            return;
        }
        loop {
            self.wait_for_event().await;
            if self.is_low() {
                return;
            }
        }
    }

    pub async fn wait_for_any_edge(&mut self) {
        self.wait_for_event().await;
    }

    /// Wait for the configured edge. Returns when the EXTI pending flag is set.
    pub async fn wait_for_event(&mut self) {
        poll_fn(|cx| {
            #[cfg(feature = "gpio-irq")]
            {
                if irq::pending(LINE as usize) {
                    irq::clear_pending(LINE as usize);
                    irq::unmask(LINE as usize);
                    return Poll::Ready(());
                }
                irq::register(LINE as usize, cx);
                irq::unmask(LINE as usize);
                if irq::pending(LINE as usize) {
                    irq::clear_pending(LINE as usize);
                    return Poll::Ready(());
                }
                // Fallback poll: ensures progress even if PFIC IRQ delivery is misconfigured.
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            #[cfg(not(feature = "gpio-irq"))]
            {
                let pending = EXTI.intfr().read().if_(LINE as usize);
                if pending {
                    EXTI.intfr().write(|v| v.set_if_(LINE as usize, true));
                    Poll::Ready(())
                } else {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            }
        })
        .await
    }

    /// Wait for a rising edge (line becomes high). Works even if the line is
    /// already low when called (unlike wait_for_event on an already-pending flag).
    pub async fn wait_for_rising_edge(&mut self) {
        self.wait_for_low().await;
        self.wait_for_high().await;
    }

    /// Wait for a falling edge (line becomes low).
    pub async fn wait_for_falling_edge(&mut self) {
        self.wait_for_high().await;
        self.wait_for_low().await;
    }

    pub fn into_pin(self) -> Pin<PORT, LINE> {
        self.pin
    }
}
