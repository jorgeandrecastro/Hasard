#[doc = "Register `analog_ctrl0` reader"]
pub type R = crate::R<AnalogCtrl0Spec>;
#[doc = "Register `analog_ctrl0` writer"]
pub type W = crate::W<AnalogCtrl0Spec>;
#[doc = "Field `spi_det_en` reader - "]
pub type SpiDetEnR = crate::BitReader;
#[doc = "Field `spi_det_en` writer - "]
pub type SpiDetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_trig_bit` reader - "]
pub type SpiTrigBitR = crate::BitReader;
#[doc = "Field `spi_trig_bit` writer - "]
pub type SpiTrigBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lpen_dpll` reader - "]
pub type LpenDpllR = crate::BitReader;
#[doc = "Field `lpen_dpll` writer - "]
pub type LpenDpllW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_det_en(&self) -> SpiDetEnR {
        SpiDetEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn spi_trig_bit(&self) -> SpiTrigBitR {
        SpiTrigBitR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn lpen_dpll(&self) -> LpenDpllR {
        LpenDpllR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_det_en(&mut self) -> SpiDetEnW<'_, AnalogCtrl0Spec> {
        SpiDetEnW::new(self, 4)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn spi_trig_bit(&mut self) -> SpiTrigBitW<'_, AnalogCtrl0Spec> {
        SpiTrigBitW::new(self, 19)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn lpen_dpll(&mut self) -> LpenDpllW<'_, AnalogCtrl0Spec> {
        LpenDpllW::new(self, 27)
    }
}
#[doc = "analog_ctrl0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl0Spec;
impl crate::RegisterSpec for AnalogCtrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl0::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl0::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl0 to value 0"]
impl crate::Resettable for AnalogCtrl0Spec {}
