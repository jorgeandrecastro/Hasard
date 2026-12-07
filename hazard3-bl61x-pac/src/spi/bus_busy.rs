#[doc = "Register `bus_busy` reader"]
pub type R = crate::R<BusBusySpec>;
#[doc = "Register `bus_busy` writer"]
pub type W = crate::W<BusBusySpec>;
#[doc = "Field `spi_sts_spi_bus_busy` reader - "]
pub type SpiStsSpiBusBusyR = crate::BitReader;
#[doc = "Field `spi_sts_spi_bus_busy` writer - "]
pub type SpiStsSpiBusBusyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_sts_spi_bus_busy(&self) -> SpiStsSpiBusBusyR {
        SpiStsSpiBusBusyR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_sts_spi_bus_busy(&mut self) -> SpiStsSpiBusBusyW<'_, BusBusySpec> {
        SpiStsSpiBusBusyW::new(self, 0)
    }
}
#[doc = "Bus busy state indicator\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_busy::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_busy::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BusBusySpec;
impl crate::RegisterSpec for BusBusySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bus_busy::R`](R) reader structure"]
impl crate::Readable for BusBusySpec {}
#[doc = "`write(|w| ..)` method takes [`bus_busy::W`](W) writer structure"]
impl crate::Writable for BusBusySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bus_busy to value 0"]
impl crate::Resettable for BusBusySpec {}
