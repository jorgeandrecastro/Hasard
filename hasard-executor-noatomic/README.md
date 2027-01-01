# hasard-executor-noatomic (experimental)

Isolated experimental crate for bringing `hasard-executor`-style execution to
targets without pointer atomics (e.g. BK7238 / thumbv5te).

Status: **not validated / not published**.

## Why separate
- Do not break existing `hasard-executor` users/targets.
- BK7238 needs no-atomic fallbacks for task state, run queue, timer queue/wake
  paths and metadata; this requires careful bring-up and hardware validation.

## Current HW notes (XH-WB3S BK7238)
- HAL PWM/time-driver/IRQ path validated separately (`hasard-bk7238-hal`).
- A local executor smoke showed spawn/poll works, but `Timer::after().await`
  wake integration reset-looped; root cause is incomplete no-atomic coverage.

## Next steps
1. Port minimal single-core executor with `critical-section`/`Cell` state (no core atomics).
2. Replace/avoid atomic-dependent queue/timer integration (`cordyceps`/timer queue) or provide no-atomic backend.
3. Validate on BK7238: blink task, then timer wake, then OLED/UART template.
4. Only then consider API alignment with `hasard-executor` and opt-in CLI template.
