#[doc = "Register `dat` reader"]
pub type R = crate::R<DatSpec>;
#[doc = "Register `dat` writer"]
pub type W = crate::W<DatSpec>;
#[doc = "Field `spi_dat` reader - "]
pub type SpiDatR = crate::FieldReader<u16>;
#[doc = "Field `spi_dat` writer - "]
pub type SpiDatW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn spi_dat(&self) -> SpiDatR {
        SpiDatR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn spi_dat(&mut self) -> SpiDatW<'_, DatSpec> {
        SpiDatW::new(self, 0)
    }
}
#[doc = "dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`dat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DatSpec;
impl crate::RegisterSpec for DatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dat::R`](R) reader structure"]
impl crate::Readable for DatSpec {}
#[doc = "`write(|w| ..)` method takes [`dat::W`](W) writer structure"]
impl crate::Writable for DatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dat to value 0"]
impl crate::Resettable for DatSpec {}
