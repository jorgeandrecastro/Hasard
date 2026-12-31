//! Deep-sleep / dormant support (RP2350 POWMAN).
//!
//! This module provides a minimal level-2 low-power path:
//! - configure wake sources (AON timer alarm and/or POWMAN GPIO wake)
//! - request POWMAN switched-core power-down (optionally retaining SRAM)
//!
//! Wake from switched-core power-down restarts execution through the normal boot
//! flow, so [`go_dormant`] does not return on successful entry.

use crate::pac;

/// POWMAN register password (upper 16 bits).
const POWMAN_PASSWORD: u32 = 0x5AFE << 16;

/// POWMAN GPIO wake edge/level mode.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WakeMode {
    /// Level-sensitive wake.
    Level,
    /// Edge-sensitive wake.
    Edge,
}

/// POWMAN GPIO wake direction/polarity.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WakeDirection {
    /// Wake on low level / falling edge.
    LowFalling,
    /// Wake on high level / rising edge.
    HighRising,
}

/// A configured POWMAN GPIO wake slot (0..=3).
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct GpioWake {
    slot: usize,
    source: u8,
}

impl GpioWake {
    /// Configure a POWMAN GPIO wake source in slot `slot` (0..=3).
    ///
    /// `gpio` is a GPIO number (0..=47 for RP2350 bank0 GPIOs).
    /// For QSPI pins use [`Self::configure_qspi`].
    pub fn configure_gpio(
        slot: usize,
        gpio: u8,
        direction: WakeDirection,
        mode: WakeMode,
    ) -> Result<Self, DormantError> {
        if slot >= 4 {
            return Err(DormantError::InvalidSlot);
        }
        if gpio > 47 {
            return Err(DormantError::InvalidSource);
        }
        Self::configure_raw(slot, gpio, direction, mode)
    }

    /// Configure a POWMAN wake source for a QSPI pin (SS/SD0/SD1/SD2/SD3/SCLK).
    ///
    /// `qspi_index`: 0=SS, 1=SD0, 2=SD1, 3=SD2, 4=SD3, 5=SCLK.
    pub fn configure_qspi(
        slot: usize,
        qspi_index: u8,
        direction: WakeDirection,
        mode: WakeMode,
    ) -> Result<Self, DormantError> {
        if slot >= 4 {
            return Err(DormantError::InvalidSlot);
        }
        if qspi_index > 5 {
            return Err(DormantError::InvalidSource);
        }
        Self::configure_raw(slot, 48 + qspi_index, direction, mode)
    }

    fn configure_raw(slot: usize, source: u8, direction: WakeDirection, mode: WakeMode) -> Result<Self, DormantError> {
        let powman = pac::POWMAN;
        // Disable before changing source/mode, then clear pending status.
        powman.pwrup(slot).write(|w| {
            w.0 = POWMAN_PASSWORD;
            w.set_source(source);
            w.set_enable(false);
            w.set_direction(match direction {
                WakeDirection::LowFalling => pac::powman::vals::Direction::LowFalling,
                WakeDirection::HighRising => pac::powman::vals::Direction::HighRising,
            });
            w.set_mode(match mode {
                WakeMode::Level => pac::powman::vals::Mode::Level,
                WakeMode::Edge => pac::powman::vals::Mode::Edge,
            });
            w.set_status(true); // write 1 to clear latched edge
        });
        powman.pwrup(slot).write(|w| {
            w.0 = POWMAN_PASSWORD;
            w.set_source(source);
            w.set_enable(true);
            w.set_direction(match direction {
                WakeDirection::LowFalling => pac::powman::vals::Direction::LowFalling,
                WakeDirection::HighRising => pac::powman::vals::Direction::HighRising,
            });
            w.set_mode(match mode {
                WakeMode::Level => pac::powman::vals::Mode::Level,
                WakeMode::Edge => pac::powman::vals::Mode::Edge,
            });
            w.set_status(true);
        });
        Ok(Self { slot, source })
    }

    /// Returns the POWMAN pwrup slot index.
    pub fn slot(&self) -> usize {
        self.slot
    }

