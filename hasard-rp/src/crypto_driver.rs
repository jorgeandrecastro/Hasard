//! `hasard-crypto` driver registrations for RP2350.
//!
//! - `crypto-rng`: registers TRNG as global `hasard_crypto::driver::Rng`.
//! - `crypto-sha256`: registers the SHA-256 HW accelerator as global `Sha256`.

#[cfg(feature = "crypto-rng")]
mod rng {
    use hasard_crypto::driver::Rng;

    /// Global RNG backed by the RP2350 TRNG (blocking).
    ///
    /// Panics on health-check exhaustion, as a CSPRNG backend must not silently
    /// return bad entropy.
    pub struct Rp2350Rng;

    impl Rng for Rp2350Rng {
        fn fill_bytes(buf: &mut [u8]) {
            critical_section::with(|_cs| {
                let trng = unsafe { crate::peripherals::TRNG::steal() };
                let mut t = crate::trng::Trng::new_blocking(trng, crate::trng::Config::default());
                t.blocking_fill_bytes(buf);
            });
        }
    }

    hasard_crypto::rng_impl!(Rp2350Rng);
}

#[cfg(feature = "crypto-sha256")]
mod sha256 {
    use hasard_crypto::driver::Sha256;

    /// Incremental SHA-256 context backed by the RP2350 SHA-256 HW accelerator.
    ///
    /// The accelerator is a streaming engine with no mid-digest readback, so the
    /// running digest lives in hardware. The context buffers partial blocks and
    /// feeds complete blocks eagerly. `Clone` copies the buffered software state
    /// but cannot clone the in-hardware digest state; cloning a context after a
    /// partial block has been streamed to HW is not supported.
    #[derive(Clone, Copy)]
    pub struct Sha256Ctx {
        total: u64,
        buf: [u8; 64],
        buf_len: u8,
        started: bool,
    }

    impl Sha256Ctx {
        fn new_ctx() -> Self {
            Self {
                total: 0,
                buf: [0; 64],
                buf_len: 0,
                started: false,
            }
        }
    }

    fn regs() -> crate::pac::sha256::Sha256 {
        crate::pac::SHA256
    }

    fn ensure_unreset() {
        let mut reset = crate::pac::resets::regs::Peripherals::default();
        reset.set_sha256(true);
        crate::reset::unreset_wait(reset);
    }

    fn hw_start() {
        let mut reset = crate::pac::resets::regs::Peripherals::default();
        reset.set_sha256(true);
        crate::reset::reset(reset);
        crate::reset::unreset_wait(reset);
        let r = regs();
        r.csr().write(|w| {
            w.set_start(true);
            w.set_dma_size(crate::pac::sha256::vals::DmaSize::_32bit);
            w.set_bswap(true);
            w.set_err_wdata_not_rdy(true);
        });
    }

    fn hw_write_block(block: &[u8; 64]) {
        let r = regs();
        while !r.csr().read().wdata_rdy() {}
        for chunk in block.chunks_exact(4) {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            while !r.csr().read().wdata_rdy() {}
            r.wdata().write_value(word);
        }
    }

    fn hw_finish(out: &mut [u8; 32]) {
        let r = regs();
        while !r.csr().read().sum_vld() {}
        let words = [
            r.sum0().read(),
            r.sum1().read(),
            r.sum2().read(),
            r.sum3().read(),
            r.sum4().read(),
            r.sum5().read(),
            r.sum6().read(),
            r.sum7().read(),
        ];
        for (i, w) in words.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
    }

