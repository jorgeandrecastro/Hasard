#[doc = "Register `RD_MAC_SPI_SYS_4` reader"]
pub type R = crate::R<RdMacSpiSys4Spec>;
#[doc = "Field `SYS_DATA_PART0_1` reader - Stores the fist 32 bits of the zeroth part of system data."]
pub type SysDataPart0_1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fist 32 bits of the zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_1(&self) -> SysDataPart0_1R {
        SysDataPart0_1R::new(self.bits)
    }
}
#[doc = "BLOCK1 data register 4.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdMacSpiSys4Spec;
impl crate::RegisterSpec for RdMacSpiSys4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_mac_spi_sys_4::R`](R) reader structure"]
impl crate::Readable for RdMacSpiSys4Spec {}
#[doc = "`reset()` method sets RD_MAC_SPI_SYS_4 to value 0"]
impl crate::Resettable for RdMacSpiSys4Spec {}
