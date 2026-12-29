#[doc = "Register `RWBT_IRQ_MAP` reader"]
pub type R = crate::R<RwbtIrqMapSpec>;
#[doc = "Register `RWBT_IRQ_MAP` writer"]
pub type W = crate::W<RwbtIrqMapSpec>;
#[doc = "Field `RWBT_IRQ_MAP` reader - reg_core0_rwbt_irq_map"]
pub type RwbtIrqMapR = crate::FieldReader;
#[doc = "Field `RWBT_IRQ_MAP` writer - reg_core0_rwbt_irq_map"]
pub type RwbtIrqMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rwbt_irq_map"]
    #[inline(always)]
    pub fn rwbt_irq_map(&self) -> RwbtIrqMapR {
        RwbtIrqMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rwbt_irq_map"]
    #[inline(always)]
    pub fn rwbt_irq_map(&mut self) -> RwbtIrqMapW<'_, RwbtIrqMapSpec> {
        RwbtIrqMapW::new(self, 0)
    }
}
#[doc = "rwbt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwbt_irq_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwbt_irq_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RwbtIrqMapSpec;
impl crate::RegisterSpec for RwbtIrqMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rwbt_irq_map::R`](R) reader structure"]
impl crate::Readable for RwbtIrqMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rwbt_irq_map::W`](W) writer structure"]
impl crate::Writable for RwbtIrqMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RWBT_IRQ_MAP to value 0"]
impl crate::Resettable for RwbtIrqMapSpec {}
