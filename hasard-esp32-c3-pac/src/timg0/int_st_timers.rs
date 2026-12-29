#[doc = "Register `INT_ST_TIMERS` reader"]
pub type R = crate::R<IntStTimersSpec>;
#[doc = "Field `T0_INT_ST` reader - t0_int_st"]
pub type T0IntStR = crate::BitReader;
#[doc = "Field `WDT_INT_ST` reader - wdt_int_st"]
pub type WdtIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - t0_int_st"]
    #[inline(always)]
    pub fn t0_int_st(&self) -> T0IntStR {
        T0IntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - wdt_int_st"]
    #[inline(always)]
    pub fn wdt_int_st(&self) -> WdtIntStR {
        WdtIntStR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "INT_ST_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_timers::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStTimersSpec;
impl crate::RegisterSpec for IntStTimersSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st_timers::R`](R) reader structure"]
impl crate::Readable for IntStTimersSpec {}
#[doc = "`reset()` method sets INT_ST_TIMERS to value 0"]
impl crate::Resettable for IntStTimersSpec {}
