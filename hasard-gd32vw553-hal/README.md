# hasard-gd32vw553-hal

Hardware Abstraction Layer (HAL) for the **GigaDevice GD32VW553** microcontroller
(RISC-V Nuclei N307 core, up to 160 MHz, Wi-Fi 6 + Bluetooth LE 5.2), built on
[`hasard-gd32vw553-pac`](../hasard-gd32vw553-pac). Part of the
[Hasard](https://github.com/jorgeandrecastro/Hasard) ecosystem, like
`hasard-bl61x-hal` for the BL61x.

## Status: 0.18.1, HAL with ECLIC async runtime (blocking GPIO + UART + I2C + SPI + PWM + watchdog + ADC + timer capture, TRNG, async I2C/UART/GPIO/DMA/time)

| Item | State |
|---|---|
| PAC re-export (`hasard_gd32vw553_hal::pac`), `riscv_rt::entry` re-export | done |
| GPIO (ports A/B/C) | done: typed `Pin` → `Input`/`Output`/`Alternate` conversion (mode, pull, AF, output speed), port clock enabled on conversion, `embedded-hal` digital traits; with `gpio-irq`, `wait_for_rising_edge`/`wait_for_falling_edge` park on EXTI interrupts (SYSCFG-routed, ECLIC lines 25-29/42/59), cooperative level polling otherwise |
| UART (`USART0`/`UART1`/`UART2`) | done: blocking 8N1 polling, baud divider from the input clock (oversampling 16), inherent `read_byte`/`write_byte`/`write_all` + `core::fmt::Write` (no `embedded-hal` serial traits: removed in embedded-hal 1.0); with `uart-irq`, `write_async`/`read_async`/`flush_async` park on TX/RX interrupts (handler masks sources, overrun reported) |
| I2C (`I2C0`/`I2C1`) | done: blocking master, AUTOEND byte-count transfers (255-byte chunks), NACK detection + poll timeout, TIMING computed from the input clock, `embedded-hal` + `embedded-hal-async` i2c `I2c` traits; with `i2c-irq`, async transfers park on EV/ER interrupts (polling fallback otherwise) |
| ECLIC runtime (`interrupt`, `_eclic`) | done following the BL61x CLIC pattern adapted to the N307 ECLIC (mtvec CLIC-mode 3, MTVT, `mnxti` dispatch, `bind` API); hardware-validated via the CLI `quirky-async` template |
| DMA (`dma`) | done: blocking single-data memory↔peripheral byte transfers (CH0-7, SRAM only) + async IRQ/waker (`dma-irq`, `wait_async`/`transfer_async`). UART: TX `write_all_dma_blocking`/`write_all_dma` (CH7/SUBPERI4), RX `read_exact_dma_blocking`/`read_exact_dma` (CH2/SUBPERI4). SPI: `with_tx_dma(tx,rx,subperi)` (TX CH3 / RX CH2 / SUBPERI3, RX drained) routes `SpiBus` writes; `transfer_dma_blocking` for full-duplex SRAM buffers. Flash-resident buffers fall back to CPU. Hardware-validated: `uart-dma-tx`, USART0 DMA RX echo (blocking+async), ST7789V (sprite+text) |
| Time driver (`time_driver`, `time-driver`) | done: SysTimer `MTIMER`/`MTIMERCMP` (ECLIC line 7) `Driver` impl with backup re-arm; hardware-validated via the CLI `quirky-async` template |
| SPI0 | done: blocking master (modes 0-3, prescaler from the input clock), `embedded-hal` + `embedded-hal-async` `SpiBus` (cooperative async), `ExclusiveDevice` CS wrapper; hardware-validated via the CLI `st7789v` template |
| Delay (`delay`) | done: busy-wait on the SysTimer `MTIMER` (selects CLKSRC=1 on creation), inherent + `embedded-hal` `DelayNs`; hardware-validated via the CLI templates |
| Timer PWM (`timer`) | done: TIMER0/1/2 channels 0-3 by raw register offsets (prescaler/period from the input clock, duty in ticks or percent); hardware-validated via the CLI `pwm-led-fade` template (external LED on PA2/TIMER1_CH2) |
| Timer input capture (`timer`) | done: TIMER0/1/2 capture channels 0-3 (polling, rising/falling/both, raw counter); hardware-validated via the CLI `tim-capture` template (PA1/TIMER1_CH1) |
| Watchdog (`wdg`) | done: FWDGT on IRC32K (prescaler DIV4-256, reload, `feed`); hardware-validated via the CLI `iwdg-reset` template (reset-cause flags over UART, deliberate starvation reset loop) |
| ADC (`adc`) | done: blocking single-shot conversions (software trigger, EOC polling), clock prescaler + sample time config, channels 0-8 + internal temperature (9) and Vrefint (10); hardware-validated via the CLI `adc-temp` template (die temperature + Vref over UART, no external hardware) |
| Example `blinky_uart` | done, links for `riscv32imafc-unknown-none-elf` (compile-verified only) |
| Test on real hardware | done for the I2C0/GPIO-AF path (blocking `quirky` template) and the ECLIC/SysTimer/async-I2C/UART path (`quirky-async` template): SSD1306 counter increments per screen change, onboard LED (PC13) blinks, and the async UART echo task responds in the terminal, on a GD32VW553-IOT-V2 style board (CH340, tyutool ISP flash). The SPI0 path is likewise validated via the CLI `st7789v` template (ST7789V TFT showing Quirky + counter, LED blinking). Timer PWM, FWDGT watchdog, SysTimer delay and the ADC internal channels are validated via the `pwm-led-fade`, `iwdg-reset` and `adc-temp` templates. EXTI async GPIO edge waits are validated via the `gpio-irq-button` template (PA2 3-pin switch, LED toggle + UART log) |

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
| `i2c-irq` | interrupt-driven async I2C through the ECLIC runtime (implies `_eclic`) |
| `uart-irq` | interrupt-driven async UART waits through the ECLIC runtime (implies `_eclic`) |
| `gpio-irq` | interrupt-driven async GPIO edge waits through EXTI/ECLIC (implies `_eclic`) |
| `time-driver` | SysTimer Hasard time driver (implies `_eclic`; select the tick rate via `hasard-time-driver` features) |
| `time` | `hasard-time` re-export path (dependency only) |
| `executor-thread` | `hasard-executor` with the `platform-riscv32-n307` idle (wfi with interrupts enabled, like the BL61x e907 platform) |

## Design notes and limitations

- **No clock-tree configuration**: drivers enable their own peripheral clocks
  (GPIO ports on pin conversion), but system clocks are the caller's job:
  `uart::Config::input_clock_hz` must be the actual USART input clock.
- **Blocking by default**: UART/I2C transfers poll the status flags;
  async waits park on interrupts only under `i2c-irq`/`uart-irq`
  (cooperative polling otherwise, and the async paths have no poll
  timeout — the blocking paths keep theirs).
- **ECLIC runtime**: implemented (`interrupt` module, BL61x CLIC pattern
  adapted to the N307 ECLIC) and validated on hardware via the
  `quirky-async` CLI template (executor idle in `wfi`, SysTimer wakes,
  I2C EV/ER wakes). One async transfer parks at a time (single waker slot).
- GPIO mode/pull/AF encodings and the UART init sequence follow the GD32VW55x
  SPL headers and examples; the `GD32VW55x_RM` (user manual) cross-check of
  access/reset semantics is still pending.
- Roadmap: DMA (SPI/UART), RTC, Wi-Fi/BLE via the vendor SDK.

## License

Dual-licensed, at your option: Apache License 2.0 or MIT, like the rest of
Hasard. See the repository `LICENSE-APACHE` / `LICENSE-MIT` files. Register
definitions come from the PAC (GigaDevice headers, BSD-3-Clause/Apache-2.0;
see `../hasard-gd32vw553-pac/NOTICE`).
