#[doc = "Register `burst_request` reader"]
pub type R = crate::R<BurstRequestSpec>;
#[doc = "Register `burst_request` writer"]
pub type W = crate::W<BurstRequestSpec>;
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
    pub fn dma_softbreq(&mut self) -> DmaSoftbreqW<'_, BurstRequestSpec> {
        DmaSoftbreqW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`burst_request::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`burst_request::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BurstRequestSpec;
impl crate::RegisterSpec for BurstRequestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`burst_request::R`](R) reader structure"]
impl crate::Readable for BurstRequestSpec {}
#[doc = "`write(|w| ..)` method takes [`burst_request::W`](W) writer structure"]
impl crate::Writable for BurstRequestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets burst_request to value 0"]
impl crate::Resettable for BurstRequestSpec {}
