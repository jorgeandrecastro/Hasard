#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `TARGET0_INT_CLR` writer - interupt0 clear"]
pub type Target0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET1_INT_CLR` writer - interupt1 clear"]
pub type Target1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET2_INT_CLR` writer - interupt2 clear"]
pub type Target2IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - interupt0 clear"]
    #[inline(always)]
    pub fn target0_int_clr(&mut self) -> Target0IntClrW<'_, IntClrSpec> {
        Target0IntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - interupt1 clear"]
    #[inline(always)]
    pub fn target1_int_clr(&mut self) -> Target1IntClrW<'_, IntClrSpec> {
        Target1IntClrW::new(self, 1)
    }
    #[doc = "Bit 2 - interupt2 clear"]
    #[inline(always)]
    pub fn target2_int_clr(&mut self) -> Target2IntClrW<'_, IntClrSpec> {
        Target2IntClrW::new(self, 2)
    }
}
#[doc = "SYSTIMER_INT_CLR.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrSpec;
impl crate::RegisterSpec for IntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr::W`](W) writer structure"]
impl crate::Writable for IntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR to value 0"]
impl crate::Resettable for IntClrSpec {}
