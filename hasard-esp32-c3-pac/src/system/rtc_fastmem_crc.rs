#[doc = "Register `RTC_FASTMEM_CRC` reader"]
pub type R = crate::R<RtcFastmemCrcSpec>;
#[doc = "Field `RTC_MEM_CRC_RES` reader - reg_rtc_mem_crc_res"]
pub type RtcMemCrcResR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_rtc_mem_crc_res"]
    #[inline(always)]
    pub fn rtc_mem_crc_res(&self) -> RtcMemCrcResR {
        RtcMemCrcResR::new(self.bits)
    }
}
#[doc = "reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_fastmem_crc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcFastmemCrcSpec;
impl crate::RegisterSpec for RtcFastmemCrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_fastmem_crc::R`](R) reader structure"]
impl crate::Readable for RtcFastmemCrcSpec {}
#[doc = "`reset()` method sets RTC_FASTMEM_CRC to value 0"]
impl crate::Resettable for RtcFastmemCrcSpec {}
