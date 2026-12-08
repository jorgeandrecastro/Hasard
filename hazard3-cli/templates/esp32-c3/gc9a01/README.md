# {{project-name}}

Minimal Hazard3 ESP32-C3 starter for a **GC9A01** round SPI display (240x240, RGB565).

## Build and flash

```sh
rustup target add riscv32imc-unknown-none-elf
cargo build --release --target riscv32imc-unknown-none-elf --bin gc9a01
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/gc9a01
```

## Wiring

Example pins, change the `Output::<N>`, `Spi2::new`, pin numbers in `src/gc9a01.rs` if needed.

| GC9A01 pin | ESP32-C3 connection |
|---|---|
| `SCL` / `SCK` | GPIO2 (SPI clock) |
| `SDA` / `MOSI` | GPIO3 (SPI data output) |
| `CS` | GPIO8 (chip select, active low) |
| `DC` | GPIO9 (data/command: low command, high data) |
| `RST` / `RES` | GPIO10 (reset, active low) |
| `GND` | GND |
| `VCC` | Power according to module datasheet, commonly 3.3 V or 5 V on modules with onboard regulator |

`SDA` and `SCL` are **SPI**, not I2C. `SCL` corresponds to SPI `SCK`; `SDA`
corresponds to `MOSI`. `DIN` on some modules corresponds to `SDA`. No `MISO`
connection is needed; `Spi2::new` receives a free `miso` GPIO number (GPIO7 in
this example), but nothing is connected to it.

If the module has no `BL` / `LED` pin, no backlight wiring is needed. If it has
one, connect it according to its datasheet.

SPI mode is **0**, MSB first. Initial speed is `1_000_000` Hz; after validating
wiring it can often be raised. `CS`, `DC`, `RST`, `SDA`, and `SCL` must match
the GPIO numbers in `src/gc9a01.rs`. ESP32-C3 logic is 3.3 V; if `VCC` is 5 V,
verify that the module has onboard regulator/level shifting.

The example tests `RED`, `GREEN`, `BLUE`, a blue rectangle, `HAZARD3` text, and
a diagnostic blink on GPIO4. `check!` prints `OK` / `ERR` instead of panicking
on display errors.
