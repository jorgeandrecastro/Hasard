#[doc = "Register `sw_addr` reader"]
pub type R = crate::R<SwAddrSpec>;
#[doc = "Register `sw_addr` writer"]
pub type W = crate::W<SwAddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "sw_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwAddrSpec;
impl crate::RegisterSpec for SwAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sw_addr::R`](R) reader structure"]
impl crate::Readable for SwAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`sw_addr::W`](W) writer structure"]
impl crate::Writable for SwAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sw_addr to value 0"]
impl crate::Resettable for SwAddrSpec {}
