//! Carte mémoire et adresses de base des périphériques.
//!
//! Source : *BL616/BL618 Datasheet v2.5*, tables 2.1 et 2.2.
//! Les entrées marquées « BL618 » n'existent que sur le BL618 (feature `bl618`).

// ---------------------------------------------------------------- Mémoires
pub const ROM_BASE: usize = 0x9000_0000;
pub const ROM_SIZE: usize = 128 * 1024;

pub const FLASH_BASE: usize = 0xA000_0000;
pub const FLASH_SIZE: usize = 128 * 1024 * 1024;

/// OCRAM via le cache (accès par AXI).
pub const OCRAM_CACHED: usize = 0x62FC_0000;
/// OCRAM sans cache (accès direct AHB, à utiliser pour le DMA).
pub const OCRAM_NONCACHE: usize = 0x22FC_0000;
pub const OCRAM_SIZE: usize = 320 * 1024;

pub const WRAM_CACHED: usize = 0x6301_0000;
pub const WRAM_NONCACHE: usize = 0x2301_0000;
pub const WRAM_SIZE: usize = 160 * 1024;

/// RAM conservée en mode hibernation.
pub const HBN_RAM_BASE: usize = 0x2001_0000;
pub const HBN_RAM_SIZE: usize = 4 * 1024;

// OCRAM et WRAM sont contigus dans l'espace adressable.
const _: () = assert!(OCRAM_CACHED + OCRAM_SIZE == WRAM_CACHED);
const _: () = assert!(OCRAM_NONCACHE + OCRAM_SIZE == WRAM_NONCACHE);

// ------------------------------------------------------------ Périphériques
pub const GLB_BASE: usize = 0x2000_0000;
/// GPIP : DAC/ADC/ACOMP à usage général (1 KB).
pub const GPIP_BASE: usize = 0x2000_2000;
/// AGC : absent du tableau du datasheet, présent dans le SVD Bouffalo.
pub const AGC_BASE: usize = 0x2000_2C00;
pub const SEC_ENG_BASE: usize = 0x2000_4000;
pub const TZ_BASE: usize = 0x2000_5000;
pub const UART0_BASE: usize = 0x2000_A000;
pub const UART1_BASE: usize = 0x2000_A100;
pub const SPI_BASE: usize = 0x2000_A200;
pub const I2C0_BASE: usize = 0x2000_A300;
pub const PWM_BASE: usize = 0x2000_A400;
pub const TIMER_BASE: usize = 0x2000_A500;
pub const IRR_BASE: usize = 0x2000_A600;
/// CRC (nommé CKS dans le SDK) : absent du tableau du datasheet, présent dans le SVD Bouffalo.
pub const CRC_BASE: usize = 0x2000_A700;
/// ISO11898 (CAN) : absent du tableau du datasheet, présent dans le SVD Bouffalo.
pub const ISO11898_BASE: usize = 0x2000_AA00;
pub const I2C1_BASE: usize = 0x2000_A900;
pub const I2S_BASE: usize = 0x2000_AB00;
pub const SF_CTRL_BASE: usize = 0x2000_B000;
pub const DMA_BASE: usize = 0x2000_C000;
pub const SDU_BASE: usize = 0x2000_D000;
pub const PDS_BASE: usize = 0x2000_E000;
pub const HBN_BASE: usize = 0x2000_F000;
pub const EFUSE_BASE: usize = 0x2005_6000;
pub const SDH_BASE: usize = 0x2006_0000;
pub const USB_BASE: usize = 0x2007_2000;

// ------------------------------------------ Autres blocs (bouffalo_sdk, bl616.h)
pub const MIX_BASE: usize = 0x2000_1000;
pub const PHY_BASE: usize = 0x2000_2800;
pub const SEC_DBG_BASE: usize = 0x2000_3000;
pub const TZC_SEC_BASE: usize = TZ_BASE;
pub const TZC_NSEC_BASE: usize = 0x2000_6000;
pub const CCI_BASE: usize = 0x2000_8000;
pub const MCU_MISC_BASE: usize = 0x2000_9000;
/// Tampon du contrôleur flash série (SF_CTRL).
pub const SF_CTRL_BUF_BASE: usize = 0x2000_B600;
/// AON : ses registres sont à HBN_BASE + 0x800 (le SDK numérote les offsets depuis HBN_BASE).
pub const AON_BASE: usize = HBN_BASE + 0x800;
pub const MM_MISC_BASE: usize = 0x2005_0000;

// ------------------------------------------------------------- BL618 seul
/// DVP2AXI0 (port caméra AXI 0) : nom court conservé pour compatibilité.
#[cfg(feature = "bl618")]
pub const DVP2AXI0_BASE: usize = 0x2005_7000;
/// DVP2AXI1 (port caméra AXI 1) : absent du SVD officiel, défini dans bl616.h.
#[cfg(feature = "bl618")]
pub const DVP2AXI1_BASE: usize = 0x2005_8000;
#[cfg(feature = "bl618")]
pub const PSRAM_BASE: usize = 0xA800_0000;
#[cfg(feature = "bl618")]
pub const PSRAM_SIZE: usize = 128 * 1024 * 1024;
#[cfg(feature = "bl618")]
pub const DISPLAY_BASE: usize = 0x2000_A800;
#[cfg(feature = "bl618")]
pub const AUDIO_ADC_BASE: usize = 0x2000_AC00;
#[cfg(feature = "bl618")]
pub const PSRAM_CTRL_BASE: usize = 0x2005_2000;
#[cfg(feature = "bl618")]
pub const AUDIO_DAC_BASE: usize = 0x2005_5000;
#[cfg(feature = "bl618")]
pub const DVP_BASE: usize = DVP2AXI0_BASE;
#[cfg(feature = "bl618")]
pub const DVP1_BASE: usize = DVP2AXI1_BASE;
#[cfg(feature = "bl618")]
pub const MJPEG_BASE: usize = 0x2005_9000;
#[cfg(feature = "bl618")]
pub const EMAC_BASE: usize = 0x2007_0000;
