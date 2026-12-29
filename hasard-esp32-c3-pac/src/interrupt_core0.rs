#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    mac_intr_map: MacIntrMap,
    mac_nmi_map: MacNmiMap,
    pwr_intr_map: PwrIntrMap,
    bb_int_map: BbIntMap,
    bt_mac_int_map: BtMacIntMap,
    bt_bb_int_map: BtBbIntMap,
    bt_bb_nmi_map: BtBbNmiMap,
    rwbt_irq_map: RwbtIrqMap,
    rwble_irq_map: RwbleIrqMap,
    rwbt_nmi_map: RwbtNmiMap,
    rwble_nmi_map: RwbleNmiMap,
    i2c_mst_int_map: I2cMstIntMap,
    slc0_intr_map: Slc0IntrMap,
    slc1_intr_map: Slc1IntrMap,
    apb_ctrl_intr_map: ApbCtrlIntrMap,
    uhci0_intr_map: Uhci0IntrMap,
    gpio_interrupt_pro_map: GpioInterruptProMap,
    gpio_interrupt_pro_nmi_map: GpioInterruptProNmiMap,
    spi_intr_1_map: SpiIntr1Map,
    spi_intr_2_map: SpiIntr2Map,
    i2s1_int_map: I2s1IntMap,
    uart_intr_map: UartIntrMap,
    uart1_intr_map: Uart1IntrMap,
    ledc_int_map: LedcIntMap,
    efuse_int_map: EfuseIntMap,
    can_int_map: CanIntMap,
    usb_intr_map: UsbIntrMap,
    rtc_core_intr_map: RtcCoreIntrMap,
    rmt_intr_map: RmtIntrMap,
    i2c_ext0_intr_map: I2cExt0IntrMap,
    timer_int1_map: TimerInt1Map,
    timer_int2_map: TimerInt2Map,
    tg_t0_int_map: TgT0IntMap,
    tg_wdt_int_map: TgWdtIntMap,
    tg1_t0_int_map: Tg1T0IntMap,
    tg1_wdt_int_map: Tg1WdtIntMap,
    cache_ia_int_map: CacheIaIntMap,
    systimer_target0_int_map: SystimerTarget0IntMap,
    systimer_target1_int_map: SystimerTarget1IntMap,
    systimer_target2_int_map: SystimerTarget2IntMap,
    spi_mem_reject_intr_map: SpiMemRejectIntrMap,
    icache_preload_int_map: IcachePreloadIntMap,
    icache_sync_int_map: IcacheSyncIntMap,
    apb_adc_int_map: ApbAdcIntMap,
    dma_ch0_int_map: DmaCh0IntMap,
    dma_ch1_int_map: DmaCh1IntMap,
    dma_ch2_int_map: DmaCh2IntMap,
    rsa_int_map: RsaIntMap,
    aes_int_map: AesIntMap,
    sha_int_map: ShaIntMap,
    cpu_intr_from_cpu_0_map: CpuIntrFromCpu0Map,
    cpu_intr_from_cpu_1_map: CpuIntrFromCpu1Map,
    cpu_intr_from_cpu_2_map: CpuIntrFromCpu2Map,
    cpu_intr_from_cpu_3_map: CpuIntrFromCpu3Map,
    assist_debug_intr_map: AssistDebugIntrMap,
    dma_apbperi_pms_monitor_violate_intr_map: DmaApbperiPmsMonitorViolateIntrMap,
    core_0_iram0_pms_monitor_violate_intr_map: Core0Iram0PmsMonitorViolateIntrMap,
    core_0_dram0_pms_monitor_violate_intr_map: Core0Dram0PmsMonitorViolateIntrMap,
    core_0_pif_pms_monitor_violate_intr_map: Core0PifPmsMonitorViolateIntrMap,
    core_0_pif_pms_monitor_violate_size_intr_map: Core0PifPmsMonitorViolateSizeIntrMap,
    backup_pms_violate_intr_map: BackupPmsViolateIntrMap,
    cache_core0_acs_int_map: CacheCore0AcsIntMap,
    intr_status_reg_0: IntrStatusReg0,
    intr_status_reg_1: IntrStatusReg1,
    clock_gate: ClockGate,
    cpu_int_enable: CpuIntEnable,
    cpu_int_type: CpuIntType,
    cpu_int_clear: CpuIntClear,
    cpu_int_eip_status: CpuIntEipStatus,
    cpu_int_pri_0: CpuIntPri0,
    cpu_int_pri_1: CpuIntPri1,
    cpu_int_pri_2: CpuIntPri2,
    cpu_int_pri_3: CpuIntPri3,
    cpu_int_pri_4: CpuIntPri4,
    cpu_int_pri_5: CpuIntPri5,
    cpu_int_pri_6: CpuIntPri6,
    cpu_int_pri_7: CpuIntPri7,
    cpu_int_pri_8: CpuIntPri8,
    cpu_int_pri_9: CpuIntPri9,
    cpu_int_pri_10: CpuIntPri10,
    cpu_int_pri_11: CpuIntPri11,
    cpu_int_pri_12: CpuIntPri12,
    cpu_int_pri_13: CpuIntPri13,
    cpu_int_pri_14: CpuIntPri14,
    cpu_int_pri_15: CpuIntPri15,
    cpu_int_pri_16: CpuIntPri16,
    cpu_int_pri_17: CpuIntPri17,
    cpu_int_pri_18: CpuIntPri18,
    cpu_int_pri_19: CpuIntPri19,
    cpu_int_pri_20: CpuIntPri20,
    cpu_int_pri_21: CpuIntPri21,
    cpu_int_pri_22: CpuIntPri22,
    cpu_int_pri_23: CpuIntPri23,
    cpu_int_pri_24: CpuIntPri24,
    cpu_int_pri_25: CpuIntPri25,
    cpu_int_pri_26: CpuIntPri26,
    cpu_int_pri_27: CpuIntPri27,
    cpu_int_pri_28: CpuIntPri28,
    cpu_int_pri_29: CpuIntPri29,
    cpu_int_pri_30: CpuIntPri30,
    cpu_int_pri_31: CpuIntPri31,
    cpu_int_thresh: CpuIntThresh,
    _reserved102: [u8; 0x0664],
    interrupt_reg_date: InterruptRegDate,
}
impl RegisterBlock {
    #[doc = "0x00 - mac intr map register"]
    #[inline(always)]
    pub const fn mac_intr_map(&self) -> &MacIntrMap {
        &self.mac_intr_map
    }
    #[doc = "0x04 - mac nmi_intr map register"]
    #[inline(always)]
    pub const fn mac_nmi_map(&self) -> &MacNmiMap {
        &self.mac_nmi_map
    }
    #[doc = "0x08 - pwr intr map register"]
    #[inline(always)]
    pub const fn pwr_intr_map(&self) -> &PwrIntrMap {
        &self.pwr_intr_map
    }
    #[doc = "0x0c - bb intr map register"]
    #[inline(always)]
    pub const fn bb_int_map(&self) -> &BbIntMap {
        &self.bb_int_map
    }
    #[doc = "0x10 - bt intr map register"]
    #[inline(always)]
    pub const fn bt_mac_int_map(&self) -> &BtMacIntMap {
        &self.bt_mac_int_map
    }
    #[doc = "0x14 - bb_bt intr map register"]
    #[inline(always)]
    pub const fn bt_bb_int_map(&self) -> &BtBbIntMap {
        &self.bt_bb_int_map
    }
    #[doc = "0x18 - bb_bt_nmi intr map register"]
    #[inline(always)]
    pub const fn bt_bb_nmi_map(&self) -> &BtBbNmiMap {
        &self.bt_bb_nmi_map
    }
    #[doc = "0x1c - rwbt intr map register"]
    #[inline(always)]
    pub const fn rwbt_irq_map(&self) -> &RwbtIrqMap {
        &self.rwbt_irq_map
    }
    #[doc = "0x20 - rwble intr map register"]
    #[inline(always)]
    pub const fn rwble_irq_map(&self) -> &RwbleIrqMap {
        &self.rwble_irq_map
    }
    #[doc = "0x24 - rwbt_nmi intr map register"]
    #[inline(always)]
    pub const fn rwbt_nmi_map(&self) -> &RwbtNmiMap {
        &self.rwbt_nmi_map
    }
    #[doc = "0x28 - rwble_nmi intr map register"]
    #[inline(always)]
    pub const fn rwble_nmi_map(&self) -> &RwbleNmiMap {
        &self.rwble_nmi_map
    }
    #[doc = "0x2c - i2c intr map register"]
    #[inline(always)]
    pub const fn i2c_mst_int_map(&self) -> &I2cMstIntMap {
        &self.i2c_mst_int_map
    }
    #[doc = "0x30 - slc0 intr map register"]
    #[inline(always)]
    pub const fn slc0_intr_map(&self) -> &Slc0IntrMap {
        &self.slc0_intr_map
    }
    #[doc = "0x34 - slc1 intr map register"]
    #[inline(always)]
    pub const fn slc1_intr_map(&self) -> &Slc1IntrMap {
        &self.slc1_intr_map
    }
    #[doc = "0x38 - apb_ctrl intr map register"]
    #[inline(always)]
    pub const fn apb_ctrl_intr_map(&self) -> &ApbCtrlIntrMap {
        &self.apb_ctrl_intr_map
    }
    #[doc = "0x3c - uchi0 intr map register"]
    #[inline(always)]
    pub const fn uhci0_intr_map(&self) -> &Uhci0IntrMap {
        &self.uhci0_intr_map
    }
    #[doc = "0x40 - gpio intr map register"]
    #[inline(always)]
    pub const fn gpio_interrupt_pro_map(&self) -> &GpioInterruptProMap {
        &self.gpio_interrupt_pro_map
    }
    #[doc = "0x44 - gpio_pro intr map register"]
    #[inline(always)]
    pub const fn gpio_interrupt_pro_nmi_map(&self) -> &GpioInterruptProNmiMap {
        &self.gpio_interrupt_pro_nmi_map
    }
    #[doc = "0x48 - gpio_pro_nmi intr map register"]
    #[inline(always)]
    pub const fn spi_intr_1_map(&self) -> &SpiIntr1Map {
        &self.spi_intr_1_map
    }
    #[doc = "0x4c - spi1 intr map register"]
    #[inline(always)]
    pub const fn spi_intr_2_map(&self) -> &SpiIntr2Map {
        &self.spi_intr_2_map
    }
    #[doc = "0x50 - spi2 intr map register"]
    #[inline(always)]
    pub const fn i2s1_int_map(&self) -> &I2s1IntMap {
        &self.i2s1_int_map
    }
    #[doc = "0x54 - i2s1 intr map register"]
    #[inline(always)]
    pub const fn uart_intr_map(&self) -> &UartIntrMap {
        &self.uart_intr_map
    }
    #[doc = "0x58 - uart1 intr map register"]
    #[inline(always)]
    pub const fn uart1_intr_map(&self) -> &Uart1IntrMap {
        &self.uart1_intr_map
    }
    #[doc = "0x5c - ledc intr map register"]
    #[inline(always)]
    pub const fn ledc_int_map(&self) -> &LedcIntMap {
        &self.ledc_int_map
    }
    #[doc = "0x60 - efuse intr map register"]
    #[inline(always)]
    pub const fn efuse_int_map(&self) -> &EfuseIntMap {
        &self.efuse_int_map
    }
    #[doc = "0x64 - can intr map register"]
    #[inline(always)]
    pub const fn can_int_map(&self) -> &CanIntMap {
        &self.can_int_map
    }
    #[doc = "0x68 - usb intr map register"]
    #[inline(always)]
    pub const fn usb_intr_map(&self) -> &UsbIntrMap {
        &self.usb_intr_map
    }
    #[doc = "0x6c - rtc intr map register"]
    #[inline(always)]
    pub const fn rtc_core_intr_map(&self) -> &RtcCoreIntrMap {
        &self.rtc_core_intr_map
    }
    #[doc = "0x70 - rmt intr map register"]
    #[inline(always)]
    pub const fn rmt_intr_map(&self) -> &RmtIntrMap {
        &self.rmt_intr_map
    }
    #[doc = "0x74 - i2c intr map register"]
    #[inline(always)]
    pub const fn i2c_ext0_intr_map(&self) -> &I2cExt0IntrMap {
        &self.i2c_ext0_intr_map
    }
    #[doc = "0x78 - timer1 intr map register"]
    #[inline(always)]
    pub const fn timer_int1_map(&self) -> &TimerInt1Map {
        &self.timer_int1_map
    }
    #[doc = "0x7c - timer2 intr map register"]
    #[inline(always)]
    pub const fn timer_int2_map(&self) -> &TimerInt2Map {
        &self.timer_int2_map
    }
    #[doc = "0x80 - tg to intr map register"]
    #[inline(always)]
    pub const fn tg_t0_int_map(&self) -> &TgT0IntMap {
        &self.tg_t0_int_map
    }
    #[doc = "0x84 - tg wdt intr map register"]
    #[inline(always)]
    pub const fn tg_wdt_int_map(&self) -> &TgWdtIntMap {
        &self.tg_wdt_int_map
    }
    #[doc = "0x88 - tg1 to intr map register"]
    #[inline(always)]
    pub const fn tg1_t0_int_map(&self) -> &Tg1T0IntMap {
        &self.tg1_t0_int_map
    }
    #[doc = "0x8c - tg1 wdt intr map register"]
    #[inline(always)]
    pub const fn tg1_wdt_int_map(&self) -> &Tg1WdtIntMap {
        &self.tg1_wdt_int_map
    }
    #[doc = "0x90 - cache ia intr map register"]
    #[inline(always)]
    pub const fn cache_ia_int_map(&self) -> &CacheIaIntMap {
        &self.cache_ia_int_map
    }
    #[doc = "0x94 - systimer intr map register"]
    #[inline(always)]
    pub const fn systimer_target0_int_map(&self) -> &SystimerTarget0IntMap {
        &self.systimer_target0_int_map
    }
    #[doc = "0x98 - systimer target1 intr map register"]
    #[inline(always)]
    pub const fn systimer_target1_int_map(&self) -> &SystimerTarget1IntMap {
        &self.systimer_target1_int_map
    }
    #[doc = "0x9c - systimer target2 intr map register"]
    #[inline(always)]
    pub const fn systimer_target2_int_map(&self) -> &SystimerTarget2IntMap {
        &self.systimer_target2_int_map
    }
    #[doc = "0xa0 - spi mem reject intr map register"]
    #[inline(always)]
    pub const fn spi_mem_reject_intr_map(&self) -> &SpiMemRejectIntrMap {
        &self.spi_mem_reject_intr_map
    }
    #[doc = "0xa4 - icache perload intr map register"]
    #[inline(always)]
    pub const fn icache_preload_int_map(&self) -> &IcachePreloadIntMap {
        &self.icache_preload_int_map
    }
    #[doc = "0xa8 - icache sync intr map register"]
    #[inline(always)]
    pub const fn icache_sync_int_map(&self) -> &IcacheSyncIntMap {
        &self.icache_sync_int_map
    }
    #[doc = "0xac - adc intr map register"]
    #[inline(always)]
    pub const fn apb_adc_int_map(&self) -> &ApbAdcIntMap {
        &self.apb_adc_int_map
    }
    #[doc = "0xb0 - dma ch0 intr map register"]
    #[inline(always)]
    pub const fn dma_ch0_int_map(&self) -> &DmaCh0IntMap {
        &self.dma_ch0_int_map
    }
    #[doc = "0xb4 - dma ch1 intr map register"]
    #[inline(always)]
    pub const fn dma_ch1_int_map(&self) -> &DmaCh1IntMap {
        &self.dma_ch1_int_map
    }
    #[doc = "0xb8 - dma ch2 intr map register"]
    #[inline(always)]
    pub const fn dma_ch2_int_map(&self) -> &DmaCh2IntMap {
        &self.dma_ch2_int_map
    }
    #[doc = "0xbc - rsa intr map register"]
    #[inline(always)]
    pub const fn rsa_int_map(&self) -> &RsaIntMap {
        &self.rsa_int_map
    }
    #[doc = "0xc0 - aes intr map register"]
    #[inline(always)]
    pub const fn aes_int_map(&self) -> &AesIntMap {
        &self.aes_int_map
    }
    #[doc = "0xc4 - sha intr map register"]
    #[inline(always)]
    pub const fn sha_int_map(&self) -> &ShaIntMap {
        &self.sha_int_map
    }
    #[doc = "0xc8 - cpu from cpu 0 intr map register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_0_map(&self) -> &CpuIntrFromCpu0Map {
        &self.cpu_intr_from_cpu_0_map
    }
    #[doc = "0xcc - cpu from cpu 0 intr map register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_1_map(&self) -> &CpuIntrFromCpu1Map {
        &self.cpu_intr_from_cpu_1_map
    }
    #[doc = "0xd0 - cpu from cpu 1 intr map register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_2_map(&self) -> &CpuIntrFromCpu2Map {
        &self.cpu_intr_from_cpu_2_map
    }
    #[doc = "0xd4 - cpu from cpu 3 intr map register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_3_map(&self) -> &CpuIntrFromCpu3Map {
        &self.cpu_intr_from_cpu_3_map
    }
    #[doc = "0xd8 - assist debug intr map register"]
    #[inline(always)]
    pub const fn assist_debug_intr_map(&self) -> &AssistDebugIntrMap {
        &self.assist_debug_intr_map
    }
    #[doc = "0xdc - dma pms violatile intr map register"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_violate_intr_map(&self) -> &DmaApbperiPmsMonitorViolateIntrMap {
        &self.dma_apbperi_pms_monitor_violate_intr_map
    }
    #[doc = "0xe0 - iram0 pms violatile intr map register"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_violate_intr_map(&self) -> &Core0Iram0PmsMonitorViolateIntrMap {
        &self.core_0_iram0_pms_monitor_violate_intr_map
    }
    #[doc = "0xe4 - mac intr map register"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_violate_intr_map(&self) -> &Core0Dram0PmsMonitorViolateIntrMap {
        &self.core_0_dram0_pms_monitor_violate_intr_map
    }
    #[doc = "0xe8 - mac intr map register"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_violate_intr_map(&self) -> &Core0PifPmsMonitorViolateIntrMap {
        &self.core_0_pif_pms_monitor_violate_intr_map
    }
    #[doc = "0xec - mac intr map register"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_violate_size_intr_map(&self) -> &Core0PifPmsMonitorViolateSizeIntrMap {
        &self.core_0_pif_pms_monitor_violate_size_intr_map
    }
    #[doc = "0xf0 - mac intr map register"]
    #[inline(always)]
    pub const fn backup_pms_violate_intr_map(&self) -> &BackupPmsViolateIntrMap {
        &self.backup_pms_violate_intr_map
    }
    #[doc = "0xf4 - mac intr map register"]
    #[inline(always)]
    pub const fn cache_core0_acs_int_map(&self) -> &CacheCore0AcsIntMap {
        &self.cache_core0_acs_int_map
    }
    #[doc = "0xf8 - mac intr map register"]
    #[inline(always)]
    pub const fn intr_status_reg_0(&self) -> &IntrStatusReg0 {
        &self.intr_status_reg_0
    }
    #[doc = "0xfc - mac intr map register"]
    #[inline(always)]
    pub const fn intr_status_reg_1(&self) -> &IntrStatusReg1 {
        &self.intr_status_reg_1
    }
    #[doc = "0x100 - mac intr map register"]
    #[inline(always)]
    pub const fn clock_gate(&self) -> &ClockGate {
        &self.clock_gate
    }
    #[doc = "0x104 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_enable(&self) -> &CpuIntEnable {
        &self.cpu_int_enable
    }
    #[doc = "0x108 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_type(&self) -> &CpuIntType {
        &self.cpu_int_type
    }
    #[doc = "0x10c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_clear(&self) -> &CpuIntClear {
        &self.cpu_int_clear
    }
    #[doc = "0x110 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_eip_status(&self) -> &CpuIntEipStatus {
        &self.cpu_int_eip_status
    }
    #[doc = "0x114 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_0(&self) -> &CpuIntPri0 {
        &self.cpu_int_pri_0
    }
    #[doc = "0x118 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_1(&self) -> &CpuIntPri1 {
        &self.cpu_int_pri_1
    }
    #[doc = "0x11c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_2(&self) -> &CpuIntPri2 {
        &self.cpu_int_pri_2
    }
    #[doc = "0x120 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_3(&self) -> &CpuIntPri3 {
        &self.cpu_int_pri_3
    }
    #[doc = "0x124 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_4(&self) -> &CpuIntPri4 {
        &self.cpu_int_pri_4
    }
    #[doc = "0x128 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_5(&self) -> &CpuIntPri5 {
        &self.cpu_int_pri_5
    }
    #[doc = "0x12c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_6(&self) -> &CpuIntPri6 {
        &self.cpu_int_pri_6
    }
    #[doc = "0x130 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_7(&self) -> &CpuIntPri7 {
        &self.cpu_int_pri_7
    }
    #[doc = "0x134 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_8(&self) -> &CpuIntPri8 {
        &self.cpu_int_pri_8
    }
    #[doc = "0x138 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_9(&self) -> &CpuIntPri9 {
        &self.cpu_int_pri_9
    }
    #[doc = "0x13c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_10(&self) -> &CpuIntPri10 {
        &self.cpu_int_pri_10
    }
    #[doc = "0x140 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_11(&self) -> &CpuIntPri11 {
        &self.cpu_int_pri_11
    }
    #[doc = "0x144 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_12(&self) -> &CpuIntPri12 {
        &self.cpu_int_pri_12
    }
    #[doc = "0x148 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_13(&self) -> &CpuIntPri13 {
        &self.cpu_int_pri_13
    }
    #[doc = "0x14c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_14(&self) -> &CpuIntPri14 {
        &self.cpu_int_pri_14
    }
    #[doc = "0x150 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_15(&self) -> &CpuIntPri15 {
        &self.cpu_int_pri_15
    }
    #[doc = "0x154 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_16(&self) -> &CpuIntPri16 {
        &self.cpu_int_pri_16
    }
    #[doc = "0x158 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_17(&self) -> &CpuIntPri17 {
        &self.cpu_int_pri_17
    }
    #[doc = "0x15c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_18(&self) -> &CpuIntPri18 {
        &self.cpu_int_pri_18
    }
    #[doc = "0x160 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_19(&self) -> &CpuIntPri19 {
        &self.cpu_int_pri_19
    }
    #[doc = "0x164 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_20(&self) -> &CpuIntPri20 {
        &self.cpu_int_pri_20
    }
    #[doc = "0x168 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_21(&self) -> &CpuIntPri21 {
        &self.cpu_int_pri_21
    }
    #[doc = "0x16c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_22(&self) -> &CpuIntPri22 {
        &self.cpu_int_pri_22
    }
    #[doc = "0x170 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_23(&self) -> &CpuIntPri23 {
        &self.cpu_int_pri_23
    }
    #[doc = "0x174 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_24(&self) -> &CpuIntPri24 {
        &self.cpu_int_pri_24
    }
    #[doc = "0x178 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_25(&self) -> &CpuIntPri25 {
        &self.cpu_int_pri_25
    }
    #[doc = "0x17c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_26(&self) -> &CpuIntPri26 {
        &self.cpu_int_pri_26
    }
    #[doc = "0x180 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_27(&self) -> &CpuIntPri27 {
        &self.cpu_int_pri_27
    }
    #[doc = "0x184 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_28(&self) -> &CpuIntPri28 {
        &self.cpu_int_pri_28
    }
    #[doc = "0x188 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_29(&self) -> &CpuIntPri29 {
        &self.cpu_int_pri_29
    }
    #[doc = "0x18c - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_30(&self) -> &CpuIntPri30 {
        &self.cpu_int_pri_30
    }
    #[doc = "0x190 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_pri_31(&self) -> &CpuIntPri31 {
        &self.cpu_int_pri_31
    }
    #[doc = "0x194 - mac intr map register"]
    #[inline(always)]
    pub const fn cpu_int_thresh(&self) -> &CpuIntThresh {
        &self.cpu_int_thresh
    }
    #[doc = "0x7fc - mac intr map register"]
    #[inline(always)]
    pub const fn interrupt_reg_date(&self) -> &InterruptRegDate {
        &self.interrupt_reg_date
    }
}
#[doc = "MAC_INTR_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_intr_map`] module"]
#[doc(alias = "MAC_INTR_MAP")]
pub type MacIntrMap = crate::Reg<mac_intr_map::MacIntrMapSpec>;
#[doc = "mac intr map register"]
pub mod mac_intr_map;
#[doc = "MAC_NMI_MAP (rw) register accessor: mac nmi_intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_nmi_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_nmi_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_nmi_map`] module"]
#[doc(alias = "MAC_NMI_MAP")]
pub type MacNmiMap = crate::Reg<mac_nmi_map::MacNmiMapSpec>;
#[doc = "mac nmi_intr map register"]
pub mod mac_nmi_map;
#[doc = "PWR_INTR_MAP (rw) register accessor: pwr intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_intr_map`] module"]
#[doc(alias = "PWR_INTR_MAP")]
pub type PwrIntrMap = crate::Reg<pwr_intr_map::PwrIntrMapSpec>;
#[doc = "pwr intr map register"]
pub mod pwr_intr_map;
#[doc = "BB_INT_MAP (rw) register accessor: bb intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bb_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bb_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bb_int_map`] module"]
#[doc(alias = "BB_INT_MAP")]
pub type BbIntMap = crate::Reg<bb_int_map::BbIntMapSpec>;
#[doc = "bb intr map register"]
pub mod bb_int_map;
#[doc = "BT_MAC_INT_MAP (rw) register accessor: bt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_mac_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_mac_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_mac_int_map`] module"]
#[doc(alias = "BT_MAC_INT_MAP")]
pub type BtMacIntMap = crate::Reg<bt_mac_int_map::BtMacIntMapSpec>;
#[doc = "bt intr map register"]
pub mod bt_mac_int_map;
#[doc = "BT_BB_INT_MAP (rw) register accessor: bb_bt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_bb_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_bb_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_bb_int_map`] module"]
#[doc(alias = "BT_BB_INT_MAP")]
pub type BtBbIntMap = crate::Reg<bt_bb_int_map::BtBbIntMapSpec>;
#[doc = "bb_bt intr map register"]
pub mod bt_bb_int_map;
#[doc = "BT_BB_NMI_MAP (rw) register accessor: bb_bt_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_bb_nmi_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_bb_nmi_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_bb_nmi_map`] module"]
#[doc(alias = "BT_BB_NMI_MAP")]
pub type BtBbNmiMap = crate::Reg<bt_bb_nmi_map::BtBbNmiMapSpec>;
#[doc = "bb_bt_nmi intr map register"]
pub mod bt_bb_nmi_map;
#[doc = "RWBT_IRQ_MAP (rw) register accessor: rwbt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwbt_irq_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwbt_irq_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rwbt_irq_map`] module"]
#[doc(alias = "RWBT_IRQ_MAP")]
pub type RwbtIrqMap = crate::Reg<rwbt_irq_map::RwbtIrqMapSpec>;
#[doc = "rwbt intr map register"]
pub mod rwbt_irq_map;
#[doc = "RWBLE_IRQ_MAP (rw) register accessor: rwble intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwble_irq_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwble_irq_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rwble_irq_map`] module"]
#[doc(alias = "RWBLE_IRQ_MAP")]
pub type RwbleIrqMap = crate::Reg<rwble_irq_map::RwbleIrqMapSpec>;
#[doc = "rwble intr map register"]
pub mod rwble_irq_map;
#[doc = "RWBT_NMI_MAP (rw) register accessor: rwbt_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwbt_nmi_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwbt_nmi_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rwbt_nmi_map`] module"]
#[doc(alias = "RWBT_NMI_MAP")]
pub type RwbtNmiMap = crate::Reg<rwbt_nmi_map::RwbtNmiMapSpec>;
#[doc = "rwbt_nmi intr map register"]
pub mod rwbt_nmi_map;
#[doc = "RWBLE_NMI_MAP (rw) register accessor: rwble_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwble_nmi_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwble_nmi_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rwble_nmi_map`] module"]
#[doc(alias = "RWBLE_NMI_MAP")]
pub type RwbleNmiMap = crate::Reg<rwble_nmi_map::RwbleNmiMapSpec>;
#[doc = "rwble_nmi intr map register"]
pub mod rwble_nmi_map;
#[doc = "I2C_MST_INT_MAP (rw) register accessor: i2c intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_mst_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_mst_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2c_mst_int_map`] module"]
#[doc(alias = "I2C_MST_INT_MAP")]
pub type I2cMstIntMap = crate::Reg<i2c_mst_int_map::I2cMstIntMapSpec>;
#[doc = "i2c intr map register"]
pub mod i2c_mst_int_map;
#[doc = "SLC0_INTR_MAP (rw) register accessor: slc0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`slc0_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slc0_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slc0_intr_map`] module"]
#[doc(alias = "SLC0_INTR_MAP")]
pub type Slc0IntrMap = crate::Reg<slc0_intr_map::Slc0IntrMapSpec>;
#[doc = "slc0 intr map register"]
pub mod slc0_intr_map;
#[doc = "SLC1_INTR_MAP (rw) register accessor: slc1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`slc1_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slc1_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slc1_intr_map`] module"]
#[doc(alias = "SLC1_INTR_MAP")]
pub type Slc1IntrMap = crate::Reg<slc1_intr_map::Slc1IntrMapSpec>;
#[doc = "slc1 intr map register"]
pub mod slc1_intr_map;
#[doc = "APB_CTRL_INTR_MAP (rw) register accessor: apb_ctrl intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_ctrl_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_ctrl_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb_ctrl_intr_map`] module"]
#[doc(alias = "APB_CTRL_INTR_MAP")]
pub type ApbCtrlIntrMap = crate::Reg<apb_ctrl_intr_map::ApbCtrlIntrMapSpec>;
#[doc = "apb_ctrl intr map register"]
pub mod apb_ctrl_intr_map;
#[doc = "UHCI0_INTR_MAP (rw) register accessor: uchi0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`uhci0_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uhci0_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uhci0_intr_map`] module"]
#[doc(alias = "UHCI0_INTR_MAP")]
pub type Uhci0IntrMap = crate::Reg<uhci0_intr_map::Uhci0IntrMapSpec>;
#[doc = "uchi0 intr map register"]
pub mod uhci0_intr_map;
#[doc = "GPIO_INTERRUPT_PRO_MAP (rw) register accessor: gpio intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_interrupt_pro_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_interrupt_pro_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_interrupt_pro_map`] module"]
#[doc(alias = "GPIO_INTERRUPT_PRO_MAP")]
pub type GpioInterruptProMap = crate::Reg<gpio_interrupt_pro_map::GpioInterruptProMapSpec>;
#[doc = "gpio intr map register"]
pub mod gpio_interrupt_pro_map;
#[doc = "GPIO_INTERRUPT_PRO_NMI_MAP (rw) register accessor: gpio_pro intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_interrupt_pro_nmi_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_interrupt_pro_nmi_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_interrupt_pro_nmi_map`] module"]
#[doc(alias = "GPIO_INTERRUPT_PRO_NMI_MAP")]
pub type GpioInterruptProNmiMap = crate::Reg<gpio_interrupt_pro_nmi_map::GpioInterruptProNmiMapSpec>;
#[doc = "gpio_pro intr map register"]
pub mod gpio_interrupt_pro_nmi_map;
#[doc = "SPI_INTR_1_MAP (rw) register accessor: gpio_pro_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_intr_1_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_intr_1_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_intr_1_map`] module"]
#[doc(alias = "SPI_INTR_1_MAP")]
pub type SpiIntr1Map = crate::Reg<spi_intr_1_map::SpiIntr1MapSpec>;
#[doc = "gpio_pro_nmi intr map register"]
pub mod spi_intr_1_map;
#[doc = "SPI_INTR_2_MAP (rw) register accessor: spi1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_intr_2_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_intr_2_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_intr_2_map`] module"]
#[doc(alias = "SPI_INTR_2_MAP")]
pub type SpiIntr2Map = crate::Reg<spi_intr_2_map::SpiIntr2MapSpec>;
#[doc = "spi1 intr map register"]
pub mod spi_intr_2_map;
#[doc = "I2S1_INT_MAP (rw) register accessor: spi2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2s1_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2s1_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2s1_int_map`] module"]
#[doc(alias = "I2S1_INT_MAP")]
pub type I2s1IntMap = crate::Reg<i2s1_int_map::I2s1IntMapSpec>;
#[doc = "spi2 intr map register"]
pub mod i2s1_int_map;
#[doc = "UART_INTR_MAP (rw) register accessor: i2s1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uart_intr_map`] module"]
#[doc(alias = "UART_INTR_MAP")]
pub type UartIntrMap = crate::Reg<uart_intr_map::UartIntrMapSpec>;
#[doc = "i2s1 intr map register"]
pub mod uart_intr_map;
#[doc = "UART1_INTR_MAP (rw) register accessor: uart1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart1_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart1_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@uart1_intr_map`] module"]
#[doc(alias = "UART1_INTR_MAP")]
pub type Uart1IntrMap = crate::Reg<uart1_intr_map::Uart1IntrMapSpec>;
#[doc = "uart1 intr map register"]
pub mod uart1_intr_map;
#[doc = "LEDC_INT_MAP (rw) register accessor: ledc intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`ledc_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ledc_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ledc_int_map`] module"]
#[doc(alias = "LEDC_INT_MAP")]
pub type LedcIntMap = crate::Reg<ledc_int_map::LedcIntMapSpec>;
#[doc = "ledc intr map register"]
pub mod ledc_int_map;
#[doc = "EFUSE_INT_MAP (rw) register accessor: efuse intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@efuse_int_map`] module"]
#[doc(alias = "EFUSE_INT_MAP")]
pub type EfuseIntMap = crate::Reg<efuse_int_map::EfuseIntMapSpec>;
#[doc = "efuse intr map register"]
pub mod efuse_int_map;
#[doc = "CAN_INT_MAP (rw) register accessor: can intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`can_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`can_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@can_int_map`] module"]
#[doc(alias = "CAN_INT_MAP")]
pub type CanIntMap = crate::Reg<can_int_map::CanIntMapSpec>;
#[doc = "can intr map register"]
pub mod can_int_map;
#[doc = "USB_INTR_MAP (rw) register accessor: usb intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_intr_map`] module"]
#[doc(alias = "USB_INTR_MAP")]
pub type UsbIntrMap = crate::Reg<usb_intr_map::UsbIntrMapSpec>;
#[doc = "usb intr map register"]
pub mod usb_intr_map;
#[doc = "RTC_CORE_INTR_MAP (rw) register accessor: rtc intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_core_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_core_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_core_intr_map`] module"]
#[doc(alias = "RTC_CORE_INTR_MAP")]
pub type RtcCoreIntrMap = crate::Reg<rtc_core_intr_map::RtcCoreIntrMapSpec>;
#[doc = "rtc intr map register"]
pub mod rtc_core_intr_map;
#[doc = "RMT_INTR_MAP (rw) register accessor: rmt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rmt_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rmt_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rmt_intr_map`] module"]
#[doc(alias = "RMT_INTR_MAP")]
pub type RmtIntrMap = crate::Reg<rmt_intr_map::RmtIntrMapSpec>;
#[doc = "rmt intr map register"]
pub mod rmt_intr_map;
#[doc = "I2C_EXT0_INTR_MAP (rw) register accessor: i2c intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_ext0_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_ext0_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2c_ext0_intr_map`] module"]
#[doc(alias = "I2C_EXT0_INTR_MAP")]
pub type I2cExt0IntrMap = crate::Reg<i2c_ext0_intr_map::I2cExt0IntrMapSpec>;
#[doc = "i2c intr map register"]
pub mod i2c_ext0_intr_map;
#[doc = "TIMER_INT1_MAP (rw) register accessor: timer1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_int1_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_int1_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_int1_map`] module"]
#[doc(alias = "TIMER_INT1_MAP")]
pub type TimerInt1Map = crate::Reg<timer_int1_map::TimerInt1MapSpec>;
#[doc = "timer1 intr map register"]
pub mod timer_int1_map;
#[doc = "TIMER_INT2_MAP (rw) register accessor: timer2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_int2_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_int2_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_int2_map`] module"]
#[doc(alias = "TIMER_INT2_MAP")]
pub type TimerInt2Map = crate::Reg<timer_int2_map::TimerInt2MapSpec>;
#[doc = "timer2 intr map register"]
pub mod timer_int2_map;
#[doc = "TG_T0_INT_MAP (rw) register accessor: tg to intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg_t0_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg_t0_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tg_t0_int_map`] module"]
#[doc(alias = "TG_T0_INT_MAP")]
pub type TgT0IntMap = crate::Reg<tg_t0_int_map::TgT0IntMapSpec>;
#[doc = "tg to intr map register"]
pub mod tg_t0_int_map;
#[doc = "TG_WDT_INT_MAP (rw) register accessor: tg wdt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg_wdt_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg_wdt_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tg_wdt_int_map`] module"]
#[doc(alias = "TG_WDT_INT_MAP")]
pub type TgWdtIntMap = crate::Reg<tg_wdt_int_map::TgWdtIntMapSpec>;
#[doc = "tg wdt intr map register"]
pub mod tg_wdt_int_map;
#[doc = "TG1_T0_INT_MAP (rw) register accessor: tg1 to intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg1_t0_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg1_t0_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tg1_t0_int_map`] module"]
#[doc(alias = "TG1_T0_INT_MAP")]
pub type Tg1T0IntMap = crate::Reg<tg1_t0_int_map::Tg1T0IntMapSpec>;
#[doc = "tg1 to intr map register"]
pub mod tg1_t0_int_map;
#[doc = "TG1_WDT_INT_MAP (rw) register accessor: tg1 wdt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg1_wdt_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg1_wdt_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tg1_wdt_int_map`] module"]
#[doc(alias = "TG1_WDT_INT_MAP")]
pub type Tg1WdtIntMap = crate::Reg<tg1_wdt_int_map::Tg1WdtIntMapSpec>;
#[doc = "tg1 wdt intr map register"]
pub mod tg1_wdt_int_map;
#[doc = "CACHE_IA_INT_MAP (rw) register accessor: cache ia intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_ia_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_ia_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_ia_int_map`] module"]
#[doc(alias = "CACHE_IA_INT_MAP")]
pub type CacheIaIntMap = crate::Reg<cache_ia_int_map::CacheIaIntMapSpec>;
#[doc = "cache ia intr map register"]
pub mod cache_ia_int_map;
#[doc = "SYSTIMER_TARGET0_INT_MAP (rw) register accessor: systimer intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target0_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target0_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimer_target0_int_map`] module"]
#[doc(alias = "SYSTIMER_TARGET0_INT_MAP")]
pub type SystimerTarget0IntMap = crate::Reg<systimer_target0_int_map::SystimerTarget0IntMapSpec>;
#[doc = "systimer intr map register"]
pub mod systimer_target0_int_map;
#[doc = "SYSTIMER_TARGET1_INT_MAP (rw) register accessor: systimer target1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target1_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target1_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimer_target1_int_map`] module"]
#[doc(alias = "SYSTIMER_TARGET1_INT_MAP")]
pub type SystimerTarget1IntMap = crate::Reg<systimer_target1_int_map::SystimerTarget1IntMapSpec>;
#[doc = "systimer target1 intr map register"]
pub mod systimer_target1_int_map;
#[doc = "SYSTIMER_TARGET2_INT_MAP (rw) register accessor: systimer target2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target2_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target2_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systimer_target2_int_map`] module"]
#[doc(alias = "SYSTIMER_TARGET2_INT_MAP")]
pub type SystimerTarget2IntMap = crate::Reg<systimer_target2_int_map::SystimerTarget2IntMapSpec>;
#[doc = "systimer target2 intr map register"]
pub mod systimer_target2_int_map;
#[doc = "SPI_MEM_REJECT_INTR_MAP (rw) register accessor: spi mem reject intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_reject_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_mem_reject_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_mem_reject_intr_map`] module"]
#[doc(alias = "SPI_MEM_REJECT_INTR_MAP")]
pub type SpiMemRejectIntrMap = crate::Reg<spi_mem_reject_intr_map::SpiMemRejectIntrMapSpec>;
#[doc = "spi mem reject intr map register"]
pub mod spi_mem_reject_intr_map;
#[doc = "ICACHE_PRELOAD_INT_MAP (rw) register accessor: icache perload intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_preload_int_map`] module"]
#[doc(alias = "ICACHE_PRELOAD_INT_MAP")]
pub type IcachePreloadIntMap = crate::Reg<icache_preload_int_map::IcachePreloadIntMapSpec>;
#[doc = "icache perload intr map register"]
pub mod icache_preload_int_map;
#[doc = "ICACHE_SYNC_INT_MAP (rw) register accessor: icache sync intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_sync_int_map`] module"]
#[doc(alias = "ICACHE_SYNC_INT_MAP")]
pub type IcacheSyncIntMap = crate::Reg<icache_sync_int_map::IcacheSyncIntMapSpec>;
#[doc = "icache sync intr map register"]
pub mod icache_sync_int_map;
#[doc = "APB_ADC_INT_MAP (rw) register accessor: adc intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_adc_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_adc_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb_adc_int_map`] module"]
#[doc(alias = "APB_ADC_INT_MAP")]
pub type ApbAdcIntMap = crate::Reg<apb_adc_int_map::ApbAdcIntMapSpec>;
#[doc = "adc intr map register"]
pub mod apb_adc_int_map;
#[doc = "DMA_CH0_INT_MAP (rw) register accessor: dma ch0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_ch0_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_ch0_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_ch0_int_map`] module"]
#[doc(alias = "DMA_CH0_INT_MAP")]
pub type DmaCh0IntMap = crate::Reg<dma_ch0_int_map::DmaCh0IntMapSpec>;
#[doc = "dma ch0 intr map register"]
pub mod dma_ch0_int_map;
#[doc = "DMA_CH1_INT_MAP (rw) register accessor: dma ch1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_ch1_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_ch1_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_ch1_int_map`] module"]
#[doc(alias = "DMA_CH1_INT_MAP")]
pub type DmaCh1IntMap = crate::Reg<dma_ch1_int_map::DmaCh1IntMapSpec>;
#[doc = "dma ch1 intr map register"]
pub mod dma_ch1_int_map;
#[doc = "DMA_CH2_INT_MAP (rw) register accessor: dma ch2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_ch2_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_ch2_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_ch2_int_map`] module"]
#[doc(alias = "DMA_CH2_INT_MAP")]
pub type DmaCh2IntMap = crate::Reg<dma_ch2_int_map::DmaCh2IntMapSpec>;
#[doc = "dma ch2 intr map register"]
pub mod dma_ch2_int_map;
#[doc = "RSA_INT_MAP (rw) register accessor: rsa intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rsa_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsa_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rsa_int_map`] module"]
#[doc(alias = "RSA_INT_MAP")]
pub type RsaIntMap = crate::Reg<rsa_int_map::RsaIntMapSpec>;
#[doc = "rsa intr map register"]
pub mod rsa_int_map;
#[doc = "AES_INT_MAP (rw) register accessor: aes intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`aes_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aes_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aes_int_map`] module"]
#[doc(alias = "AES_INT_MAP")]
pub type AesIntMap = crate::Reg<aes_int_map::AesIntMapSpec>;
#[doc = "aes intr map register"]
pub mod aes_int_map;
#[doc = "SHA_INT_MAP (rw) register accessor: sha intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`sha_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sha_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sha_int_map`] module"]
#[doc(alias = "SHA_INT_MAP")]
pub type ShaIntMap = crate::Reg<sha_int_map::ShaIntMapSpec>;
#[doc = "sha intr map register"]
pub mod sha_int_map;
#[doc = "CPU_INTR_FROM_CPU_0_MAP (rw) register accessor: cpu from cpu 0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_0_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_0_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_0_map`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_0_MAP")]
pub type CpuIntrFromCpu0Map = crate::Reg<cpu_intr_from_cpu_0_map::CpuIntrFromCpu0MapSpec>;
#[doc = "cpu from cpu 0 intr map register"]
pub mod cpu_intr_from_cpu_0_map;
#[doc = "CPU_INTR_FROM_CPU_1_MAP (rw) register accessor: cpu from cpu 0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_1_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_1_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_1_map`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_1_MAP")]
pub type CpuIntrFromCpu1Map = crate::Reg<cpu_intr_from_cpu_1_map::CpuIntrFromCpu1MapSpec>;
#[doc = "cpu from cpu 0 intr map register"]
pub mod cpu_intr_from_cpu_1_map;
#[doc = "CPU_INTR_FROM_CPU_2_MAP (rw) register accessor: cpu from cpu 1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_2_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_2_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_2_map`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_2_MAP")]
pub type CpuIntrFromCpu2Map = crate::Reg<cpu_intr_from_cpu_2_map::CpuIntrFromCpu2MapSpec>;
#[doc = "cpu from cpu 1 intr map register"]
pub mod cpu_intr_from_cpu_2_map;
#[doc = "CPU_INTR_FROM_CPU_3_MAP (rw) register accessor: cpu from cpu 3 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_3_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_3_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_3_map`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_3_MAP")]
pub type CpuIntrFromCpu3Map = crate::Reg<cpu_intr_from_cpu_3_map::CpuIntrFromCpu3MapSpec>;
#[doc = "cpu from cpu 3 intr map register"]
pub mod cpu_intr_from_cpu_3_map;
#[doc = "ASSIST_DEBUG_INTR_MAP (rw) register accessor: assist debug intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`assist_debug_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`assist_debug_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@assist_debug_intr_map`] module"]
#[doc(alias = "ASSIST_DEBUG_INTR_MAP")]
pub type AssistDebugIntrMap = crate::Reg<assist_debug_intr_map::AssistDebugIntrMapSpec>;
#[doc = "assist debug intr map register"]
pub mod assist_debug_intr_map;
#[doc = "DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP (rw) register accessor: dma pms violatile intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_violate_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_violate_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_pms_monitor_violate_intr_map`] module"]
#[doc(alias = "DMA_APBPERI_PMS_MONITOR_VIOLATE_INTR_MAP")]
pub type DmaApbperiPmsMonitorViolateIntrMap =
    crate::Reg<dma_apbperi_pms_monitor_violate_intr_map::DmaApbperiPmsMonitorViolateIntrMapSpec>;
