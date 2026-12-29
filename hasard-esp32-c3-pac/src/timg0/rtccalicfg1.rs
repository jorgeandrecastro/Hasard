#[doc = "Register `RTCCALICFG1` reader"]
pub type R = crate::R<Rtccalicfg1Spec>;
#[doc = "Field `RTC_CALI_CYCLING_DATA_VLD` reader - rtc_cali_cycling_data_vld"]
pub type RtcCaliCyclingDataVldR = crate::BitReader;
#[doc = "Field `RTC_CALI_VALUE` reader - rtc_cali_value"]
pub type RtcCaliValueR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - rtc_cali_cycling_data_vld"]
    #[inline(always)]
    pub fn rtc_cali_cycling_data_vld(&self) -> RtcCaliCyclingDataVldR {
        RtcCaliCyclingDataVldR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 7:31 - rtc_cali_value"]
    #[inline(always)]
    pub fn rtc_cali_value(&self) -> RtcCaliValueR {
        RtcCaliValueR::new((self.bits >> 7) & 0x01ff_ffff)
    }
}
#[doc = "TIMG_RTCCALICFG1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`rtccalicfg1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rtccalicfg1Spec;
impl crate::RegisterSpec for Rtccalicfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtccalicfg1::R`](R) reader structure"]
impl crate::Readable for Rtccalicfg1Spec {}
#[doc = "`reset()` method sets RTCCALICFG1 to value 0"]
impl crate::Resettable for Rtccalicfg1Spec {}
