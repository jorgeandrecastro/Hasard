#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<IntEnaSpec>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<IntEnaSpec>;
#[doc = "Field `TARGET0_INT_ENA` reader - interupt0 enable"]
pub type Target0IntEnaR = crate::BitReader;
#[doc = "Field `TARGET0_INT_ENA` writer - interupt0 enable"]
pub type Target0IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET1_INT_ENA` reader - interupt1 enable"]
pub type Target1IntEnaR = crate::BitReader;
#[doc = "Field `TARGET1_INT_ENA` writer - interupt1 enable"]
pub type Target1IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET2_INT_ENA` reader - interupt2 enable"]
pub type Target2IntEnaR = crate::BitReader;
#[doc = "Field `TARGET2_INT_ENA` writer - interupt2 enable"]
pub type Target2IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - interupt0 enable"]
    #[inline(always)]
    pub fn target0_int_ena(&self) -> Target0IntEnaR {
        Target0IntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - interupt1 enable"]
    #[inline(always)]
    pub fn target1_int_ena(&self) -> Target1IntEnaR {
        Target1IntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - interupt2 enable"]
    #[inline(always)]
    pub fn target2_int_ena(&self) -> Target2IntEnaR {
        Target2IntEnaR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - interupt0 enable"]
    #[inline(always)]
    pub fn target0_int_ena(&mut self) -> Target0IntEnaW<'_, IntEnaSpec> {
        Target0IntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - interupt1 enable"]
    #[inline(always)]
    pub fn target1_int_ena(&mut self) -> Target1IntEnaW<'_, IntEnaSpec> {
        Target1IntEnaW::new(self, 1)
    }
    #[doc = "Bit 2 - interupt2 enable"]
    #[inline(always)]
    pub fn target2_int_ena(&mut self) -> Target2IntEnaW<'_, IntEnaSpec> {
        Target2IntEnaW::new(self, 2)
    }
}
#[doc = "SYSTIMER_INT_ENA.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaSpec;
impl crate::RegisterSpec for IntEnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena::R`](R) reader structure"]
impl crate::Readable for IntEnaSpec {}
#[doc = "`write(|w| ..)` method takes [`int_ena::W`](W) writer structure"]
impl crate::Writable for IntEnaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA to value 0"]
impl crate::Resettable for IntEnaSpec {}
