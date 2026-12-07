#[doc = "Register `mac_address[%s]` reader"]
pub type R = crate::R<MacAddressSpec>;
#[doc = "Register `mac_address[%s]` writer"]
pub type W = crate::W<MacAddressSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Media Access Control address\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_address::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_address::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MacAddressSpec;
impl crate::RegisterSpec for MacAddressSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_address::R`](R) reader structure"]
impl crate::Readable for MacAddressSpec {}
#[doc = "`write(|w| ..)` method takes [`mac_address::W`](W) writer structure"]
impl crate::Writable for MacAddressSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mac_address[%s] to value 0"]
impl crate::Resettable for MacAddressSpec {}