    /// Returns the configured source value.
    pub fn source(&self) -> u8 {
        self.source
    }

    /// Disable and clear this wake source.
    pub fn disable(self) {
        disable_gpio_wake(self.slot);
    }
}

/// Disable and clear a POWMAN GPIO wake slot.
pub fn disable_gpio_wake(slot: usize) {
    assert!(slot < 4);
    let powman = pac::POWMAN;
    powman.pwrup(slot).modify(|w| {
        w.0 = (w.0 & 0x0000_FFFF) | POWMAN_PASSWORD;
        w.set_enable(false);
        w.set_status(true);
    });
}

/// Clear a pending POWMAN GPIO wake status latch.
pub fn clear_gpio_wake_status(slot: usize) {
    assert!(slot < 4);
    let powman = pac::POWMAN;
    powman.pwrup(slot).modify(|w| {
        w.0 = (w.0 & 0x0000_FFFF) | POWMAN_PASSWORD;
        w.set_status(true);
    });
}

/// Dormant configuration.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DormantConfig {
    /// Keep SRAM0 powered while switched core is down.
    pub retain_sram0: bool,
    /// Keep SRAM1 powered while switched core is down.
    pub retain_sram1: bool,
    /// Keep XIP cache powered while switched core is down.
    pub retain_xip_cache: bool,
}

impl Default for DormantConfig {
    fn default() -> Self {
        Self {
            retain_sram0: true,
            retain_sram1: true,
            retain_xip_cache: false,
        }
    }
}

/// Errors from dormant configuration.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DormantError {
    /// POWMAN pwrup slot must be 0..=3.
    InvalidSlot,
    /// GPIO/QSPI source index is out of range.
    InvalidSource,
    /// No wake source appears to be enabled.
    NoWakeSource,
    /// A wake condition is already pending/active (would block or immediately wake).
    WakeAlreadyPending,
    /// POWMAN rejected the power-down request.
    RequestRejected,
}

/// Decoded switched-core power-up source.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WakeSource {
    /// Chip reset / unknown encoding.
    ChipReset,
    /// POWMAN GPIO wake slot 0..=3.
    Gpio(u8),
    /// Coresight power-up request.
    Coresight,
    /// AON timer alarm.
    Alarm,
    /// Other/unrecognized raw value.
    Other(u8),
}

impl From<u8> for WakeSource {
    fn from(v: u8) -> Self {
        // Observed RP2350 POWMAN reporting uses bitmask-style values:
        // bit0=chip reset, bit1=pwrup0, bit2=pwrup1, bit3=pwrup2, bit4=pwrup3, bit5=coresight, bit6=alarm.
        // (Datasheet text names them 1=pwrup0..6=alarm; handle both.)
        match v {
            0 => Self::ChipReset,
            6 => Self::Alarm,
            5 => Self::Coresight,
            x if x & (1 << 6) != 0 => Self::Alarm,
            x if x & (1 << 5) != 0 => Self::Coresight,
            x if x & (1 << 4) != 0 => Self::Gpio(3),
            x if x & (1 << 3) != 0 => Self::Gpio(2),
            x if x & (1 << 2) != 0 => Self::Gpio(1),
            x if x & (1 << 1) != 0 => Self::Gpio(0),
            x if x & (1 << 0) != 0 => Self::ChipReset,
            _ => Self::Other(v),
        }
    }
}

/// Returns the last switched-core power-up source value (raw).
pub fn last_swcore_pwrup_source() -> u8 {
    pac::POWMAN.last_swcore_pwrup().read().last_swcore_pwrup()
}

/// Returns true when boot follows a switched-core dormant power-down.
pub fn woke_from_dormant() -> bool {
    // POWMAN.CHIP_RESET had_swcore_pd bit is latching; last pwrup source also helps.
    let had_swcore_pd = pac::POWMAN.chip_reset().read().had_swcore_pd();
    let src = last_swcore_pwrup_source();
    had_swcore_pd && src != 0
}

/// Read a POWMAN scratch register (0..=7), retained in low-power states.
pub fn read_scratch(index: usize) -> u32 {
    pac::POWMAN.scratch(index).read()
}

