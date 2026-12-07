#[doc = "Register `synchronize` reader"]
pub type R = crate::R<SynchronizeSpec>;
#[doc = "Register `synchronize` writer"]
pub type W = crate::W<SynchronizeSpec>;
#[doc = "Field `dma_sync` reader - "]
pub type DmaSyncR = crate::FieldReader<u32>;
#[doc = "Field `dma_sync` writer - "]
pub type DmaSyncW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_sync(&self) -> DmaSyncR {
        DmaSyncR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_sync(&mut self) -> DmaSyncW<'_, SynchronizeSpec> {
        DmaSyncW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`synchronize::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`synchronize::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SynchronizeSpec;
impl crate::RegisterSpec for SynchronizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`synchronize::R`](R) reader structure"]
impl crate::Readable for SynchronizeSpec {}
#[doc = "`write(|w| ..)` method takes [`synchronize::W`](W) writer structure"]
impl crate::Writable for SynchronizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets synchronize to value 0"]
impl crate::Resettable for SynchronizeSpec {}
