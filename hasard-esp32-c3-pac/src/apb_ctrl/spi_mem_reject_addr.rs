#[doc = "Register `SPI_MEM_REJECT_ADDR` reader"]
pub type R = crate::R<SpiMemRejectAddrSpec>;
#[doc = "Field `SPI_MEM_REJECT_ADDR` reader - reg_spi_mem_reject_addr"]
pub type SpiMemRejectAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_spi_mem_reject_addr"]
    #[inline(always)]
    pub fn spi_mem_reject_addr(&self) -> SpiMemRejectAddrR {
        SpiMemRejectAddrR::new(self.bits)
    }
}
#[doc = "APB_CTRL_SPI_MEM_REJECT_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_reject_addr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpiMemRejectAddrSpec;
impl crate::RegisterSpec for SpiMemRejectAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spi_mem_reject_addr::R`](R) reader structure"]
impl crate::Readable for SpiMemRejectAddrSpec {}
#[doc = "`reset()` method sets SPI_MEM_REJECT_ADDR to value 0"]
impl crate::Resettable for SpiMemRejectAddrSpec {}
