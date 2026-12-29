#[doc = "Register `NTIMG_DATE` reader"]
pub type R = crate::R<NtimgDateSpec>;
#[doc = "Register `NTIMG_DATE` writer"]
pub type W = crate::W<NtimgDateSpec>;
#[doc = "Field `NTIMGS_DATE` reader - reg_ntimers_date."]
pub type NtimgsDateR = crate::FieldReader<u32>;
#[doc = "Field `NTIMGS_DATE` writer - reg_ntimers_date."]
pub type NtimgsDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - reg_ntimers_date."]
    #[inline(always)]
    pub fn ntimgs_date(&self) -> NtimgsDateR {
        NtimgsDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - reg_ntimers_date."]
    #[inline(always)]
    pub fn ntimgs_date(&mut self) -> NtimgsDateW<'_, NtimgDateSpec> {
        NtimgsDateW::new(self, 0)
    }
}
#[doc = "TIMG_NTIMG_DATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ntimg_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ntimg_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NtimgDateSpec;
impl crate::RegisterSpec for NtimgDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ntimg_date::R`](R) reader structure"]
impl crate::Readable for NtimgDateSpec {}
#[doc = "`write(|w| ..)` method takes [`ntimg_date::W`](W) writer structure"]
impl crate::Writable for NtimgDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NTIMG_DATE to value 0x0200_6191"]
impl crate::Resettable for NtimgDateSpec {
    const RESET_VALUE: u32 = 0x0200_6191;
}
