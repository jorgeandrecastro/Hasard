#[doc = "Register `dma_enbldchns` reader"]
pub type R = crate::R<DmaEnbldchnsSpec>;
#[doc = "Field `dma_enabledchannels` reader - "]
pub type DmaEnabledchannelsR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_enabledchannels(&self) -> DmaEnabledchannelsR {
        DmaEnabledchannelsR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_enbldchns (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_enbldchns::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaEnbldchnsSpec;
impl crate::RegisterSpec for DmaEnbldchnsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_enbldchns::R`](R) reader structure"]
impl crate::Readable for DmaEnbldchnsSpec {}
#[doc = "`reset()` method sets dma_enbldchns to value 0"]
impl crate::Resettable for DmaEnbldchnsSpec {}
