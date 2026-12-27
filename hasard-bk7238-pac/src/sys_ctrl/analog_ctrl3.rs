#[doc = "Register `analog_ctrl3` reader"]
pub type R = crate::R<AnalogCtrl3Spec>;
#[doc = "Register `analog_ctrl3` writer"]
pub type W = crate::W<AnalogCtrl3Spec>;
#[doc = "Field `manu_en_32k` reader - "]
pub type ManuEn32kR = crate::BitReader;
#[doc = "Field `manu_en_32k` writer - "]
pub type ManuEn32kW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `analog_buf_sel_rx_bit` reader - "]
pub type AnalogBufSelRxBitR = crate::BitReader;
#[doc = "Field `analog_buf_sel_rx_bit` writer - "]
pub type AnalogBufSelRxBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ampbias_outen_bit` reader - "]
pub type AmpbiasOutenBitR = crate::BitReader;
#[doc = "Field `ampbias_outen_bit` writer - "]
pub type AmpbiasOutenBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn manu_en_32k(&self) -> ManuEn32kR {
        ManuEn32kR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn analog_buf_sel_rx_bit(&self) -> AnalogBufSelRxBitR {
        AnalogBufSelRxBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ampbias_outen_bit(&self) -> AmpbiasOutenBitR {
        AmpbiasOutenBitR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn manu_en_32k(&mut self) -> ManuEn32kW<'_, AnalogCtrl3Spec> {
        ManuEn32kW::new(self, 7)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn analog_buf_sel_rx_bit(&mut self) -> AnalogBufSelRxBitW<'_, AnalogCtrl3Spec> {
        AnalogBufSelRxBitW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ampbias_outen_bit(&mut self) -> AmpbiasOutenBitW<'_, AnalogCtrl3Spec> {
        AmpbiasOutenBitW::new(self, 11)
    }
}
#[doc = "analog_ctrl3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl3Spec;
impl crate::RegisterSpec for AnalogCtrl3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl3::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl3Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl3::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl3 to value 0"]
impl crate::Resettable for AnalogCtrl3Spec {}
