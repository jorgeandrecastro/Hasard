# hazard3-esp32-c3-hal

RISC-V HAL for Espressif ESP32-C3 microcontrollers.

This crate uses the official [`esp32c3`](https://crates.io/crates/esp32c3)
Peripheral Access Crate directly. It does not fork `esp-hal` or create a
replacement PAC.

```toml
[dependencies]
hazard3-esp32-c3-hal = { version = "0.1", features = ["esp32c3", "rt"] }
```

## Peripherals

| Peripheral | Status |
|------------|--------|
| GPIO       | Available |
| SYSTIMER time driver | Available (`time-driver`) |
| I2C master (`I2C0`) | Available: blocking and async, validated on hardware |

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
    version = "0.1",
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

- `critical-section-impl` provides the ESP32-C3 RISC-V critical section.
- `time` exposes `hazard3-time`.
- `time-driver` initializes SYSTIMER target 0 for `hazard3-time`.
- `executor-thread` enables the shared thread-mode RISC-V executor.
- `i2c-irq` makes the async I2C driver interrupt-driven (`I2C_EXT0`).
  Without it, the async driver falls back to cooperative polling.

The time driver and network stack are separate features. `hazard3-net` is not
enabled or required until the ESP32-C3 network/ESP-NOW integration is tested.

## I2C master

`hal::i2c::I2c0` is a general-purpose I2C master driver for the ESP32-C3's
`I2C0` controller. It is not tied to any device: any `embedded-hal` or
`embedded-hal-async` I2C driver can use it.

```rust
use hazard3_esp32_c3_hal as hal;

// new(scl, sda, config)
let i2c = hal::i2c::I2c0::new(5, 4, hal::i2c::Config { frequency: 100_000 })
    .expect("valid I2C configuration");
```

Here SCL is GPIO5 and SDA is GPIO4.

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
- Automatic recovery: after any error, or after a cancelled transaction, the
  controller is fully reset and reconfigured, so the next transaction works as
  soon as the device is back on the bus.
- Frequency from 1 kHz to 400 kHz, 7-bit addresses.

The blocking implementation never uses interrupts, so it also works with
interrupts disabled.

### Wiring notes

- SDA and SCL need pull-up resistors (typically 4.7 kΩ). The internal pull-ups
  are enabled as a fallback but are too weak for reliable use.
- Avoid GPIO18 and GPIO19 if you use the built-in USB-Serial-JTAG.
- The driver takes `scl` first, then `sda`.

### Limitations

- Only the `I2C0` controller, in master mode.
- 10-bit addressing is not supported.
- Read transfers are implemented but have not yet been validated on hardware.
- Completion without `i2c-irq` is detected by polling (the task yields on every
  poll, but the CPU does not sleep).

## SSD1306 OLED example

The `ssd1306` example drives a 128×64 SSD1306 OLED at address `0x3C` through
[`hazard3-ssd1306`](https://github.com/jorgeandrecastro/Hazard3), using the
async I2C driver together with the Hazard3 executor and time driver. It also
runs a LED blink task concurrently, which keeps running during I2C transfers.

Wiring: SCL on GPIO5, SDA on GPIO4, plus 3.3 V and a common ground.

```sh
cd hazard3-esp32-c3-hal/examples/esp32-c3-blinky

cargo build --release \
  --bin ssd1306 \
  --target riscv32imc-unknown-none-elf

espflash flash --monitor \
  target/riscv32imc-unknown-none-elf/release/ssd1306
```

Validated on an ESP32-C3 with a real SSD1306 module:

- the display initializes and a full frame is flushed;
- the concurrent async timer (LED blink) keeps running during transfers;
- a missing device is reported as a NACK error instead of hanging;
- after the device is unplugged and plugged back in, the next transaction
  succeeds without recreating the `I2c0` driver.

## Validation

```sh
cargo check \
  --manifest-path hazard3-esp32-c3-hal/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --no-default-features \
  --features esp32c3,rt,time,critical-section-impl,time-driver,executor-thread,i2c-irq
```

## License

Licensed under either of MIT or Apache-2.0, at your option.