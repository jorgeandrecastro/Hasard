# hazard3-bl61x-hal

HAL foundation for Bouffalo Lab BL616 and BL618 microcontrollers based on
[`hazard3-bl61x-pac`](../hazard3-bl61x-pac/).

See [CHANGELOG.md](CHANGELOG.md) for release history.

The crate establishes the chip and runtime feature selection, provides access
to the PAC, and includes an initial BL616 I2C0 driver.

```toml
[dependencies]
hazard3-bl61x-hal = { version = "0.3", features = ["bl616", "rt"] }
```

Select `bl616` or `bl618` (not both). The default chip is `bl616`; runtime
support is enabled by default. The `critical-section-impl` feature provides
the PAC's single-hart critical-section implementation. The PAC is available
through `hazard3_bl61x_hal::pac`.

## BL616 I2C and SSD1306

The initial `i2c::I2c0` driver provides blocking and async embedded-hal I2C.
Async transfers cooperatively poll; they do not use interrupts or allow the
CPU to sleep. The driver owns I2C0 and GLB and uses GPIO14 for SCL and GPIO11
for SDA, following the BL616DK SDK. Connect the OLED to 3.3 V and GND and
provide suitable external pull-ups (typically 2.2–4.7 kΩ) on both bus lines.
Check that these pins are available on your particular board.

The constructor requires the actual frequency of an already running XCLK and
configures the shared I2C clock from it. It supports standard mode up to
100 kHz. The controller handles packets of 1–256 bytes, or a read preceded by
1–4 write bytes and a repeated START. Other transaction shapes, including
empty/address-only operations, return `Error::Unsupported` without starting a
transfer. NACK, arbitration, FIFO errors and polling timeouts are reported.
The polling timeout is not a wall-clock duration. Cancellation disables and
clears the controller, but does not generate bus-clear pulses.

[`examples/ssd1306`](examples/ssd1306/src/lib.rs) shows the integration with
`hazard3-ssd1306` at address `0x3c`:

```sh
cargo check --manifest-path examples/ssd1306/Cargo.toml \
  --target riscv32imafc-unknown-none-elf
```

This is an integration example, **not yet a flashable firmware**. A board
startup must configure XCLK and flash, and the application must install a
Hazard3 time driver before calling it: `Ssd1306::init()` uses a 200 ms timer.
The existing runtime does not provide BL616 CLIC dispatch or a time driver,
and the PAC's `memory.x` is only a template. A bootable Bouffalo image also
requires the correct board-specific flash configuration and image header;
do not flash this example as-is. The driver and wiring have not yet been
validated on hardware. BL618 I2C is not implemented.

## PAC 0.3.0

This HAL uses `hazard3-bl61x-pac` 0.3.0. The PAC changes relevant to HAL users are:

- DMA exposes 34 registers and four channels (`C0..C3`).
- IR models the BL616/BL618 receiver only, with 9 IRRX registers.
- EMAC, AUADC and AUDAC are only available with the `bl618` feature.
- The memory map is checked against the SVD, and read-only or write-only
  registers now have matching register-level access.
- CLIC runtime support is still not provided by the PAC or `riscv-rt` 0.18.
  See the PAC README for the required runtime work and the hardware validation
  limitation.

See the [`hazard3-bl61x-pac` README](../hazard3-bl61x-pac/README.md) for the
full register and feature details.

The optional `time` feature re-exports `hazard3-time` types from
`hazard3_bl61x_hal::time`. The optional `executor-thread` feature exposes the
shared RISC-V executor as `hazard3_bl61x_hal::executor`. A BL61x-specific
`time-driver` is not available yet.

The crate targets `riscv32imafc-unknown-none-elf`.
