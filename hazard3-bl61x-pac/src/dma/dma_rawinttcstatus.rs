#[doc = "Register `dma_rawinttcstatus` reader"]
pub type R = crate::R<DmaRawinttcstatusSpec>;
#[doc = "Field `dma_rawinttcstatus` reader - "]
pub type DmaRawinttcstatusR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinttcstatus(&self) -> DmaRawinttcstatusR {
        DmaRawinttcstatusR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "dma_rawinttcstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_rawinttcstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaRawinttcstatusSpec;
impl crate::RegisterSpec for DmaRawinttcstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_rawinttcstatus::R`](R) reader structure"]
impl crate::Readable for DmaRawinttcstatusSpec {}
#[doc = "`reset()` method sets dma_rawinttcstatus to value 0"]
impl crate::Resettable for DmaRawinttcstatusSpec {}
