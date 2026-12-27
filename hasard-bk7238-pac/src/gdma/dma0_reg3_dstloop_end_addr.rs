#[doc = "Register `dma0_reg3_dstloop_end_addr` reader"]
pub type R = crate::R<Dma0Reg3DstloopEndAddrSpec>;
#[doc = "Register `dma0_reg3_dstloop_end_addr` writer"]
pub type W = crate::W<Dma0Reg3DstloopEndAddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma0_reg3_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg3_dstloop_end_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg3_dstloop_end_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma0Reg3DstloopEndAddrSpec;
impl crate::RegisterSpec for Dma0Reg3DstloopEndAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma0_reg3_dstloop_end_addr::R`](R) reader structure"]
impl crate::Readable for Dma0Reg3DstloopEndAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma0_reg3_dstloop_end_addr::W`](W) writer structure"]
impl crate::Writable for Dma0Reg3DstloopEndAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma0_reg3_dstloop_end_addr to value 0"]
impl crate::Resettable for Dma0Reg3DstloopEndAddrSpec {}
