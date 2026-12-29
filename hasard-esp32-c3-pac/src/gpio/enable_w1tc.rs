#[doc = "Register `ENABLE_W1TC` writer"]
pub type W = crate::W<EnableW1tcSpec>;
#[doc = "Field `ENABLE_W1TC` writer - GPIO output enable clear register for GPIO0-25"]
pub type EnableW1tcW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
impl W {
    #[doc = "Bits 0:25 - GPIO output enable clear register for GPIO0-25"]
    #[inline(always)]
    pub fn enable_w1tc(&mut self) -> EnableW1tcW<'_, EnableW1tcSpec> {
        EnableW1tcW::new(self, 0)
    }
}
#[doc = "GPIO output enable clear register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`enable_w1tc::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EnableW1tcSpec;
impl crate::RegisterSpec for EnableW1tcSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`enable_w1tc::W`](W) writer structure"]
impl crate::Writable for EnableW1tcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ENABLE_W1TC to value 0"]
impl crate::Resettable for EnableW1tcSpec {}
