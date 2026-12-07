#[doc = "Register `transmit_buffer` reader"]
pub type R = crate::R<TransmitBufferSpec>;
#[doc = "Register `transmit_buffer` writer"]
pub type W = crate::W<TransmitBufferSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Transmit buffer descriptor\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_buffer::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_buffer::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitBufferSpec;
impl crate::RegisterSpec for TransmitBufferSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_buffer::R`](R) reader structure"]
impl crate::Readable for TransmitBufferSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_buffer::W`](W) writer structure"]
impl crate::Writable for TransmitBufferSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_buffer to value 0"]
impl crate::Resettable for TransmitBufferSpec {}
