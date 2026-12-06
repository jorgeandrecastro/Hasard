# hazard3-usb-logger

Build metadata targets `riscv32imac-unknown-none-elf`.

USB implementation of the `log` crate for the Hazard3 ecosystem. This logger can be used by any device that implements the compatible `hazard3-usb` stack. When running,
it will output all logging done through the `log` facade to the USB serial peripheral.

Add `hazard3-usb-logger = "0.3"` to your application's `Cargo.toml` and use the
`hazard3_usb_logger` crate name. Pair it with `hazard3-sync` and `hazard3-futures`
to use compatible Hazard3 dependencies without duplicate copies.
Version 0.3 uses `hazard3-usb` 0.3.

## Usage

Add the following Hazard3 task to your application. The `Driver` type is different depending on which HAL you use.

 ```ignore
#[hazard3_executor::task]
async fn logger_task(driver: Driver<'static, USB>) {
    hazard3_usb_logger::run!(1024, log::LevelFilter::Info, driver);
}
```

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-usb-logger`](https://github.com/embassy-rs/embassy/tree/main/embassy-usb-logger).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.
