#[doc = "Register `dma5_reg2e_srcloop_start_addr` reader"]
pub type R = crate::R<Dma5Reg2eSrcloopStartAddrSpec>;
#[doc = "Register `dma5_reg2e_srcloop_start_addr` writer"]
pub type W = crate::W<Dma5Reg2eSrcloopStartAddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "dma5_reg2e_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2e_srcloop_start_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2e_srcloop_start_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma5Reg2eSrcloopStartAddrSpec;
impl crate::RegisterSpec for Dma5Reg2eSrcloopStartAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma5_reg2e_srcloop_start_addr::R`](R) reader structure"]
impl crate::Readable for Dma5Reg2eSrcloopStartAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma5_reg2e_srcloop_start_addr::W`](W) writer structure"]
impl crate::Writable for Dma5Reg2eSrcloopStartAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma5_reg2e_srcloop_start_addr to value 0"]
impl crate::Resettable for Dma5Reg2eSrcloopStartAddrSpec {}
