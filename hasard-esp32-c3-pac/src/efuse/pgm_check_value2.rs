#[doc = "Register `PGM_CHECK_VALUE2` reader"]
pub type R = crate::R<PgmCheckValue2Spec>;
#[doc = "Register `PGM_CHECK_VALUE2` writer"]
pub type W = crate::W<PgmCheckValue2Spec>;
#[doc = "Field `PGM_RS_DATA_2` reader - The content of the 2nd 32-bit RS code to be programmed."]
pub type PgmRsData2R = crate::FieldReader<u32>;
#[doc = "Field `PGM_RS_DATA_2` writer - The content of the 2nd 32-bit RS code to be programmed."]
pub type PgmRsData2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 2nd 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_2(&self) -> PgmRsData2R {
        PgmRsData2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 2nd 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_2(&mut self) -> PgmRsData2W<'_, PgmCheckValue2Spec> {
        PgmRsData2W::new(self, 0)
    }
}
#[doc = "Register 2 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmCheckValue2Spec;
impl crate::RegisterSpec for PgmCheckValue2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_check_value2::R`](R) reader structure"]
impl crate::Readable for PgmCheckValue2Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_check_value2::W`](W) writer structure"]
impl crate::Writable for PgmCheckValue2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_CHECK_VALUE2 to value 0"]
impl crate::Resettable for PgmCheckValue2Spec {}
