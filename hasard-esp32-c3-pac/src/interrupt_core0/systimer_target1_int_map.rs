#[doc = "Register `SYSTIMER_TARGET1_INT_MAP` reader"]
pub type R = crate::R<SystimerTarget1IntMapSpec>;
#[doc = "Register `SYSTIMER_TARGET1_INT_MAP` writer"]
pub type W = crate::W<SystimerTarget1IntMapSpec>;
#[doc = "Field `SYSTIMER_TARGET1_INT_MAP` reader - reg_core0_systimer_target1_int_map"]
pub type SystimerTarget1IntMapR = crate::FieldReader;
#[doc = "Field `SYSTIMER_TARGET1_INT_MAP` writer - reg_core0_systimer_target1_int_map"]
pub type SystimerTarget1IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_systimer_target1_int_map"]
    #[inline(always)]
    pub fn systimer_target1_int_map(&self) -> SystimerTarget1IntMapR {
        SystimerTarget1IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_systimer_target1_int_map"]
    #[inline(always)]
    pub fn systimer_target1_int_map(&mut self) -> SystimerTarget1IntMapW<'_, SystimerTarget1IntMapSpec> {
        SystimerTarget1IntMapW::new(self, 0)
    }
}
#[doc = "systimer target1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target1_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target1_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystimerTarget1IntMapSpec;
impl crate::RegisterSpec for SystimerTarget1IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimer_target1_int_map::R`](R) reader structure"]
impl crate::Readable for SystimerTarget1IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`systimer_target1_int_map::W`](W) writer structure"]
impl crate::Writable for SystimerTarget1IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSTIMER_TARGET1_INT_MAP to value 0"]
impl crate::Resettable for SystimerTarget1IntMapSpec {}
