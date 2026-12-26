//! XTS-AES pseudo-DMA (flash/manual encryption engine) for ESP32-C3.
//!
//! Niche peripheral used by flash encryption. This exposes a minimal manual
//! encrypt/decrypt of a 16-byte line at a physical flash address.

use crate::pac;

/// XTS-AES errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    Busy,
}

fn regs() -> pac::XTS_AES { unsafe { pac::XTS_AES::steal() } }
fn busy() -> bool { regs().state().read().state().bits() == 1 }

/// Encrypt a 16-byte `plain` line to `cipher` at flash `physical_address`.
///
/// `keysize` 0 => 128-bit key, 1 => 256-bit key. Waits for completion.
pub fn encrypt(keysize: u8, physical_address: u32, plain: &[u8; 16], cipher: &mut [u8; 16]) -> Result<(), Error> {
    let r = regs();
    if busy() { return Err(Error::Busy); }
    for i in 0..4 {
        let mut b = [0u8; 4];
        b.copy_from_slice(&plain[i * 4..i * 4 + 4]);
        r.plain_mem(i).write(|w| unsafe { w.bits(u32::from_le_bytes(b)) });
    }
    r.physical_address().write(|w| unsafe { w.bits(physical_address) });
    r.linesize().write(|w| unsafe { w.bits(0) }); // 16 bytes
    r.destination().write(|w| unsafe { w.bits(keysize as u32) });
    r.trigger().write(|w| unsafe { w.bits(1) });
    while busy() {}
    // result is read back through plain_mem in manual mode on C3 per TRM flow
    for i in 0..4 {
        let v = r.plain_mem(i).read().bits().to_le_bytes();
        cipher[i * 4..i * 4 + 4].copy_from_slice(&v);
    }
    r.release().write(|w| unsafe { w.bits(1) });
    Ok(())
}
