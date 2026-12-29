#[doc = "Register `SPI_INTR_2_MAP` reader"]
pub type R = crate::R<SpiIntr2MapSpec>;
#[doc = "Register `SPI_INTR_2_MAP` writer"]
pub type W = crate::W<SpiIntr2MapSpec>;
#[doc = "Field `SPI_INTR_2_MAP` reader - reg_core0_spi_intr_2_map"]
pub type SpiIntr2MapR = crate::FieldReader;
#[doc = "Field `SPI_INTR_2_MAP` writer - reg_core0_spi_intr_2_map"]
pub type SpiIntr2MapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_spi_intr_2_map"]
    #[inline(always)]
    pub fn spi_intr_2_map(&self) -> SpiIntr2MapR {
        SpiIntr2MapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_spi_intr_2_map"]
    #[inline(always)]
    pub fn spi_intr_2_map(&mut self) -> SpiIntr2MapW<'_, SpiIntr2MapSpec> {
        SpiIntr2MapW::new(self, 0)
    }
}
#[doc = "spi1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_intr_2_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_intr_2_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpiIntr2MapSpec;
impl crate::RegisterSpec for SpiIntr2MapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spi_intr_2_map::R`](R) reader structure"]
impl crate::Readable for SpiIntr2MapSpec {}
#[doc = "`write(|w| ..)` method takes [`spi_intr_2_map::W`](W) writer structure"]
impl crate::Writable for SpiIntr2MapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SPI_INTR_2_MAP to value 0"]
impl crate::Resettable for SpiIntr2MapSpec {}
