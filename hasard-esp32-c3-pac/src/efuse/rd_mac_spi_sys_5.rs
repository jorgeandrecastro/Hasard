#[doc = "Register `RD_MAC_SPI_SYS_5` reader"]
pub type R = crate::R<RdMacSpiSys5Spec>;
#[doc = "Field `SYS_DATA_PART0_2` reader - Stores the second 32 bits of the zeroth part of system data."]
pub type SysDataPart0_2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of the zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_2(&self) -> SysDataPart0_2R {
        SysDataPart0_2R::new(self.bits)
    }
}
#[doc = "BLOCK1 data register 5.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys5Spec;
impl crate::RegisterSpec for RdMacSpiSys5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_5::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys5Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_5 to value 0"]
impl crate::Resettable for RdMacSpiSys5Spec {}
