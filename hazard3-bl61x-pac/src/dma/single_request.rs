#[doc = "Register `single_request` reader"]
pub type R = crate::R<SingleRequestSpec>;
#[doc = "Register `single_request` writer"]
pub type W = crate::W<SingleRequestSpec>;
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
    pub fn dma_softsreq(&mut self) -> DmaSoftsreqW<'_, SingleRequestSpec> {
        DmaSoftsreqW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`single_request::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`single_request::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SingleRequestSpec;
impl crate::RegisterSpec for SingleRequestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`single_request::R`](R) reader structure"]
impl crate::Readable for SingleRequestSpec {}
#[doc = "`write(|w| ..)` method takes [`single_request::W`](W) writer structure"]
impl crate::Writable for SingleRequestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets single_request to value 0"]
impl crate::Resettable for SingleRequestSpec {}
