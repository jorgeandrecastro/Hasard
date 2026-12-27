#[doc = "Register `global_int_en` reader"]
pub type R = crate::R<GlobalIntEnSpec>;
#[doc = "Register `global_int_en` writer"]
pub type W = crate::W<GlobalIntEnSpec>;
#[doc = "Field `gintr_irq_en` reader - "]
pub type GintrIrqEnR = crate::BitReader;
#[doc = "Field `gintr_irq_en` writer - "]
pub type GintrIrqEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gintr_fiq_en` reader - "]
pub type GintrFiqEnR = crate::BitReader;
#[doc = "Field `gintr_fiq_en` writer - "]
pub type GintrFiqEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gintr_irq_en(&self) -> GintrIrqEnR {
        GintrIrqEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gintr_fiq_en(&self) -> GintrFiqEnR {
        GintrFiqEnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gintr_irq_en(&mut self) -> GintrIrqEnW<'_, GlobalIntEnSpec> {
        GintrIrqEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gintr_fiq_en(&mut self) -> GintrFiqEnW<'_, GlobalIntEnSpec> {
        GintrFiqEnW::new(self, 1)
    }
}
#[doc = "global_int_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`global_int_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`global_int_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GlobalIntEnSpec;
impl crate::RegisterSpec for GlobalIntEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`global_int_en::R`](R) reader structure"]
impl crate::Readable for GlobalIntEnSpec {}
#[doc = "`write(|w| ..)` method takes [`global_int_en::W`](W) writer structure"]
impl crate::Writable for GlobalIntEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets global_int_en to value 0"]
impl crate::Resettable for GlobalIntEnSpec {}
