#[doc = "Register `SPI_MEM_REJECT_INTR_MAP` reader"]
pub type R = crate::R<SpiMemRejectIntrMapSpec>;
#[doc = "Register `SPI_MEM_REJECT_INTR_MAP` writer"]
pub type W = crate::W<SpiMemRejectIntrMapSpec>;
#[doc = "Field `SPI_MEM_REJECT_INTR_MAP` reader - reg_core0_spi_mem_reject_intr_map"]
pub type SpiMemRejectIntrMapR = crate::FieldReader;
#[doc = "Field `SPI_MEM_REJECT_INTR_MAP` writer - reg_core0_spi_mem_reject_intr_map"]
pub type SpiMemRejectIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_spi_mem_reject_intr_map"]
    #[inline(always)]
    pub fn spi_mem_reject_intr_map(&self) -> SpiMemRejectIntrMapR {
        SpiMemRejectIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_spi_mem_reject_intr_map"]
    #[inline(always)]
    pub fn spi_mem_reject_intr_map(&mut self) -> SpiMemRejectIntrMapW<'_, SpiMemRejectIntrMapSpec> {
        SpiMemRejectIntrMapW::new(self, 0)
    }
}
#[doc = "spi mem reject intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_reject_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_mem_reject_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpiMemRejectIntrMapSpec;
impl crate::RegisterSpec for SpiMemRejectIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spi_mem_reject_intr_map::R`](R) reader structure"]
impl crate::Readable for SpiMemRejectIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`spi_mem_reject_intr_map::W`](W) writer structure"]
impl crate::Writable for SpiMemRejectIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SPI_MEM_REJECT_INTR_MAP to value 0"]
impl crate::Resettable for SpiMemRejectIntrMapSpec {}
