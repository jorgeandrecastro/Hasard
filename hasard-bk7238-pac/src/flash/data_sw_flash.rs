#[doc = "Register `data_sw_flash` reader"]
pub type R = crate::R<DataSwFlashSpec>;
#[doc = "Register `data_sw_flash` writer"]
pub type W = crate::W<DataSwFlashSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "data_sw_flash register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_sw_flash::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_sw_flash::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataSwFlashSpec;
impl crate::RegisterSpec for DataSwFlashSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_sw_flash::R`](R) reader structure"]
impl crate::Readable for DataSwFlashSpec {}
#[doc = "`write(|w| ..)` method takes [`data_sw_flash::W`](W) writer structure"]
impl crate::Writable for DataSwFlashSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_sw_flash to value 0"]
impl crate::Resettable for DataSwFlashSpec {}
