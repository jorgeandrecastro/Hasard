# hasard-executor

> **Published replacement:** `hasard-executor` replaces the formerly published `embassy-executor-riscv`.
> See the project repository for the publication status of the Hasard packages.
> Upstream license and attribution notices are retained.

[![Crates.io](https://img.shields.io/crates/v/hasard-executor.svg)](https://crates.io/crates/hasard-executor)
[![docs.rs](https://docs.rs/hasard-executor/badge.svg)](https://docs.rs/hasard-executor)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

> **Unofficial, RISC-V-first fork.** `hasard-executor` is an independent fork of [`embassy-executor`](https://github.com/embassy-rs/embassy/tree/main/embassy-executor)
> taken from the Embassy `main` branch, maintained by [Jorge Andre Castro](https://github.com/jorgeandrecastro) at
> <https://github.com/jorgeandrecastro/Hasard>. It was originally republished under another name because [`hasard-rp`](https://crates.io/crates/hasard-rp)
> needs the unreleased changes of `main`, and crates.io does not accept git dependencies.
> Add `hasard-executor` directly in Cargo.toml and import it as `hasard_executor`.
> **Use the `hasard-*` versions of the forked crates together** (`hasard-time`, `hasard-executor`, `hasard-sync`, ...) to avoid duplicate/incompatible copies in your build.

An async/await executor for RISC-V 32-bit and 64-bit embedded systems.

- No `alloc`, no heap needed.
- Tasks are statically allocated. Each task gets its own `static`, with the exact size to hold the task (or multiple instances of it, if using `pool_size`) calculated automatically at compile time. If tasks don't fit in RAM, this is detected at compile time by the linker. Runtime panics due to running out of memory are not possible.
- No "fixed capacity" data structures, executor works with 1 or 1000 tasks without needing config/tuning.
- Integrated timer queue: sleeping is easy, just do `Timer::after_secs(1).await;`.
- No busy-loop polling: CPU sleeps when there's no work to do, using interrupts or `WFE/SEV`.
- Efficient polling: a wake will only poll the woken task, not all of them.
- Fair: a task can't monopolize CPU time even if it's constantly being woken. All other tasks get a chance to run before a given task gets polled for the second time.
- Creating multiple executor instances is supported, to run tasks with multiple priority levels. This allows higher-priority tasks to preempt lower-priority tasks.

## Version 0.4.2

Version 0.4.2 updates `hasard-executor-timer-queue` to 0.3.3.

## Version 0.4.0

Built-in embedded platform support is now limited to RISC-V 32-bit and 64-bit.
Choose `platform-riscv32` or `platform-riscv64`; built-in support for other
embedded architectures has been removed.

```toml
[dependencies]
hasard-executor = { version = "0.4", features = ["platform-riscv32", "executor-thread"] }
```

For a 64-bit target, use `platform-riscv64` instead of `platform-riscv32`.
Use compatible versions of the other Hasard crates together.

## Migration from 0.2.x and earlier

In 0.3.0, the Rust library was renamed from `embassy_executor` to
`hasard_executor`; update imports and macro paths when upgrading from earlier
releases. The `embassy-time-driver` feature was also renamed to
`hasard-time-driver`.

## Supported embedded targets

Built-in embedded platform support is limited to RISC-V:

- `platform-riscv32` for 32-bit RISC-V targets.
- `platform-riscv32-e907` for 32-bit RISC-V targets on T-Head E907 cores
  (e.g. Bouffalo Lab BL61x): `wfi` with interrupts enabled, for cores where
  `wfi` with global interrupts disabled does not wake for pending CLIC
  interrupts. No backup timer is armed (the BL616 systimer compare trap is
  unreliable there); wakeups come from device interrupt sources handled by
  the application/HAL.
- `platform-riscv64` for 64-bit RISC-V targets.

Both platforms use `WFI` for the thread-mode executor and currently require
single-core, bare-metal, privileged-mode execution. No built-in platforms are
provided for other embedded architectures.

`platform-std` is available for host-side testing, and `platform-spin` provides
busy polling mainly for debugging; neither adds support for another embedded
architecture. Select exactly one platform implementation.

## Custom platform implementations

The raw executor API can be integrated with a custom runtime, but custom ports
are not built-in supported targets. For a RISC-V system that needs a custom
sleep/notification mechanism, define the `__pender` callback and wrap
`raw::Executor` in a platform-specific executor:

```rust,ignore
#[unsafe(export_name = "__pender")]
fn __pender(context: *mut ()) {
    // `context` is the argument passed to `raw::Executor::new`. Here we're using it
    // to pass a handle to the RTOS task but you can use it for anything.
    my_rtos::notify_task(context as _);
}
```

```rust,ignore
pub struct Executor {
    inner: raw::Executor,
    not_send: PhantomData<*mut ()>,
}

impl Executor {
    pub fn new() -> Self {
        Self {
            inner: raw::Executor::new(my_rtos::task_get_current() as _),
            not_send: PhantomData,
        }
    }

    pub fn run(&'static mut self, init: impl FnOnce(Spawner)) -> ! {
        init(self.inner.spawner());

        loop {
            unsafe { self.inner.poll() }
            my_rtos::task_wait_for_notification();
        }
    }
}
```

## Acknowledgements

This crate is part of Hasard, an unofficial, independent RISC-V-first fork of the
[Embassy project](https://github.com/embassy-rs/embassy). Credit for the original work remains
with Embassy and its contributors. The original MIT OR Apache-2.0 terms and copyright notices
are retained (see `LICENSE-MIT` and `LICENSE-APACHE`). Hasard is not affiliated with or
endorsed by Embassy.
Thank you to the Embassy team and contributors for their work.
