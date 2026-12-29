#[doc = "Register `INT_RAW_TIMERS` reader"]
pub type R = crate::R<IntRawTimersSpec>;
#[doc = "Field `T0_INT_RAW` reader - t0_int_raw"]
pub type T0IntRawR = crate::BitReader;
#[doc = "Field `WDT_INT_RAW` reader - wdt_int_raw"]
pub type WdtIntRawR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - t0_int_raw"]
    #[inline(always)]
    pub fn t0_int_raw(&self) -> T0IntRawR {
        T0IntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - wdt_int_raw"]
    #[inline(always)]
    pub fn wdt_int_raw(&self) -> WdtIntRawR {
        WdtIntRawR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "INT_RAW_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_timers::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawTimersSpec;
impl crate::RegisterSpec for IntRawTimersSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw_timers::R`](R) reader structure"]
impl crate::Readable for IntRawTimersSpec {}
#[doc = "`reset()` method sets INT_RAW_TIMERS to value 0"]
impl crate::Resettable for IntRawTimersSpec {}
