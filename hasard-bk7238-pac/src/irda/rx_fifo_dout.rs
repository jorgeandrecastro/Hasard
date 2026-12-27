#[doc = "Register `rx_fifo_dout` reader"]
pub type R = crate::R<RxFifoDoutSpec>;
#[doc = "Register `rx_fifo_dout` writer"]
pub type W = crate::W<RxFifoDoutSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "rx_fifo_dout register\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_fifo_dout::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_fifo_dout::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxFifoDoutSpec;
impl crate::RegisterSpec for RxFifoDoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_fifo_dout::R`](R) reader structure"]
impl crate::Readable for RxFifoDoutSpec {}
#[doc = "`write(|w| ..)` method takes [`rx_fifo_dout::W`](W) writer structure"]
impl crate::Writable for RxFifoDoutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rx_fifo_dout to value 0"]
impl crate::Resettable for RxFifoDoutSpec {}
