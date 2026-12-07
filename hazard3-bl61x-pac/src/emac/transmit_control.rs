#[doc = "Register `transmit_control` reader"]
pub type R = crate::R<TransmitControlSpec>;
#[doc = "Register `transmit_control` writer"]
pub type W = crate::W<TransmitControlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Transmit control register\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitControlSpec;
impl crate::RegisterSpec for TransmitControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_control::R`](R) reader structure"]
impl crate::Readable for TransmitControlSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_control::W`](W) writer structure"]
impl crate::Writable for TransmitControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_control to value 0"]
impl crate::Resettable for TransmitControlSpec {}
