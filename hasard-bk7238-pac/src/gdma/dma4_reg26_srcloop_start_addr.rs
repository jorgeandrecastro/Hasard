#[doc = "Register `dma4_reg26_srcloop_start_addr` reader"]
pub type R = crate::R<Dma4Reg26SrcloopStartAddrSpec>;
#[doc = "Register `dma4_reg26_srcloop_start_addr` writer"]
pub type W = crate::W<Dma4Reg26SrcloopStartAddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma4_reg26_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg26_srcloop_start_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg26_srcloop_start_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma4Reg26SrcloopStartAddrSpec;
impl crate::RegisterSpec for Dma4Reg26SrcloopStartAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma4_reg26_srcloop_start_addr::R`](R) reader structure"]
impl crate::Readable for Dma4Reg26SrcloopStartAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma4_reg26_srcloop_start_addr::W`](W) writer structure"]
impl crate::Writable for Dma4Reg26SrcloopStartAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma4_reg26_srcloop_start_addr to value 0"]
impl crate::Resettable for Dma4Reg26SrcloopStartAddrSpec {}
