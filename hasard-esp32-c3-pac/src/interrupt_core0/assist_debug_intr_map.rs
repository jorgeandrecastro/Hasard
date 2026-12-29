#[doc = "Register `ASSIST_DEBUG_INTR_MAP` reader"]
pub type R = crate::R<AssistDebugIntrMapSpec>;
#[doc = "Register `ASSIST_DEBUG_INTR_MAP` writer"]
pub type W = crate::W<AssistDebugIntrMapSpec>;
#[doc = "Field `ASSIST_DEBUG_INTR_MAP` reader - reg_core0_assist_debug_intr_map"]
pub type AssistDebugIntrMapR = crate::FieldReader;
#[doc = "Field `ASSIST_DEBUG_INTR_MAP` writer - reg_core0_assist_debug_intr_map"]
pub type AssistDebugIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_assist_debug_intr_map"]
    #[inline(always)]
    pub fn assist_debug_intr_map(&self) -> AssistDebugIntrMapR {
        AssistDebugIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_assist_debug_intr_map"]
    #[inline(always)]
    pub fn assist_debug_intr_map(&mut self) -> AssistDebugIntrMapW<'_, AssistDebugIntrMapSpec> {
        AssistDebugIntrMapW::new(self, 0)
    }
}
#[doc = "assist debug intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`assist_debug_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`assist_debug_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AssistDebugIntrMapSpec;
impl crate::RegisterSpec for AssistDebugIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`assist_debug_intr_map::R`](R) reader structure"]
impl crate::Readable for AssistDebugIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`assist_debug_intr_map::W`](W) writer structure"]
impl crate::Writable for AssistDebugIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASSIST_DEBUG_INTR_MAP to value 0"]
impl crate::Resettable for AssistDebugIntrMapSpec {}
