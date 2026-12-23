# hasard-gd32vw553-hal

Hardware Abstraction Layer (HAL) for the **GigaDevice GD32VW553** microcontroller
(RISC-V Nuclei N307 core, up to 160 MHz, Wi-Fi 6 + Bluetooth LE 5.2), built on
[`hasard-gd32vw553-pac`](../hasard-gd32vw553-pac). Part of the
[Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem, like
`hasard-bl61x-hal` for the BL61x.

## Status: 0.3.0, skeleton (blocking GPIO + UART + I2C)

| Item | State |
|---|---|
| PAC re-export (`hasard_gd32vw553_hal::pac`), `riscv_rt::entry` re-export | done |
| GPIO (ports A/B/C) | done: typed `Pin` → `Input`/`Output`/`Alternate` conversion (mode, pull, AF, output speed), port clock enabled on conversion, `embedded-hal` digital traits |
| UART (`USART0`/`UART1`/`UART2`) | done: blocking 8N1 polling, baud divider from the input clock (oversampling 16), inherent `read_byte`/`write_byte`/`write_all` + `core::fmt::Write` (no `embedded-hal` serial traits: removed in embedded-hal 1.0) |
| I2C (`I2C0`/`I2C1`) | done: blocking master, AUTOEND byte-count transfers (255-byte chunks), NACK detection + poll timeout, TIMING computed from the input clock, `embedded-hal` + `embedded-hal-async` i2c `I2c` traits |
| Example `blinky_uart` | done, links for `riscv32imafc-unknown-none-elf` (compile-verified only) |
| Test on real hardware | done for the I2C0/GPIO-AF path: the CLI `gd32vw553`/`quirky` template (SSD1306 counter increments per screen change) validated on a GD32VW553-IOT-V2 style board (CH340, tyutool ISP flash); UART output and GPIO output modes not yet exercised on hardware |
| I2C/SPI/timer/delay/watchdog/ADC, async, ECLIC runtime | to do (see below) |

## Usage

```rust
use hasard_gd32vw553_hal::gpio::{Pin, PORT_B};
use hasard_gd32vw553_hal::uart::{Config, Uart1};
use hasard_gd32vw553_hal::{entry, pac};

#[entry]
fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };
    per.rcu.apb1en().modify(|_r, w| w.uart1en().set_bit()); // UART1 clock

    let mut led = Pin::<PORT_B, 2>::new().into_output(false);
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(7); // UART1 TX
    let mut uart = Uart1::new(per.uart1, Config::new(115_200, 16_000_000));
    // ...
}
```

Rust target: `riscv32imafc-unknown-none-elf`. Firmware binaries link with the
`memory-x` feature and `-C link-arg=-Tlink.x` (see the `blinky_uart` example).

## Features

| Feature | Effect |
|---|---|
| `gd32vw553` (default) | GD32VW553K/H chip selection (forwarded to the PAC; registers are identical) |
| `rt` (default) | `riscv-rt` runtime, `entry` re-export, PAC `device.x` |
| `critical-section-impl` | forwards the PAC single-hart critical-section implementation |
| `memory-x` | provides the PAC `memory.x` (FLASH 0x0800_0000, RAM 0x2000_0000/320K) to the linker |

## Design notes and limitations

- **No clock-tree configuration**: drivers enable their own peripheral clocks
  (GPIO ports on pin conversion), but system clocks are the caller's job:
  `uart::Config::input_clock_hz` must be the actual USART input clock.
- **Blocking only**: UART transfers poll the status flags; there is no
  timeout and no interrupt path yet.
- **ECLIC dispatch** is the PAC-level limitation inherited from `riscv-rt` 0.18
  (no ECLIC/`mtvt` support): interrupt-driven drivers need a custom runtime,
  same as for the BL61x CLIC. See the PAC README.
- GPIO mode/pull/AF encodings and the UART init sequence follow the GD32VW55x
  SPL headers and examples; the `GD32VW55x_RM` (user manual) cross-check of
  access/reset semantics is still pending.
- Roadmap: SPI, TIMER (PWM/delay/time driver), watchdogs, ADC, then
  async variants on the Hasard executor once the ECLIC runtime exists.

## License

Dual-licensed, at your option: Apache License 2.0 or MIT, like the rest of
Hasard. See the repository `LICENSE-APACHE` / `LICENSE-MIT` files. Register
definitions come from the PAC (GigaDevice headers, BSD-3-Clause/Apache-2.0;
see `../hasard-gd32vw553-pac/NOTICE`).
