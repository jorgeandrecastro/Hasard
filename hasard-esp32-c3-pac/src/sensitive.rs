#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    rom_table_lock: RomTableLock,
    rom_table: RomTable,
    privilege_mode_sel_lock: PrivilegeModeSelLock,
    privilege_mode_sel: PrivilegeModeSel,
    apb_peripheral_access_0: ApbPeripheralAccess0,
    apb_peripheral_access_1: ApbPeripheralAccess1,
    internal_sram_usage_0: InternalSramUsage0,
    internal_sram_usage_1: InternalSramUsage1,
    internal_sram_usage_3: InternalSramUsage3,
    internal_sram_usage_4: InternalSramUsage4,
    cache_tag_access_0: CacheTagAccess0,
    cache_tag_access_1: CacheTagAccess1,
    cache_mmu_access_0: CacheMmuAccess0,
    cache_mmu_access_1: CacheMmuAccess1,
    dma_apbperi_spi2_pms_constrain_0: DmaApbperiSpi2PmsConstrain0,
    dma_apbperi_spi2_pms_constrain_1: DmaApbperiSpi2PmsConstrain1,
    dma_apbperi_uchi0_pms_constrain_0: DmaApbperiUchi0PmsConstrain0,
    dma_apbperi_uchi0_pms_constrain_1: DmaApbperiUchi0PmsConstrain1,
    dma_apbperi_i2s0_pms_constrain_0: DmaApbperiI2s0PmsConstrain0,
    dma_apbperi_i2s0_pms_constrain_1: DmaApbperiI2s0PmsConstrain1,
    dma_apbperi_mac_pms_constrain_0: DmaApbperiMacPmsConstrain0,
    dma_apbperi_mac_pms_constrain_1: DmaApbperiMacPmsConstrain1,
    dma_apbperi_backup_pms_constrain_0: DmaApbperiBackupPmsConstrain0,
    dma_apbperi_backup_pms_constrain_1: DmaApbperiBackupPmsConstrain1,
    dma_apbperi_lc_pms_constrain_0: DmaApbperiLcPmsConstrain0,
    dma_apbperi_lc_pms_constrain_1: DmaApbperiLcPmsConstrain1,
    dma_apbperi_aes_pms_constrain_0: DmaApbperiAesPmsConstrain0,
    dma_apbperi_aes_pms_constrain_1: DmaApbperiAesPmsConstrain1,
    dma_apbperi_sha_pms_constrain_0: DmaApbperiShaPmsConstrain0,
    dma_apbperi_sha_pms_constrain_1: DmaApbperiShaPmsConstrain1,
    dma_apbperi_adc_dac_pms_constrain_0: DmaApbperiAdcDacPmsConstrain0,
    dma_apbperi_adc_dac_pms_constrain_1: DmaApbperiAdcDacPmsConstrain1,
    dma_apbperi_pms_monitor_0: DmaApbperiPmsMonitor0,
    dma_apbperi_pms_monitor_1: DmaApbperiPmsMonitor1,
    dma_apbperi_pms_monitor_2: DmaApbperiPmsMonitor2,
    dma_apbperi_pms_monitor_3: DmaApbperiPmsMonitor3,
    core_x_iram0_dram0_dma_split_line_constrain_0: CoreXIram0Dram0DmaSplitLineConstrain0,
    core_x_iram0_dram0_dma_split_line_constrain_1: CoreXIram0Dram0DmaSplitLineConstrain1,
    core_x_iram0_dram0_dma_split_line_constrain_2: CoreXIram0Dram0DmaSplitLineConstrain2,
    core_x_iram0_dram0_dma_split_line_constrain_3: CoreXIram0Dram0DmaSplitLineConstrain3,
    core_x_iram0_dram0_dma_split_line_constrain_4: CoreXIram0Dram0DmaSplitLineConstrain4,
    core_x_iram0_dram0_dma_split_line_constrain_5: CoreXIram0Dram0DmaSplitLineConstrain5,
    core_x_iram0_pms_constrain_0: CoreXIram0PmsConstrain0,
    core_x_iram0_pms_constrain_1: CoreXIram0PmsConstrain1,
    core_x_iram0_pms_constrain_2: CoreXIram0PmsConstrain2,
    core_0_iram0_pms_monitor_0: Core0Iram0PmsMonitor0,
    core_0_iram0_pms_monitor_1: Core0Iram0PmsMonitor1,
    core_0_iram0_pms_monitor_2: Core0Iram0PmsMonitor2,
    core_x_dram0_pms_constrain_0: CoreXDram0PmsConstrain0,
    core_x_dram0_pms_constrain_1: CoreXDram0PmsConstrain1,
    core_0_dram0_pms_monitor_0: Core0Dram0PmsMonitor0,
    core_0_dram0_pms_monitor_1: Core0Dram0PmsMonitor1,
    core_0_dram0_pms_monitor_2: Core0Dram0PmsMonitor2,
    core_0_dram0_pms_monitor_3: Core0Dram0PmsMonitor3,
    core_0_pif_pms_constrain_0: Core0PifPmsConstrain0,
    core_0_pif_pms_constrain_1: Core0PifPmsConstrain1,
    core_0_pif_pms_constrain_2: Core0PifPmsConstrain2,
    core_0_pif_pms_constrain_3: Core0PifPmsConstrain3,
    core_0_pif_pms_constrain_4: Core0PifPmsConstrain4,
    core_0_pif_pms_constrain_5: Core0PifPmsConstrain5,
    core_0_pif_pms_constrain_6: Core0PifPmsConstrain6,
    core_0_pif_pms_constrain_7: Core0PifPmsConstrain7,
    core_0_pif_pms_constrain_8: Core0PifPmsConstrain8,
    core_0_pif_pms_constrain_9: Core0PifPmsConstrain9,
    core_0_pif_pms_constrain_10: Core0PifPmsConstrain10,
    region_pms_constrain_0: RegionPmsConstrain0,
    region_pms_constrain_1: RegionPmsConstrain1,
    region_pms_constrain_2: RegionPmsConstrain2,
    region_pms_constrain_3: RegionPmsConstrain3,
    region_pms_constrain_4: RegionPmsConstrain4,
    region_pms_constrain_5: RegionPmsConstrain5,
    region_pms_constrain_6: RegionPmsConstrain6,
    region_pms_constrain_7: RegionPmsConstrain7,
    region_pms_constrain_8: RegionPmsConstrain8,
    region_pms_constrain_9: RegionPmsConstrain9,
    region_pms_constrain_10: RegionPmsConstrain10,
    core_0_pif_pms_monitor_0: Core0PifPmsMonitor0,
    core_0_pif_pms_monitor_1: Core0PifPmsMonitor1,
    core_0_pif_pms_monitor_2: Core0PifPmsMonitor2,
    core_0_pif_pms_monitor_3: Core0PifPmsMonitor3,
    core_0_pif_pms_monitor_4: Core0PifPmsMonitor4,
    core_0_pif_pms_monitor_5: Core0PifPmsMonitor5,
    core_0_pif_pms_monitor_6: Core0PifPmsMonitor6,
    backup_bus_pms_constrain_0: BackupBusPmsConstrain0,
    backup_bus_pms_constrain_1: BackupBusPmsConstrain1,
    backup_bus_pms_constrain_2: BackupBusPmsConstrain2,
    backup_bus_pms_constrain_3: BackupBusPmsConstrain3,
    backup_bus_pms_constrain_4: BackupBusPmsConstrain4,
    backup_bus_pms_monitor_0: BackupBusPmsMonitor0,
    backup_bus_pms_monitor_1: BackupBusPmsMonitor1,
    backup_bus_pms_monitor_2: BackupBusPmsMonitor2,
    backup_bus_pms_monitor_3: BackupBusPmsMonitor3,
    clock_gate: ClockGate,
    _reserved93: [u8; 0x0e88],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - SENSITIVE_ROM_TABLE_LOCK_REG"]
    #[inline(always)]
    pub const fn rom_table_lock(&self) -> &RomTableLock {
        &self.rom_table_lock
    }
    #[doc = "0x04 - SENSITIVE_ROM_TABLE_REG"]
    #[inline(always)]
    pub const fn rom_table(&self) -> &RomTable {
        &self.rom_table
    }
    #[doc = "0x08 - SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG"]
    #[inline(always)]
    pub const fn privilege_mode_sel_lock(&self) -> &PrivilegeModeSelLock {
        &self.privilege_mode_sel_lock
    }
    #[doc = "0x0c - SENSITIVE_PRIVILEGE_MODE_SEL_REG"]
    #[inline(always)]
    pub const fn privilege_mode_sel(&self) -> &PrivilegeModeSel {
        &self.privilege_mode_sel
    }
    #[doc = "0x10 - SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn apb_peripheral_access_0(&self) -> &ApbPeripheralAccess0 {
        &self.apb_peripheral_access_0
    }
    #[doc = "0x14 - SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn apb_peripheral_access_1(&self) -> &ApbPeripheralAccess1 {
        &self.apb_peripheral_access_1
    }
    #[doc = "0x18 - SENSITIVE_INTERNAL_SRAM_USAGE_0_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_0(&self) -> &InternalSramUsage0 {
        &self.internal_sram_usage_0
    }
    #[doc = "0x1c - SENSITIVE_INTERNAL_SRAM_USAGE_1_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_1(&self) -> &InternalSramUsage1 {
        &self.internal_sram_usage_1
    }
    #[doc = "0x20 - SENSITIVE_INTERNAL_SRAM_USAGE_3_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_3(&self) -> &InternalSramUsage3 {
        &self.internal_sram_usage_3
    }
    #[doc = "0x24 - SENSITIVE_INTERNAL_SRAM_USAGE_4_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_4(&self) -> &InternalSramUsage4 {
        &self.internal_sram_usage_4
    }
    #[doc = "0x28 - SENSITIVE_CACHE_TAG_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn cache_tag_access_0(&self) -> &CacheTagAccess0 {
        &self.cache_tag_access_0
    }
    #[doc = "0x2c - SENSITIVE_CACHE_TAG_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn cache_tag_access_1(&self) -> &CacheTagAccess1 {
        &self.cache_tag_access_1
    }
    #[doc = "0x30 - SENSITIVE_CACHE_MMU_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn cache_mmu_access_0(&self) -> &CacheMmuAccess0 {
        &self.cache_mmu_access_0
    }
    #[doc = "0x34 - SENSITIVE_CACHE_MMU_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn cache_mmu_access_1(&self) -> &CacheMmuAccess1 {
        &self.cache_mmu_access_1
    }
    #[doc = "0x38 - SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_spi2_pms_constrain_0(&self) -> &DmaApbperiSpi2PmsConstrain0 {
        &self.dma_apbperi_spi2_pms_constrain_0
    }
    #[doc = "0x3c - SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_spi2_pms_constrain_1(&self) -> &DmaApbperiSpi2PmsConstrain1 {
        &self.dma_apbperi_spi2_pms_constrain_1
    }
    #[doc = "0x40 - SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_uchi0_pms_constrain_0(&self) -> &DmaApbperiUchi0PmsConstrain0 {
        &self.dma_apbperi_uchi0_pms_constrain_0
    }
    #[doc = "0x44 - SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_uchi0_pms_constrain_1(&self) -> &DmaApbperiUchi0PmsConstrain1 {
        &self.dma_apbperi_uchi0_pms_constrain_1
    }
    #[doc = "0x48 - SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_i2s0_pms_constrain_0(&self) -> &DmaApbperiI2s0PmsConstrain0 {
        &self.dma_apbperi_i2s0_pms_constrain_0
    }
    #[doc = "0x4c - SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_i2s0_pms_constrain_1(&self) -> &DmaApbperiI2s0PmsConstrain1 {
        &self.dma_apbperi_i2s0_pms_constrain_1
    }
    #[doc = "0x50 - SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_mac_pms_constrain_0(&self) -> &DmaApbperiMacPmsConstrain0 {
        &self.dma_apbperi_mac_pms_constrain_0
    }
    #[doc = "0x54 - SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_mac_pms_constrain_1(&self) -> &DmaApbperiMacPmsConstrain1 {
        &self.dma_apbperi_mac_pms_constrain_1
    }
    #[doc = "0x58 - SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_backup_pms_constrain_0(&self) -> &DmaApbperiBackupPmsConstrain0 {
        &self.dma_apbperi_backup_pms_constrain_0
    }
    #[doc = "0x5c - SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_backup_pms_constrain_1(&self) -> &DmaApbperiBackupPmsConstrain1 {
        &self.dma_apbperi_backup_pms_constrain_1
    }
    #[doc = "0x60 - SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_lc_pms_constrain_0(&self) -> &DmaApbperiLcPmsConstrain0 {
        &self.dma_apbperi_lc_pms_constrain_0
    }
    #[doc = "0x64 - SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_lc_pms_constrain_1(&self) -> &DmaApbperiLcPmsConstrain1 {
        &self.dma_apbperi_lc_pms_constrain_1
    }
    #[doc = "0x68 - SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_aes_pms_constrain_0(&self) -> &DmaApbperiAesPmsConstrain0 {
        &self.dma_apbperi_aes_pms_constrain_0
    }
    #[doc = "0x6c - SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_aes_pms_constrain_1(&self) -> &DmaApbperiAesPmsConstrain1 {
        &self.dma_apbperi_aes_pms_constrain_1
    }
    #[doc = "0x70 - SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_sha_pms_constrain_0(&self) -> &DmaApbperiShaPmsConstrain0 {
        &self.dma_apbperi_sha_pms_constrain_0
    }
    #[doc = "0x74 - SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_sha_pms_constrain_1(&self) -> &DmaApbperiShaPmsConstrain1 {
        &self.dma_apbperi_sha_pms_constrain_1
    }
    #[doc = "0x78 - SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_adc_dac_pms_constrain_0(&self) -> &DmaApbperiAdcDacPmsConstrain0 {
        &self.dma_apbperi_adc_dac_pms_constrain_0
    }
    #[doc = "0x7c - SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_adc_dac_pms_constrain_1(&self) -> &DmaApbperiAdcDacPmsConstrain1 {
        &self.dma_apbperi_adc_dac_pms_constrain_1
    }
    #[doc = "0x80 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_0(&self) -> &DmaApbperiPmsMonitor0 {
        &self.dma_apbperi_pms_monitor_0
    }
    #[doc = "0x84 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_1(&self) -> &DmaApbperiPmsMonitor1 {
        &self.dma_apbperi_pms_monitor_1
    }
    #[doc = "0x88 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_2(&self) -> &DmaApbperiPmsMonitor2 {
        &self.dma_apbperi_pms_monitor_2
    }
    #[doc = "0x8c - SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_3(&self) -> &DmaApbperiPmsMonitor3 {
        &self.dma_apbperi_pms_monitor_3
    }
    #[doc = "0x90 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_0(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain0 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_0
    }
    #[doc = "0x94 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_1(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain1 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_1
    }
    #[doc = "0x98 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_2(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain2 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_2
    }
    #[doc = "0x9c - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_3(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain3 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_3
    }
    #[doc = "0xa0 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_4(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain4 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_4
    }
    #[doc = "0xa4 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_5(&self) -> &CoreXIram0Dram0DmaSplitLineConstrain5 {
        &self.core_x_iram0_dram0_dma_split_line_constrain_5
    }
    #[doc = "0xa8 - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_0(&self) -> &CoreXIram0PmsConstrain0 {
        &self.core_x_iram0_pms_constrain_0
    }
    #[doc = "0xac - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_1(&self) -> &CoreXIram0PmsConstrain1 {
        &self.core_x_iram0_pms_constrain_1
    }
    #[doc = "0xb0 - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_2(&self) -> &CoreXIram0PmsConstrain2 {
        &self.core_x_iram0_pms_constrain_2
    }
    #[doc = "0xb4 - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_0(&self) -> &Core0Iram0PmsMonitor0 {
        &self.core_0_iram0_pms_monitor_0
    }
    #[doc = "0xb8 - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_1(&self) -> &Core0Iram0PmsMonitor1 {
        &self.core_0_iram0_pms_monitor_1
    }
    #[doc = "0xbc - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_2(&self) -> &Core0Iram0PmsMonitor2 {
        &self.core_0_iram0_pms_monitor_2
    }
    #[doc = "0xc0 - SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_0(&self) -> &CoreXDram0PmsConstrain0 {
        &self.core_x_dram0_pms_constrain_0
    }
    #[doc = "0xc4 - SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_1(&self) -> &CoreXDram0PmsConstrain1 {
        &self.core_x_dram0_pms_constrain_1
    }
    #[doc = "0xc8 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_0(&self) -> &Core0Dram0PmsMonitor0 {
        &self.core_0_dram0_pms_monitor_0
    }
    #[doc = "0xcc - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_1(&self) -> &Core0Dram0PmsMonitor1 {
        &self.core_0_dram0_pms_monitor_1
    }
    #[doc = "0xd0 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_2(&self) -> &Core0Dram0PmsMonitor2 {
        &self.core_0_dram0_pms_monitor_2
    }
    #[doc = "0xd4 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_3(&self) -> &Core0Dram0PmsMonitor3 {
        &self.core_0_dram0_pms_monitor_3
    }
    #[doc = "0xd8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_0(&self) -> &Core0PifPmsConstrain0 {
        &self.core_0_pif_pms_constrain_0
    }
    #[doc = "0xdc - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_1(&self) -> &Core0PifPmsConstrain1 {
        &self.core_0_pif_pms_constrain_1
    }
    #[doc = "0xe0 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_2(&self) -> &Core0PifPmsConstrain2 {
        &self.core_0_pif_pms_constrain_2
    }
    #[doc = "0xe4 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_3(&self) -> &Core0PifPmsConstrain3 {
        &self.core_0_pif_pms_constrain_3
    }
    #[doc = "0xe8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_4(&self) -> &Core0PifPmsConstrain4 {
        &self.core_0_pif_pms_constrain_4
    }
    #[doc = "0xec - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_5(&self) -> &Core0PifPmsConstrain5 {
        &self.core_0_pif_pms_constrain_5
    }
    #[doc = "0xf0 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_6(&self) -> &Core0PifPmsConstrain6 {
        &self.core_0_pif_pms_constrain_6
    }
    #[doc = "0xf4 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_7(&self) -> &Core0PifPmsConstrain7 {
        &self.core_0_pif_pms_constrain_7
    }
    #[doc = "0xf8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_8(&self) -> &Core0PifPmsConstrain8 {
        &self.core_0_pif_pms_constrain_8
    }
    #[doc = "0xfc - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_9(&self) -> &Core0PifPmsConstrain9 {
        &self.core_0_pif_pms_constrain_9
    }
    #[doc = "0x100 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_10(&self) -> &Core0PifPmsConstrain10 {
        &self.core_0_pif_pms_constrain_10
    }
    #[doc = "0x104 - SENSITIVE_REGION_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_0(&self) -> &RegionPmsConstrain0 {
        &self.region_pms_constrain_0
    }
    #[doc = "0x108 - SENSITIVE_REGION_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_1(&self) -> &RegionPmsConstrain1 {
        &self.region_pms_constrain_1
    }
    #[doc = "0x10c - SENSITIVE_REGION_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_2(&self) -> &RegionPmsConstrain2 {
        &self.region_pms_constrain_2
    }
    #[doc = "0x110 - SENSITIVE_REGION_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_3(&self) -> &RegionPmsConstrain3 {
        &self.region_pms_constrain_3
    }
    #[doc = "0x114 - SENSITIVE_REGION_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_4(&self) -> &RegionPmsConstrain4 {
        &self.region_pms_constrain_4
    }
    #[doc = "0x118 - SENSITIVE_REGION_PMS_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_5(&self) -> &RegionPmsConstrain5 {
        &self.region_pms_constrain_5
    }
    #[doc = "0x11c - SENSITIVE_REGION_PMS_CONSTRAIN_6_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_6(&self) -> &RegionPmsConstrain6 {
        &self.region_pms_constrain_6
    }
    #[doc = "0x120 - SENSITIVE_REGION_PMS_CONSTRAIN_7_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_7(&self) -> &RegionPmsConstrain7 {
        &self.region_pms_constrain_7
    }
    #[doc = "0x124 - SENSITIVE_REGION_PMS_CONSTRAIN_8_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_8(&self) -> &RegionPmsConstrain8 {
        &self.region_pms_constrain_8
    }
    #[doc = "0x128 - SENSITIVE_REGION_PMS_CONSTRAIN_9_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_9(&self) -> &RegionPmsConstrain9 {
        &self.region_pms_constrain_9
    }
    #[doc = "0x12c - SENSITIVE_REGION_PMS_CONSTRAIN_10_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_10(&self) -> &RegionPmsConstrain10 {
        &self.region_pms_constrain_10
    }
    #[doc = "0x130 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_0(&self) -> &Core0PifPmsMonitor0 {
        &self.core_0_pif_pms_monitor_0
    }
    #[doc = "0x134 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_1(&self) -> &Core0PifPmsMonitor1 {
        &self.core_0_pif_pms_monitor_1
    }
    #[doc = "0x138 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_2(&self) -> &Core0PifPmsMonitor2 {
        &self.core_0_pif_pms_monitor_2
    }
    #[doc = "0x13c - SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_3(&self) -> &Core0PifPmsMonitor3 {
        &self.core_0_pif_pms_monitor_3
    }
    #[doc = "0x140 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_4(&self) -> &Core0PifPmsMonitor4 {
        &self.core_0_pif_pms_monitor_4
    }
    #[doc = "0x144 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_5(&self) -> &Core0PifPmsMonitor5 {
        &self.core_0_pif_pms_monitor_5
    }
    #[doc = "0x148 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_6(&self) -> &Core0PifPmsMonitor6 {
        &self.core_0_pif_pms_monitor_6
    }
    #[doc = "0x14c - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_0(&self) -> &BackupBusPmsConstrain0 {
        &self.backup_bus_pms_constrain_0
    }
    #[doc = "0x150 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_1(&self) -> &BackupBusPmsConstrain1 {
        &self.backup_bus_pms_constrain_1
    }
    #[doc = "0x154 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_2(&self) -> &BackupBusPmsConstrain2 {
        &self.backup_bus_pms_constrain_2
    }
    #[doc = "0x158 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_3(&self) -> &BackupBusPmsConstrain3 {
        &self.backup_bus_pms_constrain_3
    }
    #[doc = "0x15c - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_4(&self) -> &BackupBusPmsConstrain4 {
        &self.backup_bus_pms_constrain_4
    }
    #[doc = "0x160 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_0(&self) -> &BackupBusPmsMonitor0 {
        &self.backup_bus_pms_monitor_0
    }
    #[doc = "0x164 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_1(&self) -> &BackupBusPmsMonitor1 {
        &self.backup_bus_pms_monitor_1
    }
    #[doc = "0x168 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_2(&self) -> &BackupBusPmsMonitor2 {
        &self.backup_bus_pms_monitor_2
    }
    #[doc = "0x16c - SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_3(&self) -> &BackupBusPmsMonitor3 {
        &self.backup_bus_pms_monitor_3
    }
    #[doc = "0x170 - SENSITIVE_CLOCK_GATE_REG_REG"]
    #[inline(always)]
    pub const fn clock_gate(&self) -> &ClockGate {
        &self.clock_gate
    }
    #[doc = "0xffc - SENSITIVE_DATE_REG"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "ROM_TABLE_LOCK (rw) register accessor: SENSITIVE_ROM_TABLE_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rom_table_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rom_table_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rom_table_lock`] module"]
