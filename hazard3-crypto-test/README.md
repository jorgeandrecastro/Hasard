# hazard3-crypto-test

Build metadata targets `riscv32imac-unknown-none-elf`.

Known-answer test suites for `hazard3-crypto` drivers.

Every suite drives the public `hazard3-crypto` API, so it tests whichever
driver the binary links.

```rust
use hazard3_crypto_rustcrypto as _; // or a HAL that registers drivers

hazard3_crypto_test::sha256().unwrap();
hazard3_crypto_test::aes128_gcm().unwrap();
```

## Vectors

- [Wycheproof](https://github.com/C2SP/wycheproof) for HMAC, HKDF, AES-CBC, GCM,
  CCM, CMAC, ChaCha20-Poly1305, ECDH, ECDSA verification, X25519 and Ed25519 verification. `build.rs` clones the
  repository at a pinned commit into `OUT_DIR`. Set `WYCHEPROOF_DIR` to an
  existing checkout to build offline.
- Generated at build time with the RustCrypto crates: plain digests, AES-ECB, AES-CTR, ChaCha8/12/20, ChaCha8/12-Poly1305, CCM with a long AAD, curve arithmetic, X25519 key generation and Ed25519 signing.
- Vectors are included for some algorithms not covered by hazard3-crypto, to
  help HALs test: raw RSA, P-192, P-224, P-521 and secp256k1.

## Credits and license

This is Hazard3's unofficial, independent RISC-V-first fork of
[Embassy's `embassy-crypto-test`](https://github.com/embassy-rs/embassy/tree/main/embassy-crypto-test).
Credit for the original work belongs to Embassy and its contributors. The original MIT OR
Apache-2.0 license terms and copyright notices are retained. Hazard3 is not affiliated with or
endorsed by Embassy.
