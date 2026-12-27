#[doc = "Register `chip_id` reader"]
pub type R = crate::R<ChipIdSpec>;
#[doc = "Register `chip_id` writer"]
pub type W = crate::W<ChipIdSpec>;
#[doc = "Field `mclk_mux` reader - "]
pub type MclkMuxR = crate::FieldReader;
#[doc = "Field `mclk_mux` writer - "]
pub type MclkMuxW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `mclk_div` reader - "]
pub type MclkDivR = crate::FieldReader;
#[doc = "Field `mclk_div` writer - "]
pub type MclkDivW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `flash_26m_mux_bit` reader - "]
pub type Flash26mMuxBitR = crate::BitReader;
#[doc = "Field `flash_26m_mux_bit` writer - "]
pub type Flash26mMuxBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hclk_div2_en_bit` reader - "]
pub type HclkDiv2EnBitR = crate::BitReader;
#[doc = "Field `hclk_div2_en_bit` writer - "]
pub type HclkDiv2EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `modem_clk480m_pwd_bit` reader - "]
pub type ModemClk480mPwdBitR = crate::BitReader;
#[doc = "Field `modem_clk480m_pwd_bit` writer - "]
pub type ModemClk480mPwdBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_clk480m_pwd_bit` reader - "]
pub type MacClk480mPwdBitR = crate::BitReader;
#[doc = "Field `mac_clk480m_pwd_bit` writer - "]
pub type MacClk480mPwdBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mpif_clk_invert_bit` reader - "]
pub type MpifClkInvertBitR = crate::BitReader;
#[doc = "Field `mpif_clk_invert_bit` writer - "]
pub type MpifClkInvertBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdio_clk_invert_bit` reader - "]
pub type SdioClkInvertBitR = crate::BitReader;
#[doc = "Field `sdio_clk_invert_bit` writer - "]
pub type SdioClkInvertBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_clkdiv_reset_bit` reader - "]
pub type DpllClkdivResetBitR = crate::BitReader;
#[doc = "Field `dpll_clkdiv_reset_bit` writer - "]
pub type DpllClkdivResetBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_rf_en_bit` reader - "]
pub type BleRfEnBitR = crate::BitReader;
#[doc = "Field `ble_rf_en_bit` writer - "]
pub type BleRfEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `flash_sck_iocap` reader - "]
pub type FlashSckIocapR = crate::FieldReader;
#[doc = "Field `flash_sck_iocap` writer - "]
pub type FlashSckIocapW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `pwd_ahbclk_in_sleep_bit` reader - "]
pub type PwdAhbclkInSleepBitR = crate::BitReader;
#[doc = "Field `pwd_ahbclk_in_sleep_bit` writer - "]
pub type PwdAhbclkInSleepBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_armclk_in_wfi_bit` reader - "]
pub type PwdArmclkInWfiBitR = crate::BitReader;
#[doc = "Field `pwd_armclk_in_wfi_bit` writer - "]
pub type PwdArmclkInWfiBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `flash_spi_mux_bit` reader - "]
pub type FlashSpiMuxBitR = crate::BitReader;
#[doc = "Field `flash_spi_mux_bit` writer - "]
pub type FlashSpiMuxBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efuse_vdd25_en` reader - "]
pub type EfuseVdd25EnR = crate::BitReader;
#[doc = "Field `efuse_vdd25_en` writer - "]
pub type EfuseVdd25EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_rf_pta_en_bit` reader - "]
pub type BleRfPtaEnBitR = crate::BitReader;
#[doc = "Field `ble_rf_pta_en_bit` writer - "]
pub type BleRfPtaEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn mclk_mux(&self) -> MclkMuxR {
        MclkMuxR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn mclk_div(&self) -> MclkDivR {
        MclkDivR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn flash_26m_mux_bit(&self) -> Flash26mMuxBitR {
        Flash26mMuxBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hclk_div2_en_bit(&self) -> HclkDiv2EnBitR {
        HclkDiv2EnBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn modem_clk480m_pwd_bit(&self) -> ModemClk480mPwdBitR {
        ModemClk480mPwdBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn mac_clk480m_pwd_bit(&self) -> MacClk480mPwdBitR {
        MacClk480mPwdBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn mpif_clk_invert_bit(&self) -> MpifClkInvertBitR {
        MpifClkInvertBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn sdio_clk_invert_bit(&self) -> SdioClkInvertBitR {
        SdioClkInvertBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dpll_clkdiv_reset_bit(&self) -> DpllClkdivResetBitR {
        DpllClkdivResetBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ble_rf_en_bit(&self) -> BleRfEnBitR {
        BleRfEnBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn flash_sck_iocap(&self) -> FlashSckIocapR {
        FlashSckIocapR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwd_ahbclk_in_sleep_bit(&self) -> PwdAhbclkInSleepBitR {
        PwdAhbclkInSleepBitR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn pwd_armclk_in_wfi_bit(&self) -> PwdArmclkInWfiBitR {
        PwdArmclkInWfiBitR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn flash_spi_mux_bit(&self) -> FlashSpiMuxBitR {
        FlashSpiMuxBitR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn efuse_vdd25_en(&self) -> EfuseVdd25EnR {
        EfuseVdd25EnR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ble_rf_pta_en_bit(&self) -> BleRfPtaEnBitR {
        BleRfPtaEnBitR::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn mclk_mux(&mut self) -> MclkMuxW<'_, ChipIdSpec> {
        MclkMuxW::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn mclk_div(&mut self) -> MclkDivW<'_, ChipIdSpec> {
        MclkDivW::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn flash_26m_mux_bit(&mut self) -> Flash26mMuxBitW<'_, ChipIdSpec> {
        Flash26mMuxBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hclk_div2_en_bit(&mut self) -> HclkDiv2EnBitW<'_, ChipIdSpec> {
        HclkDiv2EnBitW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn modem_clk480m_pwd_bit(&mut self) -> ModemClk480mPwdBitW<'_, ChipIdSpec> {
        ModemClk480mPwdBitW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn mac_clk480m_pwd_bit(&mut self) -> MacClk480mPwdBitW<'_, ChipIdSpec> {
        MacClk480mPwdBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn mpif_clk_invert_bit(&mut self) -> MpifClkInvertBitW<'_, ChipIdSpec> {
        MpifClkInvertBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn sdio_clk_invert_bit(&mut self) -> SdioClkInvertBitW<'_, ChipIdSpec> {
        SdioClkInvertBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dpll_clkdiv_reset_bit(&mut self) -> DpllClkdivResetBitW<'_, ChipIdSpec> {
        DpllClkdivResetBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ble_rf_en_bit(&mut self) -> BleRfEnBitW<'_, ChipIdSpec> {
        BleRfEnBitW::new(self, 15)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn flash_sck_iocap(&mut self) -> FlashSckIocapW<'_, ChipIdSpec> {
        FlashSckIocapW::new(self, 18)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwd_ahbclk_in_sleep_bit(&mut self) -> PwdAhbclkInSleepBitW<'_, ChipIdSpec> {
        PwdAhbclkInSleepBitW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn pwd_armclk_in_wfi_bit(&mut self) -> PwdArmclkInWfiBitW<'_, ChipIdSpec> {
        PwdArmclkInWfiBitW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn flash_spi_mux_bit(&mut self) -> FlashSpiMuxBitW<'_, ChipIdSpec> {
        FlashSpiMuxBitW::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn efuse_vdd25_en(&mut self) -> EfuseVdd25EnW<'_, ChipIdSpec> {
        EfuseVdd25EnW::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ble_rf_pta_en_bit(&mut self) -> BleRfPtaEnBitW<'_, ChipIdSpec> {
        BleRfPtaEnBitW::new(self, 24)
    }
}
#[doc = "chip_id register\n\nYou can [`read`](crate::Reg::read) this register and get [`chip_id::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chip_id::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChipIdSpec;
impl crate::RegisterSpec for ChipIdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chip_id::R`](R) reader structure"]
impl crate::Readable for ChipIdSpec {}
#[doc = "`write(|w| ..)` method takes [`chip_id::W`](W) writer structure"]
impl crate::Writable for ChipIdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets chip_id to value 0"]
impl crate::Resettable for ChipIdSpec {}
