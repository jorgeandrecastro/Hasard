#[doc = "Register `RD_MAC_SPI_SYS_2` reader"]
pub type R = crate::R<RdMacSpiSys2Spec>;
#[doc = "Field `SPI_PAD_CONF_1` reader - Stores the first part of SPI_PAD_CONF."]
pub type SpiPadConf1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first part of SPI_PAD_CONF."]
    #[inline(always)]
    pub fn spi_pad_conf_1(&self) -> SpiPadConf1R {
        SpiPadConf1R::new(self.bits)
    }
}
#[doc = "BLOCK1 data register 2.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys2Spec;
impl crate::RegisterSpec for RdMacSpiSys2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_2::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys2Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_2 to value 0"]
impl crate::Resettable for RdMacSpiSys2Spec {}
