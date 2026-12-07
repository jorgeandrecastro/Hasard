#[doc = "Register `last_single_request` reader"]
pub type R = crate::R<LastSingleRequestSpec>;
#[doc = "Register `last_single_request` writer"]
pub type W = crate::W<LastSingleRequestSpec>;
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
    pub fn dma_softlsreq(&mut self) -> DmaSoftlsreqW<'_, LastSingleRequestSpec> {
        DmaSoftlsreqW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`last_single_request::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`last_single_request::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LastSingleRequestSpec;
impl crate::RegisterSpec for LastSingleRequestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`last_single_request::R`](R) reader structure"]
impl crate::Readable for LastSingleRequestSpec {}
#[doc = "`write(|w| ..)` method takes [`last_single_request::W`](W) writer structure"]
impl crate::Writable for LastSingleRequestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets last_single_request to value 0"]
impl crate::Resettable for LastSingleRequestSpec {}
