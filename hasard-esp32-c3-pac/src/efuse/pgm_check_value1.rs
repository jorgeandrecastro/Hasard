#[doc = "Register `PGM_CHECK_VALUE1` reader"]
pub type R = crate::R<PgmCheckValue1Spec>;
#[doc = "Register `PGM_CHECK_VALUE1` writer"]
pub type W = crate::W<PgmCheckValue1Spec>;
#[doc = "Field `PGM_RS_DATA_1` reader - The content of the 1st 32-bit RS code to be programmed."]
pub type PgmRsData1R = crate::FieldReader<u32>;
#[doc = "Field `PGM_RS_DATA_1` writer - The content of the 1st 32-bit RS code to be programmed."]
pub type PgmRsData1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 1st 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_1(&self) -> PgmRsData1R {
        PgmRsData1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 1st 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_1(&mut self) -> PgmRsData1W<'_, PgmCheckValue1Spec> {
        PgmRsData1W::new(self, 0)
    }
}
#[doc = "Register 1 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmCheckValue1Spec;
impl crate::RegisterSpec for PgmCheckValue1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_check_value1::R`](R) reader structure"]
impl crate::Readable for PgmCheckValue1Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_check_value1::W`](W) writer structure"]
impl crate::Writable for PgmCheckValue1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_CHECK_VALUE1 to value 0"]
impl crate::Resettable for PgmCheckValue1Spec {}
