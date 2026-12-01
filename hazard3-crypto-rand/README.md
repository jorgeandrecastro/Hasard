# hazard3-crypto-rand

Random number generator driver for [`hazard3-crypto`](https://crates.io/crates/hazard3-crypto),
backed by the operating system's secure random source through
[`getrandom`](https://docs.rs/getrandom).

Depending on this crate registers `getrandom` as the global
[`hazard3_crypto::driver::Rng`](https://docs.rs/hazard3-crypto/latest/hazard3_crypto/driver/trait.Rng.html).

```toml
[dependencies]
hazard3-crypto = "0.1"
hazard3-crypto-rand = "0.1"
```

To make sure Rust links this crate, add a dummy `use` like this:

```rust
use hazard3_crypto_rand as _;
```

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-crypto-rand`](https://github.com/embassy-rs/embassy/tree/main/embassy-crypto-rand).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.
