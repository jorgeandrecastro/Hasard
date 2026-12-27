#[doc = "Register `qspi_ctrl` reader"]
pub type R = crate::R<QspiCtrlSpec>;
#[doc = "Register `qspi_ctrl` writer"]
pub type W = crate::W<QspiCtrlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "qspi_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QspiCtrlSpec;
impl crate::RegisterSpec for QspiCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qspi_ctrl::R`](R) reader structure"]
impl crate::Readable for QspiCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`qspi_ctrl::W`](W) writer structure"]
impl crate::Writable for QspiCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets qspi_ctrl to value 0"]
impl crate::Resettable for QspiCtrlSpec {}
