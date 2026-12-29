#[doc = "Register `APB_PERIPHERAL_ACCESS_1` reader"]
pub type R = crate::R<ApbPeripheralAccess1Spec>;
#[doc = "Register `APB_PERIPHERAL_ACCESS_1` writer"]
pub type W = crate::W<ApbPeripheralAccess1Spec>;
#[doc = "Field `APB_PERIPHERAL_ACCESS_SPLIT_BURST` reader - apb_peripheral_access_split_burst"]
pub type ApbPeripheralAccessSplitBurstR = crate::BitReader;
#[doc = "Field `APB_PERIPHERAL_ACCESS_SPLIT_BURST` writer - apb_peripheral_access_split_burst"]
pub type ApbPeripheralAccessSplitBurstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - apb_peripheral_access_split_burst"]
    #[inline(always)]
    pub fn apb_peripheral_access_split_burst(&self) -> ApbPeripheralAccessSplitBurstR {
        ApbPeripheralAccessSplitBurstR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - apb_peripheral_access_split_burst"]
    #[inline(always)]
    pub fn apb_peripheral_access_split_burst(
        &mut self,
    ) -> ApbPeripheralAccessSplitBurstW<'_, ApbPeripheralAccess1Spec> {
        ApbPeripheralAccessSplitBurstW::new(self, 0)
    }
}
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_peripheral_access_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_peripheral_access_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApbPeripheralAccess1Spec;
impl crate::RegisterSpec for ApbPeripheralAccess1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb_peripheral_access_1::R`](R) reader structure"]
impl crate::Readable for ApbPeripheralAccess1Spec {}
#[doc = "`write(|w| ..)` method takes [`apb_peripheral_access_1::W`](W) writer structure"]
impl crate::Writable for ApbPeripheralAccess1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets APB_PERIPHERAL_ACCESS_1 to value 0x01"]
impl crate::Resettable for ApbPeripheralAccess1Spec {
    const RESET_VALUE: u32 = 0x01;
}
