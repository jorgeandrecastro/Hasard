#[doc = "Register `PGM_DATA3` reader"]
pub type R = crate::R<PgmData3Spec>;
#[doc = "Register `PGM_DATA3` writer"]
pub type W = crate::W<PgmData3Spec>;
#[doc = "Field `PGM_DATA_3` reader - The content of the 3rd 32-bit data to be programmed."]
pub type PgmData3R = crate::FieldReader<u32>;
#[doc = "Field `PGM_DATA_3` writer - The content of the 3rd 32-bit data to be programmed."]
pub type PgmData3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 3rd 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_3(&self) -> PgmData3R {
        PgmData3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 3rd 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_3(&mut self) -> PgmData3W<'_, PgmData3Spec> {
        PgmData3W::new(self, 0)
    }
}
#[doc = "Register 3 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmData3Spec;
impl crate::RegisterSpec for PgmData3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_data3::R`](R) reader structure"]
impl crate::Readable for PgmData3Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_data3::W`](W) writer structure"]
impl crate::Writable for PgmData3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_DATA3 to value 0"]
impl crate::Resettable for PgmData3Spec {}
