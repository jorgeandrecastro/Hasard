#[doc = "Register `mii_address` reader"]
pub type R = crate::R<MiiAddressSpec>;
#[doc = "Register `mii_address` writer"]
pub type W = crate::W<MiiAddressSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Physical layer bus address\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_address::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_address::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MiiAddressSpec;
impl crate::RegisterSpec for MiiAddressSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mii_address::R`](R) reader structure"]
impl crate::Readable for MiiAddressSpec {}
#[doc = "`write(|w| ..)` method takes [`mii_address::W`](W) writer structure"]
impl crate::Writable for MiiAddressSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mii_address to value 0"]
impl crate::Resettable for MiiAddressSpec {}
