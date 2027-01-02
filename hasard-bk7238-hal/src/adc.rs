//! Minimal polling SARADC (BK7238).
//!
//! BK7238 XH-WB3S channel mapping (LibreTiny/OpenBK):
//! ADC1=P26, ADC2=P24, ADC3=P20, ADC4=P28, ADC5=P1, ADC6=P10.
//! P24/P26 conflict with I2C2 OLED on XH-WB3S.

use crate::pac;

/// ADC channel (SARADC channel number).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Adc1 = 1,
    Adc2 = 2,
    Adc3 = 3,
    Adc4 = 4,
    Adc5 = 5,
    Adc6 = 6,
}

/// Polling SARADC.
pub struct Adc {
    adc: pac::Saradc,
}

impl Adc {
    /// Enable SARADC block/clocks and configure for single conversions.
    pub fn new(adc: pac::Saradc, sys: &pac::SysCtrl, icu: &pac::Icu) -> Self {
        sys.block_en_cfg().modify(|_, w| w.blk_en_saradc().set_bit());
        icu.peri_clk_pwd().modify(|_, w| w.pwd_saradc_clk().clear_bit());
        icu.peri_clk_gating()
            .modify(|_, w| w.clkgate_disable_saradc_apb().clear_bit());

        adc.config0().write(|w| unsafe {
            w.saradc_adc_pwd().clear_bit();
            w.saradc_adc_clk().set_bit();
            w.saradc_adc_xtal_freq().bits(26);
            w.saradc_adc_pwr_xus().bits(0x10);
            w.saradc_adc_nt_num().bits(0)
        });
        adc.config1().write(|w| unsafe {
            w.saradc_adc_pre_div().bits(9);
            w.saradc_adc_sample_rate().bits(20);
            w.saradc_adc_target_nopwd().set_bit();
            w.saradc_adc_target_num().bits(1)
        });
        adc.config2().write(|w| unsafe {
            w.saradc_adc_chnl().bits(0);
            w.saradc_adc_drop_num().bits(0);
            w.saradc_adc_sum_filter().bits(0);
            w.saradc_adc_sat_enable().clear_bit();
            w.saradc_adc_sat_ctrl().bits(0)
        });
        adc.config5().write(|w| unsafe { w.saradc_adc_timeout().bits(0x00ff_ffff) });
        adc.state().write(|w| {
            w.saradc_adc_fifo_enable().set_bit();
            w.saradc_adc_fifo_int_state().set_bit();
            w.saradc_adc_conv_done_state().set_bit();
            w.saradc_adc_timeout_int_state().set_bit();
            w.saradc_adc_fifo_int_enable().clear_bit();
            w.saradc_adc_conv_int_enable().clear_bit();
            w.saradc_adc_timeout_int_enable().clear_bit();
            unsafe { w.saradc_adc_fifo_level().bits(0) }
        });

        Self { adc }
    }

    /// Blocking single conversion. Returns raw ADC data.
    pub fn read(&mut self, channel: Channel) -> u16 {
        let adc = &self.adc;
        adc.state().modify(|_, w| {
            w.saradc_adc_conv_done_state().set_bit();
            w.saradc_adc_timeout_int_state().set_bit();
            w.saradc_adc_fifo_int_state().set_bit()
        });
        adc.config2().modify(|_, w| unsafe { w.saradc_adc_chnl().bits(channel as u8) });
        adc.config0().modify(|_, w| {
            w.saradc_adc_pwd().clear_bit();
            w.saradc_adc_clk().set_bit();
            w.saradc_adc_force_quit().clear_bit();
            w.saradc_adc_start_sadc().set_bit()
        });

        let mut spins: u32 = 0;
        loop {
            let st = adc.state().read();
            if st.saradc_adc_conv_done_state().bit_is_set() || st.saradc_adc_fifo_empty().bit_is_clear() {
                break;
            }
            spins = spins.wrapping_add(1);
            if spins > 2_000_000 {
                break;
            }
            core::hint::spin_loop();
        }

        let data = adc.data().read().bits() as u16;
        adc.config0().modify(|_, w| w.saradc_adc_start_sadc().clear_bit());
        adc.state().modify(|_, w| {
            w.saradc_adc_conv_done_state().set_bit();
            w.saradc_adc_timeout_int_state().set_bit();
            w.saradc_adc_fifo_int_state().set_bit()
        });
        data
    }
}