/// Write a POWMAN scratch register (0..=7), retained in low-power states.
pub fn write_scratch(index: usize, value: u32) {
    // scratch regs are plain RW words in PAC; write full value.
    pac::POWMAN.scratch(index).write_value(value);
}

/// Returns the decoded last switched-core power-up source.
pub fn last_swcore_wake_source() -> WakeSource {
    WakeSource::from(last_swcore_pwrup_source())
}

/// Returns the current POWMAN power-up request state value.
pub fn current_pwrup_req() -> u8 {
    pac::POWMAN.current_pwrup_req().read().0 as u8
}

fn has_enabled_wake_source() -> bool {
    let powman = pac::POWMAN;
    // alarm pwrup
    if powman.timer().read().pwrup_on_alarm() && powman.timer().read().alarm_enab() {
        return true;
    }
    for i in 0..4 {
        if powman.pwrup(i).read().enable() {
            return true;
        }
    }
    false
}

fn disable_alarm() {
    let powman = pac::POWMAN;
    powman.timer().modify(|w| {
        w.0 = (w.0 & 0x0000_FFFF) | POWMAN_PASSWORD;
        w.set_alarm_enab(false);
    });
    powman.intr().write(|w| {
        w.0 = POWMAN_PASSWORD;
        w.set_timer(true);
    });
}

fn disable_all_pwrup_sources() {
    for i in 0..4 {
        disable_gpio_wake(i);
    }
}

/// Enter RP2350 POWMAN dormant/deep-sleep (switched-core power down).
///
/// This requests a POWMAN state transition that powers down the switched core.
/// SRAM retention is controlled by [`DormantConfig`]. XIP cache can also be kept.
///
/// Before calling this, configure at least one wake source:
/// - AON timer alarm with [`crate::aon_timer::AlarmWakeMode::DormantOnly`] or `Both`
///   (LPOSC clock source), or
/// - a POWMAN GPIO wake via [`GpioWake::configure_gpio`].
///
/// # Wake behavior
///
/// Wake from switched-core power-down restarts the device through the normal boot
/// path; this function does not return on successful dormant entry.
///
/// # Notes
///
/// - Call from a context where powering down the switched core is acceptable.
/// - Ensure no required DMA/master activity depends on powered-down domains.
/// - On RP2350 secure-only POWMAN register behavior applies as documented by the chip.
pub fn go_dormant(config: DormantConfig) -> Result<core::convert::Infallible, DormantError> {
    if !has_enabled_wake_source() {
        return Err(DormantError::NoWakeSource);
    }

    let powman = pac::POWMAN;

    // A pending pwrup request blocks powering up AND down (POWMAN STATE docs).
    // This happens e.g. when a level-sensitive GPIO wake is already active.
    let cur = powman.current_pwrup_req().read().current_pwrup_req();
    if cur != 0 {
        return Err(DormantError::WakeAlreadyPending);
    }

    // Configure what powers up when switched core is powered up by hardware wake.
    // bits in SEQ_CFG: hw_pwrup_sram0/1: 0=power-up, 1=no change.
    powman.seq_cfg().modify(|w| {
        w.0 = (w.0 & 0x0000_FFFF) | POWMAN_PASSWORD;
        w.set_hw_pwrup_sram0(!config.retain_sram0);
        w.set_hw_pwrup_sram1(!config.retain_sram1);
    });

    // STATE bits: 3=SWCORE,2=XIP,1=SRAM0,0=SRAM1 (1 = powered down)
    let mut req: u8 = 0;
    req |= 1 << 3; // SWCORE down
    if !config.retain_xip_cache {
        req |= 1 << 2;
    }
    if !config.retain_sram0 {
        req |= 1 << 1;
    }
    if !config.retain_sram1 {
        req |= 1 << 0;
    }

    // Request power-down. The actual transition happens when processors halt.
    powman.state().modify(|w| {
        w.0 = (w.0 & 0x0000_FFFF) | POWMAN_PASSWORD;
        w.set_req(req);
    });

    // Wait for the power-state machine to accept/complete the transition.
    // If SWCORE is powered down this will not continue executing.
    loop {
        crate::cpu::wfi();
    }
}
