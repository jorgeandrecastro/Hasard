#[doc = "Register `dma_rawinterrorstatus` reader"]
pub type R = crate::R<DmaRawinterrorstatusSpec>;
#[doc = "Field `dma_rawinterrorstatus` reader - "]
pub type DmaRawinterrorstatusR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinterrorstatus(&self) -> DmaRawinterrorstatusR {
        DmaRawinterrorstatusR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_rawinterrorstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_rawinterrorstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaRawinterrorstatusSpec;
impl crate::RegisterSpec for DmaRawinterrorstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_rawinterrorstatus::R`](R) reader structure"]
impl crate::Readable for DmaRawinterrorstatusSpec {}
#[doc = "`reset()` method sets dma_rawinterrorstatus to value 0"]
impl crate::Resettable for DmaRawinterrorstatusSpec {}
