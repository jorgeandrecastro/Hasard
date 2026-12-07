#[doc = "Register `transmit_width` reader"]
pub type R = crate::R<TransmitWidthSpec>;
#[doc = "Register `transmit_width` writer"]
pub type W = crate::W<TransmitWidthSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_width::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_width::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitWidthSpec;
impl crate::RegisterSpec for TransmitWidthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_width::R`](R) reader structure"]
impl crate::Readable for TransmitWidthSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_width::W`](W) writer structure"]
impl crate::Writable for TransmitWidthSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_width to value 0"]
impl crate::Resettable for TransmitWidthSpec {}
