#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x40],
    tzc_rom_tzsrg_ctrl: TzcRomTzsrgCtrl,
    tzc_rom_tzsrg_adr_mask: TzcRomTzsrgAdrMask,
    tzc_rom_tzsrg_r0: TzcRomTzsrgR0,
    tzc_rom_tzsrg_r1: TzcRomTzsrgR1,
    tzc_rom_tzsrg_r2: TzcRomTzsrgR2,
    tzc_rom_tzsrg_r3: TzcRomTzsrgR3,
    _reserved6: [u8; 0xa8],
    tzc_bmx_tzmid: TzcBmxTzmid,
    tzc_bmx_tzmid_lock: TzcBmxTzmidLock,
    tzc_bmx_s0: TzcBmxS0,
    tzc_bmx_s1: TzcBmxS1,
    tzc_bmx_s2: TzcBmxS2,
    tzc_bmx_s_lock: TzcBmxSLock,
    tzc_bmx_s1a: TzcBmxS1a,
    tzc_bmx_s1a_lock: TzcBmxS1aLock,
    _reserved14: [u8; 0x20],
    tzc_ocram_tzsrg_ctrl: TzcOcramTzsrgCtrl,
    tzc_ocram_tzsrg_adr_mask: TzcOcramTzsrgAdrMask,
    tzc_ocram_tzsrg_r0: TzcOcramTzsrgR0,
    tzc_ocram_tzsrg_r1: TzcOcramTzsrgR1,
    tzc_ocram_tzsrg_r2: TzcOcramTzsrgR2,
    tzc_ocram_tzsrg_r3: TzcOcramTzsrgR3,
    _reserved20: [u8; 0x28],
    tzc_wram_tzsrg_ctrl: TzcWramTzsrgCtrl,
    tzc_wram_tzsrg_adr_mask: TzcWramTzsrgAdrMask,
    tzc_wram_tzsrg_r0: TzcWramTzsrgR0,
    tzc_wram_tzsrg_r1: TzcWramTzsrgR1,
    tzc_wram_tzsrg_r2: TzcWramTzsrgR2,
    tzc_wram_tzsrg_r3: TzcWramTzsrgR3,
    tzc_wifi_dbg: TzcWifiDbg,
    _reserved27: [u8; 0xa4],
    tzc_pdm_ctrl: TzcPdmCtrl,
    tzc_uart_ctrl: TzcUartCtrl,
    tzc_i2c_ctrl: TzcI2cCtrl,
    tzc_timer_ctrl: TzcTimerCtrl,
    tzc_i2s_ctrl: TzcI2sCtrl,
    _reserved32: [u8; 0x2c],
    tzc_sf_tzsrg_ctrl: TzcSfTzsrgCtrl,
    tzc_sf_tzsrg_adr_mask: TzcSfTzsrgAdrMask,
    tzc_sf_tzsrg_r0: TzcSfTzsrgR0,
    tzc_sf_tzsrg_r1: TzcSfTzsrgR1,
    tzc_sf_tzsrg_r2: TzcSfTzsrgR2,
    tzc_sf_tzsrg_r3: TzcSfTzsrgR3,
    tzc_sf_tzsrg_msb: TzcSfTzsrgMsb,
    _reserved39: [u8; 0x64],
    tzc_mm_bmx_tzmid: TzcMmBmxTzmid,
    tzc_mm_bmx_tzmid_lock: TzcMmBmxTzmidLock,
    tzc_mm_bmx_s0: TzcMmBmxS0,
    tzc_mm_bmx_s1: TzcMmBmxS1,
    tzc_mm_bmx_s2: TzcMmBmxS2,
    tzc_mm_bmx_s_lock0: TzcMmBmxSLock0,
    tzc_mm_bmx_s_lock1: TzcMmBmxSLock1,
    _reserved46: [u8; 0x24],
    tzc_l2sram_tzsrg_ctrl: TzcL2sramTzsrgCtrl,
    tzc_l2sram_tzsrg_adr_mask: TzcL2sramTzsrgAdrMask,
    tzc_l2sram_tzsrg_r0: TzcL2sramTzsrgR0,
    tzc_l2sram_tzsrg_r1: TzcL2sramTzsrgR1,
    tzc_l2sram_tzsrg_r2: TzcL2sramTzsrgR2,
    tzc_l2sram_tzsrg_r3: TzcL2sramTzsrgR3,
    _reserved52: [u8; 0x08],
    tzc_vram_tzsrg_ctrl: TzcVramTzsrgCtrl,
    tzc_vram_tzsrg_adr_mask: TzcVramTzsrgAdrMask,
    tzc_vram_tzsrg_r0: TzcVramTzsrgR0,
    tzc_vram_tzsrg_r1: TzcVramTzsrgR1,
    tzc_vram_tzsrg_r2: TzcVramTzsrgR2,
    tzc_vram_tzsrg_r3: TzcVramTzsrgR3,
    _reserved58: [u8; 0x08],
    tzc_psrama_tzsrg_ctrl: TzcPsramaTzsrgCtrl,
    tzc_psrama_tzsrg_adr_mask: TzcPsramaTzsrgAdrMask,
    tzc_psrama_tzsrg_r0: TzcPsramaTzsrgR0,
    tzc_psrama_tzsrg_r1: TzcPsramaTzsrgR1,
    tzc_psrama_tzsrg_r2: TzcPsramaTzsrgR2,
    tzc_psrama_tzsrg_r3: TzcPsramaTzsrgR3,
    _reserved64: [u8; 0x08],
    tzc_psramb_tzsrg_ctrl: TzcPsrambTzsrgCtrl,
    tzc_psramb_tzsrg_adr_mask: TzcPsrambTzsrgAdrMask,
    tzc_psramb_tzsrg_r0: TzcPsrambTzsrgR0,
    tzc_psramb_tzsrg_r1: TzcPsrambTzsrgR1,
    tzc_psramb_tzsrg_r2: TzcPsrambTzsrgR2,
    tzc_psramb_tzsrg_r3: TzcPsrambTzsrgR3,
    _reserved70: [u8; 0x08],
    tzc_xram_tzsrg_ctrl: TzcXramTzsrgCtrl,
    tzc_xram_tzsrg_adr_mask: TzcXramTzsrgAdrMask,
    tzc_xram_tzsrg_r0: TzcXramTzsrgR0,
    tzc_xram_tzsrg_r1: TzcXramTzsrgR1,
    tzc_xram_tzsrg_r2: TzcXramTzsrgR2,
    tzc_xram_tzsrg_r3: TzcXramTzsrgR3,
    _reserved76: [u8; 0x0b28],
    tzc_glb_ctrl_0: TzcGlbCtrl0,
    tzc_glb_ctrl_1: TzcGlbCtrl1,
    tzc_glb_ctrl_2: TzcGlbCtrl2,
    _reserved79: [u8; 0x14],
    tzc_mm_ctrl_0: TzcMmCtrl0,
    tzc_mm_ctrl_1: TzcMmCtrl1,
    tzc_mm_ctrl_2: TzcMmCtrl2,
    _reserved82: [u8; 0x14],
    tzc_se_ctrl_0: TzcSeCtrl0,
    tzc_se_ctrl_1: TzcSeCtrl1,
    tzc_se_ctrl_2: TzcSeCtrl2,
}
impl RegisterBlock {
    #[doc = "0x40 - tzc_rom_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_ctrl(&self) -> &TzcRomTzsrgCtrl {
        &self.tzc_rom_tzsrg_ctrl
    }
    #[doc = "0x44 - tzc_rom_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_adr_mask(&self) -> &TzcRomTzsrgAdrMask {
        &self.tzc_rom_tzsrg_adr_mask
    }
    #[doc = "0x48 - tzc_rom_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_r0(&self) -> &TzcRomTzsrgR0 {
        &self.tzc_rom_tzsrg_r0
    }
    #[doc = "0x4c - tzc_rom_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_r1(&self) -> &TzcRomTzsrgR1 {
        &self.tzc_rom_tzsrg_r1
    }
    #[doc = "0x50 - tzc_rom_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_r2(&self) -> &TzcRomTzsrgR2 {
        &self.tzc_rom_tzsrg_r2
    }
    #[doc = "0x54 - tzc_rom_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_rom_tzsrg_r3(&self) -> &TzcRomTzsrgR3 {
        &self.tzc_rom_tzsrg_r3
    }
    #[doc = "0x100 - tzc_bmx_tzmid register"]
    #[inline(always)]
    pub const fn tzc_bmx_tzmid(&self) -> &TzcBmxTzmid {
        &self.tzc_bmx_tzmid
    }
    #[doc = "0x104 - tzc_bmx_tzmid_lock register"]
    #[inline(always)]
    pub const fn tzc_bmx_tzmid_lock(&self) -> &TzcBmxTzmidLock {
        &self.tzc_bmx_tzmid_lock
    }
    #[doc = "0x108 - tzc_bmx_s0 register"]
    #[inline(always)]
    pub const fn tzc_bmx_s0(&self) -> &TzcBmxS0 {
        &self.tzc_bmx_s0
    }
    #[doc = "0x10c - tzc_bmx_s1 register"]
    #[inline(always)]
    pub const fn tzc_bmx_s1(&self) -> &TzcBmxS1 {
        &self.tzc_bmx_s1
    }
    #[doc = "0x110 - tzc_bmx_s2 register"]
    #[inline(always)]
    pub const fn tzc_bmx_s2(&self) -> &TzcBmxS2 {
        &self.tzc_bmx_s2
    }
    #[doc = "0x114 - tzc_bmx_s_lock register"]
    #[inline(always)]
    pub const fn tzc_bmx_s_lock(&self) -> &TzcBmxSLock {
        &self.tzc_bmx_s_lock
    }
    #[doc = "0x118 - tzc_bmx_s1a register"]
    #[inline(always)]
    pub const fn tzc_bmx_s1a(&self) -> &TzcBmxS1a {
        &self.tzc_bmx_s1a
    }
    #[doc = "0x11c - tzc_bmx_s1a_lock register"]
    #[inline(always)]
    pub const fn tzc_bmx_s1a_lock(&self) -> &TzcBmxS1aLock {
        &self.tzc_bmx_s1a_lock
    }
    #[doc = "0x140 - tzc_ocram_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_ctrl(&self) -> &TzcOcramTzsrgCtrl {
        &self.tzc_ocram_tzsrg_ctrl
    }
    #[doc = "0x144 - tzc_ocram_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_adr_mask(&self) -> &TzcOcramTzsrgAdrMask {
        &self.tzc_ocram_tzsrg_adr_mask
    }
    #[doc = "0x148 - tzc_ocram_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_r0(&self) -> &TzcOcramTzsrgR0 {
        &self.tzc_ocram_tzsrg_r0
    }
    #[doc = "0x14c - tzc_ocram_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_r1(&self) -> &TzcOcramTzsrgR1 {
        &self.tzc_ocram_tzsrg_r1
    }
    #[doc = "0x150 - tzc_ocram_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_r2(&self) -> &TzcOcramTzsrgR2 {
        &self.tzc_ocram_tzsrg_r2
    }
    #[doc = "0x154 - tzc_ocram_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_ocram_tzsrg_r3(&self) -> &TzcOcramTzsrgR3 {
        &self.tzc_ocram_tzsrg_r3
    }
    #[doc = "0x180 - tzc_wram_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_ctrl(&self) -> &TzcWramTzsrgCtrl {
        &self.tzc_wram_tzsrg_ctrl
    }
    #[doc = "0x184 - tzc_wram_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_adr_mask(&self) -> &TzcWramTzsrgAdrMask {
        &self.tzc_wram_tzsrg_adr_mask
    }
    #[doc = "0x188 - tzc_wram_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_r0(&self) -> &TzcWramTzsrgR0 {
        &self.tzc_wram_tzsrg_r0
    }
    #[doc = "0x18c - tzc_wram_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_r1(&self) -> &TzcWramTzsrgR1 {
        &self.tzc_wram_tzsrg_r1
    }
    #[doc = "0x190 - tzc_wram_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_r2(&self) -> &TzcWramTzsrgR2 {
        &self.tzc_wram_tzsrg_r2
    }
    #[doc = "0x194 - tzc_wram_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_wram_tzsrg_r3(&self) -> &TzcWramTzsrgR3 {
        &self.tzc_wram_tzsrg_r3
    }
    #[doc = "0x198 - tzc_wifi_dbg register"]
    #[inline(always)]
    pub const fn tzc_wifi_dbg(&self) -> &TzcWifiDbg {
        &self.tzc_wifi_dbg
    }
    #[doc = "0x240 - tzc_pdm_ctrl register"]
    #[inline(always)]
    pub const fn tzc_pdm_ctrl(&self) -> &TzcPdmCtrl {
        &self.tzc_pdm_ctrl
    }
    #[doc = "0x244 - tzc_uart_ctrl register"]
    #[inline(always)]
    pub const fn tzc_uart_ctrl(&self) -> &TzcUartCtrl {
        &self.tzc_uart_ctrl
    }
    #[doc = "0x248 - tzc_i2c_ctrl register"]
    #[inline(always)]
    pub const fn tzc_i2c_ctrl(&self) -> &TzcI2cCtrl {
        &self.tzc_i2c_ctrl
    }
    #[doc = "0x24c - tzc_timer_ctrl register"]
    #[inline(always)]
    pub const fn tzc_timer_ctrl(&self) -> &TzcTimerCtrl {
        &self.tzc_timer_ctrl
    }
    #[doc = "0x250 - tzc_i2s_ctrl register"]
    #[inline(always)]
    pub const fn tzc_i2s_ctrl(&self) -> &TzcI2sCtrl {
        &self.tzc_i2s_ctrl
    }
    #[doc = "0x280 - tzc_sf_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_ctrl(&self) -> &TzcSfTzsrgCtrl {
        &self.tzc_sf_tzsrg_ctrl
    }
    #[doc = "0x284 - tzc_sf_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_adr_mask(&self) -> &TzcSfTzsrgAdrMask {
        &self.tzc_sf_tzsrg_adr_mask
    }
    #[doc = "0x288 - tzc_sf_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_r0(&self) -> &TzcSfTzsrgR0 {
        &self.tzc_sf_tzsrg_r0
    }
    #[doc = "0x28c - tzc_sf_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_r1(&self) -> &TzcSfTzsrgR1 {
        &self.tzc_sf_tzsrg_r1
    }
    #[doc = "0x290 - tzc_sf_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_r2(&self) -> &TzcSfTzsrgR2 {
        &self.tzc_sf_tzsrg_r2
    }
    #[doc = "0x294 - tzc_sf_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_r3(&self) -> &TzcSfTzsrgR3 {
        &self.tzc_sf_tzsrg_r3
    }
    #[doc = "0x298 - tzc_sf_tzsrg_msb register"]
    #[inline(always)]
    pub const fn tzc_sf_tzsrg_msb(&self) -> &TzcSfTzsrgMsb {
        &self.tzc_sf_tzsrg_msb
    }
    #[doc = "0x300 - tzc_mm_bmx_tzmid register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_tzmid(&self) -> &TzcMmBmxTzmid {
        &self.tzc_mm_bmx_tzmid
    }
    #[doc = "0x304 - tzc_mm_bmx_tzmid_lock register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_tzmid_lock(&self) -> &TzcMmBmxTzmidLock {
        &self.tzc_mm_bmx_tzmid_lock
    }
    #[doc = "0x308 - tzc_mm_bmx_s0 register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_s0(&self) -> &TzcMmBmxS0 {
        &self.tzc_mm_bmx_s0
    }
    #[doc = "0x30c - tzc_mm_bmx_s1 register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_s1(&self) -> &TzcMmBmxS1 {
        &self.tzc_mm_bmx_s1
    }
    #[doc = "0x310 - tzc_mm_bmx_s2 register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_s2(&self) -> &TzcMmBmxS2 {
        &self.tzc_mm_bmx_s2
    }
    #[doc = "0x314 - tzc_mm_bmx_s_lock0 register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_s_lock0(&self) -> &TzcMmBmxSLock0 {
        &self.tzc_mm_bmx_s_lock0
    }
    #[doc = "0x318 - tzc_mm_bmx_s_lock1 register"]
    #[inline(always)]
    pub const fn tzc_mm_bmx_s_lock1(&self) -> &TzcMmBmxSLock1 {
        &self.tzc_mm_bmx_s_lock1
    }
    #[doc = "0x340 - tzc_l2sram_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_ctrl(&self) -> &TzcL2sramTzsrgCtrl {
        &self.tzc_l2sram_tzsrg_ctrl
    }
    #[doc = "0x344 - tzc_l2sram_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_adr_mask(&self) -> &TzcL2sramTzsrgAdrMask {
        &self.tzc_l2sram_tzsrg_adr_mask
    }
    #[doc = "0x348 - tzc_l2sram_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_r0(&self) -> &TzcL2sramTzsrgR0 {
        &self.tzc_l2sram_tzsrg_r0
    }
    #[doc = "0x34c - tzc_l2sram_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_r1(&self) -> &TzcL2sramTzsrgR1 {
        &self.tzc_l2sram_tzsrg_r1
    }
    #[doc = "0x350 - tzc_l2sram_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_r2(&self) -> &TzcL2sramTzsrgR2 {
        &self.tzc_l2sram_tzsrg_r2
    }
    #[doc = "0x354 - tzc_l2sram_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_l2sram_tzsrg_r3(&self) -> &TzcL2sramTzsrgR3 {
        &self.tzc_l2sram_tzsrg_r3
    }
    #[doc = "0x360 - tzc_vram_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_ctrl(&self) -> &TzcVramTzsrgCtrl {
        &self.tzc_vram_tzsrg_ctrl
    }
    #[doc = "0x364 - tzc_vram_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_adr_mask(&self) -> &TzcVramTzsrgAdrMask {
        &self.tzc_vram_tzsrg_adr_mask
    }
    #[doc = "0x368 - tzc_vram_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_r0(&self) -> &TzcVramTzsrgR0 {
        &self.tzc_vram_tzsrg_r0
    }
    #[doc = "0x36c - tzc_vram_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_r1(&self) -> &TzcVramTzsrgR1 {
        &self.tzc_vram_tzsrg_r1
    }
    #[doc = "0x370 - tzc_vram_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_r2(&self) -> &TzcVramTzsrgR2 {
        &self.tzc_vram_tzsrg_r2
    }
    #[doc = "0x374 - tzc_vram_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_vram_tzsrg_r3(&self) -> &TzcVramTzsrgR3 {
        &self.tzc_vram_tzsrg_r3
    }
    #[doc = "0x380 - tzc_psrama_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_ctrl(&self) -> &TzcPsramaTzsrgCtrl {
        &self.tzc_psrama_tzsrg_ctrl
    }
    #[doc = "0x384 - tzc_psrama_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_adr_mask(&self) -> &TzcPsramaTzsrgAdrMask {
        &self.tzc_psrama_tzsrg_adr_mask
    }
    #[doc = "0x388 - tzc_psrama_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_r0(&self) -> &TzcPsramaTzsrgR0 {
        &self.tzc_psrama_tzsrg_r0
    }
    #[doc = "0x38c - tzc_psrama_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_r1(&self) -> &TzcPsramaTzsrgR1 {
        &self.tzc_psrama_tzsrg_r1
    }
    #[doc = "0x390 - tzc_psrama_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_r2(&self) -> &TzcPsramaTzsrgR2 {
        &self.tzc_psrama_tzsrg_r2
    }
    #[doc = "0x394 - tzc_psrama_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_psrama_tzsrg_r3(&self) -> &TzcPsramaTzsrgR3 {
        &self.tzc_psrama_tzsrg_r3
    }
    #[doc = "0x3a0 - tzc_psramb_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_ctrl(&self) -> &TzcPsrambTzsrgCtrl {
        &self.tzc_psramb_tzsrg_ctrl
    }
    #[doc = "0x3a4 - tzc_psramb_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_adr_mask(&self) -> &TzcPsrambTzsrgAdrMask {
        &self.tzc_psramb_tzsrg_adr_mask
    }
    #[doc = "0x3a8 - tzc_psramb_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_r0(&self) -> &TzcPsrambTzsrgR0 {
        &self.tzc_psramb_tzsrg_r0
    }
    #[doc = "0x3ac - tzc_psramb_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_r1(&self) -> &TzcPsrambTzsrgR1 {
        &self.tzc_psramb_tzsrg_r1
    }
    #[doc = "0x3b0 - tzc_psramb_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_r2(&self) -> &TzcPsrambTzsrgR2 {
        &self.tzc_psramb_tzsrg_r2
    }
    #[doc = "0x3b4 - tzc_psramb_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_psramb_tzsrg_r3(&self) -> &TzcPsrambTzsrgR3 {
        &self.tzc_psramb_tzsrg_r3
    }
    #[doc = "0x3c0 - tzc_xram_tzsrg_ctrl register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_ctrl(&self) -> &TzcXramTzsrgCtrl {
        &self.tzc_xram_tzsrg_ctrl
    }
    #[doc = "0x3c4 - tzc_xram_tzsrg_adr_mask register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_adr_mask(&self) -> &TzcXramTzsrgAdrMask {
        &self.tzc_xram_tzsrg_adr_mask
    }
    #[doc = "0x3c8 - tzc_xram_tzsrg_r0 register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_r0(&self) -> &TzcXramTzsrgR0 {
        &self.tzc_xram_tzsrg_r0
    }
    #[doc = "0x3cc - tzc_xram_tzsrg_r1 register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_r1(&self) -> &TzcXramTzsrgR1 {
        &self.tzc_xram_tzsrg_r1
    }
    #[doc = "0x3d0 - tzc_xram_tzsrg_r2 register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_r2(&self) -> &TzcXramTzsrgR2 {
        &self.tzc_xram_tzsrg_r2
    }
    #[doc = "0x3d4 - tzc_xram_tzsrg_r3 register"]
    #[inline(always)]
    pub const fn tzc_xram_tzsrg_r3(&self) -> &TzcXramTzsrgR3 {
        &self.tzc_xram_tzsrg_r3
    }
    #[doc = "0xf00 - tzc_glb_ctrl_0 register"]
    #[inline(always)]
    pub const fn tzc_glb_ctrl_0(&self) -> &TzcGlbCtrl0 {
        &self.tzc_glb_ctrl_0
    }
    #[doc = "0xf04 - tzc_glb_ctrl_1 register"]
    #[inline(always)]
    pub const fn tzc_glb_ctrl_1(&self) -> &TzcGlbCtrl1 {
        &self.tzc_glb_ctrl_1
    }
    #[doc = "0xf08 - tzc_glb_ctrl_2 register"]
    #[inline(always)]
    pub const fn tzc_glb_ctrl_2(&self) -> &TzcGlbCtrl2 {
        &self.tzc_glb_ctrl_2
    }
    #[doc = "0xf20 - tzc_mm_ctrl_0 register"]
    #[inline(always)]
    pub const fn tzc_mm_ctrl_0(&self) -> &TzcMmCtrl0 {
        &self.tzc_mm_ctrl_0
    }
    #[doc = "0xf24 - tzc_mm_ctrl_1 register"]
    #[inline(always)]
    pub const fn tzc_mm_ctrl_1(&self) -> &TzcMmCtrl1 {
        &self.tzc_mm_ctrl_1
    }
    #[doc = "0xf28 - tzc_mm_ctrl_2 register"]
    #[inline(always)]
    pub const fn tzc_mm_ctrl_2(&self) -> &TzcMmCtrl2 {
        &self.tzc_mm_ctrl_2
    }
    #[doc = "0xf40 - tzc_se_ctrl_0 register"]
    #[inline(always)]
    pub const fn tzc_se_ctrl_0(&self) -> &TzcSeCtrl0 {
        &self.tzc_se_ctrl_0
    }
    #[doc = "0xf44 - tzc_se_ctrl_1 register"]
    #[inline(always)]
    pub const fn tzc_se_ctrl_1(&self) -> &TzcSeCtrl1 {
        &self.tzc_se_ctrl_1
    }
    #[doc = "0xf48 - tzc_se_ctrl_2 register"]
    #[inline(always)]
    pub const fn tzc_se_ctrl_2(&self) -> &TzcSeCtrl2 {
        &self.tzc_se_ctrl_2
    }
}
#[doc = "tzc_rom_tzsrg_ctrl (rw) register accessor: tzc_rom_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_rom_tzsrg_ctrl")]
pub type TzcRomTzsrgCtrl = crate::Reg<tzc_rom_tzsrg_ctrl::TzcRomTzsrgCtrlSpec>;
#[doc = "tzc_rom_tzsrg_ctrl register"]
pub mod tzc_rom_tzsrg_ctrl;
#[doc = "tzc_rom_tzsrg_adr_mask (rw) register accessor: tzc_rom_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_rom_tzsrg_adr_mask")]
pub type TzcRomTzsrgAdrMask = crate::Reg<tzc_rom_tzsrg_adr_mask::TzcRomTzsrgAdrMaskSpec>;
#[doc = "tzc_rom_tzsrg_adr_mask register"]
pub mod tzc_rom_tzsrg_adr_mask;
#[doc = "tzc_rom_tzsrg_r0 (rw) register accessor: tzc_rom_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_r0`] module"]
#[doc(alias = "tzc_rom_tzsrg_r0")]
pub type TzcRomTzsrgR0 = crate::Reg<tzc_rom_tzsrg_r0::TzcRomTzsrgR0Spec>;
#[doc = "tzc_rom_tzsrg_r0 register"]
pub mod tzc_rom_tzsrg_r0;
#[doc = "tzc_rom_tzsrg_r1 (rw) register accessor: tzc_rom_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_r1`] module"]
#[doc(alias = "tzc_rom_tzsrg_r1")]
pub type TzcRomTzsrgR1 = crate::Reg<tzc_rom_tzsrg_r1::TzcRomTzsrgR1Spec>;
#[doc = "tzc_rom_tzsrg_r1 register"]
pub mod tzc_rom_tzsrg_r1;
#[doc = "tzc_rom_tzsrg_r2 (rw) register accessor: tzc_rom_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_r2`] module"]
#[doc(alias = "tzc_rom_tzsrg_r2")]
pub type TzcRomTzsrgR2 = crate::Reg<tzc_rom_tzsrg_r2::TzcRomTzsrgR2Spec>;
#[doc = "tzc_rom_tzsrg_r2 register"]
pub mod tzc_rom_tzsrg_r2;
#[doc = "tzc_rom_tzsrg_r3 (rw) register accessor: tzc_rom_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_rom_tzsrg_r3`] module"]
#[doc(alias = "tzc_rom_tzsrg_r3")]
pub type TzcRomTzsrgR3 = crate::Reg<tzc_rom_tzsrg_r3::TzcRomTzsrgR3Spec>;
#[doc = "tzc_rom_tzsrg_r3 register"]
pub mod tzc_rom_tzsrg_r3;
#[doc = "tzc_bmx_tzmid (rw) register accessor: tzc_bmx_tzmid register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_tzmid::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_tzmid::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_tzmid`] module"]
#[doc(alias = "tzc_bmx_tzmid")]
pub type TzcBmxTzmid = crate::Reg<tzc_bmx_tzmid::TzcBmxTzmidSpec>;
#[doc = "tzc_bmx_tzmid register"]
pub mod tzc_bmx_tzmid;
#[doc = "tzc_bmx_tzmid_lock (rw) register accessor: tzc_bmx_tzmid_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_tzmid_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_tzmid_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_tzmid_lock`] module"]
#[doc(alias = "tzc_bmx_tzmid_lock")]
pub type TzcBmxTzmidLock = crate::Reg<tzc_bmx_tzmid_lock::TzcBmxTzmidLockSpec>;
#[doc = "tzc_bmx_tzmid_lock register"]
pub mod tzc_bmx_tzmid_lock;
#[doc = "tzc_bmx_s0 (rw) register accessor: tzc_bmx_s0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s0`] module"]
#[doc(alias = "tzc_bmx_s0")]
pub type TzcBmxS0 = crate::Reg<tzc_bmx_s0::TzcBmxS0Spec>;
#[doc = "tzc_bmx_s0 register"]
pub mod tzc_bmx_s0;
#[doc = "tzc_bmx_s1 (rw) register accessor: tzc_bmx_s1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s1`] module"]
#[doc(alias = "tzc_bmx_s1")]
pub type TzcBmxS1 = crate::Reg<tzc_bmx_s1::TzcBmxS1Spec>;
#[doc = "tzc_bmx_s1 register"]
pub mod tzc_bmx_s1;
#[doc = "tzc_bmx_s2 (rw) register accessor: tzc_bmx_s2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s2`] module"]
#[doc(alias = "tzc_bmx_s2")]
pub type TzcBmxS2 = crate::Reg<tzc_bmx_s2::TzcBmxS2Spec>;
#[doc = "tzc_bmx_s2 register"]
pub mod tzc_bmx_s2;
#[doc = "tzc_bmx_s_lock (rw) register accessor: tzc_bmx_s_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s_lock`] module"]
#[doc(alias = "tzc_bmx_s_lock")]
pub type TzcBmxSLock = crate::Reg<tzc_bmx_s_lock::TzcBmxSLockSpec>;
#[doc = "tzc_bmx_s_lock register"]
pub mod tzc_bmx_s_lock;
#[doc = "tzc_bmx_s1a (rw) register accessor: tzc_bmx_s1a register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s1a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s1a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s1a`] module"]
#[doc(alias = "tzc_bmx_s1a")]
pub type TzcBmxS1a = crate::Reg<tzc_bmx_s1a::TzcBmxS1aSpec>;
#[doc = "tzc_bmx_s1a register"]
pub mod tzc_bmx_s1a;
#[doc = "tzc_bmx_s1a_lock (rw) register accessor: tzc_bmx_s1a_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s1a_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s1a_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_bmx_s1a_lock`] module"]
#[doc(alias = "tzc_bmx_s1a_lock")]
pub type TzcBmxS1aLock = crate::Reg<tzc_bmx_s1a_lock::TzcBmxS1aLockSpec>;
#[doc = "tzc_bmx_s1a_lock register"]
pub mod tzc_bmx_s1a_lock;
#[doc = "tzc_ocram_tzsrg_ctrl (rw) register accessor: tzc_ocram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_ocram_tzsrg_ctrl")]
pub type TzcOcramTzsrgCtrl = crate::Reg<tzc_ocram_tzsrg_ctrl::TzcOcramTzsrgCtrlSpec>;
#[doc = "tzc_ocram_tzsrg_ctrl register"]
pub mod tzc_ocram_tzsrg_ctrl;
#[doc = "tzc_ocram_tzsrg_adr_mask (rw) register accessor: tzc_ocram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_ocram_tzsrg_adr_mask")]
pub type TzcOcramTzsrgAdrMask = crate::Reg<tzc_ocram_tzsrg_adr_mask::TzcOcramTzsrgAdrMaskSpec>;
#[doc = "tzc_ocram_tzsrg_adr_mask register"]
pub mod tzc_ocram_tzsrg_adr_mask;
#[doc = "tzc_ocram_tzsrg_r0 (rw) register accessor: tzc_ocram_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_r0`] module"]
#[doc(alias = "tzc_ocram_tzsrg_r0")]
pub type TzcOcramTzsrgR0 = crate::Reg<tzc_ocram_tzsrg_r0::TzcOcramTzsrgR0Spec>;
#[doc = "tzc_ocram_tzsrg_r0 register"]
pub mod tzc_ocram_tzsrg_r0;
#[doc = "tzc_ocram_tzsrg_r1 (rw) register accessor: tzc_ocram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_r1`] module"]
#[doc(alias = "tzc_ocram_tzsrg_r1")]
pub type TzcOcramTzsrgR1 = crate::Reg<tzc_ocram_tzsrg_r1::TzcOcramTzsrgR1Spec>;
#[doc = "tzc_ocram_tzsrg_r1 register"]
pub mod tzc_ocram_tzsrg_r1;
#[doc = "tzc_ocram_tzsrg_r2 (rw) register accessor: tzc_ocram_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_r2`] module"]
#[doc(alias = "tzc_ocram_tzsrg_r2")]
pub type TzcOcramTzsrgR2 = crate::Reg<tzc_ocram_tzsrg_r2::TzcOcramTzsrgR2Spec>;
#[doc = "tzc_ocram_tzsrg_r2 register"]
pub mod tzc_ocram_tzsrg_r2;
#[doc = "tzc_ocram_tzsrg_r3 (rw) register accessor: tzc_ocram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_ocram_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_ocram_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_ocram_tzsrg_r3`] module"]
#[doc(alias = "tzc_ocram_tzsrg_r3")]
pub type TzcOcramTzsrgR3 = crate::Reg<tzc_ocram_tzsrg_r3::TzcOcramTzsrgR3Spec>;
#[doc = "tzc_ocram_tzsrg_r3 register"]
pub mod tzc_ocram_tzsrg_r3;
#[doc = "tzc_wram_tzsrg_ctrl (rw) register accessor: tzc_wram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_wram_tzsrg_ctrl")]
pub type TzcWramTzsrgCtrl = crate::Reg<tzc_wram_tzsrg_ctrl::TzcWramTzsrgCtrlSpec>;
#[doc = "tzc_wram_tzsrg_ctrl register"]
pub mod tzc_wram_tzsrg_ctrl;
#[doc = "tzc_wram_tzsrg_adr_mask (rw) register accessor: tzc_wram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_wram_tzsrg_adr_mask")]
pub type TzcWramTzsrgAdrMask = crate::Reg<tzc_wram_tzsrg_adr_mask::TzcWramTzsrgAdrMaskSpec>;
#[doc = "tzc_wram_tzsrg_adr_mask register"]
pub mod tzc_wram_tzsrg_adr_mask;
#[doc = "tzc_wram_tzsrg_r0 (rw) register accessor: tzc_wram_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_r0`] module"]
#[doc(alias = "tzc_wram_tzsrg_r0")]
pub type TzcWramTzsrgR0 = crate::Reg<tzc_wram_tzsrg_r0::TzcWramTzsrgR0Spec>;
#[doc = "tzc_wram_tzsrg_r0 register"]
pub mod tzc_wram_tzsrg_r0;
#[doc = "tzc_wram_tzsrg_r1 (rw) register accessor: tzc_wram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_r1`] module"]
#[doc(alias = "tzc_wram_tzsrg_r1")]
pub type TzcWramTzsrgR1 = crate::Reg<tzc_wram_tzsrg_r1::TzcWramTzsrgR1Spec>;
#[doc = "tzc_wram_tzsrg_r1 register"]
pub mod tzc_wram_tzsrg_r1;
#[doc = "tzc_wram_tzsrg_r2 (rw) register accessor: tzc_wram_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_r2`] module"]
#[doc(alias = "tzc_wram_tzsrg_r2")]
pub type TzcWramTzsrgR2 = crate::Reg<tzc_wram_tzsrg_r2::TzcWramTzsrgR2Spec>;
#[doc = "tzc_wram_tzsrg_r2 register"]
pub mod tzc_wram_tzsrg_r2;
#[doc = "tzc_wram_tzsrg_r3 (rw) register accessor: tzc_wram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wram_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wram_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wram_tzsrg_r3`] module"]
#[doc(alias = "tzc_wram_tzsrg_r3")]
pub type TzcWramTzsrgR3 = crate::Reg<tzc_wram_tzsrg_r3::TzcWramTzsrgR3Spec>;
#[doc = "tzc_wram_tzsrg_r3 register"]
pub mod tzc_wram_tzsrg_r3;
#[doc = "tzc_wifi_dbg (rw) register accessor: tzc_wifi_dbg register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wifi_dbg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_wifi_dbg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_wifi_dbg`] module"]
#[doc(alias = "tzc_wifi_dbg")]
pub type TzcWifiDbg = crate::Reg<tzc_wifi_dbg::TzcWifiDbgSpec>;
#[doc = "tzc_wifi_dbg register"]
pub mod tzc_wifi_dbg;
#[doc = "tzc_pdm_ctrl (rw) register accessor: tzc_pdm_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_pdm_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_pdm_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_pdm_ctrl`] module"]
#[doc(alias = "tzc_pdm_ctrl")]
pub type TzcPdmCtrl = crate::Reg<tzc_pdm_ctrl::TzcPdmCtrlSpec>;
#[doc = "tzc_pdm_ctrl register"]
pub mod tzc_pdm_ctrl;
#[doc = "tzc_uart_ctrl (rw) register accessor: tzc_uart_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_uart_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_uart_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_uart_ctrl`] module"]
#[doc(alias = "tzc_uart_ctrl")]
pub type TzcUartCtrl = crate::Reg<tzc_uart_ctrl::TzcUartCtrlSpec>;
#[doc = "tzc_uart_ctrl register"]
pub mod tzc_uart_ctrl;
#[doc = "tzc_i2c_ctrl (rw) register accessor: tzc_i2c_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_i2c_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_i2c_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_i2c_ctrl`] module"]
#[doc(alias = "tzc_i2c_ctrl")]
pub type TzcI2cCtrl = crate::Reg<tzc_i2c_ctrl::TzcI2cCtrlSpec>;
#[doc = "tzc_i2c_ctrl register"]
pub mod tzc_i2c_ctrl;
#[doc = "tzc_timer_ctrl (rw) register accessor: tzc_timer_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_timer_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_timer_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_timer_ctrl`] module"]
#[doc(alias = "tzc_timer_ctrl")]
pub type TzcTimerCtrl = crate::Reg<tzc_timer_ctrl::TzcTimerCtrlSpec>;
#[doc = "tzc_timer_ctrl register"]
pub mod tzc_timer_ctrl;
#[doc = "tzc_i2s_ctrl (rw) register accessor: tzc_i2s_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_i2s_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_i2s_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_i2s_ctrl`] module"]
#[doc(alias = "tzc_i2s_ctrl")]
pub type TzcI2sCtrl = crate::Reg<tzc_i2s_ctrl::TzcI2sCtrlSpec>;
#[doc = "tzc_i2s_ctrl register"]
pub mod tzc_i2s_ctrl;
#[doc = "tzc_sf_tzsrg_ctrl (rw) register accessor: tzc_sf_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_sf_tzsrg_ctrl")]
pub type TzcSfTzsrgCtrl = crate::Reg<tzc_sf_tzsrg_ctrl::TzcSfTzsrgCtrlSpec>;
#[doc = "tzc_sf_tzsrg_ctrl register"]
pub mod tzc_sf_tzsrg_ctrl;
#[doc = "tzc_sf_tzsrg_adr_mask (rw) register accessor: tzc_sf_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_sf_tzsrg_adr_mask")]
pub type TzcSfTzsrgAdrMask = crate::Reg<tzc_sf_tzsrg_adr_mask::TzcSfTzsrgAdrMaskSpec>;
#[doc = "tzc_sf_tzsrg_adr_mask register"]
pub mod tzc_sf_tzsrg_adr_mask;
#[doc = "tzc_sf_tzsrg_r0 (rw) register accessor: tzc_sf_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_r0`] module"]
#[doc(alias = "tzc_sf_tzsrg_r0")]
pub type TzcSfTzsrgR0 = crate::Reg<tzc_sf_tzsrg_r0::TzcSfTzsrgR0Spec>;
#[doc = "tzc_sf_tzsrg_r0 register"]
pub mod tzc_sf_tzsrg_r0;
#[doc = "tzc_sf_tzsrg_r1 (rw) register accessor: tzc_sf_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_r1`] module"]
#[doc(alias = "tzc_sf_tzsrg_r1")]
pub type TzcSfTzsrgR1 = crate::Reg<tzc_sf_tzsrg_r1::TzcSfTzsrgR1Spec>;
#[doc = "tzc_sf_tzsrg_r1 register"]
pub mod tzc_sf_tzsrg_r1;
#[doc = "tzc_sf_tzsrg_r2 (rw) register accessor: tzc_sf_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_r2`] module"]
#[doc(alias = "tzc_sf_tzsrg_r2")]
pub type TzcSfTzsrgR2 = crate::Reg<tzc_sf_tzsrg_r2::TzcSfTzsrgR2Spec>;
#[doc = "tzc_sf_tzsrg_r2 register"]
pub mod tzc_sf_tzsrg_r2;
#[doc = "tzc_sf_tzsrg_r3 (rw) register accessor: tzc_sf_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_r3`] module"]
#[doc(alias = "tzc_sf_tzsrg_r3")]
pub type TzcSfTzsrgR3 = crate::Reg<tzc_sf_tzsrg_r3::TzcSfTzsrgR3Spec>;
#[doc = "tzc_sf_tzsrg_r3 register"]
pub mod tzc_sf_tzsrg_r3;
#[doc = "tzc_sf_tzsrg_msb (rw) register accessor: tzc_sf_tzsrg_msb register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_msb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_msb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_sf_tzsrg_msb`] module"]
#[doc(alias = "tzc_sf_tzsrg_msb")]
pub type TzcSfTzsrgMsb = crate::Reg<tzc_sf_tzsrg_msb::TzcSfTzsrgMsbSpec>;
#[doc = "tzc_sf_tzsrg_msb register"]
pub mod tzc_sf_tzsrg_msb;
#[doc = "tzc_mm_bmx_tzmid (rw) register accessor: tzc_mm_bmx_tzmid register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_tzmid::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_tzmid`] module"]
#[doc(alias = "tzc_mm_bmx_tzmid")]
pub type TzcMmBmxTzmid = crate::Reg<tzc_mm_bmx_tzmid::TzcMmBmxTzmidSpec>;
#[doc = "tzc_mm_bmx_tzmid register"]
pub mod tzc_mm_bmx_tzmid;
#[doc = "tzc_mm_bmx_tzmid_lock (rw) register accessor: tzc_mm_bmx_tzmid_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_tzmid_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_tzmid_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_tzmid_lock`] module"]
#[doc(alias = "tzc_mm_bmx_tzmid_lock")]
pub type TzcMmBmxTzmidLock = crate::Reg<tzc_mm_bmx_tzmid_lock::TzcMmBmxTzmidLockSpec>;
#[doc = "tzc_mm_bmx_tzmid_lock register"]
pub mod tzc_mm_bmx_tzmid_lock;
#[doc = "tzc_mm_bmx_s0 (rw) register accessor: tzc_mm_bmx_s0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_s0`] module"]
#[doc(alias = "tzc_mm_bmx_s0")]
pub type TzcMmBmxS0 = crate::Reg<tzc_mm_bmx_s0::TzcMmBmxS0Spec>;
#[doc = "tzc_mm_bmx_s0 register"]
pub mod tzc_mm_bmx_s0;
#[doc = "tzc_mm_bmx_s1 (rw) register accessor: tzc_mm_bmx_s1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_s1`] module"]
#[doc(alias = "tzc_mm_bmx_s1")]
pub type TzcMmBmxS1 = crate::Reg<tzc_mm_bmx_s1::TzcMmBmxS1Spec>;
#[doc = "tzc_mm_bmx_s1 register"]
pub mod tzc_mm_bmx_s1;
#[doc = "tzc_mm_bmx_s2 (rw) register accessor: tzc_mm_bmx_s2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_s2`] module"]
#[doc(alias = "tzc_mm_bmx_s2")]
pub type TzcMmBmxS2 = crate::Reg<tzc_mm_bmx_s2::TzcMmBmxS2Spec>;
#[doc = "tzc_mm_bmx_s2 register"]
pub mod tzc_mm_bmx_s2;
#[doc = "tzc_mm_bmx_s_lock0 (rw) register accessor: tzc_mm_bmx_s_lock0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s_lock0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s_lock0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_s_lock0`] module"]
#[doc(alias = "tzc_mm_bmx_s_lock0")]
pub type TzcMmBmxSLock0 = crate::Reg<tzc_mm_bmx_s_lock0::TzcMmBmxSLock0Spec>;
#[doc = "tzc_mm_bmx_s_lock0 register"]
pub mod tzc_mm_bmx_s_lock0;
#[doc = "tzc_mm_bmx_s_lock1 (rw) register accessor: tzc_mm_bmx_s_lock1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_bmx_s_lock1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_bmx_s_lock1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_bmx_s_lock1`] module"]
#[doc(alias = "tzc_mm_bmx_s_lock1")]
pub type TzcMmBmxSLock1 = crate::Reg<tzc_mm_bmx_s_lock1::TzcMmBmxSLock1Spec>;
#[doc = "tzc_mm_bmx_s_lock1 register"]
pub mod tzc_mm_bmx_s_lock1;
#[doc = "tzc_l2sram_tzsrg_ctrl (rw) register accessor: tzc_l2sram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_ctrl")]
pub type TzcL2sramTzsrgCtrl = crate::Reg<tzc_l2sram_tzsrg_ctrl::TzcL2sramTzsrgCtrlSpec>;
#[doc = "tzc_l2sram_tzsrg_ctrl register"]
pub mod tzc_l2sram_tzsrg_ctrl;
#[doc = "tzc_l2sram_tzsrg_adr_mask (rw) register accessor: tzc_l2sram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_adr_mask")]
pub type TzcL2sramTzsrgAdrMask = crate::Reg<tzc_l2sram_tzsrg_adr_mask::TzcL2sramTzsrgAdrMaskSpec>;
#[doc = "tzc_l2sram_tzsrg_adr_mask register"]
pub mod tzc_l2sram_tzsrg_adr_mask;
#[doc = "tzc_l2sram_tzsrg_r0 (rw) register accessor: tzc_l2sram_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_r0`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_r0")]
pub type TzcL2sramTzsrgR0 = crate::Reg<tzc_l2sram_tzsrg_r0::TzcL2sramTzsrgR0Spec>;
#[doc = "tzc_l2sram_tzsrg_r0 register"]
pub mod tzc_l2sram_tzsrg_r0;
#[doc = "tzc_l2sram_tzsrg_r1 (rw) register accessor: tzc_l2sram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_r1`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_r1")]
pub type TzcL2sramTzsrgR1 = crate::Reg<tzc_l2sram_tzsrg_r1::TzcL2sramTzsrgR1Spec>;
#[doc = "tzc_l2sram_tzsrg_r1 register"]
pub mod tzc_l2sram_tzsrg_r1;
#[doc = "tzc_l2sram_tzsrg_r2 (rw) register accessor: tzc_l2sram_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_r2`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_r2")]
pub type TzcL2sramTzsrgR2 = crate::Reg<tzc_l2sram_tzsrg_r2::TzcL2sramTzsrgR2Spec>;
#[doc = "tzc_l2sram_tzsrg_r2 register"]
pub mod tzc_l2sram_tzsrg_r2;
#[doc = "tzc_l2sram_tzsrg_r3 (rw) register accessor: tzc_l2sram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_l2sram_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_l2sram_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_l2sram_tzsrg_r3`] module"]
#[doc(alias = "tzc_l2sram_tzsrg_r3")]
pub type TzcL2sramTzsrgR3 = crate::Reg<tzc_l2sram_tzsrg_r3::TzcL2sramTzsrgR3Spec>;
#[doc = "tzc_l2sram_tzsrg_r3 register"]
pub mod tzc_l2sram_tzsrg_r3;
#[doc = "tzc_vram_tzsrg_ctrl (rw) register accessor: tzc_vram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_vram_tzsrg_ctrl")]
pub type TzcVramTzsrgCtrl = crate::Reg<tzc_vram_tzsrg_ctrl::TzcVramTzsrgCtrlSpec>;
#[doc = "tzc_vram_tzsrg_ctrl register"]
pub mod tzc_vram_tzsrg_ctrl;
#[doc = "tzc_vram_tzsrg_adr_mask (rw) register accessor: tzc_vram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_vram_tzsrg_adr_mask")]
pub type TzcVramTzsrgAdrMask = crate::Reg<tzc_vram_tzsrg_adr_mask::TzcVramTzsrgAdrMaskSpec>;
#[doc = "tzc_vram_tzsrg_adr_mask register"]
pub mod tzc_vram_tzsrg_adr_mask;
#[doc = "tzc_vram_tzsrg_r0 (rw) register accessor: tzc_vram_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_r0`] module"]
#[doc(alias = "tzc_vram_tzsrg_r0")]
pub type TzcVramTzsrgR0 = crate::Reg<tzc_vram_tzsrg_r0::TzcVramTzsrgR0Spec>;
#[doc = "tzc_vram_tzsrg_r0 register"]
pub mod tzc_vram_tzsrg_r0;
#[doc = "tzc_vram_tzsrg_r1 (rw) register accessor: tzc_vram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_r1`] module"]
#[doc(alias = "tzc_vram_tzsrg_r1")]
pub type TzcVramTzsrgR1 = crate::Reg<tzc_vram_tzsrg_r1::TzcVramTzsrgR1Spec>;
#[doc = "tzc_vram_tzsrg_r1 register"]
pub mod tzc_vram_tzsrg_r1;
#[doc = "tzc_vram_tzsrg_r2 (rw) register accessor: tzc_vram_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_r2`] module"]
#[doc(alias = "tzc_vram_tzsrg_r2")]
pub type TzcVramTzsrgR2 = crate::Reg<tzc_vram_tzsrg_r2::TzcVramTzsrgR2Spec>;
#[doc = "tzc_vram_tzsrg_r2 register"]
pub mod tzc_vram_tzsrg_r2;
#[doc = "tzc_vram_tzsrg_r3 (rw) register accessor: tzc_vram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_vram_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_vram_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_vram_tzsrg_r3`] module"]
#[doc(alias = "tzc_vram_tzsrg_r3")]
pub type TzcVramTzsrgR3 = crate::Reg<tzc_vram_tzsrg_r3::TzcVramTzsrgR3Spec>;
#[doc = "tzc_vram_tzsrg_r3 register"]
pub mod tzc_vram_tzsrg_r3;
#[doc = "tzc_psrama_tzsrg_ctrl (rw) register accessor: tzc_psrama_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_psrama_tzsrg_ctrl")]
pub type TzcPsramaTzsrgCtrl = crate::Reg<tzc_psrama_tzsrg_ctrl::TzcPsramaTzsrgCtrlSpec>;
#[doc = "tzc_psrama_tzsrg_ctrl register"]
pub mod tzc_psrama_tzsrg_ctrl;
#[doc = "tzc_psrama_tzsrg_adr_mask (rw) register accessor: tzc_psrama_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_psrama_tzsrg_adr_mask")]
pub type TzcPsramaTzsrgAdrMask = crate::Reg<tzc_psrama_tzsrg_adr_mask::TzcPsramaTzsrgAdrMaskSpec>;
#[doc = "tzc_psrama_tzsrg_adr_mask register"]
pub mod tzc_psrama_tzsrg_adr_mask;
#[doc = "tzc_psrama_tzsrg_r0 (rw) register accessor: tzc_psrama_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_r0`] module"]
#[doc(alias = "tzc_psrama_tzsrg_r0")]
pub type TzcPsramaTzsrgR0 = crate::Reg<tzc_psrama_tzsrg_r0::TzcPsramaTzsrgR0Spec>;
#[doc = "tzc_psrama_tzsrg_r0 register"]
pub mod tzc_psrama_tzsrg_r0;
#[doc = "tzc_psrama_tzsrg_r1 (rw) register accessor: tzc_psrama_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_r1`] module"]
#[doc(alias = "tzc_psrama_tzsrg_r1")]
pub type TzcPsramaTzsrgR1 = crate::Reg<tzc_psrama_tzsrg_r1::TzcPsramaTzsrgR1Spec>;
#[doc = "tzc_psrama_tzsrg_r1 register"]
pub mod tzc_psrama_tzsrg_r1;
#[doc = "tzc_psrama_tzsrg_r2 (rw) register accessor: tzc_psrama_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_r2`] module"]
#[doc(alias = "tzc_psrama_tzsrg_r2")]
pub type TzcPsramaTzsrgR2 = crate::Reg<tzc_psrama_tzsrg_r2::TzcPsramaTzsrgR2Spec>;
#[doc = "tzc_psrama_tzsrg_r2 register"]
pub mod tzc_psrama_tzsrg_r2;
#[doc = "tzc_psrama_tzsrg_r3 (rw) register accessor: tzc_psrama_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psrama_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psrama_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psrama_tzsrg_r3`] module"]
#[doc(alias = "tzc_psrama_tzsrg_r3")]
pub type TzcPsramaTzsrgR3 = crate::Reg<tzc_psrama_tzsrg_r3::TzcPsramaTzsrgR3Spec>;
#[doc = "tzc_psrama_tzsrg_r3 register"]
pub mod tzc_psrama_tzsrg_r3;
#[doc = "tzc_psramb_tzsrg_ctrl (rw) register accessor: tzc_psramb_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_psramb_tzsrg_ctrl")]
pub type TzcPsrambTzsrgCtrl = crate::Reg<tzc_psramb_tzsrg_ctrl::TzcPsrambTzsrgCtrlSpec>;
#[doc = "tzc_psramb_tzsrg_ctrl register"]
pub mod tzc_psramb_tzsrg_ctrl;
#[doc = "tzc_psramb_tzsrg_adr_mask (rw) register accessor: tzc_psramb_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_psramb_tzsrg_adr_mask")]
pub type TzcPsrambTzsrgAdrMask = crate::Reg<tzc_psramb_tzsrg_adr_mask::TzcPsrambTzsrgAdrMaskSpec>;
#[doc = "tzc_psramb_tzsrg_adr_mask register"]
pub mod tzc_psramb_tzsrg_adr_mask;
#[doc = "tzc_psramb_tzsrg_r0 (rw) register accessor: tzc_psramb_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_r0`] module"]
#[doc(alias = "tzc_psramb_tzsrg_r0")]
pub type TzcPsrambTzsrgR0 = crate::Reg<tzc_psramb_tzsrg_r0::TzcPsrambTzsrgR0Spec>;
#[doc = "tzc_psramb_tzsrg_r0 register"]
pub mod tzc_psramb_tzsrg_r0;
#[doc = "tzc_psramb_tzsrg_r1 (rw) register accessor: tzc_psramb_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_r1`] module"]
#[doc(alias = "tzc_psramb_tzsrg_r1")]
pub type TzcPsrambTzsrgR1 = crate::Reg<tzc_psramb_tzsrg_r1::TzcPsrambTzsrgR1Spec>;
#[doc = "tzc_psramb_tzsrg_r1 register"]
pub mod tzc_psramb_tzsrg_r1;
#[doc = "tzc_psramb_tzsrg_r2 (rw) register accessor: tzc_psramb_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_r2`] module"]
#[doc(alias = "tzc_psramb_tzsrg_r2")]
pub type TzcPsrambTzsrgR2 = crate::Reg<tzc_psramb_tzsrg_r2::TzcPsrambTzsrgR2Spec>;
#[doc = "tzc_psramb_tzsrg_r2 register"]
pub mod tzc_psramb_tzsrg_r2;
#[doc = "tzc_psramb_tzsrg_r3 (rw) register accessor: tzc_psramb_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_psramb_tzsrg_r3`] module"]
#[doc(alias = "tzc_psramb_tzsrg_r3")]
pub type TzcPsrambTzsrgR3 = crate::Reg<tzc_psramb_tzsrg_r3::TzcPsrambTzsrgR3Spec>;
#[doc = "tzc_psramb_tzsrg_r3 register"]
pub mod tzc_psramb_tzsrg_r3;
#[doc = "tzc_xram_tzsrg_ctrl (rw) register accessor: tzc_xram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_ctrl`] module"]
#[doc(alias = "tzc_xram_tzsrg_ctrl")]
pub type TzcXramTzsrgCtrl = crate::Reg<tzc_xram_tzsrg_ctrl::TzcXramTzsrgCtrlSpec>;
#[doc = "tzc_xram_tzsrg_ctrl register"]
pub mod tzc_xram_tzsrg_ctrl;
#[doc = "tzc_xram_tzsrg_adr_mask (rw) register accessor: tzc_xram_tzsrg_adr_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_adr_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_adr_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_adr_mask`] module"]
#[doc(alias = "tzc_xram_tzsrg_adr_mask")]
pub type TzcXramTzsrgAdrMask = crate::Reg<tzc_xram_tzsrg_adr_mask::TzcXramTzsrgAdrMaskSpec>;
#[doc = "tzc_xram_tzsrg_adr_mask register"]
pub mod tzc_xram_tzsrg_adr_mask;
#[doc = "tzc_xram_tzsrg_r0 (rw) register accessor: tzc_xram_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_r0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_r0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_r0`] module"]
#[doc(alias = "tzc_xram_tzsrg_r0")]
pub type TzcXramTzsrgR0 = crate::Reg<tzc_xram_tzsrg_r0::TzcXramTzsrgR0Spec>;
#[doc = "tzc_xram_tzsrg_r0 register"]
pub mod tzc_xram_tzsrg_r0;
#[doc = "tzc_xram_tzsrg_r1 (rw) register accessor: tzc_xram_tzsrg_r1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_r1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_r1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_r1`] module"]
#[doc(alias = "tzc_xram_tzsrg_r1")]
pub type TzcXramTzsrgR1 = crate::Reg<tzc_xram_tzsrg_r1::TzcXramTzsrgR1Spec>;
#[doc = "tzc_xram_tzsrg_r1 register"]
pub mod tzc_xram_tzsrg_r1;
#[doc = "tzc_xram_tzsrg_r2 (rw) register accessor: tzc_xram_tzsrg_r2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_r2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_r2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_r2`] module"]
#[doc(alias = "tzc_xram_tzsrg_r2")]
pub type TzcXramTzsrgR2 = crate::Reg<tzc_xram_tzsrg_r2::TzcXramTzsrgR2Spec>;
#[doc = "tzc_xram_tzsrg_r2 register"]
pub mod tzc_xram_tzsrg_r2;
#[doc = "tzc_xram_tzsrg_r3 (rw) register accessor: tzc_xram_tzsrg_r3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_r3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_r3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_xram_tzsrg_r3`] module"]
#[doc(alias = "tzc_xram_tzsrg_r3")]
pub type TzcXramTzsrgR3 = crate::Reg<tzc_xram_tzsrg_r3::TzcXramTzsrgR3Spec>;
#[doc = "tzc_xram_tzsrg_r3 register"]
pub mod tzc_xram_tzsrg_r3;
#[doc = "tzc_glb_ctrl_0 (rw) register accessor: tzc_glb_ctrl_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_glb_ctrl_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_glb_ctrl_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_glb_ctrl_0`] module"]
#[doc(alias = "tzc_glb_ctrl_0")]
pub type TzcGlbCtrl0 = crate::Reg<tzc_glb_ctrl_0::TzcGlbCtrl0Spec>;
#[doc = "tzc_glb_ctrl_0 register"]
pub mod tzc_glb_ctrl_0;
#[doc = "tzc_glb_ctrl_1 (rw) register accessor: tzc_glb_ctrl_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_glb_ctrl_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_glb_ctrl_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_glb_ctrl_1`] module"]
#[doc(alias = "tzc_glb_ctrl_1")]
pub type TzcGlbCtrl1 = crate::Reg<tzc_glb_ctrl_1::TzcGlbCtrl1Spec>;
#[doc = "tzc_glb_ctrl_1 register"]
pub mod tzc_glb_ctrl_1;
#[doc = "tzc_glb_ctrl_2 (rw) register accessor: tzc_glb_ctrl_2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_glb_ctrl_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_glb_ctrl_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_glb_ctrl_2`] module"]
#[doc(alias = "tzc_glb_ctrl_2")]
pub type TzcGlbCtrl2 = crate::Reg<tzc_glb_ctrl_2::TzcGlbCtrl2Spec>;
#[doc = "tzc_glb_ctrl_2 register"]
pub mod tzc_glb_ctrl_2;
#[doc = "tzc_mm_ctrl_0 (rw) register accessor: tzc_mm_ctrl_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_ctrl_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_ctrl_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_ctrl_0`] module"]
#[doc(alias = "tzc_mm_ctrl_0")]
pub type TzcMmCtrl0 = crate::Reg<tzc_mm_ctrl_0::TzcMmCtrl0Spec>;
#[doc = "tzc_mm_ctrl_0 register"]
pub mod tzc_mm_ctrl_0;
#[doc = "tzc_mm_ctrl_1 (rw) register accessor: tzc_mm_ctrl_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_ctrl_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_ctrl_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_ctrl_1`] module"]
#[doc(alias = "tzc_mm_ctrl_1")]
pub type TzcMmCtrl1 = crate::Reg<tzc_mm_ctrl_1::TzcMmCtrl1Spec>;
#[doc = "tzc_mm_ctrl_1 register"]
pub mod tzc_mm_ctrl_1;
#[doc = "tzc_mm_ctrl_2 (rw) register accessor: tzc_mm_ctrl_2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_mm_ctrl_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_mm_ctrl_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_mm_ctrl_2`] module"]
#[doc(alias = "tzc_mm_ctrl_2")]
pub type TzcMmCtrl2 = crate::Reg<tzc_mm_ctrl_2::TzcMmCtrl2Spec>;
#[doc = "tzc_mm_ctrl_2 register"]
pub mod tzc_mm_ctrl_2;
#[doc = "tzc_se_ctrl_0 (rw) register accessor: tzc_se_ctrl_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_se_ctrl_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_se_ctrl_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_se_ctrl_0`] module"]
#[doc(alias = "tzc_se_ctrl_0")]
pub type TzcSeCtrl0 = crate::Reg<tzc_se_ctrl_0::TzcSeCtrl0Spec>;
#[doc = "tzc_se_ctrl_0 register"]
pub mod tzc_se_ctrl_0;
#[doc = "tzc_se_ctrl_1 (rw) register accessor: tzc_se_ctrl_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_se_ctrl_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_se_ctrl_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_se_ctrl_1`] module"]
#[doc(alias = "tzc_se_ctrl_1")]
pub type TzcSeCtrl1 = crate::Reg<tzc_se_ctrl_1::TzcSeCtrl1Spec>;
#[doc = "tzc_se_ctrl_1 register"]
pub mod tzc_se_ctrl_1;
#[doc = "tzc_se_ctrl_2 (rw) register accessor: tzc_se_ctrl_2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_se_ctrl_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_se_ctrl_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_se_ctrl_2`] module"]
#[doc(alias = "tzc_se_ctrl_2")]
pub type TzcSeCtrl2 = crate::Reg<tzc_se_ctrl_2::TzcSeCtrl2Spec>;
#[doc = "tzc_se_ctrl_2 register"]
pub mod tzc_se_ctrl_2;
