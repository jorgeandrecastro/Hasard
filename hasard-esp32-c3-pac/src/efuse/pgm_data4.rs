#[doc = "Register `PGM_DATA4` reader"]
pub type R = crate::R<PgmData4Spec>;
#[doc = "Register `PGM_DATA4` writer"]
pub type W = crate::W<PgmData4Spec>;
#[doc = "Field `PGM_DATA_4` reader - The content of the 4th 32-bit data to be programmed."]
pub type PgmData4R = crate::FieldReader<u32>;
#[doc = "Field `PGM_DATA_4` writer - The content of the 4th 32-bit data to be programmed."]
pub type PgmData4W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 4th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_4(&self) -> PgmData4R {
        PgmData4R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 4th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_4(&mut self) -> PgmData4W<'_, PgmData4Spec> {
        PgmData4W::new(self, 0)
    }
}
#[doc = "Register 4 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmData4Spec;
impl crate::RegisterSpec for PgmData4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_data4::R`](R) reader structure"]
impl crate::Readable for PgmData4Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_data4::W`](W) writer structure"]
impl crate::Writable for PgmData4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_DATA4 to value 0"]
impl crate::Resettable for PgmData4Spec {}
