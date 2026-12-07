#[doc = "Register `period_interval` reader"]
pub type R = crate::R<PeriodIntervalSpec>;
#[doc = "Register `period_interval` writer"]
pub type W = crate::W<PeriodIntervalSpec>;
#[doc = "Field `spi_cr_spi_prd_i` reader - "]
pub type SpiCrSpiPrdIR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_prd_i` writer - "]
pub type SpiCrSpiPrdIW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_i(&self) -> SpiCrSpiPrdIR {
        SpiCrSpiPrdIR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_i(&mut self) -> SpiCrSpiPrdIW<'_, PeriodIntervalSpec> {
        SpiCrSpiPrdIW::new(self, 0)
    }
}
#[doc = "Interval bitween frames\n\nYou can [`read`](crate::Reg::read) this register and get [`period_interval::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_interval::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriodIntervalSpec;
impl crate::RegisterSpec for PeriodIntervalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`period_interval::R`](R) reader structure"]
impl crate::Readable for PeriodIntervalSpec {}
#[doc = "`write(|w| ..)` method takes [`period_interval::W`](W) writer structure"]
impl crate::Writable for PeriodIntervalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets period_interval to value 0"]
impl crate::Resettable for PeriodIntervalSpec {}
