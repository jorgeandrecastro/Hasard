#[doc = "Register `qspi_dcache_wr_dat` reader"]
pub type R = crate::R<QspiDcacheWrDatSpec>;
#[doc = "Register `qspi_dcache_wr_dat` writer"]
pub type W = crate::W<QspiDcacheWrDatSpec>;
#[doc = "Field `qspi_dcache_wr_dat_enable` reader - "]
pub type QspiDcacheWrDatEnableR = crate::BitReader;
#[doc = "Field `qspi_dcache_wr_dat_enable` writer - "]
pub type QspiDcacheWrDatEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_wr_dat_enable(&self) -> QspiDcacheWrDatEnableR {
        QspiDcacheWrDatEnableR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_wr_dat_enable(&mut self) -> QspiDcacheWrDatEnableW<'_, QspiDcacheWrDatSpec> {
        QspiDcacheWrDatEnableW::new(self, 0)
    }
}
#[doc = "qspi_dcache_wr_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_wr_dat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_wr_dat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheWrDatSpec;
impl crate::RegisterSpec for QspiDcacheWrDatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_wr_dat::R`](R) reader structure"]
impl crate::Readable for QspiDcacheWrDatSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_wr_dat::W`](W) writer structure"]
impl crate::Writable for QspiDcacheWrDatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_wr_dat to value 0"]
impl crate::Resettable for QspiDcacheWrDatSpec {}
