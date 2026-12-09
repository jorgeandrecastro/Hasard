//! Core voltage regulator.

use super::ClockError;
use crate::pac;

/// Core voltage regulator settings.
///
/// The voltage regulator can be configured for different output voltages.
/// Higher voltages allow for higher clock frequencies but increase power consumption and heat.
///
/// **Note**: The maximum voltage is 1.30V, unless unlocked by setting unless the voltage limit
/// is disabled using the disable_voltage_limit field in the vreg_ctrl register. For lack of practical use at this
/// point in time, this is not implemented here. So the maximum voltage in this enum is 1.30V for now.
#[cfg(feature = "_rp235x")]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CoreVoltage {
    /// 0.55V
    V0_55 = 0b00000,
    /// 0.60V
    V0_60 = 0b00001,
    /// 0.65V
    V0_65 = 0b00010,
    /// 0.70V
    V0_70 = 0b00011,
    /// 0.75V
    V0_75 = 0b00100,
    /// 0.80V
    V0_80 = 0b00101,
    /// 0.85V
    V0_85 = 0b00110,
    /// 0.90V
    V0_90 = 0b00111,
    /// 0.95V
    V0_95 = 0b01000,
    /// 1.00V
    V1_00 = 0b01001,
    /// 1.05V
    V1_05 = 0b01010,
    /// 1.10V - Default voltage level
    V1_10 = 0b01011,
    /// 1.15V
    V1_15 = 0b01100,
    /// 1.20V
    V1_20 = 0b01101,
    /// 1.25V
    V1_25 = 0b01110,
    /// 1.30V
    V1_30 = 0b01111,
}

impl CoreVoltage {
    /// Get the recommended Brown-Out Detection (BOD) setting for this voltage.
    /// Sets the BOD threshold to approximately 80% of the core voltage.
    fn recommended_bod(self) -> u8 {
        match self {
            CoreVoltage::V0_55 => 0b00001, // 0.516V (~94% of 0.55V)
            CoreVoltage::V0_60 => 0b00010, // 0.559V (~93% of 0.60V)
            CoreVoltage::V0_65 => 0b00011, // 0.602V (~93% of 0.65V)
            CoreVoltage::V0_70 => 0b00011, // 0.602V (~86% of 0.70V)
            CoreVoltage::V0_75 => 0b00100, // 0.645V (~86% of 0.75V)
            CoreVoltage::V0_80 => 0b00101, // 0.688V (~86% of 0.80V)
            CoreVoltage::V0_85 => 0b00110, // 0.731V (~86% of 0.85V)
            CoreVoltage::V0_90 => 0b00110, // 0.731V (~81% of 0.90V)
            CoreVoltage::V0_95 => 0b00111, // 0.774V (~81% of 0.95V)
            CoreVoltage::V1_00 => 0b01000, // 0.817V (~82% of 1.00V)
            CoreVoltage::V1_05 => 0b01000, // 0.817V (~78% of 1.05V)
            CoreVoltage::V1_10 => 0b01001, // 0.860V (~78% of 1.10V), the default
            CoreVoltage::V1_15 => 0b01001, // 0.860V (~75% of 1.15V)
            CoreVoltage::V1_20 => 0b01010, // 0.903V (~75% of 1.20V)
            CoreVoltage::V1_25 => 0b01010, // 0.903V (~72% of 1.25V)
            CoreVoltage::V1_30 => 0b01011, // 0.946V (~73% of 1.30V)
        }
    }
}

/// Apply a core voltage, if it differs from the current one.
///
/// `rosc_freq` is used to convert the stabilization delay into CPU cycles.
pub(super) fn apply(voltage: CoreVoltage, stabilization_delay_us: Option<u32>, rosc_freq: u32) {
    let vreg = pac::POWMAN;

    let current_vsel = vreg.vreg().read().vsel();
    let target_vsel = voltage as u8;

    if target_vsel == current_vsel {
        return;
    }

    // For rp235x changes to the voltage regulator are protected by a password, see datasheet
    // section 6.4 Power Management (POWMAN) Registers. The password is "5AFE" (0x5AFE),
    // it must be set in the top 16 bits of the registers.
    // Unlock the VREG control interface, this cannot be locked after being unlocked.
    vreg.vreg_ctrl().modify(|w| {
        w.0 = (w.0 & 0x0000FFFF) | (0x5AFE << 16); // Password
        w.set_unlock(true);
    });
    // Set the regulator to the target voltage
    vreg.vreg().modify(|w| {
        w.0 = (w.0 & 0x0000FFFF) | (0x5AFE << 16); // Password
        w.set_vsel(target_vsel);
    });

    // Wait for the voltage to stabilize. Use the provided delay or default based on voltage.
    let settling_time_us = stabilization_delay_us.unwrap_or(match voltage {
        CoreVoltage::V1_15 => 1000,                                           // 1ms for 1.15V
        CoreVoltage::V1_20 | CoreVoltage::V1_25 | CoreVoltage::V1_30 => 2000, // 2ms for higher voltages
        _ => 0,                                                               // no delay for all others
    });

    if settling_time_us != 0 {
        // Delay in microseconds, using the ROSC frequency to calculate cycles
        let cycles_per_us = rosc_freq / 1_000_000;
        let delay_cycles = settling_time_us * cycles_per_us;
        crate::cpu::delay(delay_cycles);
    }

    vreg.bod().write(|w| {
        w.0 = (w.0 & 0x0000FFFF) | (0x5AFE << 16); // Set the password
        w.set_vsel(voltage.recommended_bod());
        w.set_en(true); // Enable brownout detection
    });
}

/// The core voltage of the chip.
///
/// Returns the current core voltage or an error if the voltage register
/// contains an unknown value.
pub fn core_voltage() -> Result<CoreVoltage, ClockError> {
    let vreg = pac::POWMAN;
    let vsel = vreg.vreg().read().vsel();
    match vsel {
        0b00000 => Ok(CoreVoltage::V0_55),
        0b00001 => Ok(CoreVoltage::V0_60),
        0b00010 => Ok(CoreVoltage::V0_65),
        0b00011 => Ok(CoreVoltage::V0_70),
        0b00100 => Ok(CoreVoltage::V0_75),
        0b00101 => Ok(CoreVoltage::V0_80),
        0b00110 => Ok(CoreVoltage::V0_85),
        0b00111 => Ok(CoreVoltage::V0_90),
        0b01000 => Ok(CoreVoltage::V0_95),
        0b01001 => Ok(CoreVoltage::V1_00),
        0b01010 => Ok(CoreVoltage::V1_05),
        0b01011 => Ok(CoreVoltage::V1_10),
        0b01100 => Ok(CoreVoltage::V1_15),
        0b01101 => Ok(CoreVoltage::V1_20),
        0b01110 => Ok(CoreVoltage::V1_25),
        0b01111 => Ok(CoreVoltage::V1_30),
        _ => Err(ClockError::UnexpectedCoreVoltageRead),
    }
}
