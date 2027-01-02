# hasard-executor-noatomic

Minimal no-atomic async executor for **BK7238 / thumbv5te** (Hasard).

This crate exists to run async tasks on targets where the upstream `hasard-executor`
path is not usable because of missing native atomics / platform assumptions.
It is intentionally small and BK7238-focused (not a generic multi-target executor).

## Status

- Version: `0.3.0`
- Hardware-validated on NiceMCU XH-WB3S (BK7238):
  - single task: `Timer::after()` wake + UART2 logs + LED
  - single task: OLED (SSD1306 over I2C2) + UART2 + LED with real timer wakes
  - two tasks: OLED/UART task + PWM fade task (`Timer::after()` wakes)

## Design

- Static task slots (`MAX_TASKS`), no heap allocation.
- No Rust atomics in executor state; queue/state uses IRQ masking.
- Wakers enqueue tasks through the shared static executor state.
- `run_with_idle(...)` feeds low-power/idle hook (used for WDT refresh on BK7238).

## Notes

- BK7238 build uses `thumbv5te-none-eabi` (Tier 3) with `-Z build-std=core`.
- This crate currently relies on BK7238 IRQ mask/restore symbols provided by the
  Hasard BK7238 runtime (`hasard_bk7238_irq_disable` / `hasard_bk7238_irq_restore`).
- Scope is BK7238 bring-up/support, not a drop-in replacement for `hasard-executor`.