#[doc(alias = "ROM_TABLE_LOCK")]
pub type RomTableLock = crate::Reg<rom_table_lock::RomTableLockSpec>;
#[doc = "SENSITIVE_ROM_TABLE_LOCK_REG"]
pub mod rom_table_lock;
#[doc = "ROM_TABLE (rw) register accessor: SENSITIVE_ROM_TABLE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rom_table::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rom_table::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rom_table`] module"]
#[doc(alias = "ROM_TABLE")]
pub type RomTable = crate::Reg<rom_table::RomTableSpec>;
#[doc = "SENSITIVE_ROM_TABLE_REG"]
pub mod rom_table;
#[doc = "PRIVILEGE_MODE_SEL_LOCK (rw) register accessor: SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`privilege_mode_sel_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privilege_mode_sel_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@privilege_mode_sel_lock`] module"]
#[doc(alias = "PRIVILEGE_MODE_SEL_LOCK")]
pub type PrivilegeModeSelLock = crate::Reg<privilege_mode_sel_lock::PrivilegeModeSelLockSpec>;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG"]
pub mod privilege_mode_sel_lock;
#[doc = "PRIVILEGE_MODE_SEL (rw) register accessor: SENSITIVE_PRIVILEGE_MODE_SEL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`privilege_mode_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privilege_mode_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@privilege_mode_sel`] module"]
#[doc(alias = "PRIVILEGE_MODE_SEL")]
pub type PrivilegeModeSel = crate::Reg<privilege_mode_sel::PrivilegeModeSelSpec>;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_REG"]
pub mod privilege_mode_sel;
#[doc = "APB_PERIPHERAL_ACCESS_0 (rw) register accessor: SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_peripheral_access_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_peripheral_access_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb_peripheral_access_0`] module"]
#[doc(alias = "APB_PERIPHERAL_ACCESS_0")]
pub type ApbPeripheralAccess0 = crate::Reg<apb_peripheral_access_0::ApbPeripheralAccess0Spec>;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG"]
pub mod apb_peripheral_access_0;
#[doc = "APB_PERIPHERAL_ACCESS_1 (rw) register accessor: SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_peripheral_access_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_peripheral_access_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb_peripheral_access_1`] module"]
#[doc(alias = "APB_PERIPHERAL_ACCESS_1")]
pub type ApbPeripheralAccess1 = crate::Reg<apb_peripheral_access_1::ApbPeripheralAccess1Spec>;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG"]
pub mod apb_peripheral_access_1;
#[doc = "INTERNAL_SRAM_USAGE_0 (rw) register accessor: SENSITIVE_INTERNAL_SRAM_USAGE_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@internal_sram_usage_0`] module"]
#[doc(alias = "INTERNAL_SRAM_USAGE_0")]
pub type InternalSramUsage0 = crate::Reg<internal_sram_usage_0::InternalSramUsage0Spec>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_0_REG"]
pub mod internal_sram_usage_0;
#[doc = "INTERNAL_SRAM_USAGE_1 (rw) register accessor: SENSITIVE_INTERNAL_SRAM_USAGE_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@internal_sram_usage_1`] module"]
#[doc(alias = "INTERNAL_SRAM_USAGE_1")]
pub type InternalSramUsage1 = crate::Reg<internal_sram_usage_1::InternalSramUsage1Spec>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_1_REG"]
pub mod internal_sram_usage_1;
#[doc = "INTERNAL_SRAM_USAGE_3 (rw) register accessor: SENSITIVE_INTERNAL_SRAM_USAGE_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@internal_sram_usage_3`] module"]
#[doc(alias = "INTERNAL_SRAM_USAGE_3")]
pub type InternalSramUsage3 = crate::Reg<internal_sram_usage_3::InternalSramUsage3Spec>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_3_REG"]
pub mod internal_sram_usage_3;
#[doc = "INTERNAL_SRAM_USAGE_4 (rw) register accessor: SENSITIVE_INTERNAL_SRAM_USAGE_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`internal_sram_usage_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`internal_sram_usage_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@internal_sram_usage_4`] module"]
#[doc(alias = "INTERNAL_SRAM_USAGE_4")]
pub type InternalSramUsage4 = crate::Reg<internal_sram_usage_4::InternalSramUsage4Spec>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_4_REG"]
pub mod internal_sram_usage_4;
#[doc = "CACHE_TAG_ACCESS_0 (rw) register accessor: SENSITIVE_CACHE_TAG_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_tag_access_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_tag_access_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_tag_access_0`] module"]
#[doc(alias = "CACHE_TAG_ACCESS_0")]
pub type CacheTagAccess0 = crate::Reg<cache_tag_access_0::CacheTagAccess0Spec>;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_0_REG"]
pub mod cache_tag_access_0;
#[doc = "CACHE_TAG_ACCESS_1 (rw) register accessor: SENSITIVE_CACHE_TAG_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_tag_access_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_tag_access_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_tag_access_1`] module"]
#[doc(alias = "CACHE_TAG_ACCESS_1")]
pub type CacheTagAccess1 = crate::Reg<cache_tag_access_1::CacheTagAccess1Spec>;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_1_REG"]
pub mod cache_tag_access_1;
#[doc = "CACHE_MMU_ACCESS_0 (rw) register accessor: SENSITIVE_CACHE_MMU_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_access_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_access_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_access_0`] module"]
#[doc(alias = "CACHE_MMU_ACCESS_0")]
pub type CacheMmuAccess0 = crate::Reg<cache_mmu_access_0::CacheMmuAccess0Spec>;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_0_REG"]
pub mod cache_mmu_access_0;
#[doc = "CACHE_MMU_ACCESS_1 (rw) register accessor: SENSITIVE_CACHE_MMU_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_access_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_access_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_access_1`] module"]
#[doc(alias = "CACHE_MMU_ACCESS_1")]
pub type CacheMmuAccess1 = crate::Reg<cache_mmu_access_1::CacheMmuAccess1Spec>;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_1_REG"]
pub mod cache_mmu_access_1;
#[doc = "DMA_APBPERI_SPI2_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_spi2_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_spi2_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_spi2_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_SPI2_PMS_CONSTRAIN_0")]
pub type DmaApbperiSpi2PmsConstrain0 = crate::Reg<dma_apbperi_spi2_pms_constrain_0::DmaApbperiSpi2PmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_spi2_pms_constrain_0;
#[doc = "DMA_APBPERI_SPI2_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_spi2_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_spi2_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_spi2_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_SPI2_PMS_CONSTRAIN_1")]
pub type DmaApbperiSpi2PmsConstrain1 = crate::Reg<dma_apbperi_spi2_pms_constrain_1::DmaApbperiSpi2PmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_spi2_pms_constrain_1;
#[doc = "DMA_APBPERI_UCHI0_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_uchi0_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_uchi0_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_uchi0_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_UCHI0_PMS_CONSTRAIN_0")]
pub type DmaApbperiUchi0PmsConstrain0 = crate::Reg<dma_apbperi_uchi0_pms_constrain_0::DmaApbperiUchi0PmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_uchi0_pms_constrain_0;
#[doc = "DMA_APBPERI_UCHI0_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_uchi0_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_uchi0_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_uchi0_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_UCHI0_PMS_CONSTRAIN_1")]
pub type DmaApbperiUchi0PmsConstrain1 = crate::Reg<dma_apbperi_uchi0_pms_constrain_1::DmaApbperiUchi0PmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_UCHI0_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_uchi0_pms_constrain_1;
#[doc = "DMA_APBPERI_I2S0_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_i2s0_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_i2s0_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_i2s0_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_I2S0_PMS_CONSTRAIN_0")]
pub type DmaApbperiI2s0PmsConstrain0 = crate::Reg<dma_apbperi_i2s0_pms_constrain_0::DmaApbperiI2s0PmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_i2s0_pms_constrain_0;
#[doc = "DMA_APBPERI_I2S0_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_i2s0_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_i2s0_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_i2s0_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_I2S0_PMS_CONSTRAIN_1")]
pub type DmaApbperiI2s0PmsConstrain1 = crate::Reg<dma_apbperi_i2s0_pms_constrain_1::DmaApbperiI2s0PmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_I2S0_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_i2s0_pms_constrain_1;
#[doc = "DMA_APBPERI_MAC_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_mac_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_mac_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_mac_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_MAC_PMS_CONSTRAIN_0")]
pub type DmaApbperiMacPmsConstrain0 = crate::Reg<dma_apbperi_mac_pms_constrain_0::DmaApbperiMacPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_mac_pms_constrain_0;
#[doc = "DMA_APBPERI_MAC_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_mac_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_mac_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_mac_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_MAC_PMS_CONSTRAIN_1")]
pub type DmaApbperiMacPmsConstrain1 = crate::Reg<dma_apbperi_mac_pms_constrain_1::DmaApbperiMacPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_MAC_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_mac_pms_constrain_1;
#[doc = "DMA_APBPERI_BACKUP_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_backup_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_backup_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_backup_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_BACKUP_PMS_CONSTRAIN_0")]
pub type DmaApbperiBackupPmsConstrain0 =
    crate::Reg<dma_apbperi_backup_pms_constrain_0::DmaApbperiBackupPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_backup_pms_constrain_0;
