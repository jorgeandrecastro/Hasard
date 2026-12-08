#[doc = "Register `dma_softlsreq` reader"]
pub type R = crate::R<DmaSoftlsreqSpec>;
#[doc = "Register `dma_softlsreq` writer"]
pub type W = crate::W<DmaSoftlsreqSpec>;
#[doc = "Field `dma_softlsreq` reader - "]
pub type DmaSoftlsreqR = crate::FieldReader<u32>;
#[doc = "Field `dma_softlsreq` writer - "]
pub type DmaSoftlsreqW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softlsreq(&self) -> DmaSoftlsreqR {
        DmaSoftlsreqR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softlsreq(&mut self) -> DmaSoftlsreqW<'_, DmaSoftlsreqSpec> {
        DmaSoftlsreqW::new(self, 0)
    }
}
#[doc = "dma_softlsreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softlsreq::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softlsreq::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaSoftlsreqSpec;
impl crate::RegisterSpec for DmaSoftlsreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_softlsreq::R`](R) reader structure"]
impl crate::Readable for DmaSoftlsreqSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_softlsreq::W`](W) writer structure"]
impl crate::Writable for DmaSoftlsreqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_softlsreq to value 0"]
impl crate::Resettable for DmaSoftlsreqSpec {}