#[doc = "dma pms violatile intr map register"]
pub mod dma_apbperi_pms_monitor_violate_intr_map;
#[doc = "CORE_0_IRAM0_PMS_MONITOR_VIOLATE_INTR_MAP (rw) register accessor: iram0 pms violatile intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_pms_monitor_violate_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_iram0_pms_monitor_violate_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_pms_monitor_violate_intr_map`] module"]
#[doc(alias = "CORE_0_IRAM0_PMS_MONITOR_VIOLATE_INTR_MAP")]
pub type Core0Iram0PmsMonitorViolateIntrMap =
    crate::Reg<core_0_iram0_pms_monitor_violate_intr_map::Core0Iram0PmsMonitorViolateIntrMapSpec>;
#[doc = "iram0 pms violatile intr map register"]
pub mod core_0_iram0_pms_monitor_violate_intr_map;
#[doc = "CORE_0_DRAM0_PMS_MONITOR_VIOLATE_INTR_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_violate_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_dram0_pms_monitor_violate_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_pms_monitor_violate_intr_map`] module"]
#[doc(alias = "CORE_0_DRAM0_PMS_MONITOR_VIOLATE_INTR_MAP")]
pub type Core0Dram0PmsMonitorViolateIntrMap =
    crate::Reg<core_0_dram0_pms_monitor_violate_intr_map::Core0Dram0PmsMonitorViolateIntrMapSpec>;
