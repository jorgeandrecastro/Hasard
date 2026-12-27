#[doc = "Register `qspi_dcache_rd_dat` reader"]
pub type R = crate::R<QspiDcacheRdDatSpec>;
#[doc = "Register `qspi_dcache_rd_dat` writer"]
pub type W = crate::W<QspiDcacheRdDatSpec>;
#[doc = "Field `qspi_dcache_rd_dat_enable` reader - "]
pub type QspiDcacheRdDatEnableR = crate::BitReader;
#[doc = "Field `qspi_dcache_rd_dat_enable` writer - "]
pub type QspiDcacheRdDatEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_rd_dat_enable(&self) -> QspiDcacheRdDatEnableR {
        QspiDcacheRdDatEnableR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_rd_dat_enable(&mut self) -> QspiDcacheRdDatEnableW<'_, QspiDcacheRdDatSpec> {
        QspiDcacheRdDatEnableW::new(self, 0)
    }
}
#[doc = "qspi_dcache_rd_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_dat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_dat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheRdDatSpec;
impl crate::RegisterSpec for QspiDcacheRdDatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_rd_dat::R`](R) reader structure"]
impl crate::Readable for QspiDcacheRdDatSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_rd_dat::W`](W) writer structure"]
impl crate::Writable for QspiDcacheRdDatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_rd_dat to value 0"]
impl crate::Resettable for QspiDcacheRdDatSpec {}
