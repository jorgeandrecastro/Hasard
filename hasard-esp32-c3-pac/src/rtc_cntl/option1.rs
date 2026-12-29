#[doc = "Register `OPTION1` reader"]
pub type R = crate::R<Option1Spec>;
#[doc = "Register `OPTION1` writer"]
pub type W = crate::W<Option1Spec>;
#[doc = "Field `FORCE_DOWNLOAD_BOOT` reader - force chip entry download mode"]
pub type ForceDownloadBootR = crate::BitReader;
#[doc = "Field `FORCE_DOWNLOAD_BOOT` writer - force chip entry download mode"]
pub type ForceDownloadBootW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - force chip entry download mode"]
    #[inline(always)]
    pub fn force_download_boot(&self) -> ForceDownloadBootR {
        ForceDownloadBootR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - force chip entry download mode"]
    #[inline(always)]
    pub fn force_download_boot(&mut self) -> ForceDownloadBootW<'_, Option1Spec> {
        ForceDownloadBootW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`option1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`option1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Option1Spec;
impl crate::RegisterSpec for Option1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`option1::R`](R) reader structure"]
impl crate::Readable for Option1Spec {}
#[doc = "`write(|w| ..)` method takes [`option1::W`](W) writer structure"]
impl crate::Writable for Option1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OPTION1 to value 0"]
impl crate::Resettable for Option1Spec {}
