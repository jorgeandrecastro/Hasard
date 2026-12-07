#[doc = "Register `tzc_uart_ctrl` reader"]
pub type R = crate::R<TzcUartCtrlSpec>;
#[doc = "Register `tzc_uart_ctrl` writer"]
pub type W = crate::W<TzcUartCtrlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_uart_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_uart_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_uart_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcUartCtrlSpec;
impl crate::RegisterSpec for TzcUartCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_uart_ctrl::R`](R) reader structure"]
impl crate::Readable for TzcUartCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_uart_ctrl::W`](W) writer structure"]
impl crate::Writable for TzcUartCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_uart_ctrl to value 0"]
impl crate::Resettable for TzcUartCtrlSpec {}
