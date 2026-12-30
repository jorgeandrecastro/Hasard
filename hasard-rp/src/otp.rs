//! Interface to the RP2350's One Time Programmable Memory

// Credit: taken from `rp-hal` (also licensed Apache+MIT)
// https://github.com/rp-rs/rp-hal/blob/main/rp235x-hal/src/rom_data.rs

use crate::rom_data::otp_access;

/// The ways in which we can fail to access OTP
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// The user passed an invalid index to a function.
    InvalidIndex,
    /// The hardware refused to let us read this word, probably due to
    /// read or write lock set earlier in the boot process.
    InvalidPermissions,
    /// Modification is impossible based on current state; e.g.
    /// attempted to clear an OTP bit.
    UnsupportedModification,
    /// Value being written is bigger than 24 bits allowed for raw writes.
    Overflow,
    /// The requested page lock policy is invalid or cannot be represented.
    InvalidLockPolicy,
    /// An unexpected failure that contains the exact return code
    UnexpectedFailure(i32),
}

/// OTP read address, using automatic Error Correction.
///
/// A 32-bit read returns the ECC-corrected data for two neighbouring rows, or
/// all-ones on permission failure. Only the first 8 KiB is populated.
pub const OTP_DATA_BASE: *const u32 = 0x4013_0000 as *const u32;

/// OTP read address, without using any automatic Error Correction.
///
/// A 32-bit read returns 24-bits of raw data from the OTP word.
pub const OTP_DATA_RAW_BASE: *const u32 = 0x4013_4000 as *const u32;

/// How many pages in OTP (post error-correction)
pub const NUM_PAGES: usize = 64;

/// How many rows in one page in OTP (post error-correction)
pub const NUM_ROWS_PER_PAGE: usize = 64;

/// How many rows in OTP (post error-correction)
pub const NUM_ROWS: usize = NUM_PAGES * NUM_ROWS_PER_PAGE;

/// 24bit mask for raw writes
pub const RAW_WRITE_BIT_MASK: u32 = 0x00FF_FFFF;

/// First user/data OTP page (pages 0-2 are reserved by boot ROM / chip data).
pub const FIRST_USER_PAGE: usize = 3;
/// Last OTP page index.
pub const LAST_PAGE: usize = NUM_PAGES - 1;
/// Base row of the page lock words (`PAGEn_LOCK0/LOCK1` pairs).
pub const PAGE_LOCK_BASE_ROW: usize = NUM_ROWS - 2 * NUM_PAGES;

/// Access permission encoded in a 2-bit OTP lock field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum LockPermission {
    /// Read and write allowed.
    ReadWrite = 0b00,
    /// Read-only.
    ReadOnly = 0b01,
    /// Inaccessible.
    Inaccessible = 0b10,
    /// Inaccessible (alternate encoding).
    InaccessibleAlt = 0b11,
}

impl LockPermission {
    /// Decodes a 2-bit field.
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0b00 => Self::ReadWrite,
            0b01 => Self::ReadOnly,
            0b10 => Self::Inaccessible,
            _ => Self::InaccessibleAlt,
        }
    }

    /// Returns the raw 2-bit encoding.
    pub const fn bits(self) -> u8 {
        self as u8
    }

    /// Returns `true` when writes are denied.
    pub const fn denies_write(self) -> bool {
        !matches!(self, Self::ReadWrite)
    }

    /// Returns `true` when reads are denied.
    pub const fn denies_read(self) -> bool {
        matches!(self, Self::Inaccessible | Self::InaccessibleAlt)
    }
}

/// Lock policy stored in a page `LOCK1` row.
///
/// The policy byte is replicated three times in the 24-bit raw row (majority vote).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PageLockPolicy {
    /// Secure/normal access permission (`LOCK_S`, bits 1:0).
    pub secure: LockPermission,
    /// Non-secure access permission (`LOCK_NS`, bits 3:2).
    pub non_secure: LockPermission,
    /// Bootloader access permission (`LOCK_BL`, bits 5:4).
    pub bootloader: LockPermission,
}

impl PageLockPolicy {
    /// No restrictions.
    pub const READ_WRITE: Self = Self {
        secure: LockPermission::ReadWrite,
        non_secure: LockPermission::ReadWrite,
        bootloader: LockPermission::ReadWrite,
    };

    /// Read-only for secure access, inaccessible to non-secure and bootloader.
    pub const SECURE_READ_ONLY: Self = Self {
        secure: LockPermission::ReadOnly,
        non_secure: LockPermission::InaccessibleAlt,
        bootloader: LockPermission::InaccessibleAlt,
    };

