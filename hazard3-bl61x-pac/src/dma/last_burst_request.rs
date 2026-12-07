#[doc = "Register `last_burst_request` reader"]
pub type R = crate::R<LastBurstRequestSpec>;
#[doc = "Register `last_burst_request` writer"]
pub type W = crate::W<LastBurstRequestSpec>;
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
    pub fn dma_softlbreq(&mut self) -> DmaSoftlbreqW<'_, LastBurstRequestSpec> {
        DmaSoftlbreqW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`last_burst_request::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`last_burst_request::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LastBurstRequestSpec;
impl crate::RegisterSpec for LastBurstRequestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`last_burst_request::R`](R) reader structure"]
impl crate::Readable for LastBurstRequestSpec {}
#[doc = "`write(|w| ..)` method takes [`last_burst_request::W`](W) writer structure"]
impl crate::Writable for LastBurstRequestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets last_burst_request to value 0"]
impl crate::Resettable for LastBurstRequestSpec {}