    fn feed(ctx: &mut Sha256Ctx, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        let mut input = data;
        ctx.total = ctx.total.wrapping_add(data.len() as u64);
        if ctx.buf_len > 0 {
            let need = 64 - ctx.buf_len as usize;
            if input.len() < need {
                let n = ctx.buf_len as usize;
                ctx.buf[n..n + input.len()].copy_from_slice(input);
                ctx.buf_len += input.len() as u8;
                return;
            }
            let n = ctx.buf_len as usize;
            let mut block = [0u8; 64];
            block[..n].copy_from_slice(&ctx.buf[..n]);
            block[n..64].copy_from_slice(&input[..need]);
            if !ctx.started {
                hw_start();
                ctx.started = true;
            }
            hw_write_block(&block);
            ctx.buf_len = 0;
            input = &input[need..];
        }
        while input.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&input[..64]);
            if !ctx.started {
                hw_start();
                ctx.started = true;
            }
            hw_write_block(&block);
            input = &input[64..];
        }
        if !input.is_empty() {
            ctx.buf[..input.len()].copy_from_slice(input);
            ctx.buf_len = input.len() as u8;
        }
    }

    struct Sha256HwDriver;

    impl Sha256 for Sha256HwDriver {
        type Context = Sha256Ctx;

        fn init() -> Self::Context {
            Sha256Ctx::new_ctx()
        }

        fn update(ctx: &mut Self::Context, data: &[u8]) {
            if data.is_empty() {
                return;
            }
            critical_section::with(|_cs| {
                ensure_unreset();
                feed(ctx, data);
            });
        }

        fn finalize(mut ctx: Self::Context, out: &mut [u8; 32]) {
            critical_section::with(|_cs| {
                ensure_unreset();
                if !ctx.started {
                    hw_start();
                    ctx.started = true;
                }
                let bit_len = ctx.total * 8;
                let rem = ctx.buf_len as usize;
                let mut block = [0u8; 64];
                block[..rem].copy_from_slice(&ctx.buf[..rem]);
                block[rem] = 0x80;
                if rem >= 56 {
                    hw_write_block(&block);
                    block = [0u8; 64];
                }
                block[56..64].copy_from_slice(&bit_len.to_be_bytes());
                hw_write_block(&block);
                hw_finish(out);
            });
        }
    }

    hasard_crypto::sha256_impl!(Sha256HwDriver);
}

#[cfg(feature = "crypto-hmac-sha256")]
mod hmac_sha256 {
    use hasard_crypto::driver::HmacSha256;

    #[derive(Clone, Copy)]
    pub struct HmacSha256Ctx {
        total: u64,
        buf: [u8; 64],
        buf_len: u8,
        started: bool,
        opad: [u8; 64],
    }

    fn regs() -> crate::pac::sha256::Sha256 {
        crate::pac::SHA256
    }

    fn ensure_unreset() {
        let mut reset = crate::pac::resets::regs::Peripherals::default();
        reset.set_sha256(true);
        crate::reset::unreset_wait(reset);
    }

    fn hw_start() {
        let mut reset = crate::pac::resets::regs::Peripherals::default();
        reset.set_sha256(true);
        crate::reset::reset(reset);
        crate::reset::unreset_wait(reset);
        let r = regs();
        r.csr().write(|w| {
            w.set_start(true);
            w.set_dma_size(crate::pac::sha256::vals::DmaSize::_32bit);
            w.set_bswap(true);
            w.set_err_wdata_not_rdy(true);
        });
    }

    fn hw_write_block(block: &[u8; 64]) {
        let r = regs();
        while !r.csr().read().wdata_rdy() {}
        for chunk in block.chunks_exact(4) {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            while !r.csr().read().wdata_rdy() {}
            r.wdata().write_value(word);
        }
    }

    fn hw_finish(out: &mut [u8; 32]) {
        let r = regs();
        while !r.csr().read().sum_vld() {}
        let words = [
            r.sum0().read(),
            r.sum1().read(),
            r.sum2().read(),
            r.sum3().read(),
            r.sum4().read(),
            r.sum5().read(),
            r.sum6().read(),
            r.sum7().read(),
        ];
        for (i, w) in words.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
    }

