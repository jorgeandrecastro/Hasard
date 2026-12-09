#[doc = "Register `timeout` reader"]
pub type R = crate::R<TimeoutSpec>;
#[doc = "Register `timeout` writer"]
pub type W = crate::W<TimeoutSpec>;
#[doc = "Field `spi_cr_spi_sto_value` reader - "]
pub type SpiCrSpiStoValueR = crate::FieldReader<u16>;
#[doc = "Field `spi_cr_spi_sto_value` writer - "]
pub type SpiCrSpiStoValueW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_value(&self) -> SpiCrSpiStoValueR {
        SpiCrSpiStoValueR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_value(&mut self) -> SpiCrSpiStoValueW<'_, TimeoutSpec> {
        SpiCrSpiStoValueW::new(self, 0)
    }
}
#[doc = "Slave mode transmit timeout values\n\nYou can [`read`](crate::Reg::read) this register and get [`timeout::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timeout::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeoutSpec;
impl crate::RegisterSpec for TimeoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timeout::R`](R) reader structure"]
impl crate::Readable for TimeoutSpec {}
#[doc = "`write(|w| ..)` method takes [`timeout::W`](W) writer structure"]
impl crate::Writable for TimeoutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timeout to value 0"]
impl crate::Resettable for TimeoutSpec {}
