# hasard-esp32-c3-hal

RISC-V HAL for Espressif ESP32-C3 microcontrollers.

Part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem.
The fastest way to start is [`hasard-cli`](../hasard-cli/), which generates a
ready-to-build project (wiring, linker, flash command, pinned deps):

```sh
cargo install hasard-cli
hasard-cli new my-esp32c3 --chip esp32-c3 --example quirky
cd my-esp32c3
```

This crate uses the official [`esp32c3`](https://crates.io/crates/esp32c3)
Peripheral Access Crate directly. It does not fork `esp-hal` or create a
replacement PAC.

```toml
[dependencies]
hasard-esp32-c3-hal = { version = "0.22.0", features = ["esp32c3", "rt"] }
```

See [CHANGELOG.md](CHANGELOG.md) for the changes in each release.

## Peripherals

| Peripheral | Status |
|------------|--------|
| GPIO       | Available |
| SYSTIMER time driver | Available (`time-driver`) |
| I2C master (`I2C0`) | Available: blocking and async, shared bus, bus recovery, software timeout, address vs. data NACK. Validated on hardware (SSD1306, BMP280) |
| UART (`UART1`) | Available: blocking, `nb` and async (`uart-irq`). Validated on hardware (GPIO4 to GPIO5 loopback and LD2410C at 256 000 baud) |
| SPI master (`SPI2`) | Available: blocking and async (polling, or interrupt-driven with `spi-irq`), full-duplex loopback and TX-only. Validated on hardware in four modes and at 1, 4, 10, 20 and 40 MHz (polling async); the `spi-irq` path is build-checked but not yet hardware-validated |
| ADC1 (`APB_SARADC`) | Available: blocking and async (polling, or interrupt-driven with `adc-irq`) one-shot reads on GPIO0-GPIO5, raw 12-bit and nominal millivolts. Validated on hardware (blocking and async IRQ reads sweep the full range); `read_mv` is an uncalibrated nominal estimate |
| LEDC PWM | Available: 6 low-speed channels, 4 timers, GPIO-matrix output on any pin, 1-14 bit duty. Validated on hardware (fade on GPIO8) |
| GPIO input + IRQ (`gpio-irq`) | Available: `Input` with async edge/level waits (`wait_for_*`) on `GPIO` interrupt. Validated on hardware (BOOT button GPIO9) |
| Internal temperature sensor (`tsens`) | Available: raw + Celsius estimate (uncalibrated). Validated on hardware |
| RNG | Available: 32-bit hardware random values / byte fill. `crypto` feature registers the `hasard-crypto` RNG driver. Validated on hardware |
| AES (128/256 ECB/CBC/CTR/GCM/CCM/CMAC) | Available: hardware-accelerated AES-128/256 (ECB/CBC/CTR; GCM/CCM/CMAC with SW auth). `crypto` feature registers `hasard-crypto` AES drivers. Validated on hardware |
| TIMG (general-purpose timer) | Available: TIMG0/TIMG1 54-bit counter (APB 80 MHz). Validated on hardware |
| SHA (SHA-1/224/256) | Available: hardware-accelerated SHA-1/SHA-224/SHA-256, streaming/multi-block. `crypto` feature registers the `hasard-crypto` SHA drivers. Validated on hardware |
| HMAC (SHA-1/224/256) | Available: HMAC-SHA1/224/256 over HW SHA. `crypto` feature registers `hasard-crypto` HMAC drivers. Validated on hardware |
| HMAC (peripheral, eFuse) | Available: upstream HMAC-SHA256 using an eFuse key block (HMAC_UP). Key never readable by software. Validated on hardware |
| RSA (modexp) | Available: hardware-accelerated modular exponentiation (32-bit size steps, up to 3072-bit). Validated on hardware |
| eFuse (read-only) | Available: MAC address, key purposes, secure-boot flag. Validated on hardware |
| WDT (MWDT) | Available: TIMG0/TIMG1 disable/enable/feed (stage-0). Validated on hardware |
| SYSTIMER | Available: UNIT0/UNIT1 52-bit counter read. Validated on hardware |

## Blinky

The example uses GPIO8:

```sh
cargo run \
  --manifest-path hasard-esp32-c3-hal/Cargo.toml \
  --example blinky \
  --target riscv32imc-unknown-none-elf
```

## Hasard features

The crate exposes optional integration with the shared Hasard runtime:

```toml
hasard-esp32-c3-hal = {
    version = "0.5.0",
    features = [
        "esp32c3",
        "rt",
        "critical-section-impl",
        "time",
        "time-driver",
        "executor-thread",
        "i2c-irq",
        "uart-irq",
        "spi-irq",
        "adc-irq",
        "gpio-irq",
    ]
}
```

- `critical-section-impl` provides the ESP32-C3 RISC-V critical section. The
  `critical-section` crate itself is always a dependency (the shared-bus lock
  uses it), so the application must provide an implementation, either with
  this feature or its own.
- `time` exposes `hasard-time`.
- `time-driver` initializes SYSTIMER target 0 for `hasard-time`.
- `executor-thread` enables the shared thread-mode RISC-V executor.
- `i2c-irq` makes the async I2C driver interrupt-driven (`I2C_EXT0`) and
  enables the `interrupt` module. Without it, the async driver falls back to
  cooperative polling.
- `uart-irq` makes the async UART driver interrupt-driven (`UART1`) and enables
  the `interrupt` module. Without it, the async methods poll cooperatively.
- `spi-irq` makes the async SPI driver interrupt-driven (`SPI2` transfer-done)
  and enables the `interrupt` module. Without it, the async methods poll
  cooperatively with a spin budget; with it there is no budget, so race the
  transfer against your own timeout if a lost completion interrupt must not
  hang the task (the same trade-off as `i2c-irq`).
- `adc-irq` makes the async ADC driver interrupt-driven (`APB_ADC`) and enables
  the `interrupt` module. Without it, the async reads poll cooperatively.
- `gpio-irq` enables async GPIO input waits (`gpio::Input::wait_for_*`) on the
  `GPIO` interrupt.
- `irq` is the common base of `i2c-irq`, `uart-irq`, `spi-irq`, `adc-irq` and `gpio-irq`; you do not need to
  select it yourself.

The time driver and network stack are separate features. `hasard-net` is not
enabled or required until the ESP32-C3 network/ESP-NOW integration is tested.

## SPI master

`hal::spi::Spi2` drives the ESP32-C3 `SPI2` controller with GPIO-matrix
routing and software chip select. It implements blocking and async
`embedded-hal` SPI traits and splits transfers into 64-byte FIFO blocks. With
the `spi-irq` feature the async transfers wait on the `SPI_TRANS_DONE`
interrupt instead of polling the busy bit; the handler only clears and masks
the interrupt and wakes the task, never touching the CPU buffer.

```rust
use hasard_esp32_c3_hal::spi::{Config, Mode, Spi2};

// Full-duplex: SCLK GPIO6, MOSI GPIO7, MISO GPIO2.
let mut spi = Spi2::new(
    6,
    7,
    2,
    Config::new()
        .frequency(10_000_000)
        .mode(Mode::Mode0),
)?;

// TX-only: no MISO pin is allocated.
let mut display_spi = Spi2::new_tx_only(
    2,
    3,
    Config::new()
        .frequency(10_000_000)
        .mode(Mode::Mode0),
)?;
```

`set_config` changes frequency or mode on an existing instance. The maximum
accepted frequency is 40 MHz, subject to the hardware divider. Only one
`Spi2` instance may exist; a second instance returns `Error::InUse`.
Dropping the instance releases its pins, the SPI2 clock and the instance guard.

`new_tx_only` has no MISO pin. Reads and full-duplex transfers return
`Error::RxDisabled`; writes and `flush` remain available. GPIO12 through GPIO17
are rejected because they are normally connected to the flash.

## ADC1

`hal::adc::Adc` drives the ESP32-C3 SAR ADC (`APB_SARADC`) in one-shot mode:
one software-triggered conversion at a time on channels GPIO0-GPIO5. Configure
the pin as analog first, then read raw (exact) or nominal millivolts
(uncalibrated estimate — no eFuse curve fitting yet):

```rust
use hasard_esp32_c3_hal::adc::{Adc, Attenuation, Channel, Config};

hal::adc::configure_analog_pin(0)?;
let mut adc = Adc::new(Config::new().attenuation(Attenuation::Db11))?;

let raw: u16 = adc.read_raw(Channel::Gpio0)?; // 0..=4095, blocking
let mv: u32 = adc.read_mv_async(Channel::Gpio4).await?; // nominal, async
```

`read_raw` spins with a budget and returns `Error::Timeout` if the conversion
never completes. The async variants poll cooperatively by default, or sleep
on the `APB_ADC` interrupt with the `adc-irq` feature. Only one `Adc` may
exist at a time (`Error::InUse`).

## I2C master

`hal::i2c::I2c0` is a general-purpose I2C master driver for the ESP32-C3's
`I2C0` controller. It is not tied to any device: any `embedded-hal` or
`embedded-hal-async` I2C driver can use it.

```rust
use hasard_esp32_c3_hal as hal;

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
use hasard_esp32_c3_hal::i2c::Config;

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
use hasard_esp32_c3_hal::i2c::{Config, I2c0, SharedI2c};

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

## UART

`hal::uart::Uart1` drives `UART1`. `UART0` is left to the console.

```rust,ignore
use embedded_io_async::{Read as _, Write as _};
use hasard_esp32_c3_hal::uart::{Config, Uart1};

// new(tx, rx, config): TX on GPIO4, RX on GPIO5.
let (mut tx, mut rx) = Uart1::new(4, 5, Config::default())?.split();

tx.write_all(b"AT\r\n").await?;
tx.flush().await?;                 // waits until the last bit has left

let mut buf = [0u8; 64];
let n = rx.read(&mut buf).await?;  // no need to know the length in advance
```

### Configuration

```rust,ignore
use hasard_esp32_c3_hal::uart::{Config, DataBits, Parity, StopBits};

let cfg = Config::default()
    .baud(256_000)                // up to 5 000 000 (default 115 200)
    .data_bits(DataBits::Eight)   // Five ..= Eight (default Eight)
    .parity(Parity::None)         // None, Even, Odd (default None)
    .stop_bits(StopBits::One)     // One, OnePointFive, Two (default One)
    .rx_full_threshold(32)        // 1 ..= 127 bytes (default 64)
    .rx_idle_timeout(4);          // 1 ..= 85 characters (default 10)
```

An invalid pin, baud rate or threshold makes `Uart1::new` return
`Error::InvalidArgument`. The baud rate is derived from the 40 MHz XTAL, so it
does not depend on the CPU or APB frequency.

### Reading

`read` returns the bytes received so far when the line stays idle for
`rx_idle_timeout` characters, when the FIFO reaches `rx_full_threshold`, or
when the buffer can be filled (checked each time the task is woken). One call
is therefore not guaranteed to return one whole protocol frame: accumulate the
bytes and search for the frame boundaries.

Dropping a `read` future loses no data. To bound the wait:

```rust,ignore
// `delay` is any `embedded_hal_async::delay::DelayNs` timer.
let n = rx.read_with_timeout(&mut buf, &mut delay, 100).await?;
```

### Traits

`Uart1`, `Uart1Tx` and `Uart1Rx` implement, according to their direction:

- `embedded_io::{Read, Write}` (blocking);
- `embedded_io_async::{Read, Write}` (async);
- `embedded_hal_nb::serial::{Read, Write}` (non-blocking, byte by byte).

`Uart1Tx` also implements `embedded_io::WriteReady`, and `Uart1Rx`
`embedded_io::ReadReady`. The blocking and `nb` methods never use interrupts.

### Errors

`Framing`, `Parity`, `Overrun` and `Break` are reported by reads. Bytes with a
framing or parity error are discarded by the hardware; after an overrun the RX
FIFO is emptied. Reading can go on after any of them.

### Limitations

- Only `UART1`; only one `Uart1` must exist at a time.
- No hardware or software flow control, no RS-485 mode, no DMA.
- No reconfiguration without calling `Uart1::new` again.

## Examples

The examples are in `hasard-esp32-c3-hal/examples/esp32-c3-blinky`. Wiring of the I2C bus:
SCL on GPIO5, SDA on GPIO4, plus 3.3 V and a common ground. They use the async
drivers together with the Hasard executor and time driver, and run a LED
blink task concurrently, which keeps running during I2C transfers.

### SSD1306 OLED

Drives a 128×64 SSD1306 OLED at address `0x3C` through
[`hasard-ssd1306`](https://github.com/jorgeandrecastro/Hasard).

```sh
cd hasard-esp32-c3-hal/examples/esp32-c3-blinky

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

### GC9A01 SPI display

Uses [`hasard-gc9a01`](https://crates.io/crates/hasard-gc9a01). SPI mode 0,
MSB first, 10 MHz initial speed. No `MISO` connection is needed. `SCL` and
`SDA` on the display are SPI clock and data output, not I2C.

| GC9A01 pin | ESP32-C3 connection |
|------------|---------------------|
| `SCL` | GPIO2 (SPI clock) |
| `SDA` | GPIO3 (SPI data output) |
| `CS` | GPIO8 (chip select) |
| `DC` | GPIO9 (data/command) |
| `RST` / `RES` | GPIO10 (hardware reset) |
| `VCC` / `GND` | Module power and common ground according to its datasheet |

If the module has a `BL` / `LED` backlight pin, connect it according to its
datasheet; it is not used by this example.

```sh
cd hasard-esp32-c3-hal

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin gc9a01

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/gc9a01
```

### ADC1: potentiometer on GPIO0

Reads ADC1_CH0 (GPIO0) blocking and async in turn and prints the raw value and
its nominal millivolt estimate. Connect a potentiometer between 3V3 and GND
with the wiper on GPIO0.

```sh
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin adc1

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/adc1
```

### `uart_loopback`

UART transmit/receive test. Connect **GPIO4 (TX)** to **GPIO5 (RX)**.

```sh
cd hasard-esp32-c3-hal

cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin uart_loopback

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/uart_loopback
```

### UART: LD2410C radar + SSD1306

Reads the frames of an LD2410C 24 GHz presence sensor on `UART1` at 256 000
baud and displays them on the OLED.

| ESP32-C3 | Connect to |
|----------|------------|
| GPIO6 (TX) | LD2410C RX |
| GPIO21 (RX) | LD2410C TX |
| GPIO5 / GPIO4 | OLED SCL / SDA |

Power the sensor according to its module's datasheet and share the ground.
GPIO21 is also the default `UART0` TX pin, which the boot ROM drives at reset:
prefer another free pin for your own wiring.

```sh
cargo build --release \
  --manifest-path examples/esp32-c3-blinky/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --bin ld2410c

espflash flash --monitor \
  examples/esp32-c3-blinky/target/riscv32imc-unknown-none-elf/release/ld2410c
```

### Validated on hardware

UART: tested on an ESP32-C3 with a GPIO4 to GPIO5 loopback bridge (with and
without `uart-irq`) and with an LD2410C radar at 256 000 baud (8N1):

- TX and `flush` (`write_all` + `flush`) with loopback verification;
- concurrent read/write transfers larger than 128 bytes;
- `read_with_timeout` returning on timeout when the link is disconnected;
- `Overrun` error reporting when incoming data overflows without reading;
- continuous async reception and OLED rendering with the `ld2410c` example.

Blocking and `nb` traits, as well as parity/framing errors with an external
peer, remain to be tested with a second UART device.

I2C: tested on an ESP32-C3 with a real SSD1306 module and a BMP280 sensor:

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
  --manifest-path hasard-esp32-c3-hal/Cargo.toml \
  --target riscv32imc-unknown-none-elf \
  --no-default-features \
  --features esp32c3,rt,time,critical-section-impl,time-driver,executor-thread,i2c-irq,uart-irq,spi-irq,adc-irq
```

Hardware validation of peripherals is performed with the target binaries in
`examples/esp32-c3-blinky`. The SPI loopback test connects GPIO7 to GPIO2 and
has passed modes 0 through 3 at 1, 4, 10, 20 and 40 MHz.

## License

Licensed under either of MIT or Apache-2.0, at your option.