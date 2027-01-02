# hasard-bk7238-hal

Minimal HAL for the **Beken BK7238** (Wi-Fi + BLE SoC): boot runtime,
GPIO pin helpers, polling I2C2 master, polling UART2 logger (plus a UART1
helper for the P11/P10 bootloader console), a free-running TIMER0 time
driver, a shared TIMER1/TIMER2 IRQ dispatcher, minimal PWM groups, minimal
ICU IRQ dispatch and watchdog refresh. Standalone port in the Hasard
repository layout (companion of `hasard-bk7238-pac`); it does not use the
RISC-V executor crates of this repository — async I2C futures are
ready-on-first-poll wrappers around busy-wait transfers.

## Status: 0.5.0, hardware-validated on NiceMCU XH-WB3S

| Item | State |
|---|---|
| Boot runtime (`rt` feature): classic vector table, reset handler (stacks, `.data` copy, `.bss` zero), bootloader-compatible low-SRAM exception pointers, `bk7238.x` linker script | done, mirrors the SDK `boot_vectors.S` / `bk7238_bsp.lds` layout (flash XIP at `0x0001_0000`, SRAM at `0x0040_0100`); reset installs the IRQ handler at `0x0040_0000` and traps in the other bootloader pointer slots |
| IRQ dispatch (`interrupt` + `rt` trampoline) | done: ICU line handlers 0..=15, enable/disable/pending/clear, CPSR mask/save/restore, ARM IRQ trampoline; `irq_boot_handler` accounts for the bootloader's `r0`/`r1` push; TIMER1 1 Hz IRQ validated on XH-WB3S (two `hb` beats per `tk` tick) |
| Shared timer IRQ dispatcher (`timer`) | done: TIMER1/TIMER2 periodic or one-shot callbacks over the shared `IRQ_TIMER` line, W1C pending-bit handling for TIMER0..2, channel stop/start and no clobbering of other channels |
| `irq-tick` example / CLI template (`bk7238/irq-tick`) | builds, packages and runs on XH-WB3S: TIMER1 periodic IRQ increments `tk` on SSD1306 OLED (with 500 ms `hb` heartbeat), UART2 logs, LED toggle, watchdog feed |
| `async_tick` example | builds, packages and runs on XH-WB3S: `hasard_time::Timer::after(500ms)` wakes from a real TIMER2 one-shot while TIMER1 increments a 1 Hz counter on the shared dispatcher (OLED/UART/LED) |
| Async multitask (`hasard-executor-noatomic`) | validated on XH-WB3S: 2-task executor (OLED/UART + PWM fade on P7) with real `Timer::after()` wakes (`bk7238/async-noatomic` CLI template) |
| GPIO | done: per-pin helpers for output, I2C2 on P24 (SCL, function 3) / P26 (SDA, function 2), UART2 on P0/P1, UART1 on P10/P11, LED on P6 |
| I2C2 | done (polling): SDK `i2c2.c` state machine on the SI bit; fixed STOP after the last byte, `SMBUS_STA`/`SMBUS_ACK` handling, bus-idle wait before START; embedded-hal blocking + async traits; NACK/timeout errors |
| UART | done (polling): UART2 writer + `fmt::Write` logs on P0/P1 (TX P0, RX P1, 115200 8N1), `enable_uart1_clocks` and `Uart1` for the P11/P10 bootloader console |
| Time tick | done: TIMER0 free-running at 26 MHz; reads the live count via `TIMER0_2_READ_CTL`/`TIMER0_2_READ_VALUE` (`+0x14`, missing from the generated PAC) and extends it to a monotonic 64-bit microsecond clock across the ~165 s wrap; `now_micros()` is IRQ-safe |
| Time driver (`time-driver`) | done: `hasard-time-driver` registration with real `schedule_wake` (TIMER2 one-shot alarm, fixed waker slots) for `hasard-time::Timer`/`Ticker` |
| PWM (`pwm`) | bring-up: PWM groups 0..2, prescaler/mode/raw timing and `set_duty_ticks`; validated on XH-WB3S P6 PWM0 `f1 G0C0 m1`, P7 PWM1 `f0 G0C1 m1`, P8 PWM2 `f0 G1C0 m1`, P9 PWM3 `f0 G1C1 m1` (1 kHz, `t1=0,t2=duty,t3=0,t4=period`); other pins/modes unconfirmed |
| Watchdog | done: `wdt::feed` reloads the running watchdog with the SDK two-key sequence (`0x5A` / 200 µs TIMER0 delay / `0xA5`) and the period already programmed in `ctrl_reg` |
| critical-section | done behind `critical-section-impl`: CPSR IRQ/FIQ masking in native state |
| `quirky` example (SSD1306 OLED over I2C2 via `hasard-ssd1306`) | builds, packages and **runs on XH-WB3S**: sprite, `Hello Hasard!!` and inverted-sprite screens with counter and 1 s refresh, LED blink on P6, UART2 `frame N` logs, no reset past the watchdog period |
| On hardware | **validated** on NiceMCU XH-WB3S (OLED wiring below); see the flashing and backup procedure before reflashing your own board |

