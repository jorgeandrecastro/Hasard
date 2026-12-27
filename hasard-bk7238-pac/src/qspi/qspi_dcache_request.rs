#[doc = "Register `qspi_dcache_request` reader"]
pub type R = crate::R<QspiDcacheRequestSpec>;
#[doc = "Register `qspi_dcache_request` writer"]
pub type W = crate::W<QspiDcacheRequestSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "qspi_dcache_request register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_request::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_request::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheRequestSpec;
impl crate::RegisterSpec for QspiDcacheRequestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_request::R`](R) reader structure"]
impl crate::Readable for QspiDcacheRequestSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_request::W`](W) writer structure"]
impl crate::Writable for QspiDcacheRequestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_request to value 0"]
impl crate::Resettable for QspiDcacheRequestSpec {}
