#[doc = "Register `SCL_MAIN_ST_TIME_OUT` reader"]
pub type R = crate::R<SclMainStTimeOutSpec>;
#[doc = "Register `SCL_MAIN_ST_TIME_OUT` writer"]
pub type W = crate::W<SclMainStTimeOutSpec>;
#[doc = "Field `SCL_MAIN_ST_TO_I2C` reader - reg_scl_main_st_to_regno more than 23"]
pub type SclMainStToI2cR = crate::FieldReader;
#[doc = "Field `SCL_MAIN_ST_TO_I2C` writer - reg_scl_main_st_to_regno more than 23"]
pub type SclMainStToI2cW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_scl_main_st_to_regno more than 23"]
    #[inline(always)]
    pub fn scl_main_st_to_i2c(&self) -> SclMainStToI2cR {
        SclMainStToI2cR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_scl_main_st_to_regno more than 23"]
    #[inline(always)]
    pub fn scl_main_st_to_i2c(&mut self) -> SclMainStToI2cW<'_, SclMainStTimeOutSpec> {
        SclMainStToI2cW::new(self, 0)
    }
}
#[doc = "I2C_SCL_MAIN_ST_TIME_OUT_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`scl_main_st_time_out::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scl_main_st_time_out::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SclMainStTimeOutSpec;
impl crate::RegisterSpec for SclMainStTimeOutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scl_main_st_time_out::R`](R) reader structure"]
impl crate::Readable for SclMainStTimeOutSpec {}
#[doc = "`write(|w| ..)` method takes [`scl_main_st_time_out::W`](W) writer structure"]
impl crate::Writable for SclMainStTimeOutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCL_MAIN_ST_TIME_OUT to value 0x10"]
impl crate::Resettable for SclMainStTimeOutSpec {
    const RESET_VALUE: u32 = 0x10;
}
