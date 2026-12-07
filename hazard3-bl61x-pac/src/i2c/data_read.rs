#[doc = "Register `data_read` reader"]
pub type R = crate::R<DataReadSpec>;
#[doc = "Field `value` reader - Read data from FIFO"]
pub type ValueR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Read data from FIFO"]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "FIFO read data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_read::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataReadSpec;
impl crate::RegisterSpec for DataReadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_read::R`](R) reader structure"]
impl crate::Readable for DataReadSpec {}
#[doc = "`reset()` method sets data_read to value 0"]
impl crate::Resettable for DataReadSpec {}
