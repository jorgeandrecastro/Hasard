#[doc = "Register `ble_subsys_reset_req` reader"]
pub type R = crate::R<BleSubsysResetReqSpec>;
#[doc = "Register `ble_subsys_reset_req` writer"]
pub type W = crate::W<BleSubsysResetReqSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "ble_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`ble_subsys_reset_req::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ble_subsys_reset_req::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BleSubsysResetReqSpec;
impl crate::RegisterSpec for BleSubsysResetReqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ble_subsys_reset_req::R`](R) reader structure"]
impl crate::Readable for BleSubsysResetReqSpec {}
#[doc = "`write(|w| ..)` method takes [`ble_subsys_reset_req::W`](W) writer structure"]
impl crate::Writable for BleSubsysResetReqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ble_subsys_reset_req to value 0"]
impl crate::Resettable for BleSubsysResetReqSpec {}
