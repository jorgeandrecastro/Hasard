#[doc = "Register `analog_spi` reader"]
pub type R = crate::R<AnalogSpiSpec>;
#[doc = "Register `analog_spi` writer"]
pub type W = crate::W<AnalogSpiSpec>;
#[doc = "Field `ana_spi_staet` reader - "]
pub type AnaSpiStaetR = crate::FieldReader;
#[doc = "Field `ana_spi_staet` writer - "]
pub type AnaSpiStaetW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `ana_spi_freq_div` reader - "]
pub type AnaSpiFreqDivR = crate::FieldReader;
#[doc = "Field `ana_spi_freq_div` writer - "]
pub type AnaSpiFreqDivW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn ana_spi_staet(&self) -> AnaSpiStaetR {
        AnaSpiStaetR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn ana_spi_freq_div(&self) -> AnaSpiFreqDivR {
        AnaSpiFreqDivR::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn ana_spi_staet(&mut self) -> AnaSpiStaetW<'_, AnalogSpiSpec> {
        AnaSpiStaetW::new(self, 0)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn ana_spi_freq_div(&mut self) -> AnaSpiFreqDivW<'_, AnalogSpiSpec> {
        AnaSpiFreqDivW::new(self, 26)
    }
}
#[doc = "analog_spi register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_spi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_spi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogSpiSpec;
impl crate::RegisterSpec for AnalogSpiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_spi::R`](R) reader structure"]
impl crate::Readable for AnalogSpiSpec {}
#[doc = "`write(|w| ..)` method takes [`analog_spi::W`](W) writer structure"]
impl crate::Writable for AnalogSpiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_spi to value 0"]
impl crate::Resettable for AnalogSpiSpec {}