#[doc = "DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_backup_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_backup_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_backup_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1")]
pub type DmaApbperiBackupPmsConstrain1 =
    crate::Reg<dma_apbperi_backup_pms_constrain_1::DmaApbperiBackupPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_backup_pms_constrain_1;
#[doc = "DMA_APBPERI_LC_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_lc_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_lc_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_lc_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_LC_PMS_CONSTRAIN_0")]
pub type DmaApbperiLcPmsConstrain0 = crate::Reg<dma_apbperi_lc_pms_constrain_0::DmaApbperiLcPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_lc_pms_constrain_0;
#[doc = "DMA_APBPERI_LC_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_lc_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_lc_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_lc_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_LC_PMS_CONSTRAIN_1")]
pub type DmaApbperiLcPmsConstrain1 = crate::Reg<dma_apbperi_lc_pms_constrain_1::DmaApbperiLcPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_lc_pms_constrain_1;
#[doc = "DMA_APBPERI_AES_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_aes_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_aes_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_aes_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_AES_PMS_CONSTRAIN_0")]
pub type DmaApbperiAesPmsConstrain0 = crate::Reg<dma_apbperi_aes_pms_constrain_0::DmaApbperiAesPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_aes_pms_constrain_0;
#[doc = "DMA_APBPERI_AES_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_aes_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_aes_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_aes_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_AES_PMS_CONSTRAIN_1")]
pub type DmaApbperiAesPmsConstrain1 = crate::Reg<dma_apbperi_aes_pms_constrain_1::DmaApbperiAesPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_AES_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_aes_pms_constrain_1;
#[doc = "DMA_APBPERI_SHA_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_sha_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_sha_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_sha_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_SHA_PMS_CONSTRAIN_0")]
pub type DmaApbperiShaPmsConstrain0 = crate::Reg<dma_apbperi_sha_pms_constrain_0::DmaApbperiShaPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_sha_pms_constrain_0;
#[doc = "DMA_APBPERI_SHA_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_sha_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_sha_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_sha_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_SHA_PMS_CONSTRAIN_1")]
pub type DmaApbperiShaPmsConstrain1 = crate::Reg<dma_apbperi_sha_pms_constrain_1::DmaApbperiShaPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_SHA_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_sha_pms_constrain_1;
#[doc = "DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_adc_dac_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_adc_dac_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_adc_dac_pms_constrain_0`] module"]
#[doc(alias = "DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0")]
pub type DmaApbperiAdcDacPmsConstrain0 =
    crate::Reg<dma_apbperi_adc_dac_pms_constrain_0::DmaApbperiAdcDacPmsConstrain0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0_REG"]
