#[doc = "Register `data_write` writer"]
pub type W = crate::W<DataWriteSpec>;
#[doc = "Field `value` writer - Write data to FIFO"]
pub type ValueW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl W {
    #[doc = "Bits 0:7 - Write data to FIFO"]
    #[inline(always)]
    pub fn value(&mut self) -> ValueW<'_, DataWriteSpec> {
        ValueW::new(self, 0)
    }
}
#[doc = "FIFO write data register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_write::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataWriteSpec;
impl crate::RegisterSpec for DataWriteSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`data_write::W`](W) writer structure"]
impl crate::Writable for DataWriteSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_write to value 0"]
impl crate::Resettable for DataWriteSpec {}
