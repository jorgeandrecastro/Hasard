#[doc = "Register `SYSTIMER_TARGET0_INT_MAP` reader"]
pub type R = crate::R<SystimerTarget0IntMapSpec>;
#[doc = "Register `SYSTIMER_TARGET0_INT_MAP` writer"]
pub type W = crate::W<SystimerTarget0IntMapSpec>;
#[doc = "Field `SYSTIMER_TARGET0_INT_MAP` reader - reg_core0_systimer_target0_int_map"]
pub type SystimerTarget0IntMapR = crate::FieldReader;
#[doc = "Field `SYSTIMER_TARGET0_INT_MAP` writer - reg_core0_systimer_target0_int_map"]
pub type SystimerTarget0IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_systimer_target0_int_map"]
    #[inline(always)]
    pub fn systimer_target0_int_map(&self) -> SystimerTarget0IntMapR {
        SystimerTarget0IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_systimer_target0_int_map"]
    #[inline(always)]
    pub fn systimer_target0_int_map(&mut self) -> SystimerTarget0IntMapW<'_, SystimerTarget0IntMapSpec> {
        SystimerTarget0IntMapW::new(self, 0)
    }
}
#[doc = "systimer intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`systimer_target0_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systimer_target0_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystimerTarget0IntMapSpec;
impl crate::RegisterSpec for SystimerTarget0IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimer_target0_int_map::R`](R) reader structure"]
impl crate::Readable for SystimerTarget0IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`systimer_target0_int_map::W`](W) writer structure"]
impl crate::Writable for SystimerTarget0IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSTIMER_TARGET0_INT_MAP to value 0"]
impl crate::Resettable for SystimerTarget0IntMapSpec {}
