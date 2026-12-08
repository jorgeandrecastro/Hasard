#[doc = "Register `dma_softbreq` reader"]
pub type R = crate::R<DmaSoftbreqSpec>;
#[doc = "Register `dma_softbreq` writer"]
pub type W = crate::W<DmaSoftbreqSpec>;
#[doc = "Field `dma_softbreq` reader - "]
pub type DmaSoftbreqR = crate::FieldReader<u32>;
#[doc = "Field `dma_softbreq` writer - "]
pub type DmaSoftbreqW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softbreq(&self) -> DmaSoftbreqR {
        DmaSoftbreqR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_softbreq(&mut self) -> DmaSoftbreqW<'_, DmaSoftbreqSpec> {
        DmaSoftbreqW::new(self, 0)
    }
}
#[doc = "dma_softbreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softbreq::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softbreq::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaSoftbreqSpec;
impl crate::RegisterSpec for DmaSoftbreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_softbreq::R`](R) reader structure"]
impl crate::Readable for DmaSoftbreqSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_softbreq::W`](W) writer structure"]
impl crate::Writable for DmaSoftbreqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_softbreq to value 0"]
impl crate::Resettable for DmaSoftbreqSpec {}
