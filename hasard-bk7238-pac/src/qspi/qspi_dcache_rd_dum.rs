#[doc = "Register `qspi_dcache_rd_dum` reader"]
pub type R = crate::R<QspiDcacheRdDumSpec>;
#[doc = "Register `qspi_dcache_rd_dum` writer"]
pub type W = crate::W<QspiDcacheRdDumSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "qspi_dcache_rd_dum register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_dum::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_dum::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheRdDumSpec;
impl crate::RegisterSpec for QspiDcacheRdDumSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_rd_dum::R`](R) reader structure"]
impl crate::Readable for QspiDcacheRdDumSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_rd_dum::W`](W) writer structure"]
impl crate::Writable for QspiDcacheRdDumSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_rd_dum to value 0"]
impl crate::Resettable for QspiDcacheRdDumSpec {}
