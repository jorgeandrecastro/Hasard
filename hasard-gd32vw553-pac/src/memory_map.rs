//! Memory map and peripheral base addresses.
//!
//! Source: *GD32VW553xx Datasheet Rev1.5*, table 2-2, cross-checked with
//! `gd32vw55x.h` from the GD32VW55x Firmware Library V1.6.0 (bases verified
//! against the SVD by `tools/check_memory_map.py`).
//! The GD32VW553K (QFN32, 2 MB flash) and GD32VW553H (QFN40, 4 MB flash)
//! share the same memory map and register set.

// ---------------------------------------------------------------- Memories
pub const FLASH_BASE: usize = 0x0800_0000;
/// GD32VW553H (QFN40): 4 MB. GD32VW553K (QFN32): 2 MB.
pub const FLASH_H_SIZE: usize = 4 * 1024 * 1024;
pub const FLASH_K_SIZE: usize = 2 * 1024 * 1024;

pub const ROM_BASE: usize = 0x0BF4_0000;
pub const ROM_SIZE: usize = 256 * 1024;

/// Read-only eFuse window (0x0FFC0000, 256 bytes).
pub const EFUSE_RO_BASE: usize = 0x0FFC_0000;

pub const SRAM_BASE: usize = 0x2000_0000;
pub const SRAM0_BASE: usize = 0x2000_0000;
pub const SRAM1_BASE: usize = 0x2001_0000;
pub const SRAM2_BASE: usize = 0x2002_0000;
/// SRAM3: 96 KiB + 32 KiB shared, up to 0x2004FFFF.
pub const SRAM3_BASE: usize = 0x2003_0000;
pub const SRAM_SIZE: usize = 320 * 1024;

const _: () = assert!(SRAM3_BASE + 128 * 1024 == SRAM_BASE + SRAM_SIZE);

/// Memory window of the external QSPI flash.
pub const QSPI_MEM_BASE: usize = 0x9000_0000;

/// BLE block (RivieraWaves controller, registers absent from the SPL headers).
pub const BLE_BASE: usize = 0x2100_0000;
/// Wi-Fi RF interface.
pub const WIFI_RF_BASE: usize = 0x4001_7800;
/// RF interface (RFI).
pub const RFI_BASE: usize = 0x4000_CC00;

// ------------------------------------------------------------ System buses
pub const APB1_BUS_BASE: usize = 0x4000_0000;
pub const APB2_BUS_BASE: usize = 0x4001_0000;
pub const AHB1_BUS_BASE: usize = 0x4002_0000;
pub const AHB2_BUS_BASE: usize = 0x4C00_0000;

// ------------------------------------------------------------ N307 core
/// ECLIC (Nuclei interrupt controller, 116 sources).
pub const ECLIC_BASE: usize = 0xD200_0000;
/// 64-bit SysTimer of the core.
pub const SYSTIMER_BASE: usize = 0xD100_0000;

// ------------------------------------------------------------ Peripherals
pub const TIMER1_BASE: usize = 0x4000_0000;
pub const TIMER2_BASE: usize = 0x4000_0400;
pub const TIMER5_BASE: usize = 0x4000_1000;
pub const RTC_BASE: usize = 0x4000_2800;
pub const WWDGT_BASE: usize = 0x4000_2C00;
pub const FWDGT_BASE: usize = 0x4000_3000;
pub const UART1_BASE: usize = 0x4000_4400;
pub const USART0_BASE: usize = 0x4000_4800;
pub const I2C0_BASE: usize = 0x4000_5400;
pub const I2C1_BASE: usize = 0x4000_5800;
pub const PMU_BASE: usize = 0x4000_7000;

pub const TIMER0_BASE: usize = 0x4001_0000;
pub const UART2_BASE: usize = 0x4001_1000;
pub const ADC_BASE: usize = 0x4001_2000;
pub const SPI_BASE: usize = 0x4001_3000;
pub const SYSCFG_BASE: usize = 0x4001_3800;
pub const EXTI_BASE: usize = 0x4001_3C00;
pub const TIMER15_BASE: usize = 0x4001_8000;
pub const TIMER16_BASE: usize = 0x4001_8400;

pub const GPIOA_BASE: usize = 0x4002_0000;
pub const GPIOB_BASE: usize = 0x4002_0400;
pub const GPIOC_BASE: usize = 0x4002_0800;
pub const FMC_BASE: usize = 0x4002_2000;
pub const EFUSE_BASE: usize = 0x4002_2800;
pub const CRC_BASE: usize = 0x4002_3000;
pub const RCU_BASE: usize = 0x4002_3800;
pub const QSPI_BASE: usize = 0x4002_5800;
pub const DMA_BASE: usize = 0x4002_6000;
pub const WIFI_BASE: usize = 0x4003_0000;

pub const CAU_BASE: usize = 0x4C06_0000;
pub const HAU_BASE: usize = 0x4C06_0400;
pub const TRNG_BASE: usize = 0x4C06_0800;
pub const PKCAU_BASE: usize = 0x4C06_1000;

pub const DBG_BASE: usize = 0xE004_4000;
