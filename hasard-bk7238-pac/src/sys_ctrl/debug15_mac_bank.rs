#[doc = "Register `debug15_mac_bank` reader"]
pub type R = crate::R<Debug15MacBankSpec>;
#[doc = "Register `debug15_mac_bank` writer"]
pub type W = crate::W<Debug15MacBankSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "debug15_mac_bank register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug15_mac_bank::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug15_mac_bank::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Debug15MacBankSpec;
impl crate::RegisterSpec for Debug15MacBankSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`debug15_mac_bank::R`](R) reader structure"]
impl crate::Readable for Debug15MacBankSpec {}
#[doc = "`write(|w| ..)` method takes [`debug15_mac_bank::W`](W) writer structure"]
impl crate::Writable for Debug15MacBankSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets debug15_mac_bank to value 0"]
impl crate::Resettable for Debug15MacBankSpec {}
