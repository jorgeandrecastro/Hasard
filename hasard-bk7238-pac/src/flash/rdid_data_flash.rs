#[doc = "Register `rdid_data_flash` reader"]
pub type R = crate::R<RdidDataFlashSpec>;
#[doc = "Register `rdid_data_flash` writer"]
pub type W = crate::W<RdidDataFlashSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "rdid_data_flash register\n\nYou can [`read`](crate::Reg::read) this register and get [`rdid_data_flash::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rdid_data_flash::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdidDataFlashSpec;
impl crate::RegisterSpec for RdidDataFlashSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rdid_data_flash::R`](R) reader structure"]
impl crate::Readable for RdidDataFlashSpec {}
#[doc = "`write(|w| ..)` method takes [`rdid_data_flash::W`](W) writer structure"]
impl crate::Writable for RdidDataFlashSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rdid_data_flash to value 0"]
impl crate::Resettable for RdidDataFlashSpec {}
