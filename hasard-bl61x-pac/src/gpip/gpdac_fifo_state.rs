#[doc = "Register `gpdac_fifo_state` reader"]
pub type R = crate::R<GpdacFifoStateSpec>;
#[doc = "Register `gpdac_fifo_state` writer"]
pub type W = crate::W<GpdacFifoStateSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Transmit FIFO state of Generic Digital-to-Analog Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_fifo_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_fifo_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpdacFifoStateSpec;
impl crate::RegisterSpec for GpdacFifoStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpdac_fifo_state::R`](R) reader structure"]
impl crate::Readable for GpdacFifoStateSpec {}
#[doc = "`write(|w| ..)` method takes [`gpdac_fifo_state::W`](W) writer structure"]
impl crate::Writable for GpdacFifoStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpdac_fifo_state to value 0"]
impl crate::Resettable for GpdacFifoStateSpec {}