    /// Encodes the policy as a single byte (`LOCK_S/NS/BL`).
    pub const fn to_byte(self) -> u8 {
        self.secure.bits() | (self.non_secure.bits() << 2) | (self.bootloader.bits() << 4)
    }

    /// Decodes a policy byte (`LOCK_S/NS/BL`).
    pub const fn from_byte(byte: u8) -> Self {
        Self {
            secure: LockPermission::from_bits(byte),
            non_secure: LockPermission::from_bits(byte >> 2),
            bootloader: LockPermission::from_bits(byte >> 4),
        }
    }

    /// Encodes the policy as a 24-bit majority-vote raw row value.
    pub const fn encode_raw(self) -> u32 {
        encode_lock_byte(self.to_byte())
    }

    /// Decodes a 24-bit majority-vote raw row value.
    pub const fn decode_raw(raw: u32) -> Self {
        Self::from_byte(majority_byte(raw))
    }
}

const fn encode_lock_byte(byte: u8) -> u32 {
    let b = byte as u32;
    b | (b << 8) | (b << 16)
}

const fn majority_byte(raw: u32) -> u8 {
    let a = raw as u8;
    let b = (raw >> 8) as u8;
    let c = (raw >> 16) as u8;
    (a & b) | (a & c) | (b & c)
}

/// Returns the first row of an OTP page.
pub const fn page_first_row(page: usize) -> Result<usize, Error> {
    if page >= NUM_PAGES {
        return Err(Error::InvalidIndex);
    }
    Ok(page * NUM_ROWS_PER_PAGE)
}

/// Returns a row index inside an OTP page.
pub const fn page_row(page: usize, row_in_page: usize) -> Result<usize, Error> {
    if page >= NUM_PAGES || row_in_page >= NUM_ROWS_PER_PAGE {
        return Err(Error::InvalidIndex);
    }
    Ok(page * NUM_ROWS_PER_PAGE + row_in_page)
}

/// Returns the `PAGEn_LOCK0` row index.
pub const fn page_lock0_row(page: usize) -> Result<usize, Error> {
    if page >= NUM_PAGES {
        return Err(Error::InvalidIndex);
    }
    Ok(PAGE_LOCK_BASE_ROW + 2 * page)
}

/// Returns the `PAGEn_LOCK1` row index.
pub const fn page_lock1_row(page: usize) -> Result<usize, Error> {
    if page >= NUM_PAGES {
        return Err(Error::InvalidIndex);
    }
    Ok(PAGE_LOCK_BASE_ROW + 2 * page + 1)
}

/// Read one ECC protected word from the OTP
pub fn read_ecc_word(row: usize) -> Result<u16, Error> {
    if row >= NUM_ROWS {
        return Err(Error::InvalidIndex);
    }
    // First do a raw read to check permissions
    let _ = read_raw_word(row)?;
    // One 32-bit read gets us two rows
    let offset = row >> 1;
    // # Safety
    //
    // We checked this offset was in range already.
    let value = unsafe { OTP_DATA_BASE.add(offset).read() };
    if (row & 1) == 0 {
        Ok(value as u16)
    } else {
        Ok((value >> 16) as u16)
    }
}

/// Read one raw word from the OTP
///
/// You get the 24-bit raw value in the lower part of the 32-bit result.
pub fn read_raw_word(row: usize) -> Result<u32, Error> {
    if row >= NUM_ROWS {
        return Err(Error::InvalidIndex);
    }
    // One 32-bit read gets us one row
    // # Safety
    //
    // We checked this offset was in range already.
    let value = unsafe { OTP_DATA_RAW_BASE.add(row).read() };
    if value == 0xFFFF_FFFF {
        Err(Error::InvalidPermissions)
    } else {
        Ok(value)
    }
}

/// Read one raw word and decode it as a page lock policy (majority vote).
pub fn read_page_lock_policy(page: usize) -> Result<PageLockPolicy, Error> {
    Ok(PageLockPolicy::decode_raw(read_raw_word(page_lock1_row(page)?)?))
}

/// Write one raw word to the OTP
///
/// 24 bit value will be written to the OTP
pub fn write_raw_word(row: usize, data: u32) -> Result<(), Error> {
    if data > RAW_WRITE_BIT_MASK {
        return Err(Error::Overflow);
    }
    if row >= NUM_ROWS {
        return Err(Error::InvalidIndex);
    }
    let row_with_write_bit = row | 0x00010000;
    // # Safety
    //
    // We checked this row was in range already.
    let result = unsafe { otp_access(data.to_le_bytes().as_mut_ptr(), 4, row_with_write_bit as u32) };
    if result == 0 {
        Ok(())
    } else {
        Err(decode_otp_error(result))
    }
}

