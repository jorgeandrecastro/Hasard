//! RSA accelerator (modular exponentiation) for ESP32-C3 (WIP).
//!
//! Blocking, operand sizes in multiples of 512 bits (16 u32 words).

use crate::pac;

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
    r.int_clr().write(|w| w.clear_interrupt().set_bit());
}

fn check_len(words: usize) -> Result<u32, Error> {
    // ESP32-C3 RSA uses 32-bit operand size increments (1 word).
    if words == 0 || words > 96 {
        return Err(Error::InvalidOperandLen);
    }
    Ok((words - 1) as u32)
}

/// Modular exponentiation: `out = base^exponent mod modulus`.
/// - `m_prime = (-modinv(modulus[0], 2^32)) mod 2^32`
/// - `r = 2^(bitlen*2) mod modulus`
pub fn modexp(
    base: &[u32],
    exponent: &[u32],
    modulus: &[u32],
    rparam: &[u32],
    m_prime: u32,
    out: &mut [u32],
) -> Result<(), Error> {
    let n = base.len();
    if exponent.len() != n || modulus.len() != n || rparam.len() != n || out.len() != n {
        return Err(Error::InvalidOperandLen);
    }
    let mode = check_len(n)?;
    enable_clock();
    let rr = regs();
    wait_idle();
    rr.int_clr().write(|w| w.clear_interrupt().set_bit());
    rr.mode().write(|w| unsafe { w.mode().bits(mode as u8) });
    for (i, &w) in exponent.iter().enumerate() {
        unsafe {
            rr.y_mem(i).write(|reg| reg.bits(w));
        }
    } // exponent
    for (i, &w) in modulus.iter().enumerate() {
        unsafe {
            rr.m_mem(i).write(|reg| reg.bits(w));
        }
    } // modulus
    rr.m_prime().write(|w| unsafe { w.m_prime().bits(m_prime) });
    for (i, &w) in rparam.iter().enumerate() {
        unsafe {
            rr.z_mem(i).write(|reg| reg.bits(w));
        }
    } // r
    for (i, &w) in base.iter().enumerate() {
        unsafe {
            rr.x_mem(i).write(|reg| reg.bits(w));
        }
    } // base
    rr.set_start_modexp().write(|w| w.set_start_modexp().set_bit());
    wait_idle();
    for (i, w) in out.iter_mut().enumerate() {
        *w = rr.z_mem(i).read().bits();
    }
    Ok(())
}
