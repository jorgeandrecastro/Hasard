# hazard3-bl61x-hal

HAL foundation for Bouffalo Lab BL616 and BL618 microcontrollers based on
[`hazard3-bl61x-pac`](../hazard3-bl61x-pac/).

See [CHANGELOG.md](CHANGELOG.md) for release history.

This crate currently establishes the chip and runtime feature selection and
provides access to the PAC. Peripheral drivers will be added as they are
implemented and validated.

```toml
[dependencies]
hazard3-bl61x-hal = { version = "0.1", features = ["bl616", "rt"] }
```

Select `bl616` or `bl618` (not both). The default chip is `bl616`; runtime
support is enabled by default. The `critical-section-impl` feature provides
the PAC's single-hart critical-section implementation. The PAC is available
through `hazard3_bl61x_hal::pac`; driver APIs are not implemented yet.

The optional `time` feature re-exports `hazard3-time` types from
`hazard3_bl61x_hal::time`. The optional `executor-thread` feature exposes the
shared RISC-V executor as `hazard3_bl61x_hal::executor`. A BL61x-specific
`time-driver` is not available yet.

The crate targets `riscv32imafc-unknown-none-elf`.
