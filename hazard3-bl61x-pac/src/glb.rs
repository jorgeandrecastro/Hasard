#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    soc_info0: SocInfo0,
    _reserved1: [u8; 0x4c],
    core_cfg16: CoreCfg16,
    core_cfg17: CoreCfg17,
    core_cfg18: CoreCfg18,
    core_cfg19: CoreCfg19,
    core_cfg20: CoreCfg20,
    core_cfg21: CoreCfg21,
    _reserved7: [u8; 0x28],
    sys_cfg0: SysCfg0,
    sys_cfg1: SysCfg1,
    _reserved9: [u8; 0x08],
    bus_cfg0: BusCfg0,
    _reserved10: [u8; 0x4c],
    rtc_cfg0: RtcCfg0,
    _reserved11: [u8; 0x1c],
    adc_cfg0: AdcCfg0,
    _reserved12: [u8; 0x0c],
    dac_cfg0: DacCfg0,
    dac_cfg1: DacCfg1,
    dac_cfg2: DacCfg2,
    dac_cfg3: DacCfg3,
    dma_cfg0: DmaCfg0,
    dma_cfg1: DmaCfg1,
    dma_cfg2: DmaCfg2,
    _reserved19: [u8; 0x04],
    ir_cfg0: IrCfg0,
    ir_cfg1: IrCfg1,
    _reserved21: [u8; 0x08],
    uart_cfg0: UartCfg0,
    uart_cfg1: UartCfg1,
    uart_cfg2: UartCfg2,
    _reserved24: [u8; 0x14],
    sf_cfg0: SfCfg0,
    _reserved25: [u8; 0x0c],
    i2c_cfg0: I2cCfg0,
    _reserved26: [u8; 0x0c],
    i2s_cfg0: I2sCfg0,
    _reserved27: [u8; 0x1c],
    spi_cfg0: SpiCfg0,
    _reserved28: [u8; 0x1c],
    pwm_cfg0: PwmCfg0,
    _reserved29: [u8; 0x0c],
    pdm_cfg0: PdmCfg0,
    _reserved30: [u8; 0x0c],
    dbi_cfg0: DbiCfg0,
    _reserved31: [u8; 0x5c],
    dig_clk_cfg0: DigClkCfg0,
    dig_clk_cfg1: DigClkCfg1,
    dig_clk_cfg2: DigClkCfg2,
    dig_clk_cfg3: DigClkCfg3,
    rf_cfg0: RfCfg0,
    _reserved36: [u8; 0x7c],
    dbg_cfg0: DbgCfg0,
    dbg_cfg1: DbgCfg1,
    dbg_cfg2: DbgCfg2,
    dbg_cfg3: DbgCfg3,
    dbg_cfg4: DbgCfg4,
    _reserved41: [u8; 0x0c],
    mbist_cfg0: MbistCfg0,
    mbist_cfg1: MbistCfg1,
    _reserved43: [u8; 0x18],
    bmx_cfg0: BmxCfg0,
    bmx_cfg1: BmxCfg1,
    bmx_cfg2: BmxCfg2,
    bmx_cfg3: BmxCfg3,
    bmx_cfg4: BmxCfg4,
    bmx_cfg5: BmxCfg5,
    bmx_cfg6: BmxCfg6,
    _reserved50: [u8; 0x04],
    audio_cfg0: AudioCfg0,
    audio_cfg1: AudioCfg1,
    _reserved52: [u8; 0x48],
    eth_cfg0: EthCfg0,
    _reserved53: [u8; 0x8c],
    cam_cfg0: CamCfg0,
    _reserved54: [u8; 0x0c],
    sdh_cfg0: SdhCfg0,
    _reserved55: [u8; 0x0c],
    sdio_cfg0: SdioCfg0,
    _reserved56: [u8; 0x4c],
    tzc_cfg0: TzcCfg0,
    _reserved57: [u8; 0x7c],
    glb_parm_cfg0: GlbParmCfg0,
    _reserved58: [u8; 0x0c],
    debug_cfg0: DebugCfg0,
    debug_cfg1: DebugCfg1,
    _reserved60: [u8; 0x08],
    reset_sts0: ResetSts0,
    _reserved61: [u8; 0x0c],
    swrst_cfg0: SwrstCfg0,
    swrst_cfg1: SwrstCfg1,
    swrst_cfg2: SwrstCfg2,
    swrst_cfg3: SwrstCfg3,
    _reserved65: [u8; 0x30],
    cgen_cfg0: CgenCfg0,
    cgen_cfg1: CgenCfg1,
    cgen_cfg2: CgenCfg2,
    cgen_cfg3: CgenCfg3,
    _reserved69: [u8; 0x30],
    hw_rsv0: HwRsv0,
    hw_rsv1: HwRsv1,
    hw_rsv2: HwRsv2,
    hw_rsv3: HwRsv3,
    _reserved73: [u8; 0x30],
    sram_cfg0: SramCfg0,
    sram_cfg1: SramCfg1,
    sram_cfg2: SramCfg2,
    sram_cfg3: SramCfg3,
    sram_cfg4: SramCfg4,
    _reserved78: [u8; 0x0c],
    psram_cfg0: PsramCfg0,
    _reserved79: [u8; 0xcc],
    proc_mon: ProcMon,
    _reserved80: [u8; 0x0c],
    dll_cfg0: DllCfg0,
    _reserved81: [u8; 0x010c],
    wifi_pll_cfg0: WifiPllCfg0,
    wifi_pll_cfg1: WifiPllCfg1,
    wifi_pll_cfg2: WifiPllCfg2,
    wifi_pll_cfg3: WifiPllCfg3,
    wifi_pll_cfg4: WifiPllCfg4,
    wifi_pll_cfg5: WifiPllCfg5,
    wifi_pll_cfg6: WifiPllCfg6,
    wifi_pll_cfg7: WifiPllCfg7,
    wifi_pll_cfg8: WifiPllCfg8,
    wifi_pll_cfg9: WifiPllCfg9,
    wifi_pll_cfg10: WifiPllCfg10,
    wifi_pll_cfg11: WifiPllCfg11,
    wifi_pll_cfg12: WifiPllCfg12,
    wifi_pll_cfg13: WifiPllCfg13,
    wifi_pll_cfg14: WifiPllCfg14,
    _reserved96: [u8; 0x38],
    ldo18io: Ldo18io,
    _reserved97: [u8; 0x1c],
    gauge: Gauge,
    _reserved98: [u8; 0x1c],
    gpio_cfg0: GpioCfg0,
    gpio_cfg1: GpioCfg1,
    gpio_cfg2: GpioCfg2,
    gpio_cfg3: GpioCfg3,
    gpio_cfg4: GpioCfg4,
    gpio_cfg5: GpioCfg5,
    gpio_cfg6: GpioCfg6,
    gpio_cfg7: GpioCfg7,
    gpio_cfg8: GpioCfg8,
    gpio_cfg9: GpioCfg9,
    gpio_cfg10: GpioCfg10,
    gpio_cfg11: GpioCfg11,
    gpio_cfg12: GpioCfg12,
    gpio_cfg13: GpioCfg13,
    gpio_cfg14: GpioCfg14,
    gpio_cfg15: GpioCfg15,
    gpio_cfg16: GpioCfg16,
    gpio_cfg17: GpioCfg17,
    gpio_cfg18: GpioCfg18,
    gpio_cfg19: GpioCfg19,
    gpio_cfg20: GpioCfg20,
    gpio_cfg21: GpioCfg21,
    gpio_cfg22: GpioCfg22,
    gpio_cfg23: GpioCfg23,
    gpio_cfg24: GpioCfg24,
    gpio_cfg25: GpioCfg25,
    gpio_cfg26: GpioCfg26,
    gpio_cfg27: GpioCfg27,
    gpio_cfg28: GpioCfg28,
    gpio_cfg29: GpioCfg29,
    gpio_cfg30: GpioCfg30,
    gpio_cfg31: GpioCfg31,
    gpio_cfg32: GpioCfg32,
    gpio_cfg33: GpioCfg33,
    gpio_cfg34: GpioCfg34,
    gpio_cfg35: GpioCfg35,
    gpio_cfg36: GpioCfg36,
    gpio_cfg37: GpioCfg37,
    gpio_cfg38: GpioCfg38,
    gpio_cfg39: GpioCfg39,
    gpio_cfg40: GpioCfg40,
    gpio_cfg41: GpioCfg41,
    gpio_cfg42: GpioCfg42,
    gpio_cfg43: GpioCfg43,
    gpio_cfg44: GpioCfg44,
    gpio_cfg45: GpioCfg45,
    gpio_cfg46: GpioCfg46,
    gpio_cfg47: GpioCfg47,
    gpio_cfg48: GpioCfg48,
    gpio_cfg49: GpioCfg49,
    gpio_cfg50: GpioCfg50,
    gpio_cfg51: GpioCfg51,
    gpio_cfg52: GpioCfg52,
    gpio_cfg53: GpioCfg53,
    gpio_cfg54: GpioCfg54,
    gpio_cfg55: GpioCfg55,
    gpio_cfg56: GpioCfg56,
    gpio_cfg57: GpioCfg57,
    gpio_cfg58: GpioCfg58,
    gpio_cfg59: GpioCfg59,
    gpio_cfg60: GpioCfg60,
    gpio_cfg61: GpioCfg61,
    gpio_cfg62: GpioCfg62,
    gpio_cfg63: GpioCfg63,
    _reserved162: [u8; 0x0100],
    gpio_cfg128: GpioCfg128,
    gpio_cfg129: GpioCfg129,
    _reserved164: [u8; 0x18],
    gpio_cfg136: GpioCfg136,
    gpio_cfg137: GpioCfg137,
    gpio_cfg138: GpioCfg138,
    gpio_cfg139: GpioCfg139,
    gpio_cfg140: GpioCfg140,
    gpio_cfg141: GpioCfg141,
    gpio_cfg142: GpioCfg142,
    gpio_cfg143: GpioCfg143,
    gpio_cfg144: GpioCfg144,
}
impl RegisterBlock {
    #[doc = "0x00 - soc_info0 register"]
    #[inline(always)]
    pub const fn soc_info0(&self) -> &SocInfo0 {
        &self.soc_info0
    }
    #[doc = "0x50 - core_cfg16 register"]
    #[inline(always)]
    pub const fn core_cfg16(&self) -> &CoreCfg16 {
        &self.core_cfg16
    }
    #[doc = "0x54 - core_cfg17 register"]
    #[inline(always)]
    pub const fn core_cfg17(&self) -> &CoreCfg17 {
        &self.core_cfg17
    }
    #[doc = "0x58 - core_cfg18 register"]
    #[inline(always)]
    pub const fn core_cfg18(&self) -> &CoreCfg18 {
        &self.core_cfg18
    }
    #[doc = "0x5c - core_cfg19 register"]
    #[inline(always)]
    pub const fn core_cfg19(&self) -> &CoreCfg19 {
        &self.core_cfg19
    }
    #[doc = "0x60 - core_cfg20 register"]
    #[inline(always)]
    pub const fn core_cfg20(&self) -> &CoreCfg20 {
        &self.core_cfg20
    }
    #[doc = "0x64 - core_cfg21 register"]
    #[inline(always)]
    pub const fn core_cfg21(&self) -> &CoreCfg21 {
        &self.core_cfg21
    }
    #[doc = "0x90 - sys_cfg0 register"]
    #[inline(always)]
    pub const fn sys_cfg0(&self) -> &SysCfg0 {
        &self.sys_cfg0
    }
    #[doc = "0x94 - sys_cfg1 register"]
    #[inline(always)]
    pub const fn sys_cfg1(&self) -> &SysCfg1 {
        &self.sys_cfg1
    }
    #[doc = "0xa0 - bus_cfg0 register"]
    #[inline(always)]
    pub const fn bus_cfg0(&self) -> &BusCfg0 {
        &self.bus_cfg0
    }
    #[doc = "0xf0 - rtc_cfg0 register"]
    #[inline(always)]
    pub const fn rtc_cfg0(&self) -> &RtcCfg0 {
        &self.rtc_cfg0
    }
    #[doc = "0x110 - adc_cfg0 register"]
    #[inline(always)]
    pub const fn adc_cfg0(&self) -> &AdcCfg0 {
        &self.adc_cfg0
    }
    #[doc = "0x120 - dac_cfg0 register"]
    #[inline(always)]
    pub const fn dac_cfg0(&self) -> &DacCfg0 {
        &self.dac_cfg0
    }
    #[doc = "0x124 - dac_cfg1 register"]
    #[inline(always)]
    pub const fn dac_cfg1(&self) -> &DacCfg1 {
        &self.dac_cfg1
    }
    #[doc = "0x128 - dac_cfg2 register"]
    #[inline(always)]
    pub const fn dac_cfg2(&self) -> &DacCfg2 {
        &self.dac_cfg2
    }
    #[doc = "0x12c - dac_cfg3 register"]
    #[inline(always)]
    pub const fn dac_cfg3(&self) -> &DacCfg3 {
        &self.dac_cfg3
    }
    #[doc = "0x130 - dma_cfg0 register"]
    #[inline(always)]
    pub const fn dma_cfg0(&self) -> &DmaCfg0 {
        &self.dma_cfg0
    }
    #[doc = "0x134 - dma_cfg1 register"]
    #[inline(always)]
    pub const fn dma_cfg1(&self) -> &DmaCfg1 {
        &self.dma_cfg1
    }
    #[doc = "0x138 - dma_cfg2 register"]
    #[inline(always)]
    pub const fn dma_cfg2(&self) -> &DmaCfg2 {
        &self.dma_cfg2
    }
    #[doc = "0x140 - ir_cfg0 register"]
    #[inline(always)]
    pub const fn ir_cfg0(&self) -> &IrCfg0 {
        &self.ir_cfg0
    }
    #[doc = "0x144 - ir_cfg1 register"]
    #[inline(always)]
    pub const fn ir_cfg1(&self) -> &IrCfg1 {
        &self.ir_cfg1
    }
    #[doc = "0x150 - uart_cfg0 register"]
    #[inline(always)]
    pub const fn uart_cfg0(&self) -> &UartCfg0 {
        &self.uart_cfg0
    }
    #[doc = "0x154 - uart_cfg1 register"]
    #[inline(always)]
    pub const fn uart_cfg1(&self) -> &UartCfg1 {
        &self.uart_cfg1
    }
    #[doc = "0x158 - uart_cfg2 register"]
    #[inline(always)]
    pub const fn uart_cfg2(&self) -> &UartCfg2 {
        &self.uart_cfg2
    }
    #[doc = "0x170 - sf_cfg0 register"]
    #[inline(always)]
    pub const fn sf_cfg0(&self) -> &SfCfg0 {
        &self.sf_cfg0
    }
    #[doc = "0x180 - i2c_cfg0 register"]
    #[inline(always)]
    pub const fn i2c_cfg0(&self) -> &I2cCfg0 {
        &self.i2c_cfg0
    }
    #[doc = "0x190 - i2s_cfg0 register"]
    #[inline(always)]
    pub const fn i2s_cfg0(&self) -> &I2sCfg0 {
        &self.i2s_cfg0
    }
    #[doc = "0x1b0 - spi_cfg0 register"]
    #[inline(always)]
    pub const fn spi_cfg0(&self) -> &SpiCfg0 {
        &self.spi_cfg0
    }
    #[doc = "0x1d0 - pwm_cfg0 register"]
    #[inline(always)]
    pub const fn pwm_cfg0(&self) -> &PwmCfg0 {
        &self.pwm_cfg0
    }
    #[doc = "0x1e0 - pdm_cfg0 register"]
    #[inline(always)]
    pub const fn pdm_cfg0(&self) -> &PdmCfg0 {
        &self.pdm_cfg0
    }
    #[doc = "0x1f0 - dbi_cfg0 register"]
    #[inline(always)]
    pub const fn dbi_cfg0(&self) -> &DbiCfg0 {
        &self.dbi_cfg0
    }
    #[doc = "0x250 - dig_clk_cfg0 register"]
    #[inline(always)]
    pub const fn dig_clk_cfg0(&self) -> &DigClkCfg0 {
        &self.dig_clk_cfg0
    }
    #[doc = "0x254 - dig_clk_cfg1 register"]
    #[inline(always)]
    pub const fn dig_clk_cfg1(&self) -> &DigClkCfg1 {
        &self.dig_clk_cfg1
    }
    #[doc = "0x258 - dig_clk_cfg2 register"]
    #[inline(always)]
    pub const fn dig_clk_cfg2(&self) -> &DigClkCfg2 {
        &self.dig_clk_cfg2
    }
    #[doc = "0x25c - dig_clk_cfg3 register"]
    #[inline(always)]
    pub const fn dig_clk_cfg3(&self) -> &DigClkCfg3 {
        &self.dig_clk_cfg3
    }
    #[doc = "0x260 - rf_cfg0 register"]
    #[inline(always)]
    pub const fn rf_cfg0(&self) -> &RfCfg0 {
        &self.rf_cfg0
    }
    #[doc = "0x2e0 - dbg_cfg0 register"]
    #[inline(always)]
    pub const fn dbg_cfg0(&self) -> &DbgCfg0 {
        &self.dbg_cfg0
    }
    #[doc = "0x2e4 - dbg_cfg1 register"]
    #[inline(always)]
    pub const fn dbg_cfg1(&self) -> &DbgCfg1 {
        &self.dbg_cfg1
    }
    #[doc = "0x2e8 - dbg_cfg2 register"]
    #[inline(always)]
    pub const fn dbg_cfg2(&self) -> &DbgCfg2 {
        &self.dbg_cfg2
    }
    #[doc = "0x2ec - dbg_cfg3 register"]
    #[inline(always)]
    pub const fn dbg_cfg3(&self) -> &DbgCfg3 {
        &self.dbg_cfg3
    }
    #[doc = "0x2f0 - dbg_cfg4 register"]
    #[inline(always)]
    pub const fn dbg_cfg4(&self) -> &DbgCfg4 {
        &self.dbg_cfg4
    }
    #[doc = "0x300 - mbist_cfg0 register"]
    #[inline(always)]
    pub const fn mbist_cfg0(&self) -> &MbistCfg0 {
        &self.mbist_cfg0
    }
    #[doc = "0x304 - mbist_cfg1 register"]
    #[inline(always)]
    pub const fn mbist_cfg1(&self) -> &MbistCfg1 {
        &self.mbist_cfg1
    }
    #[doc = "0x320 - bmx_cfg0 register"]
    #[inline(always)]
    pub const fn bmx_cfg0(&self) -> &BmxCfg0 {
        &self.bmx_cfg0
    }
    #[doc = "0x324 - bmx_cfg1 register"]
    #[inline(always)]
    pub const fn bmx_cfg1(&self) -> &BmxCfg1 {
        &self.bmx_cfg1
    }
    #[doc = "0x328 - bmx_cfg2 register"]
    #[inline(always)]
    pub const fn bmx_cfg2(&self) -> &BmxCfg2 {
        &self.bmx_cfg2
    }
    #[doc = "0x32c - bmx_cfg3 register"]
    #[inline(always)]
    pub const fn bmx_cfg3(&self) -> &BmxCfg3 {
        &self.bmx_cfg3
    }
    #[doc = "0x330 - bmx_cfg4 register"]
    #[inline(always)]
    pub const fn bmx_cfg4(&self) -> &BmxCfg4 {
        &self.bmx_cfg4
    }
    #[doc = "0x334 - bmx_cfg5 register"]
    #[inline(always)]
    pub const fn bmx_cfg5(&self) -> &BmxCfg5 {
        &self.bmx_cfg5
    }
    #[doc = "0x338 - bmx_cfg6 register"]
    #[inline(always)]
    pub const fn bmx_cfg6(&self) -> &BmxCfg6 {
        &self.bmx_cfg6
    }
    #[doc = "0x340 - audio_cfg0 register"]
    #[inline(always)]
    pub const fn audio_cfg0(&self) -> &AudioCfg0 {
        &self.audio_cfg0
    }
    #[doc = "0x344 - audio_cfg1 register"]
    #[inline(always)]
    pub const fn audio_cfg1(&self) -> &AudioCfg1 {
        &self.audio_cfg1
    }
    #[doc = "0x390 - eth_cfg0 register"]
    #[inline(always)]
    pub const fn eth_cfg0(&self) -> &EthCfg0 {
        &self.eth_cfg0
    }
    #[doc = "0x420 - cam_cfg0 register"]
    #[inline(always)]
    pub const fn cam_cfg0(&self) -> &CamCfg0 {
        &self.cam_cfg0
    }
    #[doc = "0x430 - sdh_cfg0 register"]
    #[inline(always)]
    pub const fn sdh_cfg0(&self) -> &SdhCfg0 {
        &self.sdh_cfg0
    }
    #[doc = "0x440 - sdio_cfg0 register"]
    #[inline(always)]
    pub const fn sdio_cfg0(&self) -> &SdioCfg0 {
        &self.sdio_cfg0
    }
    #[doc = "0x490 - tzc_cfg0 register"]
    #[inline(always)]
    pub const fn tzc_cfg0(&self) -> &TzcCfg0 {
        &self.tzc_cfg0
    }
    #[doc = "0x510 - glb_parm_cfg0 register"]
    #[inline(always)]
    pub const fn glb_parm_cfg0(&self) -> &GlbParmCfg0 {
        &self.glb_parm_cfg0
    }
    #[doc = "0x520 - debug_cfg0 register"]
    #[inline(always)]
    pub const fn debug_cfg0(&self) -> &DebugCfg0 {
        &self.debug_cfg0
    }
    #[doc = "0x524 - debug_cfg1 register"]
    #[inline(always)]
    pub const fn debug_cfg1(&self) -> &DebugCfg1 {
        &self.debug_cfg1
    }
    #[doc = "0x530 - reset_sts0 register"]
    #[inline(always)]
    pub const fn reset_sts0(&self) -> &ResetSts0 {
        &self.reset_sts0
    }
    #[doc = "0x540 - swrst_s1_ext + swrst_s3 + swrst_s2"]
    #[inline(always)]
    pub const fn swrst_cfg0(&self) -> &SwrstCfg0 {
        &self.swrst_cfg0
    }
    #[doc = "0x544 - swrst_s1"]
    #[inline(always)]
    pub const fn swrst_cfg1(&self) -> &SwrstCfg1 {
        &self.swrst_cfg1
    }
    #[doc = "0x548 - swrst_cfg2 register"]
    #[inline(always)]
    pub const fn swrst_cfg2(&self) -> &SwrstCfg2 {
        &self.swrst_cfg2
    }
    #[doc = "0x54c - Disable hreset"]
    #[inline(always)]
    pub const fn swrst_cfg3(&self) -> &SwrstCfg3 {
        &self.swrst_cfg3
    }
    #[doc = "0x580 - cgen_m"]
    #[inline(always)]
    pub const fn cgen_cfg0(&self) -> &CgenCfg0 {
        &self.cgen_cfg0
    }
    #[doc = "0x584 - cgen_s1a + cgen_s1"]
    #[inline(always)]
    pub const fn cgen_cfg1(&self) -> &CgenCfg1 {
        &self.cgen_cfg1
    }
    #[doc = "0x588 - cgen_s1_ext + cgen_s3"]
    #[inline(always)]
    pub const fn cgen_cfg2(&self) -> &CgenCfg2 {
        &self.cgen_cfg2
    }
    #[doc = "0x58c - cgen_cfg3 register"]
    #[inline(always)]
    pub const fn cgen_cfg3(&self) -> &CgenCfg3 {
        &self.cgen_cfg3
    }
    #[doc = "0x5c0 - hw_rsv0 register"]
    #[inline(always)]
    pub const fn hw_rsv0(&self) -> &HwRsv0 {
        &self.hw_rsv0
    }
    #[doc = "0x5c4 - hw_rsv1 register"]
    #[inline(always)]
    pub const fn hw_rsv1(&self) -> &HwRsv1 {
        &self.hw_rsv1
    }
    #[doc = "0x5c8 - hw_rsv2 register"]
    #[inline(always)]
    pub const fn hw_rsv2(&self) -> &HwRsv2 {
        &self.hw_rsv2
    }
    #[doc = "0x5cc - hw_rsv3 register"]
    #[inline(always)]
    pub const fn hw_rsv3(&self) -> &HwRsv3 {
        &self.hw_rsv3
    }
    #[doc = "0x600 - reg_sram_ret"]
    #[inline(always)]
    pub const fn sram_cfg0(&self) -> &SramCfg0 {
        &self.sram_cfg0
    }
    #[doc = "0x604 - reg_sram_slp"]
    #[inline(always)]
    pub const fn sram_cfg1(&self) -> &SramCfg1 {
        &self.sram_cfg1
    }
    #[doc = "0x608 - reg_sram_parm"]
    #[inline(always)]
    pub const fn sram_cfg2(&self) -> &SramCfg2 {
        &self.sram_cfg2
    }
    #[doc = "0x60c - sram_cfg3 register"]
    #[inline(always)]
    pub const fn sram_cfg3(&self) -> &SramCfg3 {
        &self.sram_cfg3
    }
    #[doc = "0x610 - reg_sram_parm2"]
    #[inline(always)]
    pub const fn sram_cfg4(&self) -> &SramCfg4 {
        &self.sram_cfg4
    }
    #[doc = "0x620 - psram_cfg0 register"]
    #[inline(always)]
    pub const fn psram_cfg0(&self) -> &PsramCfg0 {
        &self.psram_cfg0
    }
    #[doc = "0x6f0 - proc_mon register"]
    #[inline(always)]
    pub const fn proc_mon(&self) -> &ProcMon {
        &self.proc_mon
    }
    #[doc = "0x700 - dll_cfg0 register"]
    #[inline(always)]
    pub const fn dll_cfg0(&self) -> &DllCfg0 {
        &self.dll_cfg0
    }
    #[doc = "0x810 - wifi_pll_cfg0 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg0(&self) -> &WifiPllCfg0 {
        &self.wifi_pll_cfg0
    }
    #[doc = "0x814 - wifi_pll_cfg1 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg1(&self) -> &WifiPllCfg1 {
        &self.wifi_pll_cfg1
    }
    #[doc = "0x818 - wifi_pll_cfg2 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg2(&self) -> &WifiPllCfg2 {
        &self.wifi_pll_cfg2
    }
    #[doc = "0x81c - wifi_pll_cfg3 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg3(&self) -> &WifiPllCfg3 {
        &self.wifi_pll_cfg3
    }
    #[doc = "0x820 - wifi_pll_cfg4 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg4(&self) -> &WifiPllCfg4 {
        &self.wifi_pll_cfg4
    }
    #[doc = "0x824 - wifi_pll_cfg5 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg5(&self) -> &WifiPllCfg5 {
        &self.wifi_pll_cfg5
    }
    #[doc = "0x828 - wifi_pll_cfg6 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg6(&self) -> &WifiPllCfg6 {
        &self.wifi_pll_cfg6
    }
    #[doc = "0x82c - wifi_pll_cfg7 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg7(&self) -> &WifiPllCfg7 {
        &self.wifi_pll_cfg7
    }
    #[doc = "0x830 - wifi_pll_cfg8 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg8(&self) -> &WifiPllCfg8 {
        &self.wifi_pll_cfg8
    }
    #[doc = "0x834 - wifi_pll_cfg9 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg9(&self) -> &WifiPllCfg9 {
        &self.wifi_pll_cfg9
    }
    #[doc = "0x838 - wifi_pll_cfg10 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg10(&self) -> &WifiPllCfg10 {
        &self.wifi_pll_cfg10
    }
    #[doc = "0x83c - wifi_pll_cfg11 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg11(&self) -> &WifiPllCfg11 {
        &self.wifi_pll_cfg11
    }
    #[doc = "0x840 - wifi_pll_cfg12 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg12(&self) -> &WifiPllCfg12 {
        &self.wifi_pll_cfg12
    }
    #[doc = "0x844 - wifi_pll_cfg13 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg13(&self) -> &WifiPllCfg13 {
        &self.wifi_pll_cfg13
    }
    #[doc = "0x848 - wifi_pll_cfg14 register"]
    #[inline(always)]
    pub const fn wifi_pll_cfg14(&self) -> &WifiPllCfg14 {
        &self.wifi_pll_cfg14
    }
    #[doc = "0x884 - ldo18io register"]
    #[inline(always)]
    pub const fn ldo18io(&self) -> &Ldo18io {
        &self.ldo18io
    }
    #[doc = "0x8a4 - gauge register"]
    #[inline(always)]
    pub const fn gauge(&self) -> &Gauge {
        &self.gauge
    }
    #[doc = "0x8c4 - gpio_cfg0 register"]
    #[inline(always)]
    pub const fn gpio_cfg0(&self) -> &GpioCfg0 {
        &self.gpio_cfg0
    }
    #[doc = "0x8c8 - gpio_cfg1 register"]
    #[inline(always)]
    pub const fn gpio_cfg1(&self) -> &GpioCfg1 {
        &self.gpio_cfg1
    }
    #[doc = "0x8cc - gpio_cfg2 register"]
    #[inline(always)]
    pub const fn gpio_cfg2(&self) -> &GpioCfg2 {
        &self.gpio_cfg2
    }
    #[doc = "0x8d0 - gpio_cfg3 register"]
    #[inline(always)]
    pub const fn gpio_cfg3(&self) -> &GpioCfg3 {
        &self.gpio_cfg3
    }
    #[doc = "0x8d4 - gpio_cfg4 register"]
    #[inline(always)]
    pub const fn gpio_cfg4(&self) -> &GpioCfg4 {
        &self.gpio_cfg4
    }
    #[doc = "0x8d8 - gpio_cfg5 register"]
    #[inline(always)]
    pub const fn gpio_cfg5(&self) -> &GpioCfg5 {
        &self.gpio_cfg5
    }
    #[doc = "0x8dc - gpio_cfg6 register"]
    #[inline(always)]
    pub const fn gpio_cfg6(&self) -> &GpioCfg6 {
        &self.gpio_cfg6
    }
    #[doc = "0x8e0 - gpio_cfg7 register"]
    #[inline(always)]
    pub const fn gpio_cfg7(&self) -> &GpioCfg7 {
        &self.gpio_cfg7
    }
    #[doc = "0x8e4 - gpio_cfg8 register"]
    #[inline(always)]
    pub const fn gpio_cfg8(&self) -> &GpioCfg8 {
        &self.gpio_cfg8
    }
    #[doc = "0x8e8 - gpio_cfg9 register"]
    #[inline(always)]
    pub const fn gpio_cfg9(&self) -> &GpioCfg9 {
        &self.gpio_cfg9
    }
    #[doc = "0x8ec - gpio_cfg10 register"]
    #[inline(always)]
    pub const fn gpio_cfg10(&self) -> &GpioCfg10 {
        &self.gpio_cfg10
    }
    #[doc = "0x8f0 - gpio_cfg11 register"]
    #[inline(always)]
    pub const fn gpio_cfg11(&self) -> &GpioCfg11 {
        &self.gpio_cfg11
    }
    #[doc = "0x8f4 - gpio_cfg12 register"]
    #[inline(always)]
    pub const fn gpio_cfg12(&self) -> &GpioCfg12 {
        &self.gpio_cfg12
    }
    #[doc = "0x8f8 - gpio_cfg13 register"]
    #[inline(always)]
    pub const fn gpio_cfg13(&self) -> &GpioCfg13 {
        &self.gpio_cfg13
    }
    #[doc = "0x8fc - gpio_cfg14 register"]
    #[inline(always)]
    pub const fn gpio_cfg14(&self) -> &GpioCfg14 {
        &self.gpio_cfg14
    }
    #[doc = "0x900 - gpio_cfg15 register"]
    #[inline(always)]
    pub const fn gpio_cfg15(&self) -> &GpioCfg15 {
        &self.gpio_cfg15
    }
    #[doc = "0x904 - gpio_cfg16 register"]
    #[inline(always)]
    pub const fn gpio_cfg16(&self) -> &GpioCfg16 {
        &self.gpio_cfg16
    }
    #[doc = "0x908 - gpio_cfg17 register"]
    #[inline(always)]
    pub const fn gpio_cfg17(&self) -> &GpioCfg17 {
        &self.gpio_cfg17
    }
    #[doc = "0x90c - gpio_cfg18 register"]
    #[inline(always)]
    pub const fn gpio_cfg18(&self) -> &GpioCfg18 {
        &self.gpio_cfg18
    }
    #[doc = "0x910 - gpio_cfg19 register"]
    #[inline(always)]
    pub const fn gpio_cfg19(&self) -> &GpioCfg19 {
        &self.gpio_cfg19
    }
    #[doc = "0x914 - gpio_cfg20 register"]
    #[inline(always)]
    pub const fn gpio_cfg20(&self) -> &GpioCfg20 {
        &self.gpio_cfg20
    }
    #[doc = "0x918 - gpio_cfg21 register"]
    #[inline(always)]
    pub const fn gpio_cfg21(&self) -> &GpioCfg21 {
        &self.gpio_cfg21
    }
    #[doc = "0x91c - gpio_cfg22 register"]
    #[inline(always)]
    pub const fn gpio_cfg22(&self) -> &GpioCfg22 {
        &self.gpio_cfg22
    }
    #[doc = "0x920 - gpio_cfg23 register"]
    #[inline(always)]
    pub const fn gpio_cfg23(&self) -> &GpioCfg23 {
        &self.gpio_cfg23
    }
    #[doc = "0x924 - gpio_cfg24 register"]
    #[inline(always)]
    pub const fn gpio_cfg24(&self) -> &GpioCfg24 {
        &self.gpio_cfg24
    }
    #[doc = "0x928 - gpio_cfg25 register"]
    #[inline(always)]
    pub const fn gpio_cfg25(&self) -> &GpioCfg25 {
        &self.gpio_cfg25
    }
    #[doc = "0x92c - gpio_cfg26 register"]
    #[inline(always)]
    pub const fn gpio_cfg26(&self) -> &GpioCfg26 {
        &self.gpio_cfg26
    }
    #[doc = "0x930 - gpio_cfg27 register"]
    #[inline(always)]
    pub const fn gpio_cfg27(&self) -> &GpioCfg27 {
        &self.gpio_cfg27
    }
    #[doc = "0x934 - gpio_cfg28 register"]
    #[inline(always)]
    pub const fn gpio_cfg28(&self) -> &GpioCfg28 {
        &self.gpio_cfg28
    }
    #[doc = "0x938 - gpio_cfg29 register"]
    #[inline(always)]
    pub const fn gpio_cfg29(&self) -> &GpioCfg29 {
        &self.gpio_cfg29
    }
    #[doc = "0x93c - gpio_cfg30 register"]
    #[inline(always)]
    pub const fn gpio_cfg30(&self) -> &GpioCfg30 {
        &self.gpio_cfg30
    }
    #[doc = "0x940 - gpio_cfg31 register"]
    #[inline(always)]
    pub const fn gpio_cfg31(&self) -> &GpioCfg31 {
        &self.gpio_cfg31
    }
    #[doc = "0x944 - gpio_cfg32 register"]
    #[inline(always)]
    pub const fn gpio_cfg32(&self) -> &GpioCfg32 {
        &self.gpio_cfg32
    }
    #[doc = "0x948 - gpio_cfg33 register"]
    #[inline(always)]
    pub const fn gpio_cfg33(&self) -> &GpioCfg33 {
        &self.gpio_cfg33
    }
    #[doc = "0x94c - gpio_cfg34 register"]
    #[inline(always)]
    pub const fn gpio_cfg34(&self) -> &GpioCfg34 {
        &self.gpio_cfg34
    }
    #[doc = "0x950 - gpio_cfg35 register"]
    #[inline(always)]
    pub const fn gpio_cfg35(&self) -> &GpioCfg35 {
        &self.gpio_cfg35
    }
    #[doc = "0x954 - gpio_cfg36 register"]
    #[inline(always)]
    pub const fn gpio_cfg36(&self) -> &GpioCfg36 {
        &self.gpio_cfg36
    }
    #[doc = "0x958 - gpio_cfg37 register"]
    #[inline(always)]
    pub const fn gpio_cfg37(&self) -> &GpioCfg37 {
        &self.gpio_cfg37
    }
    #[doc = "0x95c - gpio_cfg38 register"]
    #[inline(always)]
    pub const fn gpio_cfg38(&self) -> &GpioCfg38 {
        &self.gpio_cfg38
    }
    #[doc = "0x960 - gpio_cfg39 register"]
    #[inline(always)]
    pub const fn gpio_cfg39(&self) -> &GpioCfg39 {
        &self.gpio_cfg39
    }
    #[doc = "0x964 - gpio_cfg40 register"]
    #[inline(always)]
    pub const fn gpio_cfg40(&self) -> &GpioCfg40 {
        &self.gpio_cfg40
    }
    #[doc = "0x968 - gpio_cfg41 register"]
    #[inline(always)]
    pub const fn gpio_cfg41(&self) -> &GpioCfg41 {
        &self.gpio_cfg41
    }
    #[doc = "0x96c - gpio_cfg42 register"]
    #[inline(always)]
    pub const fn gpio_cfg42(&self) -> &GpioCfg42 {
        &self.gpio_cfg42
    }
    #[doc = "0x970 - gpio_cfg43 register"]
    #[inline(always)]
    pub const fn gpio_cfg43(&self) -> &GpioCfg43 {
        &self.gpio_cfg43
    }
    #[doc = "0x974 - gpio_cfg44 register"]
    #[inline(always)]
    pub const fn gpio_cfg44(&self) -> &GpioCfg44 {
        &self.gpio_cfg44
    }
    #[doc = "0x978 - gpio_cfg45 register"]
    #[inline(always)]
    pub const fn gpio_cfg45(&self) -> &GpioCfg45 {
        &self.gpio_cfg45
    }
    #[doc = "0x97c - gpio_cfg46 register"]
    #[inline(always)]
    pub const fn gpio_cfg46(&self) -> &GpioCfg46 {
        &self.gpio_cfg46
    }
    #[doc = "0x980 - gpio_cfg47 register"]
    #[inline(always)]
    pub const fn gpio_cfg47(&self) -> &GpioCfg47 {
        &self.gpio_cfg47
    }
    #[doc = "0x984 - gpio_cfg48 register"]
    #[inline(always)]
    pub const fn gpio_cfg48(&self) -> &GpioCfg48 {
        &self.gpio_cfg48
    }
    #[doc = "0x988 - gpio_cfg49 register"]
    #[inline(always)]
    pub const fn gpio_cfg49(&self) -> &GpioCfg49 {
        &self.gpio_cfg49
    }
    #[doc = "0x98c - gpio_cfg50 register"]
    #[inline(always)]
    pub const fn gpio_cfg50(&self) -> &GpioCfg50 {
        &self.gpio_cfg50
    }
    #[doc = "0x990 - gpio_cfg51 register"]
    #[inline(always)]
    pub const fn gpio_cfg51(&self) -> &GpioCfg51 {
        &self.gpio_cfg51
    }
    #[doc = "0x994 - gpio_cfg52 register"]
    #[inline(always)]
    pub const fn gpio_cfg52(&self) -> &GpioCfg52 {
        &self.gpio_cfg52
    }
    #[doc = "0x998 - gpio_cfg53 register"]
    #[inline(always)]
    pub const fn gpio_cfg53(&self) -> &GpioCfg53 {
        &self.gpio_cfg53
    }
    #[doc = "0x99c - gpio_cfg54 register"]
    #[inline(always)]
    pub const fn gpio_cfg54(&self) -> &GpioCfg54 {
        &self.gpio_cfg54
    }
    #[doc = "0x9a0 - gpio_cfg55 register"]
    #[inline(always)]
    pub const fn gpio_cfg55(&self) -> &GpioCfg55 {
        &self.gpio_cfg55
    }
    #[doc = "0x9a4 - gpio_cfg56 register"]
    #[inline(always)]
    pub const fn gpio_cfg56(&self) -> &GpioCfg56 {
        &self.gpio_cfg56
    }
    #[doc = "0x9a8 - gpio_cfg57 register"]
    #[inline(always)]
    pub const fn gpio_cfg57(&self) -> &GpioCfg57 {
        &self.gpio_cfg57
    }
    #[doc = "0x9ac - gpio_cfg58 register"]
    #[inline(always)]
    pub const fn gpio_cfg58(&self) -> &GpioCfg58 {
        &self.gpio_cfg58
    }
    #[doc = "0x9b0 - gpio_cfg59 register"]
    #[inline(always)]
    pub const fn gpio_cfg59(&self) -> &GpioCfg59 {
        &self.gpio_cfg59
    }
    #[doc = "0x9b4 - gpio_cfg60 register"]
    #[inline(always)]
    pub const fn gpio_cfg60(&self) -> &GpioCfg60 {
        &self.gpio_cfg60
    }
    #[doc = "0x9b8 - gpio_cfg61 register"]
    #[inline(always)]
    pub const fn gpio_cfg61(&self) -> &GpioCfg61 {
        &self.gpio_cfg61
    }
    #[doc = "0x9bc - gpio_cfg62 register"]
    #[inline(always)]
    pub const fn gpio_cfg62(&self) -> &GpioCfg62 {
        &self.gpio_cfg62
    }
    #[doc = "0x9c0 - gpio_cfg63 register"]
    #[inline(always)]
    pub const fn gpio_cfg63(&self) -> &GpioCfg63 {
        &self.gpio_cfg63
    }
    #[doc = "0xac4 - gpio_cfg128 register"]
    #[inline(always)]
    pub const fn gpio_cfg128(&self) -> &GpioCfg128 {
        &self.gpio_cfg128
    }
    #[doc = "0xac8 - gpio_cfg129 register"]
    #[inline(always)]
    pub const fn gpio_cfg129(&self) -> &GpioCfg129 {
        &self.gpio_cfg129
    }
    #[doc = "0xae4 - gpio_cfg136 register"]
    #[inline(always)]
    pub const fn gpio_cfg136(&self) -> &GpioCfg136 {
        &self.gpio_cfg136
    }
    #[doc = "0xae8 - gpio_cfg137 register"]
    #[inline(always)]
    pub const fn gpio_cfg137(&self) -> &GpioCfg137 {
        &self.gpio_cfg137
    }
    #[doc = "0xaec - gpio_cfg138 register"]
    #[inline(always)]
    pub const fn gpio_cfg138(&self) -> &GpioCfg138 {
        &self.gpio_cfg138
    }
    #[doc = "0xaf0 - gpio_cfg139 register"]
    #[inline(always)]
    pub const fn gpio_cfg139(&self) -> &GpioCfg139 {
        &self.gpio_cfg139
    }
    #[doc = "0xaf4 - gpio_cfg140 register"]
    #[inline(always)]
    pub const fn gpio_cfg140(&self) -> &GpioCfg140 {
        &self.gpio_cfg140
    }
    #[doc = "0xaf8 - gpio_cfg141 register"]
    #[inline(always)]
    pub const fn gpio_cfg141(&self) -> &GpioCfg141 {
        &self.gpio_cfg141
    }
    #[doc = "0xafc - gpio_cfg142 register"]
    #[inline(always)]
    pub const fn gpio_cfg142(&self) -> &GpioCfg142 {
        &self.gpio_cfg142
    }
    #[doc = "0xb00 - gpio_cfg143 register"]
    #[inline(always)]
    pub const fn gpio_cfg143(&self) -> &GpioCfg143 {
        &self.gpio_cfg143
    }
    #[doc = "0xb04 - gpio_cfg144 register"]
    #[inline(always)]
    pub const fn gpio_cfg144(&self) -> &GpioCfg144 {
        &self.gpio_cfg144
    }
}
#[doc = "soc_info0 (rw) register accessor: soc_info0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`soc_info0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`soc_info0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@soc_info0`] module"]
#[doc(alias = "soc_info0")]
pub type SocInfo0 = crate::Reg<soc_info0::SocInfo0Spec>;
#[doc = "soc_info0 register"]
pub mod soc_info0;
#[doc = "core_cfg16 (rw) register accessor: core_cfg16 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg16`] module"]
#[doc(alias = "core_cfg16")]
pub type CoreCfg16 = crate::Reg<core_cfg16::CoreCfg16Spec>;
#[doc = "core_cfg16 register"]
pub mod core_cfg16;
#[doc = "core_cfg17 (rw) register accessor: core_cfg17 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg17`] module"]
#[doc(alias = "core_cfg17")]
pub type CoreCfg17 = crate::Reg<core_cfg17::CoreCfg17Spec>;
#[doc = "core_cfg17 register"]
pub mod core_cfg17;
#[doc = "core_cfg18 (rw) register accessor: core_cfg18 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg18`] module"]
#[doc(alias = "core_cfg18")]
pub type CoreCfg18 = crate::Reg<core_cfg18::CoreCfg18Spec>;
#[doc = "core_cfg18 register"]
pub mod core_cfg18;
#[doc = "core_cfg19 (rw) register accessor: core_cfg19 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg19`] module"]
#[doc(alias = "core_cfg19")]
pub type CoreCfg19 = crate::Reg<core_cfg19::CoreCfg19Spec>;
#[doc = "core_cfg19 register"]
pub mod core_cfg19;
#[doc = "core_cfg20 (rw) register accessor: core_cfg20 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg20::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg20::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg20`] module"]
#[doc(alias = "core_cfg20")]
pub type CoreCfg20 = crate::Reg<core_cfg20::CoreCfg20Spec>;
#[doc = "core_cfg20 register"]
pub mod core_cfg20;
#[doc = "core_cfg21 (rw) register accessor: core_cfg21 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg21::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg21::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_cfg21`] module"]
#[doc(alias = "core_cfg21")]
pub type CoreCfg21 = crate::Reg<core_cfg21::CoreCfg21Spec>;
#[doc = "core_cfg21 register"]
pub mod core_cfg21;
#[doc = "sys_cfg0 (rw) register accessor: sys_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sys_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sys_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sys_cfg0`] module"]
#[doc(alias = "sys_cfg0")]
pub type SysCfg0 = crate::Reg<sys_cfg0::SysCfg0Spec>;
#[doc = "sys_cfg0 register"]
pub mod sys_cfg0;
#[doc = "sys_cfg1 (rw) register accessor: sys_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sys_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sys_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sys_cfg1`] module"]
#[doc(alias = "sys_cfg1")]
pub type SysCfg1 = crate::Reg<sys_cfg1::SysCfg1Spec>;
#[doc = "sys_cfg1 register"]
pub mod sys_cfg1;
#[doc = "bus_cfg0 (rw) register accessor: bus_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bus_cfg0`] module"]
#[doc(alias = "bus_cfg0")]
pub type BusCfg0 = crate::Reg<bus_cfg0::BusCfg0Spec>;
#[doc = "bus_cfg0 register"]
pub mod bus_cfg0;
#[doc = "rtc_cfg0 (rw) register accessor: rtc_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_cfg0`] module"]
#[doc(alias = "rtc_cfg0")]
pub type RtcCfg0 = crate::Reg<rtc_cfg0::RtcCfg0Spec>;
#[doc = "rtc_cfg0 register"]
pub mod rtc_cfg0;
#[doc = "adc_cfg0 (rw) register accessor: adc_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`adc_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adc_cfg0`] module"]
#[doc(alias = "adc_cfg0")]
pub type AdcCfg0 = crate::Reg<adc_cfg0::AdcCfg0Spec>;
#[doc = "adc_cfg0 register"]
pub mod adc_cfg0;
#[doc = "dac_cfg0 (rw) register accessor: dac_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dac_cfg0`] module"]
#[doc(alias = "dac_cfg0")]
pub type DacCfg0 = crate::Reg<dac_cfg0::DacCfg0Spec>;
#[doc = "dac_cfg0 register"]
pub mod dac_cfg0;
#[doc = "dac_cfg1 (rw) register accessor: dac_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dac_cfg1`] module"]
#[doc(alias = "dac_cfg1")]
pub type DacCfg1 = crate::Reg<dac_cfg1::DacCfg1Spec>;
#[doc = "dac_cfg1 register"]
pub mod dac_cfg1;
#[doc = "dac_cfg2 (rw) register accessor: dac_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dac_cfg2`] module"]
#[doc(alias = "dac_cfg2")]
pub type DacCfg2 = crate::Reg<dac_cfg2::DacCfg2Spec>;
#[doc = "dac_cfg2 register"]
pub mod dac_cfg2;
#[doc = "dac_cfg3 (rw) register accessor: dac_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dac_cfg3`] module"]
#[doc(alias = "dac_cfg3")]
pub type DacCfg3 = crate::Reg<dac_cfg3::DacCfg3Spec>;
#[doc = "dac_cfg3 register"]
pub mod dac_cfg3;
#[doc = "dma_cfg0 (rw) register accessor: dma_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_cfg0`] module"]
#[doc(alias = "dma_cfg0")]
pub type DmaCfg0 = crate::Reg<dma_cfg0::DmaCfg0Spec>;
#[doc = "dma_cfg0 register"]
pub mod dma_cfg0;
#[doc = "dma_cfg1 (rw) register accessor: dma_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_cfg1`] module"]
#[doc(alias = "dma_cfg1")]
pub type DmaCfg1 = crate::Reg<dma_cfg1::DmaCfg1Spec>;
#[doc = "dma_cfg1 register"]
pub mod dma_cfg1;
#[doc = "dma_cfg2 (rw) register accessor: dma_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_cfg2`] module"]
#[doc(alias = "dma_cfg2")]
pub type DmaCfg2 = crate::Reg<dma_cfg2::DmaCfg2Spec>;
#[doc = "dma_cfg2 register"]
pub mod dma_cfg2;
#[doc = "ir_cfg0 (rw) register accessor: ir_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_cfg0`] module"]
#[doc(alias = "ir_cfg0")]
pub type IrCfg0 = crate::Reg<ir_cfg0::IrCfg0Spec>;
#[doc = "ir_cfg0 register"]
pub mod ir_cfg0;
#[doc = "ir_cfg1 (rw) register accessor: ir_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_cfg1`] module"]
#[doc(alias = "ir_cfg1")]
pub type IrCfg1 = crate::Reg<ir_cfg1::IrCfg1Spec>;
#[doc = "ir_cfg1 register"]
pub mod ir_cfg1;
#[doc = "uart_cfg0 (rw) register accessor: uart_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uart_cfg0`] module"]
#[doc(alias = "uart_cfg0")]
pub type UartCfg0 = crate::Reg<uart_cfg0::UartCfg0Spec>;
#[doc = "uart_cfg0 register"]
pub mod uart_cfg0;
#[doc = "uart_cfg1 (rw) register accessor: uart_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uart_cfg1`] module"]
#[doc(alias = "uart_cfg1")]
pub type UartCfg1 = crate::Reg<uart_cfg1::UartCfg1Spec>;
#[doc = "uart_cfg1 register"]
pub mod uart_cfg1;
#[doc = "uart_cfg2 (rw) register accessor: uart_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uart_cfg2`] module"]
#[doc(alias = "uart_cfg2")]
pub type UartCfg2 = crate::Reg<uart_cfg2::UartCfg2Spec>;
#[doc = "uart_cfg2 register"]
pub mod uart_cfg2;
#[doc = "sf_cfg0 (rw) register accessor: sf_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sf_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sf_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sf_cfg0`] module"]
#[doc(alias = "sf_cfg0")]
pub type SfCfg0 = crate::Reg<sf_cfg0::SfCfg0Spec>;
#[doc = "sf_cfg0 register"]
pub mod sf_cfg0;
#[doc = "i2c_cfg0 (rw) register accessor: i2c_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2c_cfg0`] module"]
#[doc(alias = "i2c_cfg0")]
pub type I2cCfg0 = crate::Reg<i2c_cfg0::I2cCfg0Spec>;
#[doc = "i2c_cfg0 register"]
pub mod i2c_cfg0;
#[doc = "i2s_cfg0 (rw) register accessor: i2s_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2s_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2s_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2s_cfg0`] module"]
#[doc(alias = "i2s_cfg0")]
pub type I2sCfg0 = crate::Reg<i2s_cfg0::I2sCfg0Spec>;
#[doc = "i2s_cfg0 register"]
pub mod i2s_cfg0;
#[doc = "spi_cfg0 (rw) register accessor: spi_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_cfg0`] module"]
#[doc(alias = "spi_cfg0")]
pub type SpiCfg0 = crate::Reg<spi_cfg0::SpiCfg0Spec>;
#[doc = "spi_cfg0 register"]
pub mod spi_cfg0;
#[doc = "pwm_cfg0 (rw) register accessor: pwm_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_cfg0`] module"]
#[doc(alias = "pwm_cfg0")]
pub type PwmCfg0 = crate::Reg<pwm_cfg0::PwmCfg0Spec>;
#[doc = "pwm_cfg0 register"]
pub mod pwm_cfg0;
#[doc = "pdm_cfg0 (rw) register accessor: pdm_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pdm_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdm_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdm_cfg0`] module"]
#[doc(alias = "pdm_cfg0")]
pub type PdmCfg0 = crate::Reg<pdm_cfg0::PdmCfg0Spec>;
#[doc = "pdm_cfg0 register"]
pub mod pdm_cfg0;
#[doc = "dbi_cfg0 (rw) register accessor: dbi_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbi_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbi_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbi_cfg0`] module"]
#[doc(alias = "dbi_cfg0")]
pub type DbiCfg0 = crate::Reg<dbi_cfg0::DbiCfg0Spec>;
#[doc = "dbi_cfg0 register"]
pub mod dbi_cfg0;
#[doc = "dig_clk_cfg0 (rw) register accessor: dig_clk_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_clk_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_clk_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_clk_cfg0`] module"]
#[doc(alias = "dig_clk_cfg0")]
pub type DigClkCfg0 = crate::Reg<dig_clk_cfg0::DigClkCfg0Spec>;
#[doc = "dig_clk_cfg0 register"]
pub mod dig_clk_cfg0;
#[doc = "dig_clk_cfg1 (rw) register accessor: dig_clk_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_clk_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_clk_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_clk_cfg1`] module"]
#[doc(alias = "dig_clk_cfg1")]
pub type DigClkCfg1 = crate::Reg<dig_clk_cfg1::DigClkCfg1Spec>;
#[doc = "dig_clk_cfg1 register"]
pub mod dig_clk_cfg1;
#[doc = "dig_clk_cfg2 (rw) register accessor: dig_clk_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_clk_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_clk_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_clk_cfg2`] module"]
#[doc(alias = "dig_clk_cfg2")]
pub type DigClkCfg2 = crate::Reg<dig_clk_cfg2::DigClkCfg2Spec>;
#[doc = "dig_clk_cfg2 register"]
pub mod dig_clk_cfg2;
#[doc = "dig_clk_cfg3 (rw) register accessor: dig_clk_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_clk_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_clk_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_clk_cfg3`] module"]
#[doc(alias = "dig_clk_cfg3")]
pub type DigClkCfg3 = crate::Reg<dig_clk_cfg3::DigClkCfg3Spec>;
#[doc = "dig_clk_cfg3 register"]
pub mod dig_clk_cfg3;
#[doc = "rf_cfg0 (rw) register accessor: rf_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rf_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rf_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rf_cfg0`] module"]
#[doc(alias = "rf_cfg0")]
pub type RfCfg0 = crate::Reg<rf_cfg0::RfCfg0Spec>;
#[doc = "rf_cfg0 register"]
pub mod rf_cfg0;
#[doc = "dbg_cfg0 (rw) register accessor: dbg_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_cfg0`] module"]
#[doc(alias = "dbg_cfg0")]
pub type DbgCfg0 = crate::Reg<dbg_cfg0::DbgCfg0Spec>;
#[doc = "dbg_cfg0 register"]
pub mod dbg_cfg0;
#[doc = "dbg_cfg1 (rw) register accessor: dbg_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_cfg1`] module"]
#[doc(alias = "dbg_cfg1")]
pub type DbgCfg1 = crate::Reg<dbg_cfg1::DbgCfg1Spec>;
#[doc = "dbg_cfg1 register"]
pub mod dbg_cfg1;
#[doc = "dbg_cfg2 (rw) register accessor: dbg_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_cfg2`] module"]
#[doc(alias = "dbg_cfg2")]
pub type DbgCfg2 = crate::Reg<dbg_cfg2::DbgCfg2Spec>;
#[doc = "dbg_cfg2 register"]
pub mod dbg_cfg2;
#[doc = "dbg_cfg3 (rw) register accessor: dbg_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_cfg3`] module"]
#[doc(alias = "dbg_cfg3")]
pub type DbgCfg3 = crate::Reg<dbg_cfg3::DbgCfg3Spec>;
#[doc = "dbg_cfg3 register"]
pub mod dbg_cfg3;
#[doc = "dbg_cfg4 (rw) register accessor: dbg_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_cfg4`] module"]
#[doc(alias = "dbg_cfg4")]
pub type DbgCfg4 = crate::Reg<dbg_cfg4::DbgCfg4Spec>;
#[doc = "dbg_cfg4 register"]
pub mod dbg_cfg4;
#[doc = "mbist_cfg0 (rw) register accessor: mbist_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mbist_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mbist_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbist_cfg0`] module"]
#[doc(alias = "mbist_cfg0")]
pub type MbistCfg0 = crate::Reg<mbist_cfg0::MbistCfg0Spec>;
#[doc = "mbist_cfg0 register"]
pub mod mbist_cfg0;
#[doc = "mbist_cfg1 (rw) register accessor: mbist_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mbist_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mbist_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mbist_cfg1`] module"]
#[doc(alias = "mbist_cfg1")]
pub type MbistCfg1 = crate::Reg<mbist_cfg1::MbistCfg1Spec>;
#[doc = "mbist_cfg1 register"]
pub mod mbist_cfg1;
#[doc = "bmx_cfg0 (rw) register accessor: bmx_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg0`] module"]
#[doc(alias = "bmx_cfg0")]
pub type BmxCfg0 = crate::Reg<bmx_cfg0::BmxCfg0Spec>;
#[doc = "bmx_cfg0 register"]
pub mod bmx_cfg0;
#[doc = "bmx_cfg1 (rw) register accessor: bmx_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg1`] module"]
#[doc(alias = "bmx_cfg1")]
pub type BmxCfg1 = crate::Reg<bmx_cfg1::BmxCfg1Spec>;
#[doc = "bmx_cfg1 register"]
pub mod bmx_cfg1;
#[doc = "bmx_cfg2 (rw) register accessor: bmx_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg2`] module"]
#[doc(alias = "bmx_cfg2")]
pub type BmxCfg2 = crate::Reg<bmx_cfg2::BmxCfg2Spec>;
#[doc = "bmx_cfg2 register"]
pub mod bmx_cfg2;
#[doc = "bmx_cfg3 (rw) register accessor: bmx_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg3`] module"]
#[doc(alias = "bmx_cfg3")]
pub type BmxCfg3 = crate::Reg<bmx_cfg3::BmxCfg3Spec>;
#[doc = "bmx_cfg3 register"]
pub mod bmx_cfg3;
#[doc = "bmx_cfg4 (rw) register accessor: bmx_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg4`] module"]
#[doc(alias = "bmx_cfg4")]
pub type BmxCfg4 = crate::Reg<bmx_cfg4::BmxCfg4Spec>;
#[doc = "bmx_cfg4 register"]
pub mod bmx_cfg4;
#[doc = "bmx_cfg5 (rw) register accessor: bmx_cfg5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg5`] module"]
#[doc(alias = "bmx_cfg5")]
pub type BmxCfg5 = crate::Reg<bmx_cfg5::BmxCfg5Spec>;
#[doc = "bmx_cfg5 register"]
pub mod bmx_cfg5;
#[doc = "bmx_cfg6 (rw) register accessor: bmx_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bmx_cfg6`] module"]
#[doc(alias = "bmx_cfg6")]
pub type BmxCfg6 = crate::Reg<bmx_cfg6::BmxCfg6Spec>;
#[doc = "bmx_cfg6 register"]
pub mod bmx_cfg6;
#[doc = "audio_cfg0 (rw) register accessor: audio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_cfg0`] module"]
#[doc(alias = "audio_cfg0")]
pub type AudioCfg0 = crate::Reg<audio_cfg0::AudioCfg0Spec>;
#[doc = "audio_cfg0 register"]
pub mod audio_cfg0;
#[doc = "audio_cfg1 (rw) register accessor: audio_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_cfg1`] module"]
#[doc(alias = "audio_cfg1")]
pub type AudioCfg1 = crate::Reg<audio_cfg1::AudioCfg1Spec>;
#[doc = "audio_cfg1 register"]
pub mod audio_cfg1;
#[doc = "eth_cfg0 (rw) register accessor: eth_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`eth_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`eth_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@eth_cfg0`] module"]
#[doc(alias = "eth_cfg0")]
pub type EthCfg0 = crate::Reg<eth_cfg0::EthCfg0Spec>;
#[doc = "eth_cfg0 register"]
pub mod eth_cfg0;
#[doc = "cam_cfg0 (rw) register accessor: cam_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`cam_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cam_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cam_cfg0`] module"]
#[doc(alias = "cam_cfg0")]
pub type CamCfg0 = crate::Reg<cam_cfg0::CamCfg0Spec>;
#[doc = "cam_cfg0 register"]
pub mod cam_cfg0;
#[doc = "sdh_cfg0 (rw) register accessor: sdh_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdh_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdh_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sdh_cfg0`] module"]
#[doc(alias = "sdh_cfg0")]
pub type SdhCfg0 = crate::Reg<sdh_cfg0::SdhCfg0Spec>;
#[doc = "sdh_cfg0 register"]
pub mod sdh_cfg0;
#[doc = "sdio_cfg0 (rw) register accessor: sdio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sdio_cfg0`] module"]
#[doc(alias = "sdio_cfg0")]
pub type SdioCfg0 = crate::Reg<sdio_cfg0::SdioCfg0Spec>;
#[doc = "sdio_cfg0 register"]
pub mod sdio_cfg0;
#[doc = "tzc_cfg0 (rw) register accessor: tzc_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tzc_cfg0`] module"]
#[doc(alias = "tzc_cfg0")]
pub type TzcCfg0 = crate::Reg<tzc_cfg0::TzcCfg0Spec>;
#[doc = "tzc_cfg0 register"]
pub mod tzc_cfg0;
#[doc = "glb_parm_cfg0 (rw) register accessor: glb_parm_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`glb_parm_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`glb_parm_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@glb_parm_cfg0`] module"]
#[doc(alias = "glb_parm_cfg0")]
pub type GlbParmCfg0 = crate::Reg<glb_parm_cfg0::GlbParmCfg0Spec>;
#[doc = "glb_parm_cfg0 register"]
pub mod glb_parm_cfg0;
#[doc = "debug_cfg0 (rw) register accessor: debug_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@debug_cfg0`] module"]
#[doc(alias = "debug_cfg0")]
pub type DebugCfg0 = crate::Reg<debug_cfg0::DebugCfg0Spec>;
#[doc = "debug_cfg0 register"]
pub mod debug_cfg0;
#[doc = "debug_cfg1 (rw) register accessor: debug_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@debug_cfg1`] module"]
#[doc(alias = "debug_cfg1")]
pub type DebugCfg1 = crate::Reg<debug_cfg1::DebugCfg1Spec>;
#[doc = "debug_cfg1 register"]
pub mod debug_cfg1;
#[doc = "reset_sts0 (rw) register accessor: reset_sts0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`reset_sts0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reset_sts0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reset_sts0`] module"]
#[doc(alias = "reset_sts0")]
pub type ResetSts0 = crate::Reg<reset_sts0::ResetSts0Spec>;
#[doc = "reset_sts0 register"]
pub mod reset_sts0;
#[doc = "swrst_cfg0 (rw) register accessor: swrst_s1_ext + swrst_s3 + swrst_s2\n\nYou can [`read`](crate::Reg::read) this register and get [`swrst_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swrst_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swrst_cfg0`] module"]
#[doc(alias = "swrst_cfg0")]
pub type SwrstCfg0 = crate::Reg<swrst_cfg0::SwrstCfg0Spec>;
#[doc = "swrst_s1_ext + swrst_s3 + swrst_s2"]
pub mod swrst_cfg0;
#[doc = "swrst_cfg1 (rw) register accessor: swrst_s1\n\nYou can [`read`](crate::Reg::read) this register and get [`swrst_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swrst_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swrst_cfg1`] module"]
#[doc(alias = "swrst_cfg1")]
pub type SwrstCfg1 = crate::Reg<swrst_cfg1::SwrstCfg1Spec>;
#[doc = "swrst_s1"]
pub mod swrst_cfg1;
#[doc = "swrst_cfg2 (rw) register accessor: swrst_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`swrst_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swrst_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swrst_cfg2`] module"]
#[doc(alias = "swrst_cfg2")]
pub type SwrstCfg2 = crate::Reg<swrst_cfg2::SwrstCfg2Spec>;
#[doc = "swrst_cfg2 register"]
pub mod swrst_cfg2;
#[doc = "swrst_cfg3 (rw) register accessor: Disable hreset\n\nYou can [`read`](crate::Reg::read) this register and get [`swrst_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swrst_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swrst_cfg3`] module"]
#[doc(alias = "swrst_cfg3")]
pub type SwrstCfg3 = crate::Reg<swrst_cfg3::SwrstCfg3Spec>;
#[doc = "Disable hreset"]
pub mod swrst_cfg3;
#[doc = "cgen_cfg0 (rw) register accessor: cgen_m\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cgen_cfg0`] module"]
#[doc(alias = "cgen_cfg0")]
pub type CgenCfg0 = crate::Reg<cgen_cfg0::CgenCfg0Spec>;
#[doc = "cgen_m"]
pub mod cgen_cfg0;
#[doc = "cgen_cfg1 (rw) register accessor: cgen_s1a + cgen_s1\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cgen_cfg1`] module"]
#[doc(alias = "cgen_cfg1")]
pub type CgenCfg1 = crate::Reg<cgen_cfg1::CgenCfg1Spec>;
#[doc = "cgen_s1a + cgen_s1"]
pub mod cgen_cfg1;
#[doc = "cgen_cfg2 (rw) register accessor: cgen_s1_ext + cgen_s3\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cgen_cfg2`] module"]
#[doc(alias = "cgen_cfg2")]
pub type CgenCfg2 = crate::Reg<cgen_cfg2::CgenCfg2Spec>;
#[doc = "cgen_s1_ext + cgen_s3"]
pub mod cgen_cfg2;
#[doc = "cgen_cfg3 (rw) register accessor: cgen_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cgen_cfg3`] module"]
#[doc(alias = "cgen_cfg3")]
pub type CgenCfg3 = crate::Reg<cgen_cfg3::CgenCfg3Spec>;
#[doc = "cgen_cfg3 register"]
pub mod cgen_cfg3;
#[doc = "hw_rsv0 (rw) register accessor: hw_rsv0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hw_rsv0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hw_rsv0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hw_rsv0`] module"]
#[doc(alias = "hw_rsv0")]
pub type HwRsv0 = crate::Reg<hw_rsv0::HwRsv0Spec>;
#[doc = "hw_rsv0 register"]
pub mod hw_rsv0;
#[doc = "hw_rsv1 (rw) register accessor: hw_rsv1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hw_rsv1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hw_rsv1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hw_rsv1`] module"]
#[doc(alias = "hw_rsv1")]
pub type HwRsv1 = crate::Reg<hw_rsv1::HwRsv1Spec>;
#[doc = "hw_rsv1 register"]
pub mod hw_rsv1;
#[doc = "hw_rsv2 (rw) register accessor: hw_rsv2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hw_rsv2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hw_rsv2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hw_rsv2`] module"]
#[doc(alias = "hw_rsv2")]
pub type HwRsv2 = crate::Reg<hw_rsv2::HwRsv2Spec>;
#[doc = "hw_rsv2 register"]
pub mod hw_rsv2;
#[doc = "hw_rsv3 (rw) register accessor: hw_rsv3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hw_rsv3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hw_rsv3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hw_rsv3`] module"]
#[doc(alias = "hw_rsv3")]
pub type HwRsv3 = crate::Reg<hw_rsv3::HwRsv3Spec>;
#[doc = "hw_rsv3 register"]
pub mod hw_rsv3;
#[doc = "sram_cfg0 (rw) register accessor: reg_sram_ret\n\nYou can [`read`](crate::Reg::read) this register and get [`sram_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sram_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sram_cfg0`] module"]
#[doc(alias = "sram_cfg0")]
pub type SramCfg0 = crate::Reg<sram_cfg0::SramCfg0Spec>;
#[doc = "reg_sram_ret"]
pub mod sram_cfg0;
#[doc = "sram_cfg1 (rw) register accessor: reg_sram_slp\n\nYou can [`read`](crate::Reg::read) this register and get [`sram_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sram_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sram_cfg1`] module"]
#[doc(alias = "sram_cfg1")]
pub type SramCfg1 = crate::Reg<sram_cfg1::SramCfg1Spec>;
#[doc = "reg_sram_slp"]
pub mod sram_cfg1;
#[doc = "sram_cfg2 (rw) register accessor: reg_sram_parm\n\nYou can [`read`](crate::Reg::read) this register and get [`sram_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sram_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sram_cfg2`] module"]
#[doc(alias = "sram_cfg2")]
pub type SramCfg2 = crate::Reg<sram_cfg2::SramCfg2Spec>;
#[doc = "reg_sram_parm"]
pub mod sram_cfg2;
#[doc = "sram_cfg3 (rw) register accessor: sram_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sram_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sram_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sram_cfg3`] module"]
#[doc(alias = "sram_cfg3")]
pub type SramCfg3 = crate::Reg<sram_cfg3::SramCfg3Spec>;
#[doc = "sram_cfg3 register"]
pub mod sram_cfg3;
#[doc = "sram_cfg4 (rw) register accessor: reg_sram_parm2\n\nYou can [`read`](crate::Reg::read) this register and get [`sram_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sram_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sram_cfg4`] module"]
#[doc(alias = "sram_cfg4")]
pub type SramCfg4 = crate::Reg<sram_cfg4::SramCfg4Spec>;
#[doc = "reg_sram_parm2"]
pub mod sram_cfg4;
#[doc = "psram_cfg0 (rw) register accessor: psram_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`psram_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`psram_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@psram_cfg0`] module"]
#[doc(alias = "psram_cfg0")]
pub type PsramCfg0 = crate::Reg<psram_cfg0::PsramCfg0Spec>;
#[doc = "psram_cfg0 register"]
pub mod psram_cfg0;
#[doc = "proc_mon (rw) register accessor: proc_mon register\n\nYou can [`read`](crate::Reg::read) this register and get [`proc_mon::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`proc_mon::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@proc_mon`] module"]
#[doc(alias = "proc_mon")]
pub type ProcMon = crate::Reg<proc_mon::ProcMonSpec>;
#[doc = "proc_mon register"]
pub mod proc_mon;
#[doc = "dll_cfg0 (rw) register accessor: dll_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dll_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dll_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dll_cfg0`] module"]
#[doc(alias = "dll_cfg0")]
pub type DllCfg0 = crate::Reg<dll_cfg0::DllCfg0Spec>;
#[doc = "dll_cfg0 register"]
pub mod dll_cfg0;
#[doc = "wifi_pll_cfg0 (rw) register accessor: wifi_pll_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg0`] module"]
#[doc(alias = "wifi_pll_cfg0")]
pub type WifiPllCfg0 = crate::Reg<wifi_pll_cfg0::WifiPllCfg0Spec>;
#[doc = "wifi_pll_cfg0 register"]
pub mod wifi_pll_cfg0;
#[doc = "wifi_pll_cfg1 (rw) register accessor: wifi_pll_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg1`] module"]
#[doc(alias = "wifi_pll_cfg1")]
pub type WifiPllCfg1 = crate::Reg<wifi_pll_cfg1::WifiPllCfg1Spec>;
#[doc = "wifi_pll_cfg1 register"]
pub mod wifi_pll_cfg1;
#[doc = "wifi_pll_cfg2 (rw) register accessor: wifi_pll_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg2`] module"]
#[doc(alias = "wifi_pll_cfg2")]
pub type WifiPllCfg2 = crate::Reg<wifi_pll_cfg2::WifiPllCfg2Spec>;
#[doc = "wifi_pll_cfg2 register"]
pub mod wifi_pll_cfg2;
#[doc = "wifi_pll_cfg3 (rw) register accessor: wifi_pll_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg3`] module"]
#[doc(alias = "wifi_pll_cfg3")]
pub type WifiPllCfg3 = crate::Reg<wifi_pll_cfg3::WifiPllCfg3Spec>;
#[doc = "wifi_pll_cfg3 register"]
pub mod wifi_pll_cfg3;
#[doc = "wifi_pll_cfg4 (rw) register accessor: wifi_pll_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg4`] module"]
#[doc(alias = "wifi_pll_cfg4")]
pub type WifiPllCfg4 = crate::Reg<wifi_pll_cfg4::WifiPllCfg4Spec>;
#[doc = "wifi_pll_cfg4 register"]
pub mod wifi_pll_cfg4;
#[doc = "wifi_pll_cfg5 (rw) register accessor: wifi_pll_cfg5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg5`] module"]
#[doc(alias = "wifi_pll_cfg5")]
pub type WifiPllCfg5 = crate::Reg<wifi_pll_cfg5::WifiPllCfg5Spec>;
#[doc = "wifi_pll_cfg5 register"]
pub mod wifi_pll_cfg5;
#[doc = "wifi_pll_cfg6 (rw) register accessor: wifi_pll_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg6`] module"]
#[doc(alias = "wifi_pll_cfg6")]
pub type WifiPllCfg6 = crate::Reg<wifi_pll_cfg6::WifiPllCfg6Spec>;
#[doc = "wifi_pll_cfg6 register"]
pub mod wifi_pll_cfg6;
#[doc = "wifi_pll_cfg7 (rw) register accessor: wifi_pll_cfg7 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg7`] module"]
#[doc(alias = "wifi_pll_cfg7")]
pub type WifiPllCfg7 = crate::Reg<wifi_pll_cfg7::WifiPllCfg7Spec>;
#[doc = "wifi_pll_cfg7 register"]
pub mod wifi_pll_cfg7;
#[doc = "wifi_pll_cfg8 (rw) register accessor: wifi_pll_cfg8 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg8`] module"]
#[doc(alias = "wifi_pll_cfg8")]
pub type WifiPllCfg8 = crate::Reg<wifi_pll_cfg8::WifiPllCfg8Spec>;
#[doc = "wifi_pll_cfg8 register"]
pub mod wifi_pll_cfg8;
#[doc = "wifi_pll_cfg9 (rw) register accessor: wifi_pll_cfg9 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg9`] module"]
#[doc(alias = "wifi_pll_cfg9")]
pub type WifiPllCfg9 = crate::Reg<wifi_pll_cfg9::WifiPllCfg9Spec>;
#[doc = "wifi_pll_cfg9 register"]
pub mod wifi_pll_cfg9;
#[doc = "wifi_pll_cfg10 (rw) register accessor: wifi_pll_cfg10 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg10`] module"]
#[doc(alias = "wifi_pll_cfg10")]
pub type WifiPllCfg10 = crate::Reg<wifi_pll_cfg10::WifiPllCfg10Spec>;
#[doc = "wifi_pll_cfg10 register"]
pub mod wifi_pll_cfg10;
#[doc = "wifi_pll_cfg11 (rw) register accessor: wifi_pll_cfg11 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg11`] module"]
#[doc(alias = "wifi_pll_cfg11")]
pub type WifiPllCfg11 = crate::Reg<wifi_pll_cfg11::WifiPllCfg11Spec>;
#[doc = "wifi_pll_cfg11 register"]
pub mod wifi_pll_cfg11;
#[doc = "wifi_pll_cfg12 (rw) register accessor: wifi_pll_cfg12 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg12`] module"]
#[doc(alias = "wifi_pll_cfg12")]
pub type WifiPllCfg12 = crate::Reg<wifi_pll_cfg12::WifiPllCfg12Spec>;
#[doc = "wifi_pll_cfg12 register"]
pub mod wifi_pll_cfg12;
#[doc = "wifi_pll_cfg13 (rw) register accessor: wifi_pll_cfg13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg13`] module"]
#[doc(alias = "wifi_pll_cfg13")]
pub type WifiPllCfg13 = crate::Reg<wifi_pll_cfg13::WifiPllCfg13Spec>;
#[doc = "wifi_pll_cfg13 register"]
pub mod wifi_pll_cfg13;
#[doc = "wifi_pll_cfg14 (rw) register accessor: wifi_pll_cfg14 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_pll_cfg14`] module"]
#[doc(alias = "wifi_pll_cfg14")]
pub type WifiPllCfg14 = crate::Reg<wifi_pll_cfg14::WifiPllCfg14Spec>;
#[doc = "wifi_pll_cfg14 register"]
pub mod wifi_pll_cfg14;
#[doc = "ldo18io (rw) register accessor: ldo18io register\n\nYou can [`read`](crate::Reg::read) this register and get [`ldo18io::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ldo18io::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ldo18io`] module"]
#[doc(alias = "ldo18io")]
pub type Ldo18io = crate::Reg<ldo18io::Ldo18ioSpec>;
#[doc = "ldo18io register"]
pub mod ldo18io;
#[doc = "gauge (rw) register accessor: gauge register\n\nYou can [`read`](crate::Reg::read) this register and get [`gauge::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gauge::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gauge`] module"]
#[doc(alias = "gauge")]
pub type Gauge = crate::Reg<gauge::GaugeSpec>;
#[doc = "gauge register"]
pub mod gauge;
#[doc = "gpio_cfg0 (rw) register accessor: gpio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg0`] module"]
#[doc(alias = "gpio_cfg0")]
pub type GpioCfg0 = crate::Reg<gpio_cfg0::GpioCfg0Spec>;
#[doc = "gpio_cfg0 register"]
pub mod gpio_cfg0;
#[doc = "gpio_cfg1 (rw) register accessor: gpio_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg1`] module"]
#[doc(alias = "gpio_cfg1")]
pub type GpioCfg1 = crate::Reg<gpio_cfg1::GpioCfg1Spec>;
#[doc = "gpio_cfg1 register"]
pub mod gpio_cfg1;
#[doc = "gpio_cfg2 (rw) register accessor: gpio_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg2`] module"]
#[doc(alias = "gpio_cfg2")]
pub type GpioCfg2 = crate::Reg<gpio_cfg2::GpioCfg2Spec>;
#[doc = "gpio_cfg2 register"]
pub mod gpio_cfg2;
#[doc = "gpio_cfg3 (rw) register accessor: gpio_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg3`] module"]
#[doc(alias = "gpio_cfg3")]
pub type GpioCfg3 = crate::Reg<gpio_cfg3::GpioCfg3Spec>;
#[doc = "gpio_cfg3 register"]
pub mod gpio_cfg3;
#[doc = "gpio_cfg4 (rw) register accessor: gpio_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg4`] module"]
#[doc(alias = "gpio_cfg4")]
pub type GpioCfg4 = crate::Reg<gpio_cfg4::GpioCfg4Spec>;
#[doc = "gpio_cfg4 register"]
pub mod gpio_cfg4;
#[doc = "gpio_cfg5 (rw) register accessor: gpio_cfg5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg5`] module"]
#[doc(alias = "gpio_cfg5")]
pub type GpioCfg5 = crate::Reg<gpio_cfg5::GpioCfg5Spec>;
#[doc = "gpio_cfg5 register"]
pub mod gpio_cfg5;
#[doc = "gpio_cfg6 (rw) register accessor: gpio_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg6`] module"]
#[doc(alias = "gpio_cfg6")]
pub type GpioCfg6 = crate::Reg<gpio_cfg6::GpioCfg6Spec>;
#[doc = "gpio_cfg6 register"]
pub mod gpio_cfg6;
#[doc = "gpio_cfg7 (rw) register accessor: gpio_cfg7 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg7`] module"]
#[doc(alias = "gpio_cfg7")]
pub type GpioCfg7 = crate::Reg<gpio_cfg7::GpioCfg7Spec>;
#[doc = "gpio_cfg7 register"]
pub mod gpio_cfg7;
#[doc = "gpio_cfg8 (rw) register accessor: gpio_cfg8 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg8`] module"]
#[doc(alias = "gpio_cfg8")]
pub type GpioCfg8 = crate::Reg<gpio_cfg8::GpioCfg8Spec>;
#[doc = "gpio_cfg8 register"]
pub mod gpio_cfg8;
#[doc = "gpio_cfg9 (rw) register accessor: gpio_cfg9 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg9`] module"]
#[doc(alias = "gpio_cfg9")]
pub type GpioCfg9 = crate::Reg<gpio_cfg9::GpioCfg9Spec>;
#[doc = "gpio_cfg9 register"]
pub mod gpio_cfg9;
#[doc = "gpio_cfg10 (rw) register accessor: gpio_cfg10 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg10`] module"]
#[doc(alias = "gpio_cfg10")]
pub type GpioCfg10 = crate::Reg<gpio_cfg10::GpioCfg10Spec>;
#[doc = "gpio_cfg10 register"]
pub mod gpio_cfg10;
#[doc = "gpio_cfg11 (rw) register accessor: gpio_cfg11 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg11`] module"]
#[doc(alias = "gpio_cfg11")]
pub type GpioCfg11 = crate::Reg<gpio_cfg11::GpioCfg11Spec>;
#[doc = "gpio_cfg11 register"]
pub mod gpio_cfg11;
#[doc = "gpio_cfg12 (rw) register accessor: gpio_cfg12 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg12`] module"]
#[doc(alias = "gpio_cfg12")]
pub type GpioCfg12 = crate::Reg<gpio_cfg12::GpioCfg12Spec>;
#[doc = "gpio_cfg12 register"]
pub mod gpio_cfg12;
#[doc = "gpio_cfg13 (rw) register accessor: gpio_cfg13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg13`] module"]
#[doc(alias = "gpio_cfg13")]
pub type GpioCfg13 = crate::Reg<gpio_cfg13::GpioCfg13Spec>;
#[doc = "gpio_cfg13 register"]
pub mod gpio_cfg13;
#[doc = "gpio_cfg14 (rw) register accessor: gpio_cfg14 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg14`] module"]
#[doc(alias = "gpio_cfg14")]
pub type GpioCfg14 = crate::Reg<gpio_cfg14::GpioCfg14Spec>;
#[doc = "gpio_cfg14 register"]
pub mod gpio_cfg14;
#[doc = "gpio_cfg15 (rw) register accessor: gpio_cfg15 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg15`] module"]
#[doc(alias = "gpio_cfg15")]
pub type GpioCfg15 = crate::Reg<gpio_cfg15::GpioCfg15Spec>;
#[doc = "gpio_cfg15 register"]
pub mod gpio_cfg15;
#[doc = "gpio_cfg16 (rw) register accessor: gpio_cfg16 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg16`] module"]
#[doc(alias = "gpio_cfg16")]
pub type GpioCfg16 = crate::Reg<gpio_cfg16::GpioCfg16Spec>;
#[doc = "gpio_cfg16 register"]
pub mod gpio_cfg16;
#[doc = "gpio_cfg17 (rw) register accessor: gpio_cfg17 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg17`] module"]
#[doc(alias = "gpio_cfg17")]
pub type GpioCfg17 = crate::Reg<gpio_cfg17::GpioCfg17Spec>;
#[doc = "gpio_cfg17 register"]
pub mod gpio_cfg17;
#[doc = "gpio_cfg18 (rw) register accessor: gpio_cfg18 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg18`] module"]
#[doc(alias = "gpio_cfg18")]
pub type GpioCfg18 = crate::Reg<gpio_cfg18::GpioCfg18Spec>;
#[doc = "gpio_cfg18 register"]
pub mod gpio_cfg18;
#[doc = "gpio_cfg19 (rw) register accessor: gpio_cfg19 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg19`] module"]
#[doc(alias = "gpio_cfg19")]
pub type GpioCfg19 = crate::Reg<gpio_cfg19::GpioCfg19Spec>;
#[doc = "gpio_cfg19 register"]
pub mod gpio_cfg19;
#[doc = "gpio_cfg20 (rw) register accessor: gpio_cfg20 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg20::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg20::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg20`] module"]
#[doc(alias = "gpio_cfg20")]
pub type GpioCfg20 = crate::Reg<gpio_cfg20::GpioCfg20Spec>;
#[doc = "gpio_cfg20 register"]
pub mod gpio_cfg20;
#[doc = "gpio_cfg21 (rw) register accessor: gpio_cfg21 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg21::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg21::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg21`] module"]
#[doc(alias = "gpio_cfg21")]
pub type GpioCfg21 = crate::Reg<gpio_cfg21::GpioCfg21Spec>;
#[doc = "gpio_cfg21 register"]
pub mod gpio_cfg21;
#[doc = "gpio_cfg22 (rw) register accessor: gpio_cfg22 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg22::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg22::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg22`] module"]
#[doc(alias = "gpio_cfg22")]
pub type GpioCfg22 = crate::Reg<gpio_cfg22::GpioCfg22Spec>;
#[doc = "gpio_cfg22 register"]
pub mod gpio_cfg22;
#[doc = "gpio_cfg23 (rw) register accessor: gpio_cfg23 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg23::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg23::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg23`] module"]
#[doc(alias = "gpio_cfg23")]
pub type GpioCfg23 = crate::Reg<gpio_cfg23::GpioCfg23Spec>;
#[doc = "gpio_cfg23 register"]
pub mod gpio_cfg23;
#[doc = "gpio_cfg24 (rw) register accessor: gpio_cfg24 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg24::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg24::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg24`] module"]
#[doc(alias = "gpio_cfg24")]
pub type GpioCfg24 = crate::Reg<gpio_cfg24::GpioCfg24Spec>;
#[doc = "gpio_cfg24 register"]
pub mod gpio_cfg24;
#[doc = "gpio_cfg25 (rw) register accessor: gpio_cfg25 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg25::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg25::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg25`] module"]
#[doc(alias = "gpio_cfg25")]
pub type GpioCfg25 = crate::Reg<gpio_cfg25::GpioCfg25Spec>;
#[doc = "gpio_cfg25 register"]
pub mod gpio_cfg25;
#[doc = "gpio_cfg26 (rw) register accessor: gpio_cfg26 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg26::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg26::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg26`] module"]
#[doc(alias = "gpio_cfg26")]
pub type GpioCfg26 = crate::Reg<gpio_cfg26::GpioCfg26Spec>;
#[doc = "gpio_cfg26 register"]
pub mod gpio_cfg26;
#[doc = "gpio_cfg27 (rw) register accessor: gpio_cfg27 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg27::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg27::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg27`] module"]
#[doc(alias = "gpio_cfg27")]
pub type GpioCfg27 = crate::Reg<gpio_cfg27::GpioCfg27Spec>;
#[doc = "gpio_cfg27 register"]
pub mod gpio_cfg27;
#[doc = "gpio_cfg28 (rw) register accessor: gpio_cfg28 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg28::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg28::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg28`] module"]
#[doc(alias = "gpio_cfg28")]
pub type GpioCfg28 = crate::Reg<gpio_cfg28::GpioCfg28Spec>;
#[doc = "gpio_cfg28 register"]
pub mod gpio_cfg28;
#[doc = "gpio_cfg29 (rw) register accessor: gpio_cfg29 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg29::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg29::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg29`] module"]
#[doc(alias = "gpio_cfg29")]
pub type GpioCfg29 = crate::Reg<gpio_cfg29::GpioCfg29Spec>;
#[doc = "gpio_cfg29 register"]
pub mod gpio_cfg29;
#[doc = "gpio_cfg30 (rw) register accessor: gpio_cfg30 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg30::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg30::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg30`] module"]
#[doc(alias = "gpio_cfg30")]
pub type GpioCfg30 = crate::Reg<gpio_cfg30::GpioCfg30Spec>;
#[doc = "gpio_cfg30 register"]
pub mod gpio_cfg30;
#[doc = "gpio_cfg31 (rw) register accessor: gpio_cfg31 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg31::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg31::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg31`] module"]
#[doc(alias = "gpio_cfg31")]
pub type GpioCfg31 = crate::Reg<gpio_cfg31::GpioCfg31Spec>;
#[doc = "gpio_cfg31 register"]
pub mod gpio_cfg31;
#[doc = "gpio_cfg32 (rw) register accessor: gpio_cfg32 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg32::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg32::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg32`] module"]
#[doc(alias = "gpio_cfg32")]
pub type GpioCfg32 = crate::Reg<gpio_cfg32::GpioCfg32Spec>;
#[doc = "gpio_cfg32 register"]
pub mod gpio_cfg32;
#[doc = "gpio_cfg33 (rw) register accessor: gpio_cfg33 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg33::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg33::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg33`] module"]
#[doc(alias = "gpio_cfg33")]
pub type GpioCfg33 = crate::Reg<gpio_cfg33::GpioCfg33Spec>;
#[doc = "gpio_cfg33 register"]
pub mod gpio_cfg33;
#[doc = "gpio_cfg34 (rw) register accessor: gpio_cfg34 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg34::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg34::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg34`] module"]
#[doc(alias = "gpio_cfg34")]
pub type GpioCfg34 = crate::Reg<gpio_cfg34::GpioCfg34Spec>;
#[doc = "gpio_cfg34 register"]
pub mod gpio_cfg34;
#[doc = "gpio_cfg35 (rw) register accessor: gpio_cfg35 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg35::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg35::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg35`] module"]
#[doc(alias = "gpio_cfg35")]
pub type GpioCfg35 = crate::Reg<gpio_cfg35::GpioCfg35Spec>;
#[doc = "gpio_cfg35 register"]
pub mod gpio_cfg35;
#[doc = "gpio_cfg36 (rw) register accessor: gpio_cfg36 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg36::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg36::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg36`] module"]
#[doc(alias = "gpio_cfg36")]
pub type GpioCfg36 = crate::Reg<gpio_cfg36::GpioCfg36Spec>;
#[doc = "gpio_cfg36 register"]
pub mod gpio_cfg36;
#[doc = "gpio_cfg37 (rw) register accessor: gpio_cfg37 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg37::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg37::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg37`] module"]
#[doc(alias = "gpio_cfg37")]
pub type GpioCfg37 = crate::Reg<gpio_cfg37::GpioCfg37Spec>;
#[doc = "gpio_cfg37 register"]
pub mod gpio_cfg37;
#[doc = "gpio_cfg38 (rw) register accessor: gpio_cfg38 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg38::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg38::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg38`] module"]
#[doc(alias = "gpio_cfg38")]
pub type GpioCfg38 = crate::Reg<gpio_cfg38::GpioCfg38Spec>;
#[doc = "gpio_cfg38 register"]
pub mod gpio_cfg38;
#[doc = "gpio_cfg39 (rw) register accessor: gpio_cfg39 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg39::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg39::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg39`] module"]
#[doc(alias = "gpio_cfg39")]
pub type GpioCfg39 = crate::Reg<gpio_cfg39::GpioCfg39Spec>;
#[doc = "gpio_cfg39 register"]
pub mod gpio_cfg39;
#[doc = "gpio_cfg40 (rw) register accessor: gpio_cfg40 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg40::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg40::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg40`] module"]
#[doc(alias = "gpio_cfg40")]
pub type GpioCfg40 = crate::Reg<gpio_cfg40::GpioCfg40Spec>;
#[doc = "gpio_cfg40 register"]
pub mod gpio_cfg40;
#[doc = "gpio_cfg41 (rw) register accessor: gpio_cfg41 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg41::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg41::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg41`] module"]
#[doc(alias = "gpio_cfg41")]
pub type GpioCfg41 = crate::Reg<gpio_cfg41::GpioCfg41Spec>;
#[doc = "gpio_cfg41 register"]
pub mod gpio_cfg41;
#[doc = "gpio_cfg42 (rw) register accessor: gpio_cfg42 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg42::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg42::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg42`] module"]
#[doc(alias = "gpio_cfg42")]
pub type GpioCfg42 = crate::Reg<gpio_cfg42::GpioCfg42Spec>;
#[doc = "gpio_cfg42 register"]
pub mod gpio_cfg42;
#[doc = "gpio_cfg43 (rw) register accessor: gpio_cfg43 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg43::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg43::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg43`] module"]
#[doc(alias = "gpio_cfg43")]
pub type GpioCfg43 = crate::Reg<gpio_cfg43::GpioCfg43Spec>;
#[doc = "gpio_cfg43 register"]
pub mod gpio_cfg43;
#[doc = "gpio_cfg44 (rw) register accessor: gpio_cfg44 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg44::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg44::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg44`] module"]
#[doc(alias = "gpio_cfg44")]
pub type GpioCfg44 = crate::Reg<gpio_cfg44::GpioCfg44Spec>;
#[doc = "gpio_cfg44 register"]
pub mod gpio_cfg44;
#[doc = "gpio_cfg45 (rw) register accessor: gpio_cfg45 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg45::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg45::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg45`] module"]
#[doc(alias = "gpio_cfg45")]
pub type GpioCfg45 = crate::Reg<gpio_cfg45::GpioCfg45Spec>;
#[doc = "gpio_cfg45 register"]
pub mod gpio_cfg45;
#[doc = "gpio_cfg46 (rw) register accessor: gpio_cfg46 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg46::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg46::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg46`] module"]
#[doc(alias = "gpio_cfg46")]
pub type GpioCfg46 = crate::Reg<gpio_cfg46::GpioCfg46Spec>;
#[doc = "gpio_cfg46 register"]
pub mod gpio_cfg46;
#[doc = "gpio_cfg47 (rw) register accessor: gpio_cfg47 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg47::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg47::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg47`] module"]
#[doc(alias = "gpio_cfg47")]
pub type GpioCfg47 = crate::Reg<gpio_cfg47::GpioCfg47Spec>;
#[doc = "gpio_cfg47 register"]
pub mod gpio_cfg47;
#[doc = "gpio_cfg48 (rw) register accessor: gpio_cfg48 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg48::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg48::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg48`] module"]
#[doc(alias = "gpio_cfg48")]
pub type GpioCfg48 = crate::Reg<gpio_cfg48::GpioCfg48Spec>;
#[doc = "gpio_cfg48 register"]
pub mod gpio_cfg48;
#[doc = "gpio_cfg49 (rw) register accessor: gpio_cfg49 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg49::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg49::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg49`] module"]
#[doc(alias = "gpio_cfg49")]
pub type GpioCfg49 = crate::Reg<gpio_cfg49::GpioCfg49Spec>;
#[doc = "gpio_cfg49 register"]
pub mod gpio_cfg49;
#[doc = "gpio_cfg50 (rw) register accessor: gpio_cfg50 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg50::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg50::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg50`] module"]
#[doc(alias = "gpio_cfg50")]
pub type GpioCfg50 = crate::Reg<gpio_cfg50::GpioCfg50Spec>;
#[doc = "gpio_cfg50 register"]
pub mod gpio_cfg50;
#[doc = "gpio_cfg51 (rw) register accessor: gpio_cfg51 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg51::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg51::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg51`] module"]
#[doc(alias = "gpio_cfg51")]
pub type GpioCfg51 = crate::Reg<gpio_cfg51::GpioCfg51Spec>;
#[doc = "gpio_cfg51 register"]
pub mod gpio_cfg51;
#[doc = "gpio_cfg52 (rw) register accessor: gpio_cfg52 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg52::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg52::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg52`] module"]
#[doc(alias = "gpio_cfg52")]
pub type GpioCfg52 = crate::Reg<gpio_cfg52::GpioCfg52Spec>;
#[doc = "gpio_cfg52 register"]
pub mod gpio_cfg52;
#[doc = "gpio_cfg53 (rw) register accessor: gpio_cfg53 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg53::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg53::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg53`] module"]
#[doc(alias = "gpio_cfg53")]
pub type GpioCfg53 = crate::Reg<gpio_cfg53::GpioCfg53Spec>;
#[doc = "gpio_cfg53 register"]
pub mod gpio_cfg53;
#[doc = "gpio_cfg54 (rw) register accessor: gpio_cfg54 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg54::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg54::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg54`] module"]
#[doc(alias = "gpio_cfg54")]
pub type GpioCfg54 = crate::Reg<gpio_cfg54::GpioCfg54Spec>;
#[doc = "gpio_cfg54 register"]
pub mod gpio_cfg54;
#[doc = "gpio_cfg55 (rw) register accessor: gpio_cfg55 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg55::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg55::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg55`] module"]
#[doc(alias = "gpio_cfg55")]
pub type GpioCfg55 = crate::Reg<gpio_cfg55::GpioCfg55Spec>;
#[doc = "gpio_cfg55 register"]
pub mod gpio_cfg55;
#[doc = "gpio_cfg56 (rw) register accessor: gpio_cfg56 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg56::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg56::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg56`] module"]
#[doc(alias = "gpio_cfg56")]
pub type GpioCfg56 = crate::Reg<gpio_cfg56::GpioCfg56Spec>;
#[doc = "gpio_cfg56 register"]
pub mod gpio_cfg56;
#[doc = "gpio_cfg57 (rw) register accessor: gpio_cfg57 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg57::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg57::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg57`] module"]
#[doc(alias = "gpio_cfg57")]
pub type GpioCfg57 = crate::Reg<gpio_cfg57::GpioCfg57Spec>;
#[doc = "gpio_cfg57 register"]
pub mod gpio_cfg57;
#[doc = "gpio_cfg58 (rw) register accessor: gpio_cfg58 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg58::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg58::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg58`] module"]
#[doc(alias = "gpio_cfg58")]
pub type GpioCfg58 = crate::Reg<gpio_cfg58::GpioCfg58Spec>;
#[doc = "gpio_cfg58 register"]
pub mod gpio_cfg58;
#[doc = "gpio_cfg59 (rw) register accessor: gpio_cfg59 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg59::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg59::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg59`] module"]
#[doc(alias = "gpio_cfg59")]
pub type GpioCfg59 = crate::Reg<gpio_cfg59::GpioCfg59Spec>;
#[doc = "gpio_cfg59 register"]
pub mod gpio_cfg59;
#[doc = "gpio_cfg60 (rw) register accessor: gpio_cfg60 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg60::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg60::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg60`] module"]
#[doc(alias = "gpio_cfg60")]
pub type GpioCfg60 = crate::Reg<gpio_cfg60::GpioCfg60Spec>;
#[doc = "gpio_cfg60 register"]
pub mod gpio_cfg60;
#[doc = "gpio_cfg61 (rw) register accessor: gpio_cfg61 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg61::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg61::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg61`] module"]
#[doc(alias = "gpio_cfg61")]
pub type GpioCfg61 = crate::Reg<gpio_cfg61::GpioCfg61Spec>;
#[doc = "gpio_cfg61 register"]
pub mod gpio_cfg61;
#[doc = "gpio_cfg62 (rw) register accessor: gpio_cfg62 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg62::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg62::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg62`] module"]
#[doc(alias = "gpio_cfg62")]
pub type GpioCfg62 = crate::Reg<gpio_cfg62::GpioCfg62Spec>;
#[doc = "gpio_cfg62 register"]
pub mod gpio_cfg62;
#[doc = "gpio_cfg63 (rw) register accessor: gpio_cfg63 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg63::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg63::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg63`] module"]
#[doc(alias = "gpio_cfg63")]
pub type GpioCfg63 = crate::Reg<gpio_cfg63::GpioCfg63Spec>;
#[doc = "gpio_cfg63 register"]
pub mod gpio_cfg63;
#[doc = "gpio_cfg128 (rw) register accessor: gpio_cfg128 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg128::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg128::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg128`] module"]
#[doc(alias = "gpio_cfg128")]
pub type GpioCfg128 = crate::Reg<gpio_cfg128::GpioCfg128Spec>;
#[doc = "gpio_cfg128 register"]
pub mod gpio_cfg128;
#[doc = "gpio_cfg129 (rw) register accessor: gpio_cfg129 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg129::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg129::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg129`] module"]
#[doc(alias = "gpio_cfg129")]
pub type GpioCfg129 = crate::Reg<gpio_cfg129::GpioCfg129Spec>;
#[doc = "gpio_cfg129 register"]
pub mod gpio_cfg129;
#[doc = "gpio_cfg136 (rw) register accessor: gpio_cfg136 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg136::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg136::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg136`] module"]
#[doc(alias = "gpio_cfg136")]
pub type GpioCfg136 = crate::Reg<gpio_cfg136::GpioCfg136Spec>;
#[doc = "gpio_cfg136 register"]
pub mod gpio_cfg136;
#[doc = "gpio_cfg137 (rw) register accessor: gpio_cfg137 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg137::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg137::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg137`] module"]
#[doc(alias = "gpio_cfg137")]
pub type GpioCfg137 = crate::Reg<gpio_cfg137::GpioCfg137Spec>;
#[doc = "gpio_cfg137 register"]
pub mod gpio_cfg137;
#[doc = "gpio_cfg138 (rw) register accessor: gpio_cfg138 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg138::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg138::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg138`] module"]
#[doc(alias = "gpio_cfg138")]
pub type GpioCfg138 = crate::Reg<gpio_cfg138::GpioCfg138Spec>;
#[doc = "gpio_cfg138 register"]
pub mod gpio_cfg138;
#[doc = "gpio_cfg139 (rw) register accessor: gpio_cfg139 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg139::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg139::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg139`] module"]
#[doc(alias = "gpio_cfg139")]
pub type GpioCfg139 = crate::Reg<gpio_cfg139::GpioCfg139Spec>;
#[doc = "gpio_cfg139 register"]
pub mod gpio_cfg139;
#[doc = "gpio_cfg140 (rw) register accessor: gpio_cfg140 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg140::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg140::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg140`] module"]
#[doc(alias = "gpio_cfg140")]
pub type GpioCfg140 = crate::Reg<gpio_cfg140::GpioCfg140Spec>;
#[doc = "gpio_cfg140 register"]
pub mod gpio_cfg140;
#[doc = "gpio_cfg141 (rw) register accessor: gpio_cfg141 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg141::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg141::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg141`] module"]
#[doc(alias = "gpio_cfg141")]
pub type GpioCfg141 = crate::Reg<gpio_cfg141::GpioCfg141Spec>;
#[doc = "gpio_cfg141 register"]
pub mod gpio_cfg141;
#[doc = "gpio_cfg142 (rw) register accessor: gpio_cfg142 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg142::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg142::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg142`] module"]
#[doc(alias = "gpio_cfg142")]
pub type GpioCfg142 = crate::Reg<gpio_cfg142::GpioCfg142Spec>;
#[doc = "gpio_cfg142 register"]
pub mod gpio_cfg142;
#[doc = "gpio_cfg143 (rw) register accessor: gpio_cfg143 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg143::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg143::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg143`] module"]
#[doc(alias = "gpio_cfg143")]
pub type GpioCfg143 = crate::Reg<gpio_cfg143::GpioCfg143Spec>;
#[doc = "gpio_cfg143 register"]
pub mod gpio_cfg143;
#[doc = "gpio_cfg144 (rw) register accessor: gpio_cfg144 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg144::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg144::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_cfg144`] module"]
#[doc(alias = "gpio_cfg144")]
pub type GpioCfg144 = crate::Reg<gpio_cfg144::GpioCfg144Spec>;
#[doc = "gpio_cfg144 register"]
pub mod gpio_cfg144;
