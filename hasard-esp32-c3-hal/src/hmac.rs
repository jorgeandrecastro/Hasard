//! HMAC accelerator (HMAC-SHA256, upstream mode) for ESP32-C3.
//!
//! Uses a key burned in an eFuse key block (purpose HMAC_UP). The key value is
//! never readable by software; only the block index is given here.

use crate::pac;

/// HMAC errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// The selected eFuse key block is not configured for HMAC_UP.
    KeyPurposeMismatch,
}

fn regs() -> pac::HMAC {
    unsafe { pac::HMAC::steal() }
}
fn busy() -> bool {
    regs().query_busy().read().busy_state().bit_is_set()
}
fn wait_idle() {
    while busy() {}
}

fn enable_clocks() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en1().modify(|_, w| {
        w.crypto_hmac_clk_en().set_bit();
        w.crypto_sha_clk_en().set_bit()
    });
    system.perip_rst_en1().modify(|_, w| {
        w.crypto_hmac_rst().clear_bit();
        w.crypto_sha_rst().clear_bit()
    });
}

fn write_msg_block(block: &[u8; 64]) {
    for i in 0..16 {
        let mut b = [0u8; 4];
        b.copy_from_slice(&block[i * 4..i * 4 + 4]);
        unsafe {
            regs().wr_message_mem(i).write(|w| w.bits(u32::from_le_bytes(b)));
        }
    }
}

#[derive(Clone, Copy)]
enum Next {
    None,
    Ing,
    Pad,
}
fn apply_next(next: &mut Next) {
    match *next {
        Next::Ing => {
            regs().set_message_ing().write(|w| w.set_text_ing().set_bit());
        }
        Next::Pad => {
            regs().set_message_pad().write(|w| w.set_text_pad().set_bit());
        }
        Next::None => {}
    }
    *next = Next::None;
}

/// Compute HMAC-SHA256 of `msg` using the eFuse key block `key_id` (0..=5).
///
/// `key_id` is the physical key block index (BLOCK_KEY0 => 0, ..., BLOCK_KEY5 => 5).
/// The key block must have purpose `HMAC_UP` burned in eFuse.
pub fn hmac_sha256(key_id: u8, msg: &[u8], out: &mut [u8; 32]) -> Result<(), Error> {
    enable_clocks();
    let r = regs();
    wait_idle();
    r.set_start().write(|w| w.set_start().set_bit());

    r.set_para_purpose().write(|w| unsafe { w.purpose_set().bits(8) }); // HMAC_UP
    r.set_para_key().write(|w| unsafe { w.key_set().bits(key_id) });
    r.set_para_finish().write(|w| w.set_para_end().set_bit());
    wait_idle();
    if r.query_error().read().query_check().bit_is_set() {
        r.set_result_finish().write(|w| w.set_result_end().set_bit());
        return Err(Error::KeyPurposeMismatch);
    }

    // Hardware already consumed the 64-byte ipad/key block internally.
    let total_len = 64u64 + msg.len() as u64;
    let mut next = Next::None;
    let mut block = [0u8; 64];
    let mut pos: usize = 0;
    let mut remaining = msg;

    // Feed full 64-byte blocks (mirrors esp-hal update/write_data).
    while !remaining.is_empty() {
        wait_idle();
        apply_next(&mut next);

        let take = core::cmp::min(64 - pos, remaining.len());
        block[pos..pos + take].copy_from_slice(&remaining[..take]);
        pos += take;
        remaining = &remaining[take..];

        if pos == 64 {
            write_msg_block(&block);
            r.set_message_one().write(|w| w.set_text_one().set_bit());
            next = if remaining.len() >= 56 { Next::Ing } else { Next::Pad };
            block = [0u8; 64];
            pos = 0;
        }
    }

    // Finalize
    wait_idle();
    apply_next(&mut next);

    block[pos] = 0x80;
    pos += 1;

    if pos > 56 {
        for b in block[pos..64].iter_mut() {
            *b = 0;
        }
        write_msg_block(&block);
        r.set_message_one().write(|w| w.set_text_one().set_bit());
        wait_idle();
        next = Next::Pad;
        apply_next(&mut next);
        block = [0u8; 64];
        pos = 0;
    }

    for b in block[pos..56].iter_mut() {
        *b = 0;
    }
    block[56..64].copy_from_slice(&(total_len * 8).to_be_bytes());
    write_msg_block(&block);
    r.set_message_one().write(|w| w.set_text_one().set_bit());
    wait_idle();

    if total_len < 64 + 56 {
        r.one_block().write(|w| w.set_one_block().set_bit());
        wait_idle();
    }

    for i in 0..8 {
        let wv = r.rd_result_mem(i).read().bits().to_le_bytes();
        out[i * 4..i * 4 + 4].copy_from_slice(&wv);
    }
    r.set_result_finish().write(|w| w.set_result_end().set_bit());
    Ok(())
}
