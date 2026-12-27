#[doc = "Register `sw_dum` reader"]
pub type R = crate::R<SwDumSpec>;
#[doc = "Register `sw_dum` writer"]
pub type W = crate::W<SwDumSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "sw_dum register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_dum::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_dum::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwDumSpec;
impl crate::RegisterSpec for SwDumSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sw_dum::R`](R) reader structure"]
impl crate::Readable for SwDumSpec {}
#[doc = "`write(|w| ..)` method takes [`sw_dum::W`](W) writer structure"]
impl crate::Writable for SwDumSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sw_dum to value 0"]
impl crate::Resettable for SwDumSpec {}
