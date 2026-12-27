# hasard-bl61x-hal

HAL for Bouffalo Lab BL616 and BL618 microcontrollers based on
[`hasard-bl61x-pac`](../hasard-bl61x-pac/), with BL616 I2C0, UART0, SPI0, PWM, GPIO, ADC, WDT, DMA, delay and TRNG drivers.

Part of the [Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem.
The fastest way to start is [`hasard-cli`](../hasard-cli/), which generates a
ready-to-build BL616 project (wiring, linker, flash script, pinned deps):

```sh
cargo install hasard-cli
hasard-cli new my-bl616 --chip bl616 --example quirky
cd my-bl616 && ./flash.sh
```

Examples: `quirky`, `ld2410c`, `gc9a01`, `boot-button`, `servo`,
`flame-ssd1306`, `wdg-dma-ssd1306`.

See [CHANGELOG.md](CHANGELOG.md) for release history.

The crate establishes the chip and runtime feature selection, provides access
to the PAC, and includes BL616 I2C0, UART0, SPI0, PWM, GPIO, ADC, WDT, DMA, delay and TRNG drivers.

```toml
[dependencies]
# Minimal (blocking / cooperative polling):
hasard-bl61x-hal = { version = "0.26.0", features = ["bl616", "rt", "critical-section-impl"] }

# Recommended for async apps (executor + TIMER0 time driver + CLIC IRQ wakes):
hasard-bl61x-hal = { version = "0.26.0", features = [
    "bl616",
    "rt",
    "critical-section-impl",
    "executor-thread",
    "time-driver",
    "i2c-irq",
] }
hasard-time-driver = { version = "0.3.1", features = ["tick-hz-1_000_000"] }
```

Select `bl616` or `bl618` (not both). The default chip is `bl616`; runtime
support is enabled by default. The PAC is available through
`hasard_bl61x_hal::pac`.

## Features

| Feature | What it enables |
|---|---|
| `bl616` / `bl618` | Target chip (pick one; `bl616` is the default). |
| `rt` | `riscv-rt` entry/runtime support (default). |
| `critical-section-impl` | Single-hart `critical-section` implementation from the PAC (required by the CLIC runtime). |
| `time` | Re-exports `hasard-time` types as `hasard_bl61x_hal::time`. |
| `executor-thread` | E907 single-hart executor re-exported as `hasard_bl61x_hal::executor` (uses `wfi` with interrupts enabled when idle). |
| `time-driver` | TIMER0 Hasard time driver (`Timer0Driver`) with CLIC-backed `schedule_wake` (TIMER0 compare line 52). Enables the CLIC runtime; does **not** enable `i2c-irq` (I2C stays cooperative-polling unless you also enable it). |
| `i2c-irq` | Interrupt-driven async `I2C0` waits on the CLIC (line 48). Also enables the CLIC runtime, so async UART waits can park on IRQ too. |

`crypto-rng` (BL616) registers the SEC_ENG TRNG as the global `hasard_crypto::driver::Rng` (needs `critical-section-impl` or a `_clic` feature).

`crypto` (BL616) registers SEC_ENG SHA-1/224/256/384/512(+512t), HMAC-SHA1/224/256/384/512 and AES-128/256-ECB/CBC/CTR/GCM as global `hasard-crypto` drivers (hardware-validated on BL616DK).

`time-driver` and/or `i2c-irq` install the HAL CLIC runtime (`mtvec` in CLIC mode,
`mnxti` dispatch). Do not define your own `_setup_interrupts` or
`_dispatch_core_interrupt` symbols when using them.

## BL616 SPI, GPIO, ADC and delay

- `pwm::Pwm` (PWM v2 MC0): configures clock/period, sets channel duty (thresholds
  or percent) and routes the positive output to any GPIO pad (`GPIO_FUNC_PWM0`).
  `Config::servo_50hz()` gives a 20 ms frame (32 kHz clock) for hobby servos;
  `set_pulse_us` / `set_threshold` set the pulse. Power servos from an external
  5V supply with common GND (not from board 3.3V). Use a free pad (on the
  BL616DK, GPIO17 is CAM/I2S in the SDK board config; prefer GPIO11/GPIO12).

- `spi::Spi0`: SPI0 master (mode 0, 8-bit, MSB first), polled FIFO. Blocking
  `SpiBus` and async `SpiDevice` (transaction runs inline). Pins/clock
  configured via `spi::Config` (XCLK + divisor).
- `spi::SoftSpi`: bit-banged SPI (mode 0) on any GPIO pads, implements the
  async `SpiDevice` trait for display drivers.
- `gpio::Output`: push-pull software GPIO output on any pad (0..=45), with
  `embedded-hal` `OutputPin`.
- `gpio::Input`: software GPIO input with pull-up/pull-down/none (`Pull`), with
  `embedded-hal` `InputPin` (e.g. BL616DK BOOT button on GPIO2, active-high).
  GPIO interrupts can be configured (`InterruptMode`, enable/clear/status) and,
  with the CLIC runtime enabled, awaited asynchronously via
  `Input::wait_for_interrupt` (shared `GPIO_INT0` line).
- `adc::Adc`: BL616 GPADC one-shot blocking reads (`read_raw`/`read_raw_count`/`read_mv`)
  with GPIO->channel mapping for BL616DK (`adc::Channel::from_gpio`, e.g. GPIO12=CH6).
  `adc::configure_analog_pin` sets the pad to analog mode. `Config` selects Vref
  (2.0V/3.2V) and resolution; multichannel is sequential one-shot per channel.
  No scan/DMA and no eFuse offset/gain trim.
- `wdg::Watchdog`: WDT (TIMER peripheral). `Config::reset_1k_3s()` gives a ~3s
  reset watchdog; `start()/feed()/stop()`. Uses WDT registers only, so it can
  coexist with `Timer0Driver`. Verify on hardware by not feeding it (board resets).
- `dma::Dma` (DMA0, 4 channels): minimal blocking `configure/start/wait` and
  `copy_mem` (mem-to-mem). Peripheral request IDs in `dma::request`. Hardware-validated
  on BL616DK mem-to-mem; uses non-cacheable OCRAM/WRAM alias for RAM buffers and
  returns `dma::Error::Timeout`/`Error::Dma`.

  ```rust,no_run
  let mut dma = hasard_bl61x_hal::dma::Dma::new(p.dma);
  let mut ch = dma.channel(hasard_bl61x_hal::dma::Channel::Ch0);
  let src = *b"DMA OK!!";
  let mut dst = [0u8; 8];
  ch.copy_mem(&src, &mut dst).unwrap(); // dst == src
  ```

- `trng::Trng` (SEC_ENG TRNG): blocking 32-byte entropy blocks / `fill_bytes` / `random_u32`.
  Enables SEC_ENG clock gate, waits on busy with timeout, and fails on TRNG health-test error
  (`ht_error`) instead of returning stale/bad data. With feature `crypto-rng` it registers as
  `hasard_crypto::driver::Rng` (`hasard_crypto::rng_fill_bytes`).
- `sha::Sha256` / `sha::Sha` (SEC_ENG SHA): blocking SHA-1/224/256/384/512/512T (`digest`/`update`/`finish`), busy-timeout, non-cacheable DMA staging buffer. Hardware-validated (SHA-256/1/512 NIST/"abc").
- `aes::Aes` (SEC_ENG AES): blocking AES-128/256 ECB/CBC/CTR encrypt/decrypt, busy-timeout, non-cacheable staging buffers. Hardware-validated (AES-128 ECB/CBC, AES-256 ECB, AES-128 CTR NIST vectors).
- `gmac::Gmac` (SEC_ENG GMAC): blocking GMAC/GHASH primitive (link mode), non-cacheable staging. Hardware-validated (NIST GHASH 1/2 blocks).
- `gcm` (AES-GCM): encrypt/decrypt+tag over AES-CTR+GMAC (16-byte aligned aad/pt/ct, 96-bit IV). Hardware-validated (NIST case 2).
- `delay::Delay`: blocking `DelayNs` backed by the TIMER0 free-running counter
  (1 µs ticks, matches the default time-driver rate).

### Crypto status (BL616 / SEC_ENG)

Validated (HW, BL616DK) and exposed:
- TRNG (`crypto-rng` global `Rng` driver).
- SHA-1/224/256/384/512/512-224/512-256 + HMAC-SHA1/224/256/384/512/512-224/512-256 (`crypto` global drivers).
- AES-128/256 ECB/CBC/CTR + AES-128/256-GCM (`crypto` global drivers); raw GMAC/GHASH primitive.

Remaining (not implemented / not validated):
- PKA (big-num/ECC/RSA): local draft only, wrong encoding/result on HW; blocks ECDSA/ECDH/RSA.
- AES-192: not exposed (no clear SEC_ENG AES-192 mode in SDK/reg defs checked).
- AES-GCM limits: 96-bit IV only, AAD/PT/CT must be 16-byte aligned (no streaming/partial-block API).
- No async/DMA IRQ crypto API (blocking only); no secure-boot/image-signing/OTP-key helpers.

`SoftSpi` is recommended for displays (e.g. GC9A01) when the SPI0 hardware
signal pins are not exposed on your board: it works on any GPIO pad. `Spi0`
routes the SPI0 peripheral to the pins you pass, but the BL616 SPI0 signals
are subject to pad-group routing/swap (SDK `spi_swap_set`, groups of 12 pins);
the default BL616DK mapping is SCLK=GPIO13, MOSI=GPIO19, MISO=GPIO18, CS=GPIO12.
If you do not have those pins (or a validated group mapping) available, prefer
`SoftSpi`.

## BL616 I2C and SSD1306

The `i2c::I2c0` driver provides blocking and async embedded-hal I2C. Async
transfers cooperatively poll; they do not use interrupts or allow the CPU to
sleep. The driver owns I2C0 and GLB and uses GPIO14 for SCL and GPIO11 for
SDA, following the BL616DK SDK. Connect the OLED to 3.3 V and GND and provide
suitable external pull-ups (typically 2.2–4.7 kΩ) on both bus lines; the
internal pull-ups are a fallback only. Check that these pins are available on
your particular board.

`Config` takes the actual frequency of an already running XCLK and configures
the shared I2C clock from it. It supports standard mode up to 100 kHz:

```rust,ignore
use hasard_bl61x_hal::i2c::{Config, I2c0};
use hasard_bl61x_hal::time::{khz, mhz};

let cfg = Config::new(mhz(40)).frequency(khz(100));
let mut i2c = I2c0::new(pac_i2c0, pac_glb, cfg)?;
```

`Config::internal_pullups` enables the internal pull-ups, and
`I2c0::with_timeout_polls` changes the polling timeout. The controller handles
packets of 1–256 bytes, or a read preceded by 1–4 write bytes and a repeated
START. Other transaction shapes, including empty/address-only operations,
return `Error::Unsupported` without starting a transfer. NACK, arbitration,
FIFO errors and polling timeouts are reported. After a bus error the driver
resets the controller and runs a bus clear (up to 9 SCL pulses and a STOP);
`I2c0::recover_bus` forces it, and dropping a transfer future is safe. The
polling timeout is not a wall-clock duration.

With the `i2c-irq` feature, async waits park on the `I2C0` CLIC interrupt
(line 48) instead of busy-polling: `I2c0::new` initializes the CLIC through
the `interrupt` module (standard `riscv-rt` trap setup, `mnxti` claim dispatch, machine-external
interrupts enabled), the handler masks the peripheral sources, records the
event and wakes the task, and the future performs FIFO work again in poll
context. The feature pulls in the PAC single-hart `critical-section`
implementation for the handler/task waker slot and opts `riscv-rt` out of its
default interrupt setup/dispatch — do not define your own
`_setup_interrupts` or `_dispatch_core_interrupt` symbols with it enabled.
In this mode the timeout counts polls/wakeups rather than wall time, so a
sleeping executor must bound the overall operation itself. Without the
feature, cooperative polling is unchanged. Other drivers register their
handlers the same way with
`interrupt::bind(ExternalInterrupt::<LINE>, handler, Priority::DEFAULT)`
(the template time driver uses this for `TIMER0_CH0` `schedule_wake`).

[`examples/ssd1306`](examples/ssd1306/src/lib.rs) shows the integration with
`hasard-ssd1306` at address `0x3c`:

```sh
cargo check --manifest-path examples/ssd1306/Cargo.toml \
  --target riscv32imafc-unknown-none-elf
```

This is an integration example, **not yet a flashable firmware**. A board
startup must configure XCLK and flash, and the application must install a
Hasard time driver before calling it: `Ssd1306::init()` uses a 200 ms timer.
Enable `time-driver` (and select a `hasard-time-driver` tick feature such as
`tick-hz-1_000_000`) to use the built-in `Timer0Driver`, and `i2c-irq` for
interrupt-driven I2C waits; the `hasard-cli` `bl616` / `quirky` template shows
the recommended executor + `time-driver` + `i2c-irq` setup. The PAC's
`memory.x` is only a template. A bootable
Bouffalo image also requires the correct board-specific flash configuration
and image header; do not flash this example as-is. The driver and wiring
were validated on a BL616DK board with an SSD1306 at `0x3c` (see the
`hasard-cli` `bl616` / `quirky` template, which rotates Quirky /
`Hello Hasard!!` / inverted Quirky with a running counter through the
interrupt-driven path). BL618 I2C is not implemented.

## BL616 UART

The `uart::Uart0` driver provides blocking `write`/`flush`/`read` and async
`write_async`/`read_async` for `UART0` (GPIO21 TX, GPIO22 RX on the
BL616DK). The line is 8N1 at the configured baud rate, derived from XCLK with
the SDK divisor formula.

Async waits poll cooperatively by default. When the CLIC runtime is enabled
(feature `i2c-irq` or `time-driver`), `Uart0::new` binds the UART0 CLIC line
(44) and async waits park on that interrupt (the handler masks the source,
latches the event and wakes the parked task). Hardware-validated with an
LD2410C 24 GHz radar in the `hasard-cli` `bl616` / `ld2410c` template.

## PAC 0.4.0 (breaking)

This HAL uses `hasard-bl61x-pac` 0.4.0. PAC 0.3.0 generated the BL602/BL702
I2C `config` layout (7-bit address at 8:14, packet length at 16:23); PAC
0.4.0 corrects it to the BL616 layout (10-bit address at 8:17, packet
length at 20:27). With the old pair, I2C packets were programmed with the
wrong address/length and an SSD1306 stayed black. The PAC changes relevant
to HAL users are:

- DMA exposes 34 registers and four channels (`C0..C3`).
- IR models the BL616/BL618 receiver only, with 9 IRRX registers.
- EMAC, AUADC and AUDAC are only available with the `bl618` feature.
- The memory map is checked against the SVD, and read-only or write-only
  registers now have matching register-level access.
- CLIC runtime support is still not provided by the PAC or `riscv-rt` 0.18.
  See the PAC README for the required runtime work and the hardware validation
  limitation.

See the [`hasard-bl61x-pac` README](../hasard-bl61x-pac/README.md) for the
full register and feature details.

The optional `time` feature re-exports `hasard-time` types from
`hasard_bl61x_hal::time`. The optional `executor-thread` feature exposes the
shared E907 RISC-V executor as `hasard_bl61x_hal::executor` (it sleeps in
`wfi` with interrupts enabled when idle — see the `platform-riscv32-e907`
feature in `hasard-executor`). `time-driver` provides `Timer0Driver` (register
with `time_driver_impl!`, call `init(&peripherals.glb)` once, and enable the
matching `hasard-time-driver` tick feature, e.g. `tick-hz-1_000_000`).

The crate targets `riscv32imafc-unknown-none-elf`.
