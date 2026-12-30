//! eFuse read-only access for ESP32-C3.

use crate::pac;

fn regs() -> pac::EFUSE {
    unsafe { pac::EFUSE::steal() }
}

/// Factory MAC address (6 bytes).
pub fn mac_address() -> [u8; 6] {
    let r = regs();
    let lo = r.rd_mac_spi_sys_0().read().mac_0().bits();
    let hi = r.rd_mac_spi_sys_1().read().mac_1().bits();
    let mut mac = [0u8; 6];
    // MAC is stored as: sys_0 = MAC[2..6] (low 32), sys_1 low16 = MAC[0..2] (high 16)
    mac[0] = ((hi >> 8) & 0xff) as u8;
    mac[1] = (hi & 0xff) as u8;
    mac[2] = ((lo >> 24) & 0xff) as u8;
    mac[3] = ((lo >> 16) & 0xff) as u8;
    mac[4] = ((lo >> 8) & 0xff) as u8;
    mac[5] = (lo & 0xff) as u8;
    mac
}

/// Chip package/revision info from eFuse (raw word).
pub fn rd_repeat_data3() -> u32 {
    regs().rd_repeat_data3().read().bits()
}

/// Key purpose for key block `n` (0..=5). Returns raw 4-bit purpose value.
pub fn key_purpose(n: u8) -> u8 {
    let r = regs();
    match n {
        0 => r.rd_repeat_data1().read().key_purpose_0().bits(),
        1 => r.rd_repeat_data1().read().key_purpose_1().bits(),
        2 => r.rd_repeat_data2().read().key_purpose_2().bits(),
        3 => r.rd_repeat_data2().read().key_purpose_3().bits(),
        4 => r.rd_repeat_data2().read().key_purpose_4().bits(),
        5 => r.rd_repeat_data2().read().key_purpose_5().bits(),
        _ => 0xff,
    }
}

/// Whether secure boot is enabled.
pub fn secure_boot_enabled() -> bool {
    regs().rd_repeat_data2().read().secure_boot_en().bit_is_set()
}
