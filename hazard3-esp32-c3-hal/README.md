# hazard3-esp32-c3-hal

RISC-V HAL for Espressif ESP32-C3 microcontrollers.

This crate uses the official [`esp32c3`](https://crates.io/crates/esp32c3)
Peripheral Access Crate directly. It does not fork `esp-hal` or create a
replacement PAC.

```toml
[dependencies]
hazard3-esp32-c3-hal = { version = "0.2", features = ["esp32c3", "rt"] }
```

See [CHANGELOG.md](CHANGELOG.md) for the changes in each release, including the
breaking changes of 0.2.

## Peripherals

| Peripheral | Status |
|------------|--------|
| GPIO       | Available |
| SYSTIMER time driver | Available (`time-driver`) |
| I2C master (`I2C0`) | Available: blocking and async, shared bus, bus recovery, software timeout, address vs. data NACK. Validated on hardware (SSD1306, BMP280) |

## Blinky

The example uses GPIO8:

```sh
cargo run \
  --manifest-path hazard3-esp32-c3-hal/Cargo.toml \
  --example blinky \
  --target riscv32imc-unknown-none-elf
```

## Hazard3 features

The crate exposes optional integration with the shared Hazard3 runtime:

```toml
hazard3-esp32-c3-hal = {
    version = "0.2",
    features = [
        "esp32c3",
        "rt",
        "critical-section-impl",
        "time",
        "time-driver",
        "executor-thread",
        "i2c-irq",
    ]
}
```

- `critical-section-impl` provides the ESP32-C3 RISC-V critical section. The
  `critical-section` crate itself is always a dependency (the shared-bus lock
  uses it), so the application must provide an implementation, either with
  this feature or its own.
- `time` exposes `hazard3-time`.
- `time-driver` initializes SYSTIMER target 0 for `hazard3-time`.
- `executor-thread` enables the shared thread-mode RISC-V executor.
- `i2c-irq` makes the async I2C driver interrupt-driven (`I2C_EXT0`) and
  enables the `interrupt` module. Without it, the async driver falls back to
  cooperative polling.

The time driver and network stack are separate features. `hazard3-net` is not
enabled or required until the ESP32-C3 network/ESP-NOW integration is tested.

## I2C master

`hal::i2c::I2c0` is a general-purpose I2C master driver for the ESP32-C3's
`I2C0` controller. It is not tied to any device: any `embedded-hal` or
`embedded-hal-async` I2C driver can use it.

```rust
use hazard3_esp32_c3_hal as hal;

// new(scl, sda, config)
let i2c = hal::i2c::I2c0::new(5, 4, hal::i2c::Config::default())
    .expect("valid I2C configuration");
```

Here SCL is GPIO5 and SDA is GPIO4, at 100 kHz.

### Configuration

`Config` is built with chained methods. It is `#[non_exhaustive]`, so it cannot
be written as a struct literal, which lets new settings be added without
breaking your code.

```rust
use hazard3_esp32_c3_hal::i2c::Config;

let cfg = Config::default()
    .frequency(400_000)        // 1 kHz ..= 400 kHz (default 100 kHz)
    .internal_pullups(false)   // external pull-ups only (default: on)
    .filter_threshold(4)       // glitch filter, 0 = off, max 15 (default 7)
    .bus_timeout_exp(20);      // hardware bus timeout 2^n cycles, 0 = off, max 22 (default 22)
```

Out-of-range values make `I2c0::new` return `Error::InvalidArgument`.

### Features

- Implements both `embedded_hal_async::i2c::I2c` (non-blocking) and
  `embedded_hal::i2c::I2c` (blocking), on top of a single shared state machine.
- Full `transaction` support: adjacent operations of the same direction are
  merged, a direction change produces a repeated START, and one STOP ends the
  transaction. `read`, `write` and `write_read` follow from it.
- Transfers larger than the 32-byte hardware FIFO are split automatically.
- With `i2c-irq`, the async implementation arms the `I2C_EXT0` interrupt and
  returns `Poll::Pending`: no busy-waiting, and the interrupt handler never
  touches the FIFO. Other tasks keep running during a transfer.
- Hardware bus timeout, NACK and arbitration-loss detection.
- NACK source: `Error::NoAcknowledge(NoAcknowledgeSource::Address)` means no
  device answered its address, `Data` means a data byte was refused. The
  controller does not report it, so every START sends the address in a
  hardware run of its own (one extra `END` pause, SCL held low), which makes the
  distinction exact.
- Automatic recovery: after any error, or after a cancelled transaction, the
  controller is fully reset and reconfigured, so the next transaction works as
  soon as the device is back on the bus.
- Bus clear: if a slave holds SDA low, up to 9 SCL pulses and a STOP free the
  bus before the controller is reconfigured. It runs in `I2c0::new` and on
  every recovery, and does nothing when SDA is already high. Call
  `i2c.recover_bus()` to force it; it returns `Error::Bus` if SDA stays low.
- Frequency from 1 kHz to 400 kHz, 7-bit addresses.

The blocking implementation never uses interrupts, so it also works with
interrupts disabled.

### Timeouts

Three layers, from the lowest to the highest:

| Layer | Detects | Applies to |
|-------|---------|------------|
| Hardware bus timeout (`Config::bus_timeout_exp`) | SCL held low | all transfers |
| Poll budget (`with_timeout_polls`) | a run that never completes | blocking, and async without `i2c-irq` |
| Software async timeout (`with_async_timeout`) | anything, including an interrupt that never fires | async transactions |

```rust
// `delay` is any `embedded_hal_async::delay::DelayNs` timer.
let i2c = hal::i2c::I2c0::new(5, 4, Config::default())?
    .with_async_timeout(delay, 50); // 50 ms per whole transaction
```

The software timeout covers a whole transaction, not one hardware run: size it
for the slowest case, roughly `bytes * 9 / frequency` plus margin. On timeout
the transaction is dropped, the bus is recovered and `Error::Timeout` is
returned.

### Sharing the bus

`I2c0` needs `&mut`, so one driver owns it. To use several devices, wrap the
bus in `SharedI2c` and give each driver its own handle:

```rust
use hazard3_esp32_c3_hal::i2c::{Config, I2c0, SharedI2c};

let bus = SharedI2c::new(I2c0::new(5, 4, Config::default())?);

let display = bus.device(); // implements embedded_hal_async::i2c::I2c
let sensor = bus.device();
```

The lock is held for a whole transaction, so two transactions never interleave,
and it is released if a transaction is cancelled. `SharedI2c` also wraps a
`TimedI2c`, which puts the software timeout on every device. It is async only.

### Wiring notes

- SDA and SCL need pull-up resistors (typically 4.7 kΩ). The internal pull-ups
  are enabled by default as a fallback but are too weak for reliable use; turn
  them off with `internal_pullups(false)` once external ones are fitted.
- Avoid GPIO18 and GPIO19 if you use the built-in USB-Serial-JTAG.
- The driver takes `scl` first, then `sda`.

### Limitations

- Only the `I2C0` controller, in master mode.
- 10-bit addressing is not supported.
- `I2c0` itself does not share the bus between tasks; use `SharedI2c` for that.
  `SharedI2c` has no blocking variant.
- More than 4 tasks waiting on the same `SharedI2c` still work, but the extra
  waiters poll instead of sleeping until a slot frees up.
- Completion without `i2c-irq` is detected by polling (the task yields on every
  poll, but the CPU does not sleep).
- The bus clear timing is spin-loop based and not calibrated; only its order of
  magnitude (well below 100 kHz) matters.

## Examples

Both examples are in `hazard3-esp32-c3-hal/examples/esp32-c3-blinky`. Wiring:
SCL on GPIO5, SDA on GPIO4, plus 3.3 V and a common ground. They use the async
I2C driver together with the Hazard3 executor and time driver, and run a LED
blink task concurrently, which keeps running during I2C transfers.

### SSD1306 OLED

Drives a 128×64 SSD1306 OLED at address `0x3C` through
[`hazard3-ssd1306`](https://github.com/jorgeandrecastro/Hazard3).

```sh
cd hazard3-esp32-c3-hal/examples/esp32-c3-blinky

cargo build --release \
  --bin ssd1306 \
  --target riscv32imc-unknown-none-elf

espflash flash --monitor \
  target/riscv32imc-unknown-none-elf/release/ssd1306
```

### Shared bus: SSD1306 + BMP280

Reads temperature and pressure from a BMP280 and displays them on the OLED,
with both devices on the same I2C bus. Each driver gets its own handle to the
shared bus. It exercises the read path (`write_read`), multi-device use and
error handling.

```sh
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin bmp280_oled

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/bmp280_oled
```

### Validated on hardware

Tested on an ESP32-C3 with a real SSD1306 module and a BMP280 sensor:

- the display initializes and full frames are flushed;
- sensor reads (register write followed by a read, with a repeated START)
  return correct data;
- two devices share the bus without interfering;
- the concurrent async timer (LED blink) keeps running during transfers;
- a missing device is reported as a NACK error instead of hanging;
- after a device is unplugged and plugged back in, the next transaction
  succeeds without recreating the `I2c0` driver;
- fast mode (400 kHz);
- consecutive merged reads without a repeated START, and writes larger than
  31 bytes;
- address vs. data NACK distinction (`NoAcknowledgeSource::Address` vs.
  `NoAcknowledgeSource::Data`), bus recovery, and the software async timeout.

## Validation

Build check for the target:

```sh
cargo check \
  --manifest-path hazard3-esp32-c3-hal/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --no-default-features \
  --features esp32c3,rt,time,critical-section-impl,time-driver,executor-thread,i2c-irq
```

The bus timing computation is pure and is tested on the host, without building
the HAL:

```sh
rustc --test --edition 2021 \
  hazard3-esp32-c3-hal/src/i2c/timing.rs -o /tmp/timing_tests
/tmp/timing_tests
```

## License

Licensed under either of MIT or Apache-2.0, at your option.