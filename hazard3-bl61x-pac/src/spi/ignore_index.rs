#[doc = "Register `ignore_index` reader"]
pub type R = crate::R<IgnoreIndexSpec>;
#[doc = "Register `ignore_index` writer"]
pub type W = crate::W<IgnoreIndexSpec>;
#[doc = "Field `spi_cr_spi_rxd_ignr_p` reader - "]
pub type SpiCrSpiRxdIgnrPR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_rxd_ignr_p` writer - "]
pub type SpiCrSpiRxdIgnrPW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `spi_cr_spi_rxd_ignr_s` reader - "]
pub type SpiCrSpiRxdIgnrSR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_rxd_ignr_s` writer - "]
pub type SpiCrSpiRxdIgnrSW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_p(&self) -> SpiCrSpiRxdIgnrPR {
        SpiCrSpiRxdIgnrPR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_s(&self) -> SpiCrSpiRxdIgnrSR {
        SpiCrSpiRxdIgnrSR::new(((self.bits >> 16) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_p(&mut self) -> SpiCrSpiRxdIgnrPW<'_, IgnoreIndexSpec> {
        SpiCrSpiRxdIgnrPW::new(self, 0)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_s(&mut self) -> SpiCrSpiRxdIgnrSW<'_, IgnoreIndexSpec> {
        SpiCrSpiRxdIgnrSW::new(self, 16)
    }
}
#[doc = "Receive ignore index configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`ignore_index::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ignore_index::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IgnoreIndexSpec;
impl crate::RegisterSpec for IgnoreIndexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ignore_index::R`](R) reader structure"]
impl crate::Readable for IgnoreIndexSpec {}
#[doc = "`write(|w| ..)` method takes [`ignore_index::W`](W) writer structure"]
impl crate::Writable for IgnoreIndexSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ignore_index to value 0"]
impl crate::Resettable for IgnoreIndexSpec {}
