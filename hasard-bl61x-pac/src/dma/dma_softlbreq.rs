#[doc = "Register `dma_softlbreq` reader"]
pub type R = crate::R<DmaSoftlbreqSpec>;
#[doc = "Register `dma_softlbreq` writer"]
pub type W = crate::W<DmaSoftlbreqSpec>;
#[doc = "Field `dma_softlbreq` reader - "]
pub type DmaSoftlbreqR = crate::FieldReader<u32>;
#[doc = "Field `dma_softlbreq` writer - "]
pub type DmaSoftlbreqW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softlbreq(&self) -> DmaSoftlbreqR {
        DmaSoftlbreqR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softlbreq(&mut self) -> DmaSoftlbreqW<'_, DmaSoftlbreqSpec> {
        DmaSoftlbreqW::new(self, 0)
    }
}
#[doc = "dma_softlbreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softlbreq::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softlbreq::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaSoftlbreqSpec;
impl crate::RegisterSpec for DmaSoftlbreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_softlbreq::R`](R) reader structure"]
impl crate::Readable for DmaSoftlbreqSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_softlbreq::W`](W) writer structure"]
impl crate::Writable for DmaSoftlbreqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_softlbreq to value 0"]
impl crate::Resettable for DmaSoftlbreqSpec {}
