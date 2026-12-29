#[doc = "Register `INTERRUPT_REG_DATE` reader"]
pub type R = crate::R<InterruptRegDateSpec>;
#[doc = "Register `INTERRUPT_REG_DATE` writer"]
pub type W = crate::W<InterruptRegDateSpec>;
#[doc = "Field `INTERRUPT_REG_DATE` reader - reg_core0_interrupt_reg_date"]
pub type InterruptRegDateR = crate::FieldReader<u32>;
#[doc = "Field `INTERRUPT_REG_DATE` writer - reg_core0_interrupt_reg_date"]
pub type InterruptRegDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - reg_core0_interrupt_reg_date"]
    #[inline(always)]
    pub fn interrupt_reg_date(&self) -> InterruptRegDateR {
        InterruptRegDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - reg_core0_interrupt_reg_date"]
    #[inline(always)]
    pub fn interrupt_reg_date(&mut self) -> InterruptRegDateW<'_, InterruptRegDateSpec> {
        InterruptRegDateW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_reg_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_reg_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptRegDateSpec;
impl crate::RegisterSpec for InterruptRegDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_reg_date::R`](R) reader structure"]
impl crate::Readable for InterruptRegDateSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_reg_date::W`](W) writer structure"]
impl crate::Writable for InterruptRegDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTERRUPT_REG_DATE to value 0x0200_7210"]
impl crate::Resettable for InterruptRegDateSpec {
    const RESET_VALUE: u32 = 0x0200_7210;
}
