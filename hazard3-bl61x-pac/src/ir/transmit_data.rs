#[doc = "Register `transmit_data[%s]` reader"]
pub type R = crate::R<TransmitDataSpec>;
#[doc = "Register `transmit_data[%s]` writer"]
pub type W = crate::W<TransmitDataSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitDataSpec;
impl crate::RegisterSpec for TransmitDataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_data::R`](R) reader structure"]
impl crate::Readable for TransmitDataSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_data::W`](W) writer structure"]
impl crate::Writable for TransmitDataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_data[%s] to value 0"]
impl crate::Resettable for TransmitDataSpec {}
