#[doc = "Register `data_write` reader"]
pub type R = crate::R<DataWriteSpec>;
#[doc = "Register `data_write` writer"]
pub type W = crate::W<DataWriteSpec>;
#[doc = "Field `spi_fifo_wdata` reader - "]
pub type SpiFifoWdataR = crate::FieldReader<u32>;
#[doc = "Field `spi_fifo_wdata` writer - "]
pub type SpiFifoWdataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spi_fifo_wdata(&self) -> SpiFifoWdataR {
        SpiFifoWdataR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spi_fifo_wdata(&mut self) -> SpiFifoWdataW<'_, DataWriteSpec> {
        SpiFifoWdataW::new(self, 0)
    }
}
#[doc = "FIFO write data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_write::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_write::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataWriteSpec;
impl crate::RegisterSpec for DataWriteSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_write::R`](R) reader structure"]
impl crate::Readable for DataWriteSpec {}
#[doc = "`write(|w| ..)` method takes [`data_write::W`](W) writer structure"]
impl crate::Writable for DataWriteSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_write to value 0"]
impl crate::Resettable for DataWriteSpec {}
