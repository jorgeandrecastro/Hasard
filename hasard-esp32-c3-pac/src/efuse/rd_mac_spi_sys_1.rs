#[doc = "Register `RD_MAC_SPI_SYS_1` reader"]
pub type R = crate::R<RdMacSpiSys1Spec>;
#[doc = "Field `MAC_1` reader - Stores the high 16 bits of MAC address."]
pub type Mac1R = crate::FieldReader<u16>;
#[doc = "Field `SPI_PAD_CONF_0` reader - Stores the zeroth part of SPI_PAD_CONF."]
pub type SpiPadConf0R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Stores the high 16 bits of MAC address."]
    #[inline(always)]
    pub fn mac_1(&self) -> Mac1R {
        Mac1R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Stores the zeroth part of SPI_PAD_CONF."]
    #[inline(always)]
    pub fn spi_pad_conf_0(&self) -> SpiPadConf0R {
        SpiPadConf0R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "BLOCK1 data register 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys1Spec;
impl crate::RegisterSpec for RdMacSpiSys1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_1::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys1Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_1 to value 0"]
impl crate::Resettable for RdMacSpiSys1Spec {}
