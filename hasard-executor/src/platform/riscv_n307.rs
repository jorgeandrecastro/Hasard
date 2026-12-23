#[cfg(feature = "executor-interrupt")]
compile_error!("`executor-interrupt` is not supported on RISC-V.");

#[cfg(feature = "executor-thread")]
pub use thread::*;
#[cfg(feature = "executor-thread")]
mod thread {
    use core::marker::PhantomData;
    use core::sync::atomic::{AtomicBool, Ordering};

    pub use hasard_executor_macros::main_riscv as main;

    use crate::{Spawner, raw};

    /// Global atomic used to keep track of whether there is work to do since sev() is not available on RISCV.
    static SIGNAL_WORK_THREAD_MODE: AtomicBool = AtomicBool::new(false);

    struct RiscvPender;

    impl crate::pender::Pender for RiscvPender {
        fn pend(_context: *mut ()) {
            // Release ordering pairs with the Acquire swap in `run` so the
            // queue enqueue performed before `pend` is visible to the poll
            // that follows.
            SIGNAL_WORK_THREAD_MODE.store(true, Ordering::Release);
        }
    }

    pender_impl!(RiscvPender);

    /// RISC-V Executor for Nuclei N307 cores (e.g. GigaDevice GD32VW553).
    pub struct Executor {
        inner: raw::Executor,
        not_send: PhantomData<*mut ()>,
    }

    impl Executor {
        /// Create a new Executor.
        pub fn new() -> Self {
            Self {
                inner: raw::Executor::new(core::ptr::null_mut()),
                not_send: PhantomData,
            }
        }

        /// Run the executor.
        ///
        /// The `init` closure is called with a [`Spawner`] that spawns tasks on
        /// this executor. Use it to spawn the initial task(s). After `init` returns,
        /// the executor starts running the tasks.
        ///
        /// To spawn more tasks later, you may keep copies of the [`Spawner`] (it is `Copy`),
        /// for example by passing it as an argument to the initial tasks.
        ///
        /// This function never returns.
        ///
        /// # N307 idle behavior
        ///
        /// Unlike the generic RISC-V platform, the idle path here does **not**
        /// sleep inside a critical section: CLIC-family cores (T-Head E907,
        /// Nuclei N307 ECLIC) can lose interrupt wakes taken with global
        /// interrupts disabled, which would lose interrupt-driven wakes
        /// permanently. Instead the executor polls, then — if no pend
        /// signal is set — executes `wfi` with interrupts enabled, so
        /// ECLIC interrupts are taken during the sleep and the trap
        /// handler pends the executor before `wfi` returns. Wakeups rely
        /// on device interrupt sources (peripherals, SysTimer compare via
        /// the HAL time driver) interrupting `wfi`. A wake delivered
        /// between the signal check and `wfi` is trapped before `wfi`
        /// executes; the core then sleeps until the next device wake
        /// source fires.
        pub fn run(&'static mut self, init: impl FnOnce(Spawner)) -> ! {
            init(self.inner.spawner());

            loop {
                unsafe {
                    self.inner.poll();
                    // Consume the pend signal atomically: if a wake landed
                    // during `poll`, loop straight back to polling.
                    if SIGNAL_WORK_THREAD_MODE.swap(false, Ordering::Acquire) {
                        continue;
                    }
                    // No work: sleep with global interrupts enabled so CLIC
                    // wakes are taken (and pended by their handlers) instead
                    // of being lost. Re-check immediately before `wfi`: a
                    // wake landing between the swap above and `wfi` is
                    // trapped (and pended) before `wfi` executes.
                    if SIGNAL_WORK_THREAD_MODE.load(Ordering::Acquire) {
                        continue;
                    }
                    crate::trace_idle();
                    core::arch::asm!("wfi");
                    // if an interrupt occurred while waiting, it will be serviced here
                }
            }
        }
    }
}
