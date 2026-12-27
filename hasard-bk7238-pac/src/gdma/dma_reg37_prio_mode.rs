#[doc = "Register `dma_reg37_prio_mode` reader"]
pub type R = crate::R<DmaReg37PrioModeSpec>;
#[doc = "Register `dma_reg37_prio_mode` writer"]
pub type W = crate::W<DmaReg37PrioModeSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma_reg37_prio_mode register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_reg37_prio_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_reg37_prio_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaReg37PrioModeSpec;
impl crate::RegisterSpec for DmaReg37PrioModeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_reg37_prio_mode::R`](R) reader structure"]
impl crate::Readable for DmaReg37PrioModeSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_reg37_prio_mode::W`](W) writer structure"]
impl crate::Writable for DmaReg37PrioModeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_reg37_prio_mode to value 0"]
impl crate::Resettable for DmaReg37PrioModeSpec {}
