# {{project-name}}

TRNG (hardware RNG) demo for Bouffalo Lab BL616, using the SEC_ENG TRNG via `hasard-bl61x-hal`.

It reads 32-byte blocks and also fills buffers through `hasard_crypto::rng_fill_bytes` (global CSPRNG driver).
UART0 TX on GPIO21 prints hex values (USB-UART on BL616DK). Verify on real hardware: values change,
no timeout/health-test error.

## Build

```sh
cargo build --release
```
