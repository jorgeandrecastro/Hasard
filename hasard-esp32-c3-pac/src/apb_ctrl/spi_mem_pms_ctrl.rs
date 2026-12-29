#[doc = "Register `SPI_MEM_PMS_CTRL` reader"]
pub type R = crate::R<SpiMemPmsCtrlSpec>;
#[doc = "Register `SPI_MEM_PMS_CTRL` writer"]
pub type W = crate::W<SpiMemPmsCtrlSpec>;
#[doc = "Field `SPI_MEM_REJECT_INT` reader - reg_spi_mem_reject_int"]
pub type SpiMemRejectIntR = crate::BitReader;
#[doc = "Field `SPI_MEM_REJECT_CLR` writer - reg_spi_mem_reject_clr"]
pub type SpiMemRejectClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI_MEM_REJECT_CDE` reader - reg_spi_mem_reject_cde"]
pub type SpiMemRejectCdeR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - reg_spi_mem_reject_int"]
    #[inline(always)]
    pub fn spi_mem_reject_int(&self) -> SpiMemRejectIntR {
        SpiMemRejectIntR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:6 - reg_spi_mem_reject_cde"]
    #[inline(always)]
    pub fn spi_mem_reject_cde(&self) -> SpiMemRejectCdeR {
        SpiMemRejectCdeR::new(((self.bits >> 2) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 1 - reg_spi_mem_reject_clr"]
    #[inline(always)]
    pub fn spi_mem_reject_clr(&mut self) -> SpiMemRejectClrW<'_, SpiMemPmsCtrlSpec> {
        SpiMemRejectClrW::new(self, 1)
    }
}
#[doc = "APB_CTRL_SPI_MEM_PMS_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_pms_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_mem_pms_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpiMemPmsCtrlSpec;
impl crate::RegisterSpec for SpiMemPmsCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spi_mem_pms_ctrl::R`](R) reader structure"]
impl crate::Readable for SpiMemPmsCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`spi_mem_pms_ctrl::W`](W) writer structure"]
impl crate::Writable for SpiMemPmsCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SPI_MEM_PMS_CTRL to value 0"]
impl crate::Resettable for SpiMemPmsCtrlSpec {}
