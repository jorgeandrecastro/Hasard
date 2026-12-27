#[doc = "Register `gpio_dbg_report` reader"]
pub type R = crate::R<GpioDbgReportSpec>;
#[doc = "Register `gpio_dbg_report` writer"]
pub type W = crate::W<GpioDbgReportSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_dbg_report register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_report::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_report::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioDbgReportSpec;
impl crate::RegisterSpec for GpioDbgReportSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_dbg_report::R`](R) reader structure"]
impl crate::Readable for GpioDbgReportSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_dbg_report::W`](W) writer structure"]
impl crate::Writable for GpioDbgReportSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_dbg_report to value 0"]
impl crate::Resettable for GpioDbgReportSpec {}
