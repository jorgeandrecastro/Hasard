#[doc = "Register `period_control` reader"]
pub type R = crate::R<PeriodControlSpec>;
#[doc = "Register `period_control` writer"]
pub type W = crate::W<PeriodControlSpec>;
#[doc = "Field `spi_cr_spi_prd_s` reader - "]
pub type SpiCrSpiPrdSR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_prd_s` writer - "]
pub type SpiCrSpiPrdSW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `spi_cr_spi_prd_p` reader - "]
pub type SpiCrSpiPrdPR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_prd_p` writer - "]
pub type SpiCrSpiPrdPW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `spi_cr_spi_prd_d_ph_0` reader - "]
pub type SpiCrSpiPrdDPh0R = crate::FieldReader;
#[doc = "Field `spi_cr_spi_prd_d_ph_0` writer - "]
pub type SpiCrSpiPrdDPh0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `spi_cr_spi_prd_d_ph_1` reader - "]
pub type SpiCrSpiPrdDPh1R = crate::FieldReader;
#[doc = "Field `spi_cr_spi_prd_d_ph_1` writer - "]
pub type SpiCrSpiPrdDPh1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_s(&self) -> SpiCrSpiPrdSR {
        SpiCrSpiPrdSR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_p(&self) -> SpiCrSpiPrdPR {
        SpiCrSpiPrdPR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_d_ph_0(&self) -> SpiCrSpiPrdDPh0R {
        SpiCrSpiPrdDPh0R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_d_ph_1(&self) -> SpiCrSpiPrdDPh1R {
        SpiCrSpiPrdDPh1R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_s(&mut self) -> SpiCrSpiPrdSW<'_, PeriodControlSpec> {
        SpiCrSpiPrdSW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_p(&mut self) -> SpiCrSpiPrdPW<'_, PeriodControlSpec> {
        SpiCrSpiPrdPW::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_d_ph_0(&mut self) -> SpiCrSpiPrdDPh0W<'_, PeriodControlSpec> {
        SpiCrSpiPrdDPh0W::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn spi_cr_spi_prd_d_ph_1(&mut self) -> SpiCrSpiPrdDPh1W<'_, PeriodControlSpec> {
        SpiCrSpiPrdDPh1W::new(self, 24)
    }
}
#[doc = "Duration of control signals\n\nYou can [`read`](crate::Reg::read) this register and get [`period_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriodControlSpec;
impl crate::RegisterSpec for PeriodControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`period_control::R`](R) reader structure"]
impl crate::Readable for PeriodControlSpec {}
#[doc = "`write(|w| ..)` method takes [`period_control::W`](W) writer structure"]
impl crate::Writable for PeriodControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets period_control to value 0"]
impl crate::Resettable for PeriodControlSpec {}
