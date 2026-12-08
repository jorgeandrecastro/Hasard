# hazard3-bl61x-hal

HAL foundation for Bouffalo Lab BL616 and BL618 microcontrollers based on
[`hazard3-bl61x-pac`](../hazard3-bl61x-pac/).

See [CHANGELOG.md](CHANGELOG.md) for release history.

This is the 0.3.0 release. The crate establishes the chip and runtime feature
selection and provides access to the PAC. Peripheral drivers will be added as
they are implemented and validated.

```toml
[dependencies]
hazard3-bl61x-hal = { version = "0.3", features = ["bl616", "rt"] }
```

Select `bl616` or `bl618` (not both). The default chip is `bl616`; runtime
support is enabled by default. The `critical-section-impl` feature provides
the PAC's single-hart critical-section implementation. The PAC is available
through `hazard3_bl61x_hal::pac`; driver APIs are not implemented yet.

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
