#[doc = "Register `qspi_dcache_rd_addr` reader"]
pub type R = crate::R<QspiDcacheRdAddrSpec>;
#[doc = "Register `qspi_dcache_rd_addr` writer"]
pub type W = crate::W<QspiDcacheRdAddrSpec>;
#[doc = "Field `qspi_dcache_rd_addr_enable` reader - "]
pub type QspiDcacheRdAddrEnableR = crate::BitReader;
#[doc = "Field `qspi_dcache_rd_addr_enable` writer - "]
pub type QspiDcacheRdAddrEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_rd_addr_enable(&self) -> QspiDcacheRdAddrEnableR {
        QspiDcacheRdAddrEnableR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn qspi_dcache_rd_addr_enable(&mut self) -> QspiDcacheRdAddrEnableW<'_, QspiDcacheRdAddrSpec> {
        QspiDcacheRdAddrEnableW::new(self, 0)
    }
}
#[doc = "qspi_dcache_rd_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiDcacheRdAddrSpec;
impl crate::RegisterSpec for QspiDcacheRdAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_dcache_rd_addr::R`](R) reader structure"]
impl crate::Readable for QspiDcacheRdAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_dcache_rd_addr::W`](W) writer structure"]
impl crate::Writable for QspiDcacheRdAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_dcache_rd_addr to value 0"]
impl crate::Resettable for QspiDcacheRdAddrSpec {}
