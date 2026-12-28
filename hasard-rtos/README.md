# hasard-rtos (WIP)

Native no_std RTOS for BL61x (T-Head E907, RV32IMAFC, CLIC, single hart).
Not hardware-validated beyond basic OLED/LED smoke tests. Not published.

## What works (HW smoke)
- Cooperative yield (0.0.1) and preemptive tick (0.0.2) on BL616DK.
- Tick = TIMER0 compare 0, CLIC line 52 (`TIMER0_CH0` in PAC) at 10ms.
- Trap owns `mtvec` (CLIC mode) + MTVT; saves/restores full GPR + `mepc/mstatus/fcsr` + FPU `f0-f31`.
- Priorities, round-robin per priority, `sleep_ms/ticks`, idle `wfi`.
- `Mutex` (yielding spin) for shared peripherals (I2C).

## Important constraints
- Exclusive runtime mode: do **not** enable HAL `_clic` / `time-driver` / `i2c-irq` with this RTOS (it owns `mtvec`/CLIC/timer).
- No task deletion; fixed static stacks (8 KiB) with canary pattern.
- `rtos_al.rs` is a WIP ABI shim for Bouffalo WiFi blobs (not fully validated).

## Optional Hasard integration

- `features = ["sync"]`: depends on `hasard-sync` (usable with RTOS mutex/critical section).
- `features = ["time"]`: provides a `hasard-time-driver` (tick-hz-100, 10ms) backed by the RTOS tick. The tick drains `hasard-time`/`embassy-time` wakes, so `Timer::after_*().await` works when polled from an RTOS task (minimal `block_on` or a `hasard-executor` raw executor running in an RTOS task with pender -> `task_notify`).

## WiFi limit (current)
- WiFi on BL61x depends on proprietary blobs **and** BL616 RF/PHY/platform init + real MAC/WIFI IRQ wiring. `native-rtos` cannot complete WiFi bring-up yet (blocks in blob init without RF/PHY/MAC IRQ).
- Use `hasard-bl61x-wifi` feature `sdk-c/sdk-rtos` (SDK FreeRTOS path) for WiFi validation/bring-up. Keep `native-rtos` for non-WiFi Hasard integration and as the portable RTOS base.

## Flash / binary gotcha (BL61x)
When linking WiFi/blob builds, RAM sections like `SHAREDRAM` may be marked LOAD with RAM LMA=VMA.
`objcopy -O binary` then fills the gap from flash (`0xA0000000`) to RAM (`0x62FC0000`) producing a ~1GB image.

Use:
```sh
riscv64-unknown-elf-objcopy -O binary -R SHAREDRAM -R .bss -R .uninit -R .heap -R .stack app.elf app.bin
```
(Or rely on the template flash script once fixed.)
