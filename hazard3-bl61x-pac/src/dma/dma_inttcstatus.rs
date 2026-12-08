#[doc = "Register `dma_inttcstatus` reader"]
pub type R = crate::R<DmaInttcstatusSpec>;
#[doc = "Field `dma_inttcstatus` reader - "]
pub type DmaInttcstatusR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcstatus(&self) -> DmaInttcstatusR {
        DmaInttcstatusR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_inttcstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_inttcstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaInttcstatusSpec;
impl crate::RegisterSpec for DmaInttcstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_inttcstatus::R`](R) reader structure"]
impl crate::Readable for DmaInttcstatusSpec {}
#[doc = "`reset()` method sets dma_inttcstatus to value 0"]
impl crate::Resettable for DmaInttcstatusSpec {}
