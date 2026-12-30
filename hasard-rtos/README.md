# hasard-rtos (WIP)

## Status: 0.4.1

Native `no_std` RTOS for RISC-V MCUs (Hasard ecosystem).

Ports (mutually exclusive features):
- `bl616` (default): BL61x / T-Head E907 (RV32IMAFC, CLIC), 10 ms tick via TIMER0/CLIC
- `esp32c3`: ESP32-C3 (RV32IMC, SYSTIMER target0), 10 ms tick
- `gd32vw55x`: GD32VW55x / Nuclei (RV32IMAFC, ECLIC + SysTimer MTIMER), 10 ms tick
- `rp2350`: RP2350 Hazard3 (RV32IMAC, SIO MTIME/MTIMECMP), 10 ms tick

Status: WIP / not production-ready. Core scheduler smoke is HW-validated for BL61x/ESP32-C3/GD32VW55x/RP2350 Hazard3 (2 tasks + mutex + `sleep/yield` + tick/time progression).

## What works (HW smoke)
- Preemptive tick (10 ms, `TICK_HZ=100`) + cooperative `yield_now()`.
- Priorities, round-robin among same priority, `sleep_ms/ticks`, idle `wfi`.
- `Mutex` (yielding spin) for shared peripherals.
- `now_ticks()/now_ms()`, task notifications (`task_notify/task_wait_notification`).
- Optional `hasard-time-driver` integration (`time` feature, tick-hz-100) draining `hasard-time`/`embassy-time` wakes on RTOS tick.

## Important constraints
- Exclusive runtime mode: RTOS owns trap/tick (`mtvec`/vector/interrupt/timer wiring). Do **not** enable conflicting HAL runtime drivers on the same path (e.g. BL61x HAL `_clic` / `time-driver` / IRQ runtime that owns the same trap/tick).
- No task deletion; fixed static stacks (8 KiB) with canary pattern.
- `rtos_al.rs` is a WIP ABI shim for Bouffalo WiFi blobs (not fully validated).

## ESP32-C3 notes
- Uses `SYSTIMER` UNIT0 target0 and routes interrupt via `INTERRUPT_CORE0` CPU interrupt line.
- Entry uses `esp-riscv-rt`/`esp-hal` startup conventions in the smoke template; RTOS takes over trap/tick when started.

## GD32VW55x notes
- Uses Nuclei ECLIC + SysTimer (`MTIMER`/`MTIMERCMP`), IRQ line 7, 16 MHz clock assumption (reset IRC16M) in current port.
- Smoke validated on GD32VW553-IOT-V2 style board (PC13 LED, UART1 PB15 AF7 logs).

## RP2350 notes
- Uses RP2350 Hazard3 machine timer (`SIO` `MTIME`/`MTIMECMP`, 1 MHz tick generator started by `hasard-rp` clock init).
- Trap is direct `mtvec` + `ecall` yield (RV32, no FPU context save).
- Template: `hasard-cli new ... --chip pico2 --example rtos-hasard-smoke` (GPIO25 LED). Core scheduler, mutex, sleep/yield and tick progression have been hardware smoke-tested on Pico 2.

## Optional Hasard integration

- `features = ["sync"]`: depends on `hasard-sync` (usable with RTOS mutex/critical section).
- `features = ["time"]`: provides a `hasard-time-driver` (tick-hz-100, 10ms) backed by the RTOS tick.

## WiFi limit (BL61x, current)
- WiFi on BL61x depends on proprietary blobs **and** BL616 RF/PHY/platform init + real MAC/WIFI IRQ wiring. `native-rtos` cannot complete WiFi bring-up yet.
- Use `hasard-bl61x-wifi` feature `sdk-c/sdk-rtos` (SDK FreeRTOS path) for WiFi validation/bring-up.

## BL61x flash / binary gotcha
When linking WiFi/blob builds, RAM sections like `SHAREDRAM` may be marked LOAD with RAM LMA=VMA.
`objcopy -O binary` then fills the gap from flash (`0xA0000000`) to RAM (`0x62FC0000`) producing a huge image.

Use:
```sh
riscv64-unknown-elf-objcopy -O binary -R SHAREDRAM -R .bss -R .uninit -R .heap -R .stack app.elf app.bin
```
