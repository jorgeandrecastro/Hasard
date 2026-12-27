#[doc = "Register `analog_ctrl2` reader"]
pub type R = crate::R<AnalogCtrl2Spec>;
#[doc = "Register `analog_ctrl2` writer"]
pub type W = crate::W<AnalogCtrl2Spec>;
#[doc = "Field `vref_scale_bit` reader - "]
pub type VrefScaleBitR = crate::BitReader;
#[doc = "Field `vref_scale_bit` writer - "]
pub type VrefScaleBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `xtalh_ctune` reader - "]
pub type XtalhCtuneR = crate::FieldReader;
#[doc = "Field `xtalh_ctune` writer - "]
pub type XtalhCtuneW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `rosc_spi_trig_bit` reader - "]
pub type RoscSpiTrigBitR = crate::BitReader;
#[doc = "Field `rosc_spi_trig_bit` writer - "]
pub type RoscSpiTrigBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `central_bais_enable_bit` reader - "]
pub type CentralBaisEnableBitR = crate::BitReader;
#[doc = "Field `central_bais_enable_bit` writer - "]
pub type CentralBaisEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rosc_cal_mode_bit` reader - "]
pub type RoscCalModeBitR = crate::BitReader;
#[doc = "Field `rosc_cal_mode_bit` writer - "]
pub type RoscCalModeBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bandgap_cal_manual` reader - "]
pub type BandgapCalManualR = crate::FieldReader;
#[doc = "Field `bandgap_cal_manual` writer - "]
pub type BandgapCalManualW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn vref_scale_bit(&self) -> VrefScaleBitR {
        VrefScaleBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8"]
    #[inline(always)]
    pub fn xtalh_ctune(&self) -> XtalhCtuneR {
        XtalhCtuneR::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rosc_spi_trig_bit(&self) -> RoscSpiTrigBitR {
        RoscSpiTrigBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn central_bais_enable_bit(&self) -> CentralBaisEnableBitR {
        CentralBaisEnableBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rosc_cal_mode_bit(&self) -> RoscCalModeBitR {
        RoscCalModeBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 23:28"]
    #[inline(always)]
    pub fn bandgap_cal_manual(&self) -> BandgapCalManualR {
        BandgapCalManualR::new(((self.bits >> 23) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn vref_scale_bit(&mut self) -> VrefScaleBitW<'_, AnalogCtrl2Spec> {
        VrefScaleBitW::new(self, 0)
    }
    #[doc = "Bits 1:8"]
    #[inline(always)]
    pub fn xtalh_ctune(&mut self) -> XtalhCtuneW<'_, AnalogCtrl2Spec> {
        XtalhCtuneW::new(self, 1)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rosc_spi_trig_bit(&mut self) -> RoscSpiTrigBitW<'_, AnalogCtrl2Spec> {
        RoscSpiTrigBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn central_bais_enable_bit(&mut self) -> CentralBaisEnableBitW<'_, AnalogCtrl2Spec> {
        CentralBaisEnableBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rosc_cal_mode_bit(&mut self) -> RoscCalModeBitW<'_, AnalogCtrl2Spec> {
        RoscCalModeBitW::new(self, 14)
    }
    #[doc = "Bits 23:28"]
    #[inline(always)]
    pub fn bandgap_cal_manual(&mut self) -> BandgapCalManualW<'_, AnalogCtrl2Spec> {
        BandgapCalManualW::new(self, 23)
    }
}
#[doc = "analog_ctrl2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl2Spec;
impl crate::RegisterSpec for AnalogCtrl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl2::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl2Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl2::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl2 to value 0"]
impl crate::Resettable for AnalogCtrl2Spec {}
