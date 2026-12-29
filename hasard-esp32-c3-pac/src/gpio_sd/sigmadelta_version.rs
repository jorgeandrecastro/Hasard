#[doc = "Register `SIGMADELTA_VERSION` reader"]
pub type R = crate::R<SigmadeltaVersionSpec>;
#[doc = "Register `SIGMADELTA_VERSION` writer"]
pub type W = crate::W<SigmadeltaVersionSpec>;
#[doc = "Field `GPIO_SD_DATE` reader - Version control register."]
pub type GpioSdDateR = crate::FieldReader<u32>;
#[doc = "Field `GPIO_SD_DATE` writer - Version control register."]
pub type GpioSdDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - Version control register."]
    #[inline(always)]
    pub fn gpio_sd_date(&self) -> GpioSdDateR {
        GpioSdDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - Version control register."]
    #[inline(always)]
    pub fn gpio_sd_date(&mut self) -> GpioSdDateW<'_, SigmadeltaVersionSpec> {
        GpioSdDateW::new(self, 0)
    }
}
#[doc = "Version Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta_version::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta_version::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SigmadeltaVersionSpec;
impl crate::RegisterSpec for SigmadeltaVersionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sigmadelta_version::R`](R) reader structure"]
impl crate::Readable for SigmadeltaVersionSpec {}
#[doc = "`write(|w| ..)` method takes [`sigmadelta_version::W`](W) writer structure"]
impl crate::Writable for SigmadeltaVersionSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SIGMADELTA_VERSION to value 0x0200_6230"]
impl crate::Resettable for SigmadeltaVersionSpec {
    const RESET_VALUE: u32 = 0x0200_6230;
}
