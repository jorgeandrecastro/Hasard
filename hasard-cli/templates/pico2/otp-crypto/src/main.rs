#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::sync::atomic::{AtomicU8, Ordering};

use hasard_crypto::{rng_fill_bytes, Aes128Gcm};
use hasard_crypto_rustcrypto as _;
use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::otp;
use hasard_rp::pac::OTP;
use hasard_rp::pac::otp::vals::{SwLockNsec, SwLockSec};
use hasard_rp::peripherals::I2C0;
use hasard_rp::sha256::Sha256;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

static STATUS: AtomicU8 = AtomicU8::new(0);

const OTP_PAGE: usize = 3;
const OTP_MAGIC_ROW: usize = OTP_PAGE * otp::NUM_ROWS_PER_PAGE;
const OTP_KEY_ROW: usize = OTP_MAGIC_ROW + 1;
const OTP_KEY_ROWS: usize = 8;
const OTP_MAGIC: u16 = 0x4853;
const PAGE_LOCK1_ROW: usize = (otp::NUM_ROWS - 2 * otp::NUM_PAGES) + 2 * OTP_PAGE + 1;
const LOCK_POLICY_NS_BL: u32 = 0x3C;
const LOCK_POLICY_LOCKED: u32 = 0x3D;

const fn triple(byte: u32) -> u32 {
    byte | (byte << 8) | (byte << 16)
}

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
});

struct LineBuf {
    buf: [u8; 32],
    len: usize,
}
impl LineBuf {
    const fn new() -> Self { Self { buf: [0; 32], len: 0 } }
    fn as_str(&self) -> &str { core::str::from_utf8(&self.buf[..self.len]).unwrap_or("") }
    fn clear(&mut self) { self.len = 0; }
}
impl core::fmt::Write for LineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let b = s.as_bytes();
        let n = b.len().min(self.buf.len().saturating_sub(self.len));
        self.buf[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(())
    }
}
fn hex_byte(buf: &mut [u8; 2], b: u8) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    buf[0] = HEX[(b >> 4) as usize];
    buf[1] = HEX[(b & 0x0f) as usize];
}
fn push_hex(line: &mut LineBuf, bytes: &[u8]) {
    let mut hb = [0u8; 2];
    for &b in bytes { hex_byte(&mut hb, b); let _ = line.write_str(core::str::from_utf8(&hb).unwrap()); }
}

fn majority_byte(raw: u32) -> u8 {
    let a = raw as u8;
    let b = (raw >> 8) as u8;
    let c = (raw >> 16) as u8;
    (a & b) | (a & c) | (b & c)
}

fn read_key() -> Result<[u8; 16], otp::Error> {
    let mut key = [0u8; 16];
    for i in 0..OTP_KEY_ROWS {
        let word = otp::read_ecc_word(OTP_KEY_ROW + i)?;
        key[i * 2..i * 2 + 2].copy_from_slice(&word.to_le_bytes());
    }
    if key == [0u8; 16] {
        return Err(otp::Error::UnexpectedFailure(-1));
    }
    Ok(key)
}

fn apply_sw_lock() -> Result<(), otp::Error> {
    OTP.sw_lock(OTP_PAGE).write(|w| {
        w.set_sec(SwLockSec::ReadOnly);
        w.set_nsec(SwLockNsec::Inaccessible);
    });
    let lock = OTP.sw_lock(OTP_PAGE).read();
    if lock.sec() != SwLockSec::ReadOnly || lock.nsec() != SwLockNsec::Inaccessible {
        return Err(otp::Error::UnexpectedFailure(-1));
    }
    Ok(())
}

fn lock_page() -> Result<(), otp::Error> {
    let mut policy = majority_byte(otp::read_raw_word(PAGE_LOCK1_ROW)?);
    if policy & LOCK_POLICY_LOCKED as u8 != LOCK_POLICY_LOCKED as u8 {
        if policy & LOCK_POLICY_NS_BL as u8 != LOCK_POLICY_NS_BL as u8 {
            otp::write_raw_word(PAGE_LOCK1_ROW, triple(LOCK_POLICY_NS_BL))?;
            policy = majority_byte(otp::read_raw_word(PAGE_LOCK1_ROW)?);
            if policy & LOCK_POLICY_NS_BL as u8 != LOCK_POLICY_NS_BL as u8 {
                return Err(otp::Error::UnexpectedFailure(-1));
            }
        }
        otp::write_raw_word(PAGE_LOCK1_ROW, triple(LOCK_POLICY_LOCKED))?;
        policy = majority_byte(otp::read_raw_word(PAGE_LOCK1_ROW)?);
        if policy & LOCK_POLICY_LOCKED as u8 != LOCK_POLICY_LOCKED as u8 {
            return Err(otp::Error::UnexpectedFailure(-1));
        }
    }
    apply_sw_lock()
}

