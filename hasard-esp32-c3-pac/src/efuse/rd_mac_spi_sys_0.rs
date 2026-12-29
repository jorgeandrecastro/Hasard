#[doc = "Register `RD_MAC_SPI_SYS_0` reader"]
pub type R = crate::R<RdMacSpiSys0Spec>;
#[doc = "Field `MAC_0` reader - Stores the low 32 bits of MAC address."]
pub type Mac0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the low 32 bits of MAC address."]
    #[inline(always)]
    pub fn mac_0(&self) -> Mac0R {
        Mac0R::new(self.bits)
    }
}
#[doc = "BLOCK1 data register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys0Spec;
impl crate::RegisterSpec for RdMacSpiSys0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_0::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys0Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_0 to value 0"]
impl crate::Resettable for RdMacSpiSys0Spec {}
