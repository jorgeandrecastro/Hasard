#[doc = "Register `PGM_CHECK_VALUE0` reader"]
pub type R = crate::R<PgmCheckValue0Spec>;
#[doc = "Register `PGM_CHECK_VALUE0` writer"]
pub type W = crate::W<PgmCheckValue0Spec>;
#[doc = "Field `PGM_RS_DATA_0` reader - The content of the 0th 32-bit RS code to be programmed."]
pub type PgmRsData0R = crate::FieldReader<u32>;
#[doc = "Field `PGM_RS_DATA_0` writer - The content of the 0th 32-bit RS code to be programmed."]
pub type PgmRsData0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The content of the 0th 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_0(&self) -> PgmRsData0R {
        PgmRsData0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The content of the 0th 32-bit RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_rs_data_0(&mut self) -> PgmRsData0W<'_, PgmCheckValue0Spec> {
        PgmRsData0W::new(self, 0)
    }
}
#[doc = "Register 0 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgmCheckValue0Spec;
impl crate::RegisterSpec for PgmCheckValue0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pgm_check_value0::R`](R) reader structure"]
impl crate::Readable for PgmCheckValue0Spec {}
#[doc = "`write(|w| ..)` method takes [`pgm_check_value0::W`](W) writer structure"]
impl crate::Writable for PgmCheckValue0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PGM_CHECK_VALUE0 to value 0"]
impl crate::Resettable for PgmCheckValue0Spec {}
