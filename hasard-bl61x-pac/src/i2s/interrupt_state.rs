#[doc = "Register `interrupt_state` reader"]
pub type R = crate::R<InterruptStateSpec>;
#[doc = "Register `interrupt_state` writer"]
pub type W = crate::W<InterruptStateSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Interrupt enables, masks and states\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptStateSpec;
impl crate::RegisterSpec for InterruptStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_state::R`](R) reader structure"]
impl crate::Readable for InterruptStateSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_state::W`](W) writer structure"]
impl crate::Writable for InterruptStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_state to value 0"]
impl crate::Resettable for InterruptStateSpec {}
