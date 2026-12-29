#[doc = "Register `INT_RAW` reader"]
pub type R = crate::R<IntRawSpec>;
#[doc = "Register `INT_RAW` writer"]
pub type W = crate::W<IntRawSpec>;
#[doc = "Field `TARGET0_INT_RAW` reader - interupt0 raw"]
pub type Target0IntRawR = crate::BitReader;
#[doc = "Field `TARGET0_INT_RAW` writer - interupt0 raw"]
pub type Target0IntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET1_INT_RAW` reader - interupt1 raw"]
pub type Target1IntRawR = crate::BitReader;
#[doc = "Field `TARGET1_INT_RAW` writer - interupt1 raw"]
pub type Target1IntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET2_INT_RAW` reader - interupt2 raw"]
pub type Target2IntRawR = crate::BitReader;
#[doc = "Field `TARGET2_INT_RAW` writer - interupt2 raw"]
pub type Target2IntRawW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - interupt0 raw"]
    #[inline(always)]
    pub fn target0_int_raw(&self) -> Target0IntRawR {
        Target0IntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - interupt1 raw"]
    #[inline(always)]
    pub fn target1_int_raw(&self) -> Target1IntRawR {
        Target1IntRawR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - interupt2 raw"]
    #[inline(always)]
    pub fn target2_int_raw(&self) -> Target2IntRawR {
        Target2IntRawR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - interupt0 raw"]
    #[inline(always)]
    pub fn target0_int_raw(&mut self) -> Target0IntRawW<'_, IntRawSpec> {
        Target0IntRawW::new(self, 0)
    }
    #[doc = "Bit 1 - interupt1 raw"]
    #[inline(always)]
    pub fn target1_int_raw(&mut self) -> Target1IntRawW<'_, IntRawSpec> {
        Target1IntRawW::new(self, 1)
    }
    #[doc = "Bit 2 - interupt2 raw"]
    #[inline(always)]
    pub fn target2_int_raw(&mut self) -> Target2IntRawW<'_, IntRawSpec> {
        Target2IntRawW::new(self, 2)
    }
}
#[doc = "SYSTIMER_INT_RAW.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawSpec;
impl crate::RegisterSpec for IntRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw::R`](R) reader structure"]
impl crate::Readable for IntRawSpec {}
#[doc = "`write(|w| ..)` method takes [`int_raw::W`](W) writer structure"]
impl crate::Writable for IntRawSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_RAW to value 0"]
impl crate::Resettable for IntRawSpec {}
