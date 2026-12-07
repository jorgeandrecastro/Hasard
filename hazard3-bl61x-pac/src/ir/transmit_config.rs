#[doc = "Register `transmit_config` reader"]
pub type R = crate::R<TransmitConfigSpec>;
#[doc = "Register `transmit_config` writer"]
pub type W = crate::W<TransmitConfigSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitConfigSpec;
impl crate::RegisterSpec for TransmitConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_config::R`](R) reader structure"]
impl crate::Readable for TransmitConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_config::W`](W) writer structure"]
impl crate::Writable for TransmitConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_config to value 0"]
impl crate::Resettable for TransmitConfigSpec {}
