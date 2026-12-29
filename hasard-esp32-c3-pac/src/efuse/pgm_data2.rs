#[doc = "Register `PGM_DATA2` reader"]
pub type R = crate::R<PgmData2Spec>;
#[doc = "Register `PGM_DATA2` writer"]
pub type W = crate::W<PgmData2Spec>;
#[doc = "Field `PGM_DATA_2` reader - The content of the 2nd 32-bit data to be programmed."]
pub type PgmData2R = crate::FieldReader<u32>;
#[doc = "Field `PGM_DATA_2` writer - The content of the 2nd 32-bit data to be programmed."]
pub type PgmData2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 2nd 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_2(&self) -> PgmData2R {
        PgmData2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 2nd 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_2(&mut self) -> PgmData2W<'_, PgmData2Spec> {
        PgmData2W::new(self, 0)
    }
}
#[doc = "Register 2 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmData2Spec;
impl crate::RegisterSpec for PgmData2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_data2::R`](R) reader structure"]
impl crate::Readable for PgmData2Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_data2::W`](W) writer structure"]
impl crate::Writable for PgmData2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_DATA2 to value 0"]
impl crate::Resettable for PgmData2Spec {}
