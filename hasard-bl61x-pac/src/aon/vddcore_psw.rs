#[doc = "Register `vddcore_psw` reader"]
pub type R = crate::R<VddcorePswSpec>;
#[doc = "Register `vddcore_psw` writer"]
pub type W = crate::W<VddcorePswSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "vddcore_psw register\n\nYou can [`read`](crate::Reg::read) this register and get [`vddcore_psw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vddcore_psw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VddcorePswSpec;
impl crate::RegisterSpec for VddcorePswSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vddcore_psw::R`](R) reader structure"]
impl crate::Readable for VddcorePswSpec {}
#[doc = "`write(|w| ..)` method takes [`vddcore_psw::W`](W) writer structure"]
impl crate::Writable for VddcorePswSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets vddcore_psw to value 0"]
impl crate::Resettable for VddcorePswSpec {}
