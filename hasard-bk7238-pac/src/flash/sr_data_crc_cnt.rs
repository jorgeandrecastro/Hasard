#[doc = "Register `sr_data_crc_cnt` reader"]
pub type R = crate::R<SrDataCrcCntSpec>;
#[doc = "Register `sr_data_crc_cnt` writer"]
pub type W = crate::W<SrDataCrcCntSpec>;
#[doc = "Field `sr_data_flash` reader - "]
pub type SrDataFlashR = crate::FieldReader;
#[doc = "Field `sr_data_flash` writer - "]
pub type SrDataFlashW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `crc_error_count` reader - "]
pub type CrcErrorCountR = crate::FieldReader;
#[doc = "Field `crc_error_count` writer - "]
pub type CrcErrorCountW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `data_flash_sw_sel` reader - "]
pub type DataFlashSwSelR = crate::FieldReader;
#[doc = "Field `data_flash_sw_sel` writer - "]
pub type DataFlashSwSelW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `data_sw_flash_sel` reader - "]
pub type DataSwFlashSelR = crate::FieldReader;
#[doc = "Field `data_sw_flash_sel` writer - "]
pub type DataSwFlashSelW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `page_write_en` reader - "]
pub type PageWriteEnR = crate::BitReader;
#[doc = "Field `page_write_en` writer - "]
pub type PageWriteEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sr_data_flash(&self) -> SrDataFlashR {
        SrDataFlashR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn crc_error_count(&self) -> CrcErrorCountR {
        CrcErrorCountR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn data_flash_sw_sel(&self) -> DataFlashSwSelR {
        DataFlashSwSelR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21"]
    #[inline(always)]
    pub fn data_sw_flash_sel(&self) -> DataSwFlashSelR {
        DataSwFlashSelR::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn page_write_en(&self) -> PageWriteEnR {
        PageWriteEnR::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sr_data_flash(&mut self) -> SrDataFlashW<'_, SrDataCrcCntSpec> {
        SrDataFlashW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn crc_error_count(&mut self) -> CrcErrorCountW<'_, SrDataCrcCntSpec> {
        CrcErrorCountW::new(self, 8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn data_flash_sw_sel(&mut self) -> DataFlashSwSelW<'_, SrDataCrcCntSpec> {
        DataFlashSwSelW::new(self, 16)
    }
    #[doc = "Bits 19:21"]
    #[inline(always)]
    pub fn data_sw_flash_sel(&mut self) -> DataSwFlashSelW<'_, SrDataCrcCntSpec> {
        DataSwFlashSelW::new(self, 19)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn page_write_en(&mut self) -> PageWriteEnW<'_, SrDataCrcCntSpec> {
        PageWriteEnW::new(self, 30)
    }
}
#[doc = "sr_data_crc_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`sr_data_crc_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sr_data_crc_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SrDataCrcCntSpec;
impl crate::RegisterSpec for SrDataCrcCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sr_data_crc_cnt::R`](R) reader structure"]
impl crate::Readable for SrDataCrcCntSpec {}
#[doc = "`write(|w| ..)` method takes [`sr_data_crc_cnt::W`](W) writer structure"]
impl crate::Writable for SrDataCrcCntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sr_data_crc_cnt to value 0"]
impl crate::Resettable for SrDataCrcCntSpec {}