fn provision_key() -> Result<[u8; 16], otp::Error> {
    if otp::read_raw_word(OTP_MAGIC_ROW)? != 0 {
        return Err(otp::Error::UnsupportedModification);
    }
    for i in 0..OTP_KEY_ROWS {
        if otp::read_raw_word(OTP_KEY_ROW + i)? != 0 {
            return Err(otp::Error::UnsupportedModification);
        }
    }

    let mut key = [0u8; 16];
    for _ in 0..8 {
        rng_fill_bytes(&mut key);
        if key != [0u8; 16] {
            break;
        }
    }
    if key == [0u8; 16] {
        return Err(otp::Error::UnexpectedFailure(-1));
    }

    for i in 0..OTP_KEY_ROWS {
        let word = u16::from_le_bytes([key[i * 2], key[i * 2 + 1]]);
        otp::write_ecc_word(OTP_KEY_ROW + i, word)?;
        if otp::read_ecc_word(OTP_KEY_ROW + i)? != word {
            return Err(otp::Error::UnexpectedFailure(-1));
        }
    }
    otp::write_ecc_word(OTP_MAGIC_ROW, OTP_MAGIC)?;
    if otp::read_ecc_word(OTP_MAGIC_ROW)? != OTP_MAGIC {
        return Err(otp::Error::UnexpectedFailure(-1));
    }
    Ok(key)
}

#[hasard_executor::task]
async fn blink_led(mut led: Output<'static>) {
    loop {
        let ms = match STATUS.load(Ordering::Relaxed) { 0 => 500, 1 => 120, _ => 1000 };
        led.set_high();
        Timer::after(Duration::from_millis(ms)).await;
        led.set_low();
        Timer::after(Duration::from_millis(ms)).await;
    }
}

#[hasard_executor::main(entry = "riscv_rt::entry")]
async fn main(spawner: Spawner) {
    let p = hal::init(Default::default());
    spawner.spawn(blink_led(Output::new(p.PIN_25, Level::Low)).expect("spawn blink_led"));

    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() { Timer::after(Duration::from_millis(100)).await; }

    // Page 3 is the first user OTP page (pages 3..=60 are free). The key is
    // provisioned once, verified, then the page is permanently locked read-only
    // for this secure/RISC-V context and inaccessible to non-secure/bootloader.
    let blank = matches!(otp::read_raw_word(OTP_MAGIC_ROW), Ok(0));
    let key_res: Result<([u8; 16], u8), otp::Error> = if blank {
        provision_key().map(|k| (k, 2))
    } else if matches!(otp::read_ecc_word(OTP_MAGIC_ROW), Ok(OTP_MAGIC)) {
        read_key().map(|k| (k, 1))
    } else {
        Err(otp::Error::UnsupportedModification)
    };
    let locked = key_res.is_ok() && lock_page().is_ok();
    let (otp_key, source) = key_res.unwrap_or(([0u8; 16], 0));
    let key_ok = source != 0 && locked;

    // Derive the AES key from the OTP key. 16-byte key + 13-byte context = 29
    // bytes: keep both slice lengths exact, since a mismatch would panic.
    const KDF_CTX: &[u8; 13] = b"hasard-otp-v2";
    let mut kdf_in = [0u8; 29];
    kdf_in[..16].copy_from_slice(&otp_key);
    kdf_in[16..].copy_from_slice(KDF_CTX);
    let mut sha = Sha256::new(p.SHA256);
    let kd = sha.digest(&kdf_in);
    let mut key = [0u8; 16];
    key.copy_from_slice(&kd[..16]);

    let mut nonce = [0u8; 12];
    rng_fill_bytes(&mut nonce);
    let mut msg = *b"SECRET OK!      ";
    let aad: &[u8] = &[]; // GCM driver requires aad.len() % 16 == 0
    let g = Aes128Gcm::new(&key);
    let (tag, enc_ok) = match g.encrypt(&nonce, aad, &mut msg) {
        Ok(t) => (t, true),
        Err(_) => ([0u8; 16], false),
    };

    let mut plain = msg;
    let g2 = Aes128Gcm::new(&key);
    let dec_ok = enc_ok && g2.decrypt(&nonce, aad, &mut plain, &tag).is_ok();
    let msg_ok = &plain[..10] == b"SECRET OK!";

    let mut r = [0u8; 4];
    rng_fill_bytes(&mut r);
    let ok = key_ok && dec_ok && msg_ok && r != [0, 0, 0, 0];
    STATUS.store(if ok { 2 } else { 1 }, Ordering::Relaxed);

    let mut line = LineBuf::new();
    loop {
        oled.clear();
        let _ = oled.draw_str(0, 0, b"OTP CRYPTO RP2350");
        line.clear();
        let _ = write!(&mut line, "{}", match source { 1 => "KEY LOADED", 2 => "KEY PROVISIONED", _ => "OTP KEY ERR" });
        let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        line.clear();
        let _ = write!(&mut line, "{}", if locked { "PAGE3 LOCK OK" } else { "LOCK ERR" });
        let _ = oled.draw_str(0, 3, line.as_str().as_bytes());
        line.clear(); let _ = write!(&mut line, "id "); push_hex(&mut line, &kd[..4]); let _ = oled.draw_str(0, 4, line.as_str().as_bytes());
        line.clear(); let _ = write!(&mut line, "dec {} msg {}", if dec_ok {"OK"} else {"BAD"}, if msg_ok {"OK"} else {"BAD"}); let _ = oled.draw_str(0, 5, line.as_str().as_bytes());
        line.clear(); let _ = write!(&mut line, "{}", core::str::from_utf8(&plain[..10]).unwrap_or("?")); let _ = oled.draw_str(0, 6, line.as_str().as_bytes());
        let _ = oled.flush().await;
        Timer::after(Duration::from_millis(1000)).await;
    }
}
