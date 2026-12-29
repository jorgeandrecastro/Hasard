#[doc = "Register `APB_PERIPHERAL_ACCESS_0` reader"]
pub type R = crate::R<ApbPeripheralAccess0Spec>;
#[doc = "Register `APB_PERIPHERAL_ACCESS_0` writer"]
pub type W = crate::W<ApbPeripheralAccess0Spec>;
#[doc = "Field `APB_PERIPHERAL_ACCESS_LOCK` reader - apb_peripheral_access_lock"]
pub type ApbPeripheralAccessLockR = crate::BitReader;
#[doc = "Field `APB_PERIPHERAL_ACCESS_LOCK` writer - apb_peripheral_access_lock"]
pub type ApbPeripheralAccessLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - apb_peripheral_access_lock"]
    #[inline(always)]
    pub fn apb_peripheral_access_lock(&self) -> ApbPeripheralAccessLockR {
        ApbPeripheralAccessLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - apb_peripheral_access_lock"]
    #[inline(always)]
    pub fn apb_peripheral_access_lock(&mut self) -> ApbPeripheralAccessLockW<'_, ApbPeripheralAccess0Spec> {
        ApbPeripheralAccessLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_peripheral_access_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_peripheral_access_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApbPeripheralAccess0Spec;
impl crate::RegisterSpec for ApbPeripheralAccess0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb_peripheral_access_0::R`](R) reader structure"]
impl crate::Readable for ApbPeripheralAccess0Spec {}
#[doc = "`write(|w| ..)` method takes [`apb_peripheral_access_0::W`](W) writer structure"]
impl crate::Writable for ApbPeripheralAccess0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets APB_PERIPHERAL_ACCESS_0 to value 0"]
impl crate::Resettable for ApbPeripheralAccess0Spec {}
