#[doc = "Register `mac_subsys_reset_req` reader"]
pub type R = crate::R<MacSubsysResetReqSpec>;
#[doc = "Register `mac_subsys_reset_req` writer"]
pub type W = crate::W<MacSubsysResetReqSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "mac_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_subsys_reset_req::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_subsys_reset_req::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MacSubsysResetReqSpec;
impl crate::RegisterSpec for MacSubsysResetReqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_subsys_reset_req::R`](R) reader structure"]
impl crate::Readable for MacSubsysResetReqSpec {}
#[doc = "`write(|w| ..)` method takes [`mac_subsys_reset_req::W`](W) writer structure"]
impl crate::Writable for MacSubsysResetReqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mac_subsys_reset_req to value 0"]
impl crate::Resettable for MacSubsysResetReqSpec {}
