# hasard-crypto-rand

Random number generator driver for [`hasard-crypto`](https://crates.io/crates/hasard-crypto),
backed by the operating system's secure random source through
[`getrandom`](https://docs.rs/getrandom).

Depending on this crate registers `getrandom` as the global
[`hasard_crypto::driver::Rng`](https://docs.rs/hasard-crypto/latest/hasard_crypto/driver/trait.Rng.html).

```toml
[dependencies]
hasard-crypto = "0.1"
hasard-crypto-rand = "0.1"
```

To make sure Rust links this crate, add a dummy `use` like this:

```rust
use hasard_crypto_rand as _;
```

## Credits and license

This is Hasard's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-crypto-rand`](https://github.com/embassy-rs/embassy/tree/main/embassy-crypto-rand).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hasard is not affiliated with or
endorsed by Embassy.
