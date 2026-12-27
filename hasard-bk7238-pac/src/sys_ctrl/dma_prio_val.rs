#[doc = "Register `dma_prio_val` reader"]
pub type R = crate::R<DmaPrioValSpec>;
#[doc = "Register `dma_prio_val` writer"]
pub type W = crate::W<DmaPrioValSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma_prio_val register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_prio_val::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_prio_val::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaPrioValSpec;
impl crate::RegisterSpec for DmaPrioValSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_prio_val::R`](R) reader structure"]
impl crate::Readable for DmaPrioValSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_prio_val::W`](W) writer structure"]
impl crate::Writable for DmaPrioValSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_prio_val to value 0"]
impl crate::Resettable for DmaPrioValSpec {}
