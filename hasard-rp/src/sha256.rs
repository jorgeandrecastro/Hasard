//! SHA-256 accelerator driver.

use core::marker::PhantomData;

use hasard_hal_internal::{Peri, PeripheralType};

use crate::pac;
use crate::pac::sha256::vals::DmaSize;
use crate::peripherals::SHA256;

trait SealedInstance {
    fn regs() -> pac::sha256::Sha256;
}

/// SHA-256 peripheral instance.
#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType {}

impl SealedInstance for SHA256 {
    fn regs() -> pac::sha256::Sha256 {
        pac::SHA256
    }
}
impl Instance for SHA256 {}

/// SHA-256 hasher using the RP2350 hardware accelerator.
pub struct Sha256<'d, T: Instance> {
    _peri: PhantomData<&'d mut T>,
}

impl<'d, T: Instance> Sha256<'d, T> {
    /// Create a new SHA-256 driver and reset the peripheral.
    pub fn new(_peri: Peri<'d, T>) -> Self {
        let mut reset = crate::pac::resets::regs::Peripherals::default();
        reset.set_sha256(true);
        crate::reset::reset(reset);
        crate::reset::unreset_wait(reset);
        Self { _peri: PhantomData }
    }

    /// Compute SHA-256 digest of `data`.
    pub fn digest(&mut self, data: &[u8]) -> [u8; 32] {
        let regs = T::regs();
        regs.csr().write(|w| {
            w.set_start(true);
            w.set_dma_size(DmaSize::_32bit);
            w.set_bswap(true);
            w.set_err_wdata_not_rdy(true);
        });

        let bit_len = (data.len() as u64) * 8;
        let mut total = 0usize;
        let mut block = [0u8; 64];

        // Full blocks
        let mut offset = 0usize;
        while offset + 64 <= data.len() {
            block.copy_from_slice(&data[offset..offset + 64]);
            self.write_block(&block);
            offset += 64;
            total += 64;
        }

        // Final block(s) with padding
        let rem = data.len() - offset;
        block.fill(0);
        block[..rem].copy_from_slice(&data[offset..]);
        block[rem] = 0x80;
        if rem >= 56 {
            self.write_block(&block);
            block.fill(0);
        }
        block[56..64].copy_from_slice(&bit_len.to_be_bytes());
        self.write_block(&block);
        let _ = total;

        while !regs.csr().read().sum_vld() {}
        let mut out = [0u8; 32];
        let words = [
            regs.sum0().read(),
            regs.sum1().read(),
            regs.sum2().read(),
            regs.sum3().read(),
            regs.sum4().read(),
            regs.sum5().read(),
            regs.sum6().read(),
            regs.sum7().read(),
        ];
        for (i, w) in words.iter().enumerate() {
            // SUM registers present the digest words; RP2350 returns them as 32-bit values.
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        out
    }

    fn write_block(&mut self, block: &[u8; 64]) {
        let regs = T::regs();
        while !regs.csr().read().wdata_rdy() {}
        for chunk in block.chunks_exact(4) {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            while !regs.csr().read().wdata_rdy() {}
            regs.wdata().write_value(word);
        }
    }
}
