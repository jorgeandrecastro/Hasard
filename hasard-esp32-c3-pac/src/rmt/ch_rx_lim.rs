#[doc = "Register `CH%s_RX_LIM` reader"]
pub type R = crate::R<ChRxLimSpec>;
#[doc = "Register `CH%s_RX_LIM` writer"]
pub type W = crate::W<ChRxLimSpec>;
#[doc = "Field `RX_LIM` reader - reg_rmt_rx_lim_ch2."]
pub type RxLimR = crate::FieldReader<u16>;
#[doc = "Field `RX_LIM` writer - reg_rmt_rx_lim_ch2."]
pub type RxLimW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - reg_rmt_rx_lim_ch2."]
    #[inline(always)]
    pub fn rx_lim(&self) -> RxLimR {
        RxLimR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - reg_rmt_rx_lim_ch2."]
    #[inline(always)]
    pub fn rx_lim(&mut self) -> RxLimW<'_, ChRxLimSpec> {
        RxLimW::new(self, 0)
    }
}
#[doc = "RMT_CH2_RX_LIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_lim::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_lim::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChRxLimSpec;
impl crate::RegisterSpec for ChRxLimSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_rx_lim::R`](R) reader structure"]
impl crate::Readable for ChRxLimSpec {}
#[doc = "`write(|w| ..)` method takes [`ch_rx_lim::W`](W) writer structure"]
impl crate::Writable for ChRxLimSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_RX_LIM to value 0x80"]
impl crate::Resettable for ChRxLimSpec {
    const RESET_VALUE: u32 = 0x80;
}
