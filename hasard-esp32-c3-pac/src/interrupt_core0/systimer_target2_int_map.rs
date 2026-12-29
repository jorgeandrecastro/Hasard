#[doc = "Register `SYSTIMER_TARGET2_INT_MAP` reader"]
pub type R = crate::R<SystimerTarget2IntMapSpec>;
#[doc = "Register `SYSTIMER_TARGET2_INT_MAP` writer"]
pub type W = crate::W<SystimerTarget2IntMapSpec>;
#[doc = "Field `SYSTIMER_TARGET2_INT_MAP` reader - reg_core0_systimer_target2_int_map"]
pub type SystimerTarget2IntMapR = crate::FieldReader;
#[doc = "Field `SYSTIMER_TARGET2_INT_MAP` writer - reg_core0_systimer_target2_int_map"]
pub type SystimerTarget2IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_systimer_target2_int_map"]
    #[inline(always)]
    pub fn systimer_target2_int_map(&self) -> SystimerTarget2IntMapR {
        SystimerTarget2IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_systimer_target2_int_map"]
    #[inline(always)]
    pub fn systimer_target2_int_map(&mut self) -> SystimerTarget2IntMapW<'_, SystimerTarget2IntMapSpec> {
        SystimerTarget2IntMapW::new(self, 0)
    }
}
#[doc = "systimer target2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target2_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target2_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystimerTarget2IntMapSpec;
impl crate::RegisterSpec for SystimerTarget2IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimer_target2_int_map::R`](R) reader structure"]
impl crate::Readable for SystimerTarget2IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`systimer_target2_int_map::W`](W) writer structure"]
impl crate::Writable for SystimerTarget2IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSTIMER_TARGET2_INT_MAP to value 0"]
impl crate::Resettable for SystimerTarget2IntMapSpec {}
