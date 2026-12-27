#[doc = "Register `dma1_regb_dstloop_end_addr` reader"]
pub type R = crate::R<Dma1RegbDstloopEndAddrSpec>;
#[doc = "Register `dma1_regb_dstloop_end_addr` writer"]
pub type W = crate::W<Dma1RegbDstloopEndAddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma1_regb_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_regb_dstloop_end_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_regb_dstloop_end_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma1RegbDstloopEndAddrSpec;
impl crate::RegisterSpec for Dma1RegbDstloopEndAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma1_regb_dstloop_end_addr::R`](R) reader structure"]
impl crate::Readable for Dma1RegbDstloopEndAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma1_regb_dstloop_end_addr::W`](W) writer structure"]
impl crate::Writable for Dma1RegbDstloopEndAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma1_regb_dstloop_end_addr to value 0"]
impl crate::Resettable for Dma1RegbDstloopEndAddrSpec {}
