#[doc = "Register `transmit_interrupt` reader"]
pub type R = crate::R<TransmitInterruptSpec>;
#[doc = "Register `transmit_interrupt` writer"]
pub type W = crate::W<TransmitInterruptSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_interrupt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_interrupt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitInterruptSpec;
impl crate::RegisterSpec for TransmitInterruptSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_interrupt::R`](R) reader structure"]
impl crate::Readable for TransmitInterruptSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_interrupt::W`](W) writer structure"]
impl crate::Writable for TransmitInterruptSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_interrupt to value 0"]
impl crate::Resettable for TransmitInterruptSpec {}
