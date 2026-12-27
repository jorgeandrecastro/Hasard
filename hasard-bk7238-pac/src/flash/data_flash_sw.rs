#[doc = "Register `data_flash_sw` reader"]
pub type R = crate::R<DataFlashSwSpec>;
#[doc = "Register `data_flash_sw` writer"]
pub type W = crate::W<DataFlashSwSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "data_flash_sw register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_flash_sw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_flash_sw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataFlashSwSpec;
impl crate::RegisterSpec for DataFlashSwSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_flash_sw::R`](R) reader structure"]
impl crate::Readable for DataFlashSwSpec {}
#[doc = "`write(|w| ..)` method takes [`data_flash_sw::W`](W) writer structure"]
impl crate::Writable for DataFlashSwSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_flash_sw to value 0"]
impl crate::Resettable for DataFlashSwSpec {}