/// Write one raw word to the OTP with ECC
///
/// 16 bit value will be written + ECC
pub fn write_ecc_word(row: usize, data: u16) -> Result<(), Error> {
    if row >= NUM_ROWS {
        return Err(Error::InvalidIndex);
    }
    let row_with_write_and_ecc_bit = row | 0x00030000;

    // # Safety
    //
    // We checked this row was in range already.

    let result = unsafe { otp_access(data.to_le_bytes().as_mut_ptr(), 2, row_with_write_and_ecc_bit as u32) };
    if result == 0 {
        Ok(())
    } else {
        Err(decode_otp_error(result))
    }
}

fn decode_otp_error(result: i32) -> Error {
    // 5.4.3. API Function Return Codes
    match result {
        -4 => Error::InvalidPermissions,
        -18 => Error::UnsupportedModification,
        _ => Error::UnexpectedFailure(result),
    }
}

fn ensure_lock_progress(current: u32, target: u32) -> Result<(), Error> {
    if (current & target) != current {
        return Err(Error::InvalidLockPolicy);
    }
    Ok(())
}

/// Program a page `LOCK1` policy.
///
/// OTP bits can only go from 0 to 1. This writes only the missing bits and
/// verifies the resulting majority-vote policy.
pub fn write_page_lock_policy(page: usize, policy: PageLockPolicy) -> Result<(), Error> {
    let row = page_lock1_row(page)?;
    let current = read_raw_word(row)?;
    let target = policy.encode_raw();
    ensure_lock_progress(current, target)?;
    let delta = target & !current;
    if delta != 0 {
        write_raw_word(row, delta)?;
    }
    let applied = read_raw_word(row)?;
    ensure_lock_progress(applied, target)?;
    if PageLockPolicy::decode_raw(applied) != policy {
        return Err(Error::UnexpectedFailure(-1));
    }
    Ok(())
}

/// Permanently lock a page read-only for secure access and inaccessible to non-secure/bootloader.
pub fn lock_page_secure_read_only(page: usize) -> Result<PageLockPolicy, Error> {
    let policy = PageLockPolicy::SECURE_READ_ONLY;
    write_page_lock_policy(page, policy)?;
    Ok(policy)
}

/// Get the random 64bit chipid from rows 0x0-0x3.
pub fn get_chipid() -> Result<u64, Error> {
    let w0 = read_ecc_word(0x000)?.to_be_bytes();
    let w1 = read_ecc_word(0x001)?.to_be_bytes();
    let w2 = read_ecc_word(0x002)?.to_be_bytes();
    let w3 = read_ecc_word(0x003)?.to_be_bytes();

    Ok(u64::from_be_bytes([
        w3[0], w3[1], w2[0], w2[1], w1[0], w1[1], w0[0], w0[1],
    ]))
}

/// Get the 128bit private random number from rows 0x4-0xb.
///
/// This ID is not exposed through the USB PICOBOOT GET_INFO command
/// or the ROM get_sys_info() API. However note that the USB PICOBOOT OTP
/// access point can read the entirety of page 0, so this value is not
/// meaningfully private unless the USB PICOBOOT interface is disabled via the
/// DISABLE_BOOTSEL_USB_PICOBOOT_IFC flag in BOOT_FLAGS0
pub fn get_private_random_number() -> Result<u128, Error> {
    let w0 = read_ecc_word(0x004)?.to_be_bytes();
    let w1 = read_ecc_word(0x005)?.to_be_bytes();
    let w2 = read_ecc_word(0x006)?.to_be_bytes();
    let w3 = read_ecc_word(0x007)?.to_be_bytes();
    let w4 = read_ecc_word(0x008)?.to_be_bytes();
    let w5 = read_ecc_word(0x009)?.to_be_bytes();
    let w6 = read_ecc_word(0x00a)?.to_be_bytes();
    let w7 = read_ecc_word(0x00b)?.to_be_bytes();

    Ok(u128::from_be_bytes([
        w7[0], w7[1], w6[0], w6[1], w5[0], w5[1], w4[0], w4[1], w3[0], w3[1], w2[0], w2[1], w1[0], w1[1], w0[0], w0[1],
    ]))
}
