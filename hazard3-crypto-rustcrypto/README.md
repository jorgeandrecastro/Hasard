# hazard3-crypto-rustcrypto

Build metadata targets `riscv32imac-unknown-none-elf` and `riscv32imc-unknown-none-elf`.

Software drivers for [`hazard3-crypto`](https://crates.io/crates/hazard3-crypto),
built on the [RustCrypto](https://github.com/RustCrypto) crates.

Each driver is behind one Cargo feature named `hazard3-crypto-<operation>`
(`hazard3-crypto-sha256`, `hazard3-crypto-aes128-gcm`, `hazard3-crypto-p256-ecdsa`, ...).
Enabling it registers this crate's implementation as the global driver for that
operation, and pulls in only the RustCrypto crates it needs. The `all` feature
enables every driver.

```toml
[dependencies]
hazard3-crypto = "0.1"
hazard3-crypto-rustcrypto = { version = "0.1", features = ["hazard3-crypto-sha256", "hazard3-crypto-aes128-gcm"] }
```

To make sure Rust links this crate, add a dummy `use` like this:

```rust
use hazard3_crypto_rustcrypto as _;
```

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-crypto-rustcrypto`](https://github.com/embassy-rs/embassy/tree/main/embassy-crypto-rustcrypto).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.

