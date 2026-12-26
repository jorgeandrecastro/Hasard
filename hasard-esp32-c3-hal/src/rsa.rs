//! RSA accelerator (modular exponentiation/multiplication) for ESP32-C3.
//!
//! Blocking, operand sizes in multiples of 512 bits (16 u32 words).

use crate::pac;

/// RSA errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    InvalidOperandLen,
}

fn regs() -> pac::RSA {
    unsafe { pac::RSA::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| w.crypto_rsa_clk_en().set_bit());
    system.perip_rst_en1().modify(|_, w| w.crypto_rsa_rst().clear_bit());
    system.rsa_pd_ctrl().modify(|_, w| {
        w.rsa_mem_force_pd().clear_bit();
        w.rsa_mem_force_pu().set_bit();
        w.rsa_mem_pd().clear_bit()
    });
    while regs().query_clean().read().query_clean().bit_is_clear() {}
}

fn wait_idle() {
    let r = regs();
    while r.query_idle().read().query_idle().bit_is_clear() {}
}

fn check_len(words: usize) -> Result<u32, Error> {
    if words == 0 || words % 16 != 0 { return Err(Error::InvalidOperandLen); }
    Ok((words / 16 - 1) as u32)
}

/// Modular exponentiation: `out = base^exponent mod modulus`.
///
/// `m_prime` and `r` are precomputed for `modulus`:
/// - `m_prime = (-modinv(modulus[0], 2^32)) mod 2^32`
/// - `r = 2^(bitlen*2) mod modulus` (same word length)
pub fn modexp(base: &[u32], exponent: &[u32], modulus: &[u32], rparam: &[u32], m_prime: u32, out: &mut [u32]) -> Result<(), Error> {
    let n = base.len();
    if exponent.len() != n || modulus.len() != n || rparam.len() != n || out.len() != n { return Err(Error::InvalidOperandLen); }
    let mode = check_len(n)?;
    enable_clock();
    let rr = regs();
    // clear & wait ready
    rr.int_clr().write(|w| w.int_clr().set_bit());
    wait_idle();
    rr.mode().write(|w| unsafe { w.mode().bits(mode as u8) });
    // clear search/constant-time defaults
    rr.constant_time().write(|w| w.constant_time().clear_bit());
    rr.search_enable().write(|w| w.search_enable().clear_bit());
    for (i, &w) in modulus.iter().enumerate() { unsafe { rr.m_mem(i).write(|reg| reg.bits(w)); } }
    for (i, &w) in exponent.iter().enumerate() { unsafe { rr.y_mem(i).write(|reg| reg.bits(w)); } }
    rr.m_prime().write(|w| unsafe { w.m_prime().bits(m_prime) });
    for (i, &w) in base.iter().enumerate() { unsafe { rr.x_mem(i).write(|reg| reg.bits(w)); } }
    for (i, &w) in rparam.iter().enumerate() { unsafe { rr.z_mem(i).write(|reg| reg.bits(w)); } }
    rr.set_start_modexp().write(|w| w.set_start_modexp().set_bit());
    while rr.query_idle().read().query_idle().bit_is_clear() {}
    for (i, w) in out.iter_mut().enumerate() { *w = rr.z_mem(i).read().bits(); }
    rr.int_clr().write(|w| w.int_clr().set_bit());
    Ok(())
}