#[doc = "mac intr map register"]
pub mod core_0_dram0_pms_monitor_violate_intr_map;
#[doc = "CORE_0_PIF_PMS_MONITOR_VIOLATE_INTR_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_violate_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_violate_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_violate_intr_map`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_VIOLATE_INTR_MAP")]
pub type Core0PifPmsMonitorViolateIntrMap =
    crate::Reg<core_0_pif_pms_monitor_violate_intr_map::Core0PifPmsMonitorViolateIntrMapSpec>;
#[doc = "mac intr map register"]
pub mod core_0_pif_pms_monitor_violate_intr_map;
#[doc = "CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_violate_size_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_violate_size_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_violate_size_intr_map`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_VIOLATE_SIZE_INTR_MAP")]
pub type Core0PifPmsMonitorViolateSizeIntrMap =
    crate::Reg<core_0_pif_pms_monitor_violate_size_intr_map::Core0PifPmsMonitorViolateSizeIntrMapSpec>;
#[doc = "mac intr map register"]
pub mod core_0_pif_pms_monitor_violate_size_intr_map;
#[doc = "BACKUP_PMS_VIOLATE_INTR_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_pms_violate_intr_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_pms_violate_intr_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_pms_violate_intr_map`] module"]
#[doc(alias = "BACKUP_PMS_VIOLATE_INTR_MAP")]
pub type BackupPmsViolateIntrMap = crate::Reg<backup_pms_violate_intr_map::BackupPmsViolateIntrMapSpec>;
#[doc = "mac intr map register"]
pub mod backup_pms_violate_intr_map;
#[doc = "CACHE_CORE0_ACS_INT_MAP (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_core0_acs_int_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_core0_acs_int_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_core0_acs_int_map`] module"]
#[doc(alias = "CACHE_CORE0_ACS_INT_MAP")]
pub type CacheCore0AcsIntMap = crate::Reg<cache_core0_acs_int_map::CacheCore0AcsIntMapSpec>;
#[doc = "mac intr map register"]
pub mod cache_core0_acs_int_map;
#[doc = "INTR_STATUS_REG_0 (r) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status_reg_0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intr_status_reg_0`] module"]
#[doc(alias = "INTR_STATUS_REG_0")]
pub type IntrStatusReg0 = crate::Reg<intr_status_reg_0::IntrStatusReg0Spec>;
#[doc = "mac intr map register"]
pub mod intr_status_reg_0;
#[doc = "INTR_STATUS_REG_1 (r) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status_reg_1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intr_status_reg_1`] module"]
#[doc(alias = "INTR_STATUS_REG_1")]
pub type IntrStatusReg1 = crate::Reg<intr_status_reg_1::IntrStatusReg1Spec>;
#[doc = "mac intr map register"]
pub mod intr_status_reg_1;
#[doc = "CLOCK_GATE (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`clock_gate::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock_gate::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock_gate`] module"]
#[doc(alias = "CLOCK_GATE")]
pub type ClockGate = crate::Reg<clock_gate::ClockGateSpec>;
#[doc = "mac intr map register"]
pub mod clock_gate;
#[doc = "CPU_INT_ENABLE (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_enable`] module"]
#[doc(alias = "CPU_INT_ENABLE")]
pub type CpuIntEnable = crate::Reg<cpu_int_enable::CpuIntEnableSpec>;
#[doc = "mac intr map register"]
pub mod cpu_int_enable;
#[doc = "CPU_INT_TYPE (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_type::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_type::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_type`] module"]
#[doc(alias = "CPU_INT_TYPE")]
pub type CpuIntType = crate::Reg<cpu_int_type::CpuIntTypeSpec>;
#[doc = "mac intr map register"]
pub mod cpu_int_type;
#[doc = "CPU_INT_CLEAR (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_clear::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_clear::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_clear`] module"]
#[doc(alias = "CPU_INT_CLEAR")]
pub type CpuIntClear = crate::Reg<cpu_int_clear::CpuIntClearSpec>;
#[doc = "mac intr map register"]
pub mod cpu_int_clear;
#[doc = "CPU_INT_EIP_STATUS (r) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_eip_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_eip_status`] module"]
#[doc(alias = "CPU_INT_EIP_STATUS")]
pub type CpuIntEipStatus = crate::Reg<cpu_int_eip_status::CpuIntEipStatusSpec>;
#[doc = "mac intr map register"]
pub mod cpu_int_eip_status;
#[doc = "CPU_INT_PRI_0 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_0`] module"]
#[doc(alias = "CPU_INT_PRI_0")]
pub type CpuIntPri0 = crate::Reg<cpu_int_pri_0::CpuIntPri0Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_0;
#[doc = "CPU_INT_PRI_1 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_1`] module"]
#[doc(alias = "CPU_INT_PRI_1")]
pub type CpuIntPri1 = crate::Reg<cpu_int_pri_1::CpuIntPri1Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_1;
#[doc = "CPU_INT_PRI_2 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_2`] module"]
#[doc(alias = "CPU_INT_PRI_2")]
pub type CpuIntPri2 = crate::Reg<cpu_int_pri_2::CpuIntPri2Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_2;
#[doc = "CPU_INT_PRI_3 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_3`] module"]
#[doc(alias = "CPU_INT_PRI_3")]
pub type CpuIntPri3 = crate::Reg<cpu_int_pri_3::CpuIntPri3Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_3;
#[doc = "CPU_INT_PRI_4 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_4`] module"]
#[doc(alias = "CPU_INT_PRI_4")]
pub type CpuIntPri4 = crate::Reg<cpu_int_pri_4::CpuIntPri4Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_4;
#[doc = "CPU_INT_PRI_5 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_5`] module"]
#[doc(alias = "CPU_INT_PRI_5")]
pub type CpuIntPri5 = crate::Reg<cpu_int_pri_5::CpuIntPri5Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_5;
#[doc = "CPU_INT_PRI_6 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_6`] module"]
#[doc(alias = "CPU_INT_PRI_6")]
pub type CpuIntPri6 = crate::Reg<cpu_int_pri_6::CpuIntPri6Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_6;
#[doc = "CPU_INT_PRI_7 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_7`] module"]
#[doc(alias = "CPU_INT_PRI_7")]
pub type CpuIntPri7 = crate::Reg<cpu_int_pri_7::CpuIntPri7Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_7;
#[doc = "CPU_INT_PRI_8 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_8`] module"]
#[doc(alias = "CPU_INT_PRI_8")]
pub type CpuIntPri8 = crate::Reg<cpu_int_pri_8::CpuIntPri8Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_8;
#[doc = "CPU_INT_PRI_9 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_9`] module"]
#[doc(alias = "CPU_INT_PRI_9")]
pub type CpuIntPri9 = crate::Reg<cpu_int_pri_9::CpuIntPri9Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_9;
#[doc = "CPU_INT_PRI_10 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_10`] module"]
#[doc(alias = "CPU_INT_PRI_10")]
pub type CpuIntPri10 = crate::Reg<cpu_int_pri_10::CpuIntPri10Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_10;
#[doc = "CPU_INT_PRI_11 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_11`] module"]
#[doc(alias = "CPU_INT_PRI_11")]
pub type CpuIntPri11 = crate::Reg<cpu_int_pri_11::CpuIntPri11Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_11;
#[doc = "CPU_INT_PRI_12 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_12`] module"]
#[doc(alias = "CPU_INT_PRI_12")]
pub type CpuIntPri12 = crate::Reg<cpu_int_pri_12::CpuIntPri12Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_12;
#[doc = "CPU_INT_PRI_13 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_13`] module"]
#[doc(alias = "CPU_INT_PRI_13")]
pub type CpuIntPri13 = crate::Reg<cpu_int_pri_13::CpuIntPri13Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_13;
#[doc = "CPU_INT_PRI_14 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_14`] module"]
#[doc(alias = "CPU_INT_PRI_14")]
pub type CpuIntPri14 = crate::Reg<cpu_int_pri_14::CpuIntPri14Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_14;
#[doc = "CPU_INT_PRI_15 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_15`] module"]
#[doc(alias = "CPU_INT_PRI_15")]
pub type CpuIntPri15 = crate::Reg<cpu_int_pri_15::CpuIntPri15Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_15;
#[doc = "CPU_INT_PRI_16 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_16`] module"]
#[doc(alias = "CPU_INT_PRI_16")]
pub type CpuIntPri16 = crate::Reg<cpu_int_pri_16::CpuIntPri16Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_16;
#[doc = "CPU_INT_PRI_17 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_17`] module"]
#[doc(alias = "CPU_INT_PRI_17")]
pub type CpuIntPri17 = crate::Reg<cpu_int_pri_17::CpuIntPri17Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_17;
#[doc = "CPU_INT_PRI_18 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_18`] module"]
#[doc(alias = "CPU_INT_PRI_18")]
pub type CpuIntPri18 = crate::Reg<cpu_int_pri_18::CpuIntPri18Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_18;
#[doc = "CPU_INT_PRI_19 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_19`] module"]
#[doc(alias = "CPU_INT_PRI_19")]
pub type CpuIntPri19 = crate::Reg<cpu_int_pri_19::CpuIntPri19Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_19;
#[doc = "CPU_INT_PRI_20 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_20::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_20::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_20`] module"]
#[doc(alias = "CPU_INT_PRI_20")]
pub type CpuIntPri20 = crate::Reg<cpu_int_pri_20::CpuIntPri20Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_20;
#[doc = "CPU_INT_PRI_21 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_21::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_21::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_21`] module"]
#[doc(alias = "CPU_INT_PRI_21")]
pub type CpuIntPri21 = crate::Reg<cpu_int_pri_21::CpuIntPri21Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_21;
#[doc = "CPU_INT_PRI_22 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_22::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_22::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_22`] module"]
#[doc(alias = "CPU_INT_PRI_22")]
pub type CpuIntPri22 = crate::Reg<cpu_int_pri_22::CpuIntPri22Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_22;
#[doc = "CPU_INT_PRI_23 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_23::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_23::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_23`] module"]
#[doc(alias = "CPU_INT_PRI_23")]
pub type CpuIntPri23 = crate::Reg<cpu_int_pri_23::CpuIntPri23Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_23;
#[doc = "CPU_INT_PRI_24 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_24::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_24::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_24`] module"]
#[doc(alias = "CPU_INT_PRI_24")]
pub type CpuIntPri24 = crate::Reg<cpu_int_pri_24::CpuIntPri24Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_24;
#[doc = "CPU_INT_PRI_25 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_25::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_25::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_25`] module"]
#[doc(alias = "CPU_INT_PRI_25")]
pub type CpuIntPri25 = crate::Reg<cpu_int_pri_25::CpuIntPri25Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_25;
#[doc = "CPU_INT_PRI_26 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_26::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_26::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_26`] module"]
#[doc(alias = "CPU_INT_PRI_26")]
pub type CpuIntPri26 = crate::Reg<cpu_int_pri_26::CpuIntPri26Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_26;
#[doc = "CPU_INT_PRI_27 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_27::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_27::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_27`] module"]
#[doc(alias = "CPU_INT_PRI_27")]
pub type CpuIntPri27 = crate::Reg<cpu_int_pri_27::CpuIntPri27Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_27;
#[doc = "CPU_INT_PRI_28 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_28::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_28::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_28`] module"]
#[doc(alias = "CPU_INT_PRI_28")]
pub type CpuIntPri28 = crate::Reg<cpu_int_pri_28::CpuIntPri28Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_28;
#[doc = "CPU_INT_PRI_29 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_29::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_29::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_29`] module"]
#[doc(alias = "CPU_INT_PRI_29")]
pub type CpuIntPri29 = crate::Reg<cpu_int_pri_29::CpuIntPri29Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_29;
#[doc = "CPU_INT_PRI_30 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_30::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_30::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_30`] module"]
#[doc(alias = "CPU_INT_PRI_30")]
pub type CpuIntPri30 = crate::Reg<cpu_int_pri_30::CpuIntPri30Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_30;
#[doc = "CPU_INT_PRI_31 (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_31::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_31::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_pri_31`] module"]
#[doc(alias = "CPU_INT_PRI_31")]
pub type CpuIntPri31 = crate::Reg<cpu_int_pri_31::CpuIntPri31Spec>;
#[doc = "mac intr map register"]
pub mod cpu_int_pri_31;
#[doc = "CPU_INT_THRESH (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_thresh::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_thresh::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_int_thresh`] module"]
#[doc(alias = "CPU_INT_THRESH")]
pub type CpuIntThresh = crate::Reg<cpu_int_thresh::CpuIntThreshSpec>;
#[doc = "mac intr map register"]
pub mod cpu_int_thresh;
#[doc = "INTERRUPT_REG_DATE (rw) register accessor: mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_reg_date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_reg_date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_reg_date`] module"]
#[doc(alias = "INTERRUPT_REG_DATE")]
pub type InterruptRegDate = crate::Reg<interrupt_reg_date::InterruptRegDateSpec>;
#[doc = "mac intr map register"]
pub mod interrupt_reg_date;
