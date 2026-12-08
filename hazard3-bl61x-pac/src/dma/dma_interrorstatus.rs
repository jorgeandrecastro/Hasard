#[doc = "Register `dma_interrorstatus` reader"]
pub type R = crate::R<DmaInterrorstatusSpec>;
#[doc = "Field `dma_interrorstatus` reader - "]
pub type DmaInterrorstatusR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrorstatus(&self) -> DmaInterrorstatusR {
        DmaInterrorstatusR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_interrorstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_interrorstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaInterrorstatusSpec;
impl crate::RegisterSpec for DmaInterrorstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_interrorstatus::R`](R) reader structure"]
impl crate::Readable for DmaInterrorstatusSpec {}
#[doc = "`reset()` method sets dma_interrorstatus to value 0"]
impl crate::Resettable for DmaInterrorstatusSpec {}