    fn feed(total: &mut u64, buf: &mut [u8; 64], buf_len: &mut u8, started: &mut bool, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        let mut input = data;
        *total = total.wrapping_add(data.len() as u64);
        if *buf_len > 0 {
            let need = 64 - *buf_len as usize;
            if input.len() < need {
                let n = *buf_len as usize;
                buf[n..n + input.len()].copy_from_slice(input);
                *buf_len += input.len() as u8;
                return;
            }
            let n = *buf_len as usize;
            let mut block = [0u8; 64];
            block[..n].copy_from_slice(&buf[..n]);
            block[n..64].copy_from_slice(&input[..need]);
            if !*started {
                hw_start();
                *started = true;
            }
            hw_write_block(&block);
            *buf_len = 0;
            input = &input[need..];
        }
        while input.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&input[..64]);
            if !*started {
                hw_start();
                *started = true;
            }
            hw_write_block(&block);
            input = &input[64..];
        }
        if !input.is_empty() {
            buf[..input.len()].copy_from_slice(input);
            *buf_len = input.len() as u8;
        }
    }

    fn finish_sha(total: u64, buf: &[u8; 64], buf_len: u8, started: bool, out: &mut [u8; 32]) {
        if !started {
            hw_start();
        }
        let bit_len = total * 8;
        let rem = buf_len as usize;
        let mut block = [0u8; 64];
        block[..rem].copy_from_slice(&buf[..rem]);
        block[rem] = 0x80;
        if rem >= 56 {
            hw_write_block(&block);
            block = [0u8; 64];
        }
        block[56..64].copy_from_slice(&bit_len.to_be_bytes());
        hw_write_block(&block);
        hw_finish(out);
    }

    fn sha256_bytes(data: &[u8], out: &mut [u8; 32]) {
        let mut total = 0u64;
        let mut buf = [0u8; 64];
        let mut buf_len = 0u8;
        let mut started = false;
        feed(&mut total, &mut buf, &mut buf_len, &mut started, data);
        finish_sha(total, &buf, buf_len, started, out);
    }

    struct HmacSha256Driver;

    impl HmacSha256 for HmacSha256Driver {
        type Context = HmacSha256Ctx;

        fn init(key: &[u8]) -> Self::Context {
            let mut k = [0u8; 64];
            if key.len() > 64 {
                let mut kh = [0u8; 32];
                critical_section::with(|_cs| {
                    ensure_unreset();
                    sha256_bytes(key, &mut kh);
                });
                k[..32].copy_from_slice(&kh);
            } else {
                k[..key.len()].copy_from_slice(key);
            }
            let mut ipad = [0u8; 64];
            let mut opad = [0u8; 64];
            for i in 0..64 {
                ipad[i] = k[i] ^ 0x36;
                opad[i] = k[i] ^ 0x5c;
            }
            let mut ctx = HmacSha256Ctx {
                total: 0,
                buf: [0; 64],
                buf_len: 0,
                started: false,
                opad,
            };
            critical_section::with(|_cs| {
                ensure_unreset();
                feed(&mut ctx.total, &mut ctx.buf, &mut ctx.buf_len, &mut ctx.started, &ipad);
            });
            ctx
        }

        fn update(ctx: &mut Self::Context, data: &[u8]) {
            if data.is_empty() {
                return;
            }
            critical_section::with(|_cs| {
                ensure_unreset();
                feed(&mut ctx.total, &mut ctx.buf, &mut ctx.buf_len, &mut ctx.started, data);
            });
        }

        fn finalize(ctx: Self::Context, out: &mut [u8; 32]) {
            critical_section::with(|_cs| {
                ensure_unreset();
                let mut inner = [0u8; 32];
                finish_sha(ctx.total, &ctx.buf, ctx.buf_len, ctx.started, &mut inner);
                // outer = H(opad || inner)
                let mut total = 0u64;
                let mut buf = [0u8; 64];
                let mut buf_len = 0u8;
                let mut started = false;
                feed(&mut total, &mut buf, &mut buf_len, &mut started, &ctx.opad);
                feed(&mut total, &mut buf, &mut buf_len, &mut started, &inner);
                finish_sha(total, &buf, buf_len, started, out);
            });
        }
    }

    hasard_crypto::hmac_sha256_impl!(HmacSha256Driver);
}
