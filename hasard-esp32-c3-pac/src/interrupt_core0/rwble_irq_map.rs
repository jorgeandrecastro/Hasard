#[doc = "Register `RWBLE_IRQ_MAP` reader"]
pub type R = crate::R<RwbleIrqMapSpec>;
#[doc = "Register `RWBLE_IRQ_MAP` writer"]
pub type W = crate::W<RwbleIrqMapSpec>;
#[doc = "Field `RWBLE_IRQ_MAP` reader - reg_core0_rwble_irq_map"]
pub type RwbleIrqMapR = crate::FieldReader;
#[doc = "Field `RWBLE_IRQ_MAP` writer - reg_core0_rwble_irq_map"]
pub type RwbleIrqMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rwble_irq_map"]
    #[inline(always)]
    pub fn rwble_irq_map(&self) -> RwbleIrqMapR {
        RwbleIrqMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rwble_irq_map"]
    #[inline(always)]
    pub fn rwble_irq_map(&mut self) -> RwbleIrqMapW<'_, RwbleIrqMapSpec> {
        RwbleIrqMapW::new(self, 0)
    }
}
#[doc = "rwble intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwble_irq_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwble_irq_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RwbleIrqMapSpec;
impl crate::RegisterSpec for RwbleIrqMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rwble_irq_map::R`](R) reader structure"]
impl crate::Readable for RwbleIrqMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rwble_irq_map::W`](W) writer structure"]
impl crate::Writable for RwbleIrqMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RWBLE_IRQ_MAP to value 0"]
impl crate::Resettable for RwbleIrqMapSpec {}
