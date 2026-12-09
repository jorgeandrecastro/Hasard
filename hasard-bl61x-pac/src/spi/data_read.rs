#[doc = "Register `data_read` reader"]
pub type R = crate::R<DataReadSpec>;
#[doc = "Register `data_read` writer"]
pub type W = crate::W<DataReadSpec>;
#[doc = "Field `spi_fifo_rdata` reader - "]
pub type SpiFifoRdataR = crate::FieldReader<u32>;
#[doc = "Field `spi_fifo_rdata` writer - "]
pub type SpiFifoRdataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spi_fifo_rdata(&self) -> SpiFifoRdataR {
        SpiFifoRdataR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spi_fifo_rdata(&mut self) -> SpiFifoRdataW<'_, DataReadSpec> {
        SpiFifoRdataW::new(self, 0)
    }
}
#[doc = "FIFO read data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_read::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_read::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataReadSpec;
impl crate::RegisterSpec for DataReadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_read::R`](R) reader structure"]
impl crate::Readable for DataReadSpec {}
#[doc = "`write(|w| ..)` method takes [`data_read::W`](W) writer structure"]
impl crate::Writable for DataReadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data_read to value 0"]
impl crate::Resettable for DataReadSpec {}
