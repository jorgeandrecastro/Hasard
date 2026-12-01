#![no_std]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

#[cfg(any(
    feature = "hazard3-crypto-md5",
    feature = "hazard3-crypto-sha1",
    feature = "hazard3-crypto-sha224",
    feature = "hazard3-crypto-sha256",
    feature = "hazard3-crypto-sha384",
    feature = "hazard3-crypto-sha512",
    feature = "hazard3-crypto-sha512-224",
    feature = "hazard3-crypto-sha512-256",
    feature = "hazard3-crypto-hmac-sha1",
    feature = "hazard3-crypto-hmac-sha224",
    feature = "hazard3-crypto-hmac-sha256",
    feature = "hazard3-crypto-hmac-sha384",
    feature = "hazard3-crypto-hmac-sha512",
    feature = "hazard3-crypto-hmac-sha512-224",
    feature = "hazard3-crypto-hmac-sha512-256",
))]
mod hash;

#[cfg(any(
    feature = "hazard3-crypto-aes128-ecb",
    feature = "hazard3-crypto-aes128-cbc",
    feature = "hazard3-crypto-aes128-ctr",
    feature = "hazard3-crypto-aes128-gcm",
    feature = "hazard3-crypto-aes128-ccm",
    feature = "hazard3-crypto-aes128-cmac",
    feature = "hazard3-crypto-aes256-ecb",
    feature = "hazard3-crypto-aes256-cbc",
    feature = "hazard3-crypto-aes256-ctr",
    feature = "hazard3-crypto-aes256-gcm",
    feature = "hazard3-crypto-aes256-ccm",
    feature = "hazard3-crypto-aes256-cmac",
))]
mod aes;

#[cfg(any(feature = "hazard3-crypto-aes128-ccm", feature = "hazard3-crypto-aes256-ccm"))]
mod ccm;

#[cfg(any(
    feature = "hazard3-crypto-p256-arith",
    feature = "hazard3-crypto-p256-ecdh",
    feature = "hazard3-crypto-p256-ecdsa",
    feature = "hazard3-crypto-p384-arith",
    feature = "hazard3-crypto-p384-ecdh",
    feature = "hazard3-crypto-p384-ecdsa",
))]
mod ec;

#[cfg(any(
    feature = "hazard3-crypto-chacha8",
    feature = "hazard3-crypto-chacha12",
    feature = "hazard3-crypto-chacha20",
    feature = "hazard3-crypto-chacha8-poly1305",
    feature = "hazard3-crypto-chacha12-poly1305",
    feature = "hazard3-crypto-chacha20-poly1305",
))]
mod chacha;

#[cfg(feature = "hazard3-crypto-x25519")]
mod x25519;

#[cfg(feature = "hazard3-crypto-ed25519")]
mod ed25519;