pub mod dma_apbperi_adc_dac_pms_constrain_0;
#[doc = "DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_adc_dac_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_adc_dac_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_adc_dac_pms_constrain_1`] module"]
#[doc(alias = "DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_1")]
pub type DmaApbperiAdcDacPmsConstrain1 =
    crate::Reg<dma_apbperi_adc_dac_pms_constrain_1::DmaApbperiAdcDacPmsConstrain1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_1_REG"]
pub mod dma_apbperi_adc_dac_pms_constrain_1;
#[doc = "DMA_APBPERI_PMS_MONITOR_0 (rw) register accessor: SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_pms_monitor_0`] module"]
#[doc(alias = "DMA_APBPERI_PMS_MONITOR_0")]
pub type DmaApbperiPmsMonitor0 = crate::Reg<dma_apbperi_pms_monitor_0::DmaApbperiPmsMonitor0Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG"]
pub mod dma_apbperi_pms_monitor_0;
#[doc = "DMA_APBPERI_PMS_MONITOR_1 (rw) register accessor: SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_pms_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_pms_monitor_1`] module"]
#[doc(alias = "DMA_APBPERI_PMS_MONITOR_1")]
pub type DmaApbperiPmsMonitor1 = crate::Reg<dma_apbperi_pms_monitor_1::DmaApbperiPmsMonitor1Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG"]
pub mod dma_apbperi_pms_monitor_1;
#[doc = "DMA_APBPERI_PMS_MONITOR_2 (r) register accessor: SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_pms_monitor_2`] module"]
#[doc(alias = "DMA_APBPERI_PMS_MONITOR_2")]
pub type DmaApbperiPmsMonitor2 = crate::Reg<dma_apbperi_pms_monitor_2::DmaApbperiPmsMonitor2Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG"]
pub mod dma_apbperi_pms_monitor_2;
#[doc = "DMA_APBPERI_PMS_MONITOR_3 (r) register accessor: SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_pms_monitor_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_apbperi_pms_monitor_3`] module"]
#[doc(alias = "DMA_APBPERI_PMS_MONITOR_3")]
pub type DmaApbperiPmsMonitor3 = crate::Reg<dma_apbperi_pms_monitor_3::DmaApbperiPmsMonitor3Spec>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG"]
pub mod dma_apbperi_pms_monitor_3;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_0`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0")]
pub type CoreXIram0Dram0DmaSplitLineConstrain0 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_0::CoreXIram0Dram0DmaSplitLineConstrain0Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_0;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_1`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1")]
pub type CoreXIram0Dram0DmaSplitLineConstrain1 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_1::CoreXIram0Dram0DmaSplitLineConstrain1Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_1;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_2`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2")]
pub type CoreXIram0Dram0DmaSplitLineConstrain2 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_2::CoreXIram0Dram0DmaSplitLineConstrain2Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_2;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_3`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3")]
pub type CoreXIram0Dram0DmaSplitLineConstrain3 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_3::CoreXIram0Dram0DmaSplitLineConstrain3Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_3;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_4`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4")]
pub type CoreXIram0Dram0DmaSplitLineConstrain4 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_4::CoreXIram0Dram0DmaSplitLineConstrain4Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_4;
#[doc = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_dma_split_line_constrain_5`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5")]
pub type CoreXIram0Dram0DmaSplitLineConstrain5 =
    crate::Reg<core_x_iram0_dram0_dma_split_line_constrain_5::CoreXIram0Dram0DmaSplitLineConstrain5Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_5;
