#[doc = "Register `CH%s_RX_CARRIER_RM` reader"]
pub type R = crate::R<ChRxCarrierRmSpec>;
#[doc = "Register `CH%s_RX_CARRIER_RM` writer"]
pub type W = crate::W<ChRxCarrierRmSpec>;
#[doc = "Field `CARRIER_LOW_THRES` reader - reg_carrier_low_thres_ch2."]
pub type CarrierLowThresR = crate::FieldReader<u16>;
#[doc = "Field `CARRIER_LOW_THRES` writer - reg_carrier_low_thres_ch2."]
pub type CarrierLowThresW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `CARRIER_HIGH_THRES` reader - reg_carrier_high_thres_ch2."]
pub type CarrierHighThresR = crate::FieldReader<u16>;
#[doc = "Field `CARRIER_HIGH_THRES` writer - reg_carrier_high_thres_ch2."]
pub type CarrierHighThresW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - reg_carrier_low_thres_ch2."]
    #[inline(always)]
    pub fn carrier_low_thres(&self) -> CarrierLowThresR {
        CarrierLowThresR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - reg_carrier_high_thres_ch2."]
    #[inline(always)]
    pub fn carrier_high_thres(&self) -> CarrierHighThresR {
        CarrierHighThresR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - reg_carrier_low_thres_ch2."]
    #[inline(always)]
    pub fn carrier_low_thres(&mut self) -> CarrierLowThresW<'_, ChRxCarrierRmSpec> {
        CarrierLowThresW::new(self, 0)
    }
    #[doc = "Bits 16:31 - reg_carrier_high_thres_ch2."]
    #[inline(always)]
    pub fn carrier_high_thres(&mut self) -> CarrierHighThresW<'_, ChRxCarrierRmSpec> {
        CarrierHighThresW::new(self, 16)
    }
}
#[doc = "RMT_CH2_RX_CARRIER_RM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_carrier_rm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_carrier_rm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChRxCarrierRmSpec;
impl crate::RegisterSpec for ChRxCarrierRmSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_rx_carrier_rm::R`](R) reader structure"]
impl crate::Readable for ChRxCarrierRmSpec {}
#[doc = "`write(|w| ..)` method takes [`ch_rx_carrier_rm::W`](W) writer structure"]
impl crate::Writable for ChRxCarrierRmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_RX_CARRIER_RM to value 0"]
impl crate::Resettable for ChRxCarrierRmSpec {}
