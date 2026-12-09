#![no_std]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

#[cfg(any(
    feature = "hasard-crypto-md5",
    feature = "hasard-crypto-sha1",
    feature = "hasard-crypto-sha224",
    feature = "hasard-crypto-sha256",
    feature = "hasard-crypto-sha384",
    feature = "hasard-crypto-sha512",
    feature = "hasard-crypto-sha512-224",
    feature = "hasard-crypto-sha512-256",
    feature = "hasard-crypto-hmac-sha1",
    feature = "hasard-crypto-hmac-sha224",
    feature = "hasard-crypto-hmac-sha256",
    feature = "hasard-crypto-hmac-sha384",
    feature = "hasard-crypto-hmac-sha512",
    feature = "hasard-crypto-hmac-sha512-224",
    feature = "hasard-crypto-hmac-sha512-256",
))]
mod hash;

#[cfg(any(
    feature = "hasard-crypto-aes128-ecb",
    feature = "hasard-crypto-aes128-cbc",
    feature = "hasard-crypto-aes128-ctr",
    feature = "hasard-crypto-aes128-gcm",
    feature = "hasard-crypto-aes128-ccm",
    feature = "hasard-crypto-aes128-cmac",
    feature = "hasard-crypto-aes256-ecb",
    feature = "hasard-crypto-aes256-cbc",
    feature = "hasard-crypto-aes256-ctr",
    feature = "hasard-crypto-aes256-gcm",
    feature = "hasard-crypto-aes256-ccm",
    feature = "hasard-crypto-aes256-cmac",
))]
mod aes;

#[cfg(any(feature = "hasard-crypto-aes128-ccm", feature = "hasard-crypto-aes256-ccm"))]
mod ccm;

#[cfg(any(
    feature = "hasard-crypto-p256-arith",
    feature = "hasard-crypto-p256-ecdh",
    feature = "hasard-crypto-p256-ecdsa",
    feature = "hasard-crypto-p384-arith",
    feature = "hasard-crypto-p384-ecdh",
    feature = "hasard-crypto-p384-ecdsa",
))]
mod ec;

#[cfg(any(
    feature = "hasard-crypto-chacha8",
    feature = "hasard-crypto-chacha12",
    feature = "hasard-crypto-chacha20",
    feature = "hasard-crypto-chacha8-poly1305",
    feature = "hasard-crypto-chacha12-poly1305",
    feature = "hasard-crypto-chacha20-poly1305",
))]
mod chacha;

#[cfg(feature = "hasard-crypto-x25519")]
mod x25519;

#[cfg(feature = "hasard-crypto-ed25519")]
mod ed25519;