#[doc = "CORE_X_IRAM0_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_pms_constrain_0`] module"]
#[doc(alias = "CORE_X_IRAM0_PMS_CONSTRAIN_0")]
pub type CoreXIram0PmsConstrain0 = crate::Reg<core_x_iram0_pms_constrain_0::CoreXIram0PmsConstrain0Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG"]
pub mod core_x_iram0_pms_constrain_0;
#[doc = "CORE_X_IRAM0_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_pms_constrain_1`] module"]
#[doc(alias = "CORE_X_IRAM0_PMS_CONSTRAIN_1")]
pub type CoreXIram0PmsConstrain1 = crate::Reg<core_x_iram0_pms_constrain_1::CoreXIram0PmsConstrain1Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG"]
pub mod core_x_iram0_pms_constrain_1;
#[doc = "CORE_X_IRAM0_PMS_CONSTRAIN_2 (rw) register accessor: SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_pms_constrain_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_pms_constrain_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_pms_constrain_2`] module"]
#[doc(alias = "CORE_X_IRAM0_PMS_CONSTRAIN_2")]
pub type CoreXIram0PmsConstrain2 = crate::Reg<core_x_iram0_pms_constrain_2::CoreXIram0PmsConstrain2Spec>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG"]
pub mod core_x_iram0_pms_constrain_2;
#[doc = "CORE_0_IRAM0_PMS_MONITOR_0 (rw) register accessor: SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_pms_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_iram0_pms_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_pms_monitor_0`] module"]
#[doc(alias = "CORE_0_IRAM0_PMS_MONITOR_0")]
pub type Core0Iram0PmsMonitor0 = crate::Reg<core_0_iram0_pms_monitor_0::Core0Iram0PmsMonitor0Spec>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG"]
pub mod core_0_iram0_pms_monitor_0;
#[doc = "CORE_0_IRAM0_PMS_MONITOR_1 (rw) register accessor: SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_pms_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_iram0_pms_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_pms_monitor_1`] module"]
#[doc(alias = "CORE_0_IRAM0_PMS_MONITOR_1")]
pub type Core0Iram0PmsMonitor1 = crate::Reg<core_0_iram0_pms_monitor_1::Core0Iram0PmsMonitor1Spec>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG"]
pub mod core_0_iram0_pms_monitor_1;
#[doc = "CORE_0_IRAM0_PMS_MONITOR_2 (r) register accessor: SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_pms_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_pms_monitor_2`] module"]
#[doc(alias = "CORE_0_IRAM0_PMS_MONITOR_2")]
pub type Core0Iram0PmsMonitor2 = crate::Reg<core_0_iram0_pms_monitor_2::Core0Iram0PmsMonitor2Spec>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG"]
pub mod core_0_iram0_pms_monitor_2;
#[doc = "CORE_X_DRAM0_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_dram0_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_dram0_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_dram0_pms_constrain_0`] module"]
#[doc(alias = "CORE_X_DRAM0_PMS_CONSTRAIN_0")]
pub type CoreXDram0PmsConstrain0 = crate::Reg<core_x_dram0_pms_constrain_0::CoreXDram0PmsConstrain0Spec>;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG"]
pub mod core_x_dram0_pms_constrain_0;
#[doc = "CORE_X_DRAM0_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_dram0_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_dram0_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_dram0_pms_constrain_1`] module"]
#[doc(alias = "CORE_X_DRAM0_PMS_CONSTRAIN_1")]
pub type CoreXDram0PmsConstrain1 = crate::Reg<core_x_dram0_pms_constrain_1::CoreXDram0PmsConstrain1Spec>;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG"]
pub mod core_x_dram0_pms_constrain_1;
#[doc = "CORE_0_DRAM0_PMS_MONITOR_0 (rw) register accessor: SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_dram0_pms_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_pms_monitor_0`] module"]
#[doc(alias = "CORE_0_DRAM0_PMS_MONITOR_0")]
pub type Core0Dram0PmsMonitor0 = crate::Reg<core_0_dram0_pms_monitor_0::Core0Dram0PmsMonitor0Spec>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG"]
pub mod core_0_dram0_pms_monitor_0;
#[doc = "CORE_0_DRAM0_PMS_MONITOR_1 (rw) register accessor: SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_dram0_pms_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_pms_monitor_1`] module"]
#[doc(alias = "CORE_0_DRAM0_PMS_MONITOR_1")]
pub type Core0Dram0PmsMonitor1 = crate::Reg<core_0_dram0_pms_monitor_1::Core0Dram0PmsMonitor1Spec>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG"]
pub mod core_0_dram0_pms_monitor_1;
#[doc = "CORE_0_DRAM0_PMS_MONITOR_2 (r) register accessor: SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_pms_monitor_2`] module"]
#[doc(alias = "CORE_0_DRAM0_PMS_MONITOR_2")]
pub type Core0Dram0PmsMonitor2 = crate::Reg<core_0_dram0_pms_monitor_2::Core0Dram0PmsMonitor2Spec>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG"]
pub mod core_0_dram0_pms_monitor_2;
#[doc = "CORE_0_DRAM0_PMS_MONITOR_3 (r) register accessor: SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_pms_monitor_3`] module"]
#[doc(alias = "CORE_0_DRAM0_PMS_MONITOR_3")]
pub type Core0Dram0PmsMonitor3 = crate::Reg<core_0_dram0_pms_monitor_3::Core0Dram0PmsMonitor3Spec>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG"]
pub mod core_0_dram0_pms_monitor_3;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_0`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_0")]
pub type Core0PifPmsConstrain0 = crate::Reg<core_0_pif_pms_constrain_0::Core0PifPmsConstrain0Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG"]
pub mod core_0_pif_pms_constrain_0;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_1`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_1")]
pub type Core0PifPmsConstrain1 = crate::Reg<core_0_pif_pms_constrain_1::Core0PifPmsConstrain1Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG"]
pub mod core_0_pif_pms_constrain_1;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_2 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_2`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_2")]
pub type Core0PifPmsConstrain2 = crate::Reg<core_0_pif_pms_constrain_2::Core0PifPmsConstrain2Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG"]
pub mod core_0_pif_pms_constrain_2;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_3 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_3`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_3")]
pub type Core0PifPmsConstrain3 = crate::Reg<core_0_pif_pms_constrain_3::Core0PifPmsConstrain3Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG"]
pub mod core_0_pif_pms_constrain_3;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_4 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_4`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_4")]
pub type Core0PifPmsConstrain4 = crate::Reg<core_0_pif_pms_constrain_4::Core0PifPmsConstrain4Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG"]
pub mod core_0_pif_pms_constrain_4;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_5 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_5`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_5")]
pub type Core0PifPmsConstrain5 = crate::Reg<core_0_pif_pms_constrain_5::Core0PifPmsConstrain5Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG"]
pub mod core_0_pif_pms_constrain_5;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_6 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_6`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_6")]
pub type Core0PifPmsConstrain6 = crate::Reg<core_0_pif_pms_constrain_6::Core0PifPmsConstrain6Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG"]
pub mod core_0_pif_pms_constrain_6;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_7 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_7`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_7")]
pub type Core0PifPmsConstrain7 = crate::Reg<core_0_pif_pms_constrain_7::Core0PifPmsConstrain7Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG"]
pub mod core_0_pif_pms_constrain_7;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_8 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_8`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_8")]
pub type Core0PifPmsConstrain8 = crate::Reg<core_0_pif_pms_constrain_8::Core0PifPmsConstrain8Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG"]
pub mod core_0_pif_pms_constrain_8;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_9 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_9`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_9")]
pub type Core0PifPmsConstrain9 = crate::Reg<core_0_pif_pms_constrain_9::Core0PifPmsConstrain9Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG"]
pub mod core_0_pif_pms_constrain_9;
#[doc = "CORE_0_PIF_PMS_CONSTRAIN_10 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_constrain_10`] module"]
#[doc(alias = "CORE_0_PIF_PMS_CONSTRAIN_10")]
pub type Core0PifPmsConstrain10 = crate::Reg<core_0_pif_pms_constrain_10::Core0PifPmsConstrain10Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG"]
pub mod core_0_pif_pms_constrain_10;
#[doc = "REGION_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_0`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_0")]
pub type RegionPmsConstrain0 = crate::Reg<region_pms_constrain_0::RegionPmsConstrain0Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_0_REG"]
pub mod region_pms_constrain_0;
#[doc = "REGION_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_1`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_1")]
pub type RegionPmsConstrain1 = crate::Reg<region_pms_constrain_1::RegionPmsConstrain1Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_1_REG"]
pub mod region_pms_constrain_1;
#[doc = "REGION_PMS_CONSTRAIN_2 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_2`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_2")]
pub type RegionPmsConstrain2 = crate::Reg<region_pms_constrain_2::RegionPmsConstrain2Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_2_REG"]
pub mod region_pms_constrain_2;
#[doc = "REGION_PMS_CONSTRAIN_3 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_3`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_3")]
pub type RegionPmsConstrain3 = crate::Reg<region_pms_constrain_3::RegionPmsConstrain3Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_3_REG"]
pub mod region_pms_constrain_3;
#[doc = "REGION_PMS_CONSTRAIN_4 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_4`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_4")]
pub type RegionPmsConstrain4 = crate::Reg<region_pms_constrain_4::RegionPmsConstrain4Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_4_REG"]
pub mod region_pms_constrain_4;
#[doc = "REGION_PMS_CONSTRAIN_5 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_5`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_5")]
pub type RegionPmsConstrain5 = crate::Reg<region_pms_constrain_5::RegionPmsConstrain5Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_5_REG"]
pub mod region_pms_constrain_5;
#[doc = "REGION_PMS_CONSTRAIN_6 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_6_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_6`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_6")]
pub type RegionPmsConstrain6 = crate::Reg<region_pms_constrain_6::RegionPmsConstrain6Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_6_REG"]
pub mod region_pms_constrain_6;
#[doc = "REGION_PMS_CONSTRAIN_7 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_7_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_7`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_7")]
pub type RegionPmsConstrain7 = crate::Reg<region_pms_constrain_7::RegionPmsConstrain7Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_7_REG"]
pub mod region_pms_constrain_7;
#[doc = "REGION_PMS_CONSTRAIN_8 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_8_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_8`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_8")]
pub type RegionPmsConstrain8 = crate::Reg<region_pms_constrain_8::RegionPmsConstrain8Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_8_REG"]
pub mod region_pms_constrain_8;
#[doc = "REGION_PMS_CONSTRAIN_9 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_9_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_9`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_9")]
pub type RegionPmsConstrain9 = crate::Reg<region_pms_constrain_9::RegionPmsConstrain9Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_9_REG"]
pub mod region_pms_constrain_9;
#[doc = "REGION_PMS_CONSTRAIN_10 (rw) register accessor: SENSITIVE_REGION_PMS_CONSTRAIN_10_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@region_pms_constrain_10`] module"]
#[doc(alias = "REGION_PMS_CONSTRAIN_10")]
pub type RegionPmsConstrain10 = crate::Reg<region_pms_constrain_10::RegionPmsConstrain10Spec>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_10_REG"]
pub mod region_pms_constrain_10;
#[doc = "CORE_0_PIF_PMS_MONITOR_0 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_0`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_0")]
pub type Core0PifPmsMonitor0 = crate::Reg<core_0_pif_pms_monitor_0::Core0PifPmsMonitor0Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG"]
pub mod core_0_pif_pms_monitor_0;
#[doc = "CORE_0_PIF_PMS_MONITOR_1 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_1`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_1")]
pub type Core0PifPmsMonitor1 = crate::Reg<core_0_pif_pms_monitor_1::Core0PifPmsMonitor1Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG"]
pub mod core_0_pif_pms_monitor_1;
#[doc = "CORE_0_PIF_PMS_MONITOR_2 (r) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_2`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_2")]
pub type Core0PifPmsMonitor2 = crate::Reg<core_0_pif_pms_monitor_2::Core0PifPmsMonitor2Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG"]
pub mod core_0_pif_pms_monitor_2;
#[doc = "CORE_0_PIF_PMS_MONITOR_3 (r) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_3`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_3")]
pub type Core0PifPmsMonitor3 = crate::Reg<core_0_pif_pms_monitor_3::Core0PifPmsMonitor3Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG"]
pub mod core_0_pif_pms_monitor_3;
#[doc = "CORE_0_PIF_PMS_MONITOR_4 (rw) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_4`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_4")]
pub type Core0PifPmsMonitor4 = crate::Reg<core_0_pif_pms_monitor_4::Core0PifPmsMonitor4Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG"]
pub mod core_0_pif_pms_monitor_4;
#[doc = "CORE_0_PIF_PMS_MONITOR_5 (r) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_5`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_5")]
pub type Core0PifPmsMonitor5 = crate::Reg<core_0_pif_pms_monitor_5::Core0PifPmsMonitor5Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG"]
pub mod core_0_pif_pms_monitor_5;
#[doc = "CORE_0_PIF_PMS_MONITOR_6 (r) register accessor: SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_pif_pms_monitor_6`] module"]
#[doc(alias = "CORE_0_PIF_PMS_MONITOR_6")]
pub type Core0PifPmsMonitor6 = crate::Reg<core_0_pif_pms_monitor_6::Core0PifPmsMonitor6Spec>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG"]
pub mod core_0_pif_pms_monitor_6;
#[doc = "BACKUP_BUS_PMS_CONSTRAIN_0 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_constrain_0`] module"]
#[doc(alias = "BACKUP_BUS_PMS_CONSTRAIN_0")]
pub type BackupBusPmsConstrain0 = crate::Reg<backup_bus_pms_constrain_0::BackupBusPmsConstrain0Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG"]
pub mod backup_bus_pms_constrain_0;
#[doc = "BACKUP_BUS_PMS_CONSTRAIN_1 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_constrain_1`] module"]
#[doc(alias = "BACKUP_BUS_PMS_CONSTRAIN_1")]
pub type BackupBusPmsConstrain1 = crate::Reg<backup_bus_pms_constrain_1::BackupBusPmsConstrain1Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG"]
pub mod backup_bus_pms_constrain_1;
#[doc = "BACKUP_BUS_PMS_CONSTRAIN_2 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_constrain_2`] module"]
#[doc(alias = "BACKUP_BUS_PMS_CONSTRAIN_2")]
pub type BackupBusPmsConstrain2 = crate::Reg<backup_bus_pms_constrain_2::BackupBusPmsConstrain2Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG"]
pub mod backup_bus_pms_constrain_2;
#[doc = "BACKUP_BUS_PMS_CONSTRAIN_3 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_constrain_3`] module"]
#[doc(alias = "BACKUP_BUS_PMS_CONSTRAIN_3")]
pub type BackupBusPmsConstrain3 = crate::Reg<backup_bus_pms_constrain_3::BackupBusPmsConstrain3Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG"]
pub mod backup_bus_pms_constrain_3;
#[doc = "BACKUP_BUS_PMS_CONSTRAIN_4 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_constrain_4`] module"]
#[doc(alias = "BACKUP_BUS_PMS_CONSTRAIN_4")]
pub type BackupBusPmsConstrain4 = crate::Reg<backup_bus_pms_constrain_4::BackupBusPmsConstrain4Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG"]
pub mod backup_bus_pms_constrain_4;
#[doc = "BACKUP_BUS_PMS_MONITOR_0 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_monitor_0`] module"]
#[doc(alias = "BACKUP_BUS_PMS_MONITOR_0")]
pub type BackupBusPmsMonitor0 = crate::Reg<backup_bus_pms_monitor_0::BackupBusPmsMonitor0Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG"]
pub mod backup_bus_pms_monitor_0;
#[doc = "BACKUP_BUS_PMS_MONITOR_1 (rw) register accessor: SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_monitor_1`] module"]
#[doc(alias = "BACKUP_BUS_PMS_MONITOR_1")]
pub type BackupBusPmsMonitor1 = crate::Reg<backup_bus_pms_monitor_1::BackupBusPmsMonitor1Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG"]
pub mod backup_bus_pms_monitor_1;
#[doc = "BACKUP_BUS_PMS_MONITOR_2 (r) register accessor: SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_monitor_2`] module"]
#[doc(alias = "BACKUP_BUS_PMS_MONITOR_2")]
pub type BackupBusPmsMonitor2 = crate::Reg<backup_bus_pms_monitor_2::BackupBusPmsMonitor2Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG"]
pub mod backup_bus_pms_monitor_2;
#[doc = "BACKUP_BUS_PMS_MONITOR_3 (r) register accessor: SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backup_bus_pms_monitor_3`] module"]
#[doc(alias = "BACKUP_BUS_PMS_MONITOR_3")]
pub type BackupBusPmsMonitor3 = crate::Reg<backup_bus_pms_monitor_3::BackupBusPmsMonitor3Spec>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG"]
pub mod backup_bus_pms_monitor_3;
#[doc = "CLOCK_GATE (rw) register accessor: SENSITIVE_CLOCK_GATE_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clock_gate::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock_gate::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock_gate`] module"]
#[doc(alias = "CLOCK_GATE")]
pub type ClockGate = crate::Reg<clock_gate::ClockGateSpec>;
#[doc = "SENSITIVE_CLOCK_GATE_REG_REG"]
pub mod clock_gate;
#[doc = "DATE (rw) register accessor: SENSITIVE_DATE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "SENSITIVE_DATE_REG"]
pub mod date;