## Building firmware

The BK7238 core generation is a Tier-3 Rust target: nightly +
build-std is required. Library-only checks also work on stable with a
generic bare-metal target (registers are target-independent).

```bash
# Library check (any no_std target):
cargo check --target thumbv7em-none-eabihf --features critical-section-impl,time-driver
cargo check --target thumbv7em-none-eabihf --no-default-features --features bk7238

# Firmware example (real target):
cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi \
  --features critical-section-impl,time-driver --example quirky --release

# IRQ tick example (TIMER1 interrupt + SSD1306 OLED on XH-WB3S):
cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi \
  --features critical-section-impl,time-driver --example irq_tick --release

# Async tick example (real schedule_wake TIMER2 wake + TIMER1 1 Hz):
cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi \
  --features critical-section-impl,time-driver --example async_tick --release

# PWM OLED example (P7/P8/P9 external LED fade, XH-WB3S validated mapping):
cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi \
  --features critical-section-impl,time-driver --example pwm_oled --release
```

Notes:

- Keep ELF symbols for packaging: ltchiptool's `elf2bin` looks up
  `_vector_start` and fails with `no symbols` / `KeyError: '_vector_start'`
  if the ELF was stripped. The release profile now uses `strip = false`;
  `CARGO_PROFILE_RELEASE_STRIP=none` is an equivalent override.
- Packaging also needs `arm-none-eabi-gcc-nm` and `arm-none-eabi-objcopy`
  in `PATH`. With only rustup's LLVM tools installed, symlink them:

  ```bash
  host=$(rustc -vV | awk '/^host:/{print $2}')
  llvm_bin="$(rustc --print sysroot)/lib/rustlib/$host/bin"
  mkdir -p ~/.local/bin
  ln -sf "$llvm_bin/llvm-nm" ~/.local/bin/arm-none-eabi-gcc-nm
  ln -sf "$llvm_bin/llvm-objcopy" ~/.local/bin/arm-none-eabi-objcopy
  ```

- `ltchiptool elf2bin` writes the `.rbl` next to the ELF under
  `target/...`, not necessarily in the current directory. Copy the
  freshly generated `image_bk7238_app.0x011000.rbl` to the root after
  each build; a stale root image otherwise hides firmware changes.
- The example enables only the `time-...` feature of `hasard-ssd1306`
  (its Timer type source); the application supplies the time driver
  (TIMER0, above). The sync backend of that crate is deliberately not
  enabled: it needs core atomics, which this core generation lacks.
  `heapless` is routed through `portable-atomic` + critical-section
  for the same reason (see `[dev-dependencies]`).

## Packaging and flashing (XH-WB3S)

Validated with ltchiptool (`pipx run ltchiptool`) and
`CARGO_PROFILE_RELEASE_STRIP=none`:

```bash
CARGO_PROFILE_RELEASE_STRIP=none cargo +nightly build -Z build-std=core \
  --target thumbv5te-none-eabi --features critical-section-impl,time-driver \
  --example quirky --release
pipx run ltchiptool elf2bin xh-wb3s \
  target/thumbv5te-none-eabi/release/examples/quirky 0
cp target/thumbv5te-none-eabi/release/examples/image_bk7238_app.0x011000.rbl .
# -> image_bk7238_app.0x011000.rbl (flashable at 0x11000)
```

**Back up first.** The stock BK7238 bootloader partition (flash
`0x0..0x11000`) must be preserved; a bad app image can be recovered by
UART download mode, a bad bootloader only with a backup:

```bash
ltchiptool flash read -f bk7238 backup-full.bin   # full 2 MiB dump, keep it safe
```

The dump is intentionally ignored by Git and excluded from the crate
package.

Flashing (USB-UART adapter on P11 TX / P10 RX, hold CEN to GND while
starting, per the XH-WB3S board guide):

```bash
ltchiptool flash write -d /dev/serial/by-id/usb-1a86_USB_Serial-if00-port0 \
  -f bk7238 -s 0x11000 image_bk7238_app.0x011000.rbl
```

Then reset the board (release CEN) to run the new image.

OLED wiring for the quirky example: SCL -> P24, SDA -> P26, VCC 3.3 V,
GND -> GND (address `0x3C`). Logs on UART2: TX P0, RX P1 at 115200 8N1.
The UART1 flashing interface is separate from the UART2 log port.

## Board bring-up notes (validated fixes)

These were the root causes of the initial bring-up failures on
XH-WB3S:

