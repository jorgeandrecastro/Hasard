#![no_std]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use hazard3_crypto::driver::Rng;

/// The operating system's random number generator, registered as the global
/// [`hazard3_crypto::driver::Rng`].
struct Driver;

impl Rng for Driver {
    fn fill_bytes(buf: &mut [u8]) {
        getrandom::fill(buf).unwrap()
    }
}

hazard3_crypto::rng_impl!(Driver);

#[cfg(test)]
mod tests {
    #[test]
    fn fills_random_bytes() {
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        hazard3_crypto::rng_fill_bytes(&mut a);
        hazard3_crypto::rng_fill_bytes(&mut b);
        assert_ne!(a, [0u8; 32]);
        assert_ne!(a, b);
    }
}
