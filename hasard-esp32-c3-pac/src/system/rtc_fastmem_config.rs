#[doc = "Register `RTC_FASTMEM_CONFIG` reader"]
pub type R = crate::R<RtcFastmemConfigSpec>;
#[doc = "Register `RTC_FASTMEM_CONFIG` writer"]
pub type W = crate::W<RtcFastmemConfigSpec>;
#[doc = "Field `RTC_MEM_CRC_START` reader - reg_rtc_mem_crc_start"]
pub type RtcMemCrcStartR = crate::BitReader;
#[doc = "Field `RTC_MEM_CRC_START` writer - reg_rtc_mem_crc_start"]
pub type RtcMemCrcStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTC_MEM_CRC_ADDR` reader - reg_rtc_mem_crc_addr"]
pub type RtcMemCrcAddrR = crate::FieldReader<u16>;
#[doc = "Field `RTC_MEM_CRC_ADDR` writer - reg_rtc_mem_crc_addr"]
pub type RtcMemCrcAddrW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
#[doc = "Field `RTC_MEM_CRC_LEN` reader - reg_rtc_mem_crc_len"]
pub type RtcMemCrcLenR = crate::FieldReader<u16>;
#[doc = "Field `RTC_MEM_CRC_LEN` writer - reg_rtc_mem_crc_len"]
pub type RtcMemCrcLenW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
#[doc = "Field `RTC_MEM_CRC_FINISH` reader - reg_rtc_mem_crc_finish"]
pub type RtcMemCrcFinishR = crate::BitReader;
impl R {
    #[doc = "Bit 8 - reg_rtc_mem_crc_start"]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&self) -> RtcMemCrcStartR {
        RtcMemCrcStartR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:19 - reg_rtc_mem_crc_addr"]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&self) -> RtcMemCrcAddrR {
        RtcMemCrcAddrR::new(((self.bits >> 9) & 0x07ff) as u16)
    }
    #[doc = "Bits 20:30 - reg_rtc_mem_crc_len"]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&self) -> RtcMemCrcLenR {
        RtcMemCrcLenR::new(((self.bits >> 20) & 0x07ff) as u16)
    }
    #[doc = "Bit 31 - reg_rtc_mem_crc_finish"]
    #[inline(always)]
    pub fn rtc_mem_crc_finish(&self) -> RtcMemCrcFinishR {
        RtcMemCrcFinishR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 8 - reg_rtc_mem_crc_start"]
    #[inline(always)]
    pub fn rtc_mem_crc_start(&mut self) -> RtcMemCrcStartW<'_, RtcFastmemConfigSpec> {
        RtcMemCrcStartW::new(self, 8)
    }
    #[doc = "Bits 9:19 - reg_rtc_mem_crc_addr"]
    #[inline(always)]
    pub fn rtc_mem_crc_addr(&mut self) -> RtcMemCrcAddrW<'_, RtcFastmemConfigSpec> {
        RtcMemCrcAddrW::new(self, 9)
    }
    #[doc = "Bits 20:30 - reg_rtc_mem_crc_len"]
    #[inline(always)]
    pub fn rtc_mem_crc_len(&mut self) -> RtcMemCrcLenW<'_, RtcFastmemConfigSpec> {
        RtcMemCrcLenW::new(self, 20)
    }
}
#[doc = "fast memory config register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_fastmem_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_fastmem_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcFastmemConfigSpec;
impl crate::RegisterSpec for RtcFastmemConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_fastmem_config::R`](R) reader structure"]
impl crate::Readable for RtcFastmemConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`rtc_fastmem_config::W`](W) writer structure"]
impl crate::Writable for RtcFastmemConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RTC_FASTMEM_CONFIG to value 0x7ff0_0000"]
impl crate::Resettable for RtcFastmemConfigSpec {
    const RESET_VALUE: u32 = 0x7ff0_0000;
}
