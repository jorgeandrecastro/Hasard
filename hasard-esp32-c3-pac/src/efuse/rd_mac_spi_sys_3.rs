#[doc = "Register `RD_MAC_SPI_SYS_3` reader"]
pub type R = crate::R<RdMacSpiSys3Spec>;
#[doc = "Field `SPI_PAD_CONF_2` reader - Stores the second part of SPI_PAD_CONF."]
pub type SpiPadConf2R = crate::FieldReader<u32>;
#[doc = "Field `SYS_DATA_PART0_0` reader - Stores the fist 14 bits of the zeroth part of system data."]
pub type SysDataPart0_0R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:17 - Stores the second part of SPI_PAD_CONF."]
    #[inline(always)]
    pub fn spi_pad_conf_2(&self) -> SpiPadConf2R {
        SpiPadConf2R::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:31 - Stores the fist 14 bits of the zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_0(&self) -> SysDataPart0_0R {
        SysDataPart0_0R::new(((self.bits >> 18) & 0x3fff) as u16)
    }
}
#[doc = "BLOCK1 data register 3.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys3Spec;
impl crate::RegisterSpec for RdMacSpiSys3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_3::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys3Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_3 to value 0"]
impl crate::Resettable for RdMacSpiSys3Spec {}
