#[doc = "Register `APB_CTRL_INTR_MAP` reader"]
pub type R = crate::R<ApbCtrlIntrMapSpec>;
#[doc = "Register `APB_CTRL_INTR_MAP` writer"]
pub type W = crate::W<ApbCtrlIntrMapSpec>;
#[doc = "Field `APB_CTRL_INTR_MAP` reader - reg_core0_apb_ctrl_intr_map"]
pub type ApbCtrlIntrMapR = crate::FieldReader;
#[doc = "Field `APB_CTRL_INTR_MAP` writer - reg_core0_apb_ctrl_intr_map"]
pub type ApbCtrlIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_apb_ctrl_intr_map"]
    #[inline(always)]
    pub fn apb_ctrl_intr_map(&self) -> ApbCtrlIntrMapR {
        ApbCtrlIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_apb_ctrl_intr_map"]
    #[inline(always)]
    pub fn apb_ctrl_intr_map(&mut self) -> ApbCtrlIntrMapW<'_, ApbCtrlIntrMapSpec> {
        ApbCtrlIntrMapW::new(self, 0)
    }
}
#[doc = "apb_ctrl intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_ctrl_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_ctrl_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApbCtrlIntrMapSpec;
impl crate::RegisterSpec for ApbCtrlIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb_ctrl_intr_map::R`](R) reader structure"]
impl crate::Readable for ApbCtrlIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`apb_ctrl_intr_map::W`](W) writer structure"]
impl crate::Writable for ApbCtrlIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets APB_CTRL_INTR_MAP to value 0"]
impl crate::Resettable for ApbCtrlIntrMapSpec {}
