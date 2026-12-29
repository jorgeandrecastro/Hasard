#[doc = "Register `PGM_DATA7` reader"]
pub type R = crate::R<PgmData7Spec>;
#[doc = "Register `PGM_DATA7` writer"]
pub type W = crate::W<PgmData7Spec>;
#[doc = "Field `PGM_DATA_7` reader - The content of the 7th 32-bit data to be programmed."]
pub type PgmData7R = crate::FieldReader<u32>;
#[doc = "Field `PGM_DATA_7` writer - The content of the 7th 32-bit data to be programmed."]
pub type PgmData7W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 7th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_7(&self) -> PgmData7R {
        PgmData7R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 7th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_7(&mut self) -> PgmData7W<'_, PgmData7Spec> {
        PgmData7W::new(self, 0)
    }
}
#[doc = "Register 7 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmData7Spec;
impl crate::RegisterSpec for PgmData7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_data7::R`](R) reader structure"]
impl crate::Readable for PgmData7Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_data7::W`](W) writer structure"]
impl crate::Writable for PgmData7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_DATA7 to value 0"]
impl crate::Resettable for PgmData7Spec {}
