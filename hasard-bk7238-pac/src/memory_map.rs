//! Memory map and peripheral base addresses.
//!
//! Sources: BK7238 datasheet (DS-BK7238-E15 V2.1, feature/memory tables),
//! the Beken SDK 3.0.x register headers (peripheral bases, asserted against
//! the SVD by `tools/check_memory_map.py`), and the SDK linker layout
//! (ITCM at 0x003F_0000, RAM at 0x0040_0000).
//!
//! The BK7238 has no CPU-visible flash window in this PAC: the boot ROM
//! loads the application image (physical flash offset 0x11_000 in the
//! default partition table) to ITCM/RAM before jumping to it. Flash
//! *controller* registers are the FLASH peripheral at 0x0080_3000.

// ---------------------------------------------------------------- Memories
/// Instruction Tightly-Coupled Memory (boot/app code is loaded here).
pub const ITCM_BASE: usize = 0x003F_0000;
pub const ITCM_SIZE: usize = 16 * 1024;

/// Main SRAM. The datasheet totals 288 KiB; the vector/stack area at the
/// bottom is reserved by the boot code, usable RAM starts above it.
pub const RAM_BASE: usize = 0x0040_0000;
pub const RAM_SIZE: usize = 288 * 1024;

// Between ITCM_END and RAM_BASE lies a reserved hole (the core register
// backup area used by the SDK exception handlers starts at RAM_BASE + 0x20).
const _: () = assert!(ITCM_BASE + ITCM_SIZE <= RAM_BASE);

/// Peripheral (APB) window; every block below lives inside it.
pub const PERIPH_BASE: usize = 0x0080_0000;

/// Security block of the BK723x family (AES/SHA/RSA registers). The SDK
/// header is gated to another family member, so this PAC carries no
/// register block for it; the IRQ line (SEC) is listed below.
pub const SECURITY_BASE: usize = 0x0080_6000;

// ------------------------------------------------------------ Peripherals
pub const SYS_CTRL_BASE: usize = 0x0080_0000;
/// Calendar/RTC registers, inside the SYS_CTRL range at word offset 0x55.
pub const CALENDAR_BASE: usize = 0x0080_0154;

pub const ICU_BASE: usize = 0x0080_2000;
pub const UART1_BASE: usize = 0x0080_2100;
pub const UART2_BASE: usize = 0x0080_2200;
pub const I2C1_BASE: usize = 0x0080_2300;
pub const IRDA_BASE: usize = 0x0080_2400;
pub const TRNG_BASE: usize = 0x0080_2480;
pub const I2C2_BASE: usize = 0x0080_2600;
pub const SPI_BASE: usize = 0x0080_2700;
pub const GPIO_BASE: usize = 0x0080_2800;
pub const WDT_BASE: usize = 0x0080_2900;
/// Timer groups 0-5 (see the TIMER register block).
pub const TIMER_BASE: usize = 0x0080_2A00;
pub const PWM_BASE: usize = 0x0080_2B00;
pub const SARADC_BASE: usize = 0x0080_2C00;
pub const FLASH_BASE: usize = 0x0080_3000;
pub const SPIDMA_BASE: usize = 0x0080_8000;
pub const GDMA_BASE: usize = 0x0080_9000;
pub const QSPI_BASE: usize = 0x0080_D000;

// ------------------------------------------------------------ Interrupts
// IRQ lines 0..=15 and FIQ lines 16..=31 (intc_pub.h, BK7238 branch).
// Unassigned numbers are gaps in the BK7238 routing (no IRQ_AUDIO/I2S_PCM
// at 10/4, no FIQ at 23/24/25/27 on this chip).
pub const IRQ_UART1: usize = 0;
pub const IRQ_UART2: usize = 1;
pub const IRQ_I2C1: usize = 2;
pub const IRQ_IRDA: usize = 3;
pub const IRQ_I2C2: usize = 5;
pub const IRQ_SPI: usize = 6;
pub const IRQ_GPIO: usize = 7;
pub const IRQ_TIMER: usize = 8;
pub const IRQ_PWM: usize = 9;
pub const IRQ_SARADC: usize = 11;
pub const IRQ_SDIO: usize = 12;
pub const IRQ_SEC: usize = 13;
pub const IRQ_LA: usize = 14;
pub const IRQ_GENERDMA: usize = 15;

pub const FIQ_MODEM: usize = 16;
pub const FIQ_MAC_TX_RX_TIMER: usize = 17;
pub const FIQ_MAC_TX_RX_MISC: usize = 18;
pub const FIQ_MAC_RX_TRIGGER: usize = 19;
pub const FIQ_MAC_TX_TRIGGER: usize = 20;
pub const FIQ_MAC_PROT_TRIGGER: usize = 21;
pub const FIQ_MAC_GENERAL: usize = 22;
pub const FIQ_MAC_WAKEUP: usize = 26;
pub const FIQ_DPLL_UNLOCK: usize = 28;
pub const FIQ_BTDM: usize = 29;
pub const FIQ_BLE: usize = 30;
pub const FIQ_BT: usize = 31;
