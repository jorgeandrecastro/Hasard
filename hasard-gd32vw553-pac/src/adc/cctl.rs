#[doc = "Register `cctl` reader"]
pub type R = crate::R<CctlSpec>;
#[doc = "Register `cctl` writer"]
pub type W = crate::W<CctlSpec>;
#[doc = "Field `adcck` reader - < ADC clock"]
pub type AdcckR = crate::FieldReader;
#[doc = "Field `adcck` writer - < ADC clock"]
pub type AdcckW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `tsvren` reader - < channel 9 (temperature sensor) and 10 (internal reference voltage) enable of ADC"]
pub type TsvrenR = crate::BitReader;
#[doc = "Field `tsvren` writer - < channel 9 (temperature sensor) and 10 (internal reference voltage) enable of ADC"]
pub type TsvrenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 16:18 - < ADC clock"]
    #[inline(always)]
    pub fn adcck(&self) -> AdcckR {
        AdcckR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 23 - < channel 9 (temperature sensor) and 10 (internal reference voltage) enable of ADC"]
    #[inline(always)]
    pub fn tsvren(&self) -> TsvrenR {
        TsvrenR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 16:18 - < ADC clock"]
    #[inline(always)]
    pub fn adcck(&mut self) -> AdcckW<'_, CctlSpec> {
        AdcckW::new(self, 16)
    }
    #[doc = "Bit 23 - < channel 9 (temperature sensor) and 10 (internal reference voltage) enable of ADC"]
    #[inline(always)]
    pub fn tsvren(&mut self) -> TsvrenW<'_, CctlSpec> {
        TsvrenW::new(self, 23)
    }
}
#[doc = "< ADC commom control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CctlSpec;
impl crate::RegisterSpec for CctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cctl::R`](R) reader structure"]
impl crate::Readable for CctlSpec {}
#[doc = "`write(|w| ..)` method takes [`cctl::W`](W) writer structure"]
impl crate::Writable for CctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cctl to value 0"]
impl crate::Resettable for CctlSpec {}
