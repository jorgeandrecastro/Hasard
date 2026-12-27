#[doc = "Register `qspi_dcache_rd_cmd` reader"]
pub type R = crate::R<QspiDcacheRdCmdSpec>;
#[doc = "Register `qspi_dcache_rd_cmd` writer"]
pub type W = crate::W<QspiDcacheRdCmdSpec>;
#[doc = "Field `qspi_dcache_ed_cmd_enable` reader - "]
pub type QspiDcacheEdCmdEnableR = crate::BitReader;
#[doc = "Field `qspi_dcache_ed_cmd_enable` writer - "]
pub type QspiDcacheEdCmdEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_ed_cmd_enable(&self) -> QspiDcacheEdCmdEnableR {
        QspiDcacheEdCmdEnableR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_ed_cmd_enable(&mut self) -> QspiDcacheEdCmdEnableW<'_, QspiDcacheRdCmdSpec> {
        QspiDcacheEdCmdEnableW::new(self, 0)
    }
}
#[doc = "qspi_dcache_rd_cmd register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_cmd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_cmd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheRdCmdSpec;
impl crate::RegisterSpec for QspiDcacheRdCmdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_rd_cmd::R`](R) reader structure"]
impl crate::Readable for QspiDcacheRdCmdSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_rd_cmd::W`](W) writer structure"]
impl crate::Writable for QspiDcacheRdCmdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_rd_cmd to value 0"]
impl crate::Resettable for QspiDcacheRdCmdSpec {}