- **TIMER0 counter**: `timer0_cnt` is the period/reload register
  (constant `u32::MAX` here), not the current count. The live count is
  latched through `TIMER0_2_READ_CTL` (channel 0, op bit) and read from
  `TIMER0_2_READ_VALUE = TIMER_BASE + 0x14`; the generated PAC has the
  latch control but not that value register. TIMER0 is an up-counter,
  so the HAL converts to microseconds (`cnt / 26`) and tracks wraps in
  a software high word.
- **Pin functions**: UART2 P0/P1 and UART1 P10/P11 use function `0`;
  I2C2 P24 uses `PERIAL_MODE_4` (function value 3) and P26 uses
  `PERIAL_MODE_3` (function value 2), with `I2C_IO_SEL` in
  `EXTRAL_INT_CFG`.
- **Bootloader UART1 console**: P11 mux function `0` and UART1 config
  `0x0000E01B` (the previous `0x00E00033` did not transmit).
- **Exception vectors and IRQ dispatch**: the CPU's low vectors at `0x0`
  belong to the stock bootloader, not the app vector table at `0x0001_0000`
  (the bootloader only jumps to the app reset entry there). Its IRQ stub
  pushes `r0`/`r1` and branches through the handler pointer at
  `0x0040_0000` (FIQ `0x0040_0004`, SWI `0x0040_0008`, ...), matching the
  SDK `intc_init` table. `reset_handler` installs `irq_boot_handler`
  (which pops the bootloader-saved `r0`/`r1` before the HAL trampoline) at
  `0x0040_0000` and points the remaining slots at a trap. Before this,
  the first TIMER1 interrupt jumped through uninitialised RAM and hung
  the core. TIMER interrupt flags (`timerctl1_int_bit` in
  `TIMER0_2_CTL`) are W1C; the handler clears the source and the
  dispatcher clears the ICU pending bit.
- **I2C2**: follow the SDK `i2c2.c` state machine (`SI` polling,
  `SMBUS_STA`/`SMBUS_ACK`, `BUSY` bit 15, STOP generated after the last
  byte, wait for bus idle before START). Without the STOP/ACK handling
  the OLED stayed blank.
- **Frame delay**: `quirky` now waits 1 s with TIMER0 (`now_micros()`);
  the earlier busy-wait calibrated delay was far too short around the
  LCD/I2C timing changes.
- **Watchdog**: the stock bootloader leaves the hardware watchdog
  running with a ~16 s period; without reloads the board reset after
  roughly 12 s (the boot banner restarted and the UART counter returned
  to 0). `wdt::feed` performs the mandatory two-key reload (`0x5A`,
  200 µs, `0xA5`) using the existing `ctrl_reg` period. Call
  `time_driver::init` first because the key delay uses TIMER0; the
  `quirky` example feeds after init and after each rendered frame.
  If the OLED is absent and init keeps retrying, the watchdog will
  eventually reset the board; that is expected fail-safe behaviour.

## Features

| Feature | Effect |
|---|---|
| `rt` (default) | Boot runtime (vectors/reset asm) + `bk7238.x` wiring via `build.rs` |
| `bk7238` (default) | Chip flag, forwarded to the PAC |
| `critical-section-impl` | CPSR-masking `critical-section` implementation |
| `time-driver` | `TimerDriver` for `hasard-time-driver` (TIMER0 µs tick, no-op wake) |

## Limitations

- Async transfers still poll: no IRQ-driven I2C/UART/GPIO and no executor
  integration. Minimal IRQ support covers ICU lines 0..=15 with one
  handler per line and no nesting; FIQ stays masked and the non-IRQ
  bootloader pointer slots trap. Async futures busy-wait internally.
- Clocks: the HAL does not configure the core clock tree (the stock
  bootloader leaves the part running); peripheral muxes are set
  explicitly (I2C2/UART/TIMER0 from the 26 MHz XTAL).
- TIMER0 wraps every ~165 s. `now_micros()` extends it with a software
  high word, so deadlines stay monotonic provided it is called at least
  once per wrap period; after a longer gap a missed wrap cannot be
  recovered from the 32-bit hardware counter alone. `schedule_wake` is
  a no-op (polling consumers only).
- The watchdog is not auto-fed by the HAL; applications must call
  `wdt::feed` periodically, and `wdt::feed` requires TIMER0
  initialization.
- I2C: 7-bit master only, no transactions beyond Write/Read/
  Write+Read collapsing, no clock stretching handling beyond the
  SDK's SCL-timeout recovery toggle.
- Based on the SDK register headers via `hasard-bk7238-pac`; see that
  crate's NOTICE for licensing. This crate's code is MIT OR Apache-2.0.

## License

Dual-licensed, at your option: Apache-2.0 ([LICENSE-APACHE](LICENSE-APACHE))
or MIT ([LICENSE-MIT](LICENSE-MIT)).
