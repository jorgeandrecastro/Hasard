#[doc = "Register `dma_intstatus` reader"]
pub type R = crate::R<DmaIntstatusSpec>;
#[doc = "Field `dma_intstatus` reader - "]
pub type DmaIntstatusR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_intstatus(&self) -> DmaIntstatusR {
        DmaIntstatusR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_intstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_intstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaIntstatusSpec;
impl crate::RegisterSpec for DmaIntstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_intstatus::R`](R) reader structure"]
impl crate::Readable for DmaIntstatusSpec {}
#[doc = "`reset()` method sets dma_intstatus to value 0"]
impl crate::Resettable for DmaIntstatusSpec {}
