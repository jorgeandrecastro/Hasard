#[doc = "Register `dma_softsreq` reader"]
pub type R = crate::R<DmaSoftsreqSpec>;
#[doc = "Register `dma_softsreq` writer"]
pub type W = crate::W<DmaSoftsreqSpec>;
#[doc = "Field `dma_softsreq` reader - "]
pub type DmaSoftsreqR = crate::FieldReader<u32>;
#[doc = "Field `dma_softsreq` writer - "]
pub type DmaSoftsreqW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softsreq(&self) -> DmaSoftsreqR {
        DmaSoftsreqR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softsreq(&mut self) -> DmaSoftsreqW<'_, DmaSoftsreqSpec> {
        DmaSoftsreqW::new(self, 0)
    }
}
#[doc = "dma_softsreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softsreq::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softsreq::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaSoftsreqSpec;
impl crate::RegisterSpec for DmaSoftsreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_softsreq::R`](R) reader structure"]
impl crate::Readable for DmaSoftsreqSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_softsreq::W`](W) writer structure"]
impl crate::Writable for DmaSoftsreqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_softsreq to value 0"]
impl crate::Resettable for DmaSoftsreqSpec {}
